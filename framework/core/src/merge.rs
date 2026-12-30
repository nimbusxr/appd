//! Records settled by merge.
//!
//! Most stored records have one authority: a write made away from it is a request, sent to it
//! later and run again there (see `replay`). A team may instead declare that a kind of record
//! is settled by merge: every node that the operator enrolled writes its own copy, copies are
//! exchanged in any order, any number of times, between any of them, and they all arrive at
//! the same record. No authority is needed, so nodes that can reach each other and not the
//! origin still agree.
//!
//! The component does not change. It reads and writes its entity's state as it always did. Its
//! team says, for each key of that state, how two copies of it come together:
//!
//!   counter   a number: what each node added and took away is kept apart and summed
//!   fields    an object: each field is its last writer's, and a removed field stays removed
//!   last      any value: the last writer's (the default)
//!   most      a number: the largest anyone has written
//!   least     a number: the smallest
//!   union     a list, as a set: everything anyone has put in it
//!
//! Beside the state the host keeps this module's `Doc`: who wrote what, and when. After a
//! component's operation the host calls `absorb`, which reads the difference between what the
//! record said and what the state now holds as this node's writes. Two docs come together
//! with `join`, which is commutative, associative and idempotent (the tests show it for
//! generated docs): that is what makes the order and number of exchanges irrelevant.
//!
//! What a merge cannot do is refuse: two nodes that cannot reach each other can both take the
//! last one in stock. A kind is settled by merge or by authority, never both; a team chooses
//! merge where a count that is briefly wrong is better than a building that cannot go on.
use crate::sign::canonical;
use appd_engine::Json;
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, BTreeSet};
use ts_rs::TS;

/// key -> how copies of it merge. "*" is every key not named; without it, `last`.
pub type Policies = BTreeMap<String, String>;

fn policy<'a>(policies: &'a Policies, key: &str) -> &'a str {
    policies.get(key).or_else(|| policies.get("*")).map(String::as_str).unwrap_or("last")
}

/// One value and who wrote it last. No value: it was removed.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct Written {
    pub value: Option<Json>,
    /// A clock reading that only grows within a record: a later write beats an earlier one.
    pub at: u64,
    /// The node that wrote it.
    pub by: String,
}

impl Written {
    fn newer(&self, other: &Written) -> bool {
        (self.at, &self.by, self.value.as_ref().map(canonical)) > (other.at, &other.by, other.value.as_ref().map(canonical))
    }
}

/// What is kept for one key of a record's state.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "as", rename_all = "lowercase")]
pub enum Cell {
    /// node -> how much it has added; node -> how much it has taken away.
    Counter { up: BTreeMap<String, f64>, down: BTreeMap<String, f64> },
    Fields { fields: BTreeMap<String, Written> },
    Last { last: Written },
    Least { value: f64 },
    Most { value: f64 },
    /// canonical JSON of an item -> the item.
    Union { items: BTreeMap<String, Json> },
}

impl Cell {
    fn rank(&self) -> u8 {
        match self {
            Cell::Counter { .. } => 0,
            Cell::Fields { .. } => 1,
            Cell::Last { .. } => 2,
            Cell::Least { .. } => 3,
            Cell::Most { .. } => 4,
            Cell::Union { .. } => 5,
        }
    }

    fn fresh(policy: &str) -> Cell {
        match policy {
            "counter" => Cell::Counter { up: BTreeMap::new(), down: BTreeMap::new() },
            "fields" => Cell::Fields { fields: BTreeMap::new() },
            "most" => Cell::Most { value: f64::NEG_INFINITY },
            "least" => Cell::Least { value: f64::INFINITY },
            "union" => Cell::Union { items: BTreeMap::new() },
            _ => Cell::Last { last: Written { value: None, at: 0, by: String::new() } },
        }
    }

    fn is(&self, policy: &str) -> bool {
        self.rank() == Cell::fresh(policy).rank()
    }

    /// What this key's value is now. None: there is none.
    fn value(&self) -> Option<Value> {
        match self {
            Cell::Counter { up, down } => Some(number(up.values().sum::<f64>() - down.values().sum::<f64>())),
            Cell::Fields { fields } => Some(Value::Object(fields.iter().filter_map(|(name, w)| w.value.clone().map(|v| (name.clone(), v))).collect())),
            Cell::Last { last } => last.value.clone(),
            Cell::Most { value } | Cell::Least { value } => value.is_finite().then(|| number(*value)),
            Cell::Union { items } => Some(Value::Array(items.values().cloned().collect())),
        }
    }

    fn newest(&self) -> u64 {
        match self {
            Cell::Fields { fields } => fields.values().map(|w| w.at).max().unwrap_or(0),
            Cell::Last { last } => last.at,
            _ => 0,
        }
    }

    fn join(&self, other: &Cell) -> Cell {
        let most = |a: &BTreeMap<String, f64>, b: &BTreeMap<String, f64>| {
            let mut out = a.clone();
            for (node, n) in b {
                let had = out.entry(node.clone()).or_insert(*n);
                *had = had.max(*n);
            }
            out
        };
        match (self, other) {
            (Cell::Counter { up: a, down: b }, Cell::Counter { up: c, down: d }) => Cell::Counter { up: most(a, c), down: most(b, d) },
            (Cell::Fields { fields: a }, Cell::Fields { fields: b }) => {
                let mut fields = a.clone();
                for (name, theirs) in b {
                    match fields.get(name) {
                        Some(mine) if !theirs.newer(mine) => {}
                        _ => {
                            fields.insert(name.clone(), theirs.clone());
                        }
                    }
                }
                Cell::Fields { fields }
            }
            (Cell::Last { last: a }, Cell::Last { last: b }) => Cell::Last { last: if b.newer(a) { b.clone() } else { a.clone() } },
            (Cell::Most { value: a }, Cell::Most { value: b }) => Cell::Most { value: a.max(*b) },
            (Cell::Least { value: a }, Cell::Least { value: b }) => Cell::Least { value: a.min(*b) },
            (Cell::Union { items: a }, Cell::Union { items: b }) => Cell::Union { items: a.iter().chain(b).map(|(k, v)| (k.clone(), v.clone())).collect() },
            // A key whose team changed how it merges: one way wins everywhere, the same one.
            (a, b) => if a.rank() >= b.rank() { a.clone() } else { b.clone() },
        }
    }

    /// This cell without what `node` is said to have written: a node knows its own writes, and
    /// takes nobody else's word for them.
    fn without(&self, node: &str) -> Option<Cell> {
        match self {
            Cell::Counter { up, down } => {
                let strip = |m: &BTreeMap<String, f64>| m.iter().filter(|(n, _)| n.as_str() != node).map(|(n, v)| (n.clone(), *v)).collect();
                Some(Cell::Counter { up: strip(up), down: strip(down) })
            }
            Cell::Fields { fields } => Some(Cell::Fields { fields: fields.iter().filter(|(_, w)| w.by != node).map(|(n, w)| (n.clone(), w.clone())).collect() }),
            Cell::Last { last } => (last.by != node).then(|| self.clone()),
            other => Some(other.clone()),
        }
    }
}

/// A whole number is written as one.
fn number(n: f64) -> Value {
    if n.fract() == 0.0 && n.abs() < 9_007_199_254_740_992.0 { json!(n as i64) } else { json!(n) }
}

fn amount(value: Option<&Value>) -> f64 {
    value.and_then(Value::as_f64).unwrap_or(0.0)
}

/// Two values that say the same thing: numbers by what they are worth, the rest as written.
fn same(a: Option<&Value>, b: Option<&Value>) -> bool {
    match (a, b) {
        (Some(Value::Number(x)), Some(Value::Number(y))) => x.as_f64() == y.as_f64(),
        (a, b) => a == b,
    }
}

/// Under which name the origin writes (framework/host/src/entity.ts). A node writes under its key.
pub const ORIGIN: &str = "origin";

/// Everything the host keeps about a record settled by merge.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
pub struct Doc {
    pub keys: BTreeMap<String, Cell>,
}

/// The record's state as its component reads it.
pub fn view(doc: &Doc) -> BTreeMap<String, Value> {
    doc.keys.iter().filter_map(|(key, cell)| cell.value().map(|v| (key.clone(), v))).collect()
}

/// Read the difference between what the record says and the state its component left as
/// writes by `me`, now.
pub fn absorb(doc: &Doc, policies: &Policies, state: &BTreeMap<String, Value>, me: &str, now: u64) -> Doc {
    let mut out = doc.clone();
    let at = now.max(doc.keys.values().map(Cell::newest).max().unwrap_or(0) + 1);
    let seen = view(doc);
    let keys: BTreeSet<&String> = seen.keys().chain(state.keys()).collect();
    for key in keys {
        let how = policy(policies, key);
        let (old, new) = (seen.get(key), state.get(key));
        let cell = out.keys.get(key).filter(|cell| cell.is(how)).cloned();
        // An object with nothing in it and no object at all are the same record.
        let empty = |v: Option<&Value>| v.is_none_or(|v| v.as_object().is_some_and(Map::is_empty));
        if cell.is_some() && (same(old, new) || (how == "fields" && empty(old) && empty(new))) {
            continue;
        }
        let old = if cell.is_some() { old } else { None };
        let mut cell = cell.unwrap_or_else(|| Cell::fresh(how));
        match &mut cell {
            Cell::Counter { up, down } => {
                let change = amount(new) - amount(old);
                if change > 0.0 {
                    *up.entry(me.to_string()).or_insert(0.0) += change;
                } else if change < 0.0 {
                    *down.entry(me.to_string()).or_insert(0.0) -= change;
                }
            }
            Cell::Fields { fields } => {
                let nothing = Map::new();
                let (was, is) = (old.and_then(Value::as_object).unwrap_or(&nothing), new.and_then(Value::as_object).unwrap_or(&nothing));
                for name in was.keys().chain(is.keys()).collect::<BTreeSet<_>>() {
                    if !same(was.get(name), is.get(name)) {
                        fields.insert(name.clone(), Written { value: is.get(name).cloned(), at, by: me.to_string() });
                    }
                }
            }
            Cell::Last { last } => *last = Written { value: new.cloned(), at, by: me.to_string() },
            Cell::Most { value } => *value = value.max(new.and_then(Value::as_f64).unwrap_or(f64::NEG_INFINITY)),
            Cell::Least { value } => *value = value.min(new.and_then(Value::as_f64).unwrap_or(f64::INFINITY)),
            Cell::Union { items } => {
                for item in new.and_then(Value::as_array).into_iter().flatten() {
                    items.insert(canonical(item), item.clone());
                }
            }
        }
        out.keys.insert(key.clone(), cell);
    }
    out
}

/// Two copies of a record, together. The order they are joined in, and how often, does not
/// change what comes out.
pub fn join(a: &Doc, b: &Doc) -> Doc {
    let mut out = a.clone();
    for (key, theirs) in &b.keys {
        let joined = match out.keys.get(key) {
            Some(mine) => mine.join(theirs),
            None => theirs.clone(),
        };
        out.keys.insert(key.clone(), joined);
    }
    out
}

/// Take another node's copy into mine, except for what it says I wrote.
pub fn join_from(mine: &Doc, theirs: &Doc, me: &str) -> Doc {
    join(mine, &without(theirs, me))
}

/// This copy without what `node` is said to have written.
pub fn without(doc: &Doc, node: &str) -> Doc {
    Doc { keys: doc.keys.iter().filter_map(|(key, cell)| cell.without(node).map(|cell| (key.clone(), cell))).collect() }
}

/// What `me` added to each counter between two states of a record, less what it took away.
/// Everything else a request does to a record reads the same when it is done twice.
pub fn wrote(before: &Doc, after: &Doc, me: &str) -> BTreeMap<String, f64> {
    let mine = |doc: &Doc, key: &str| match doc.keys.get(key) {
        Some(Cell::Counter { up, down }) => up.get(me).unwrap_or(&0.0) - down.get(me).unwrap_or(&0.0),
        _ => 0.0,
    };
    after.keys.keys().map(|key| (key.clone(), mine(after, key) - mine(before, key))).filter(|(_, n)| *n != 0.0).collect()
}

/// Take back what `me` had counted for a request that another node turns out to have counted
/// too. A count is never made less, only answered by its opposite, so copies of the record
/// that have not heard of this yet come to the same when they do. (With the opposite of what was
/// written, what was taken back stands again.)
pub fn take_back(doc: &Doc, wrote: &BTreeMap<String, f64>, me: &str) -> Doc {
    let mut out = doc.clone();
    for (key, n) in wrote {
        if let Some(Cell::Counter { up, down }) = out.keys.get_mut(key) {
            *(if *n > 0.0 { down } else { up }).entry(me.to_string()).or_insert(0.0) += n.abs();
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    fn stock() -> Policies {
        BTreeMap::from([("onHand".to_string(), "counter".to_string()), ("reservations".to_string(), "fields".to_string()), ("peak".to_string(), "most".to_string()), ("tags".to_string(), "union".to_string())])
    }
    fn state(pairs: &[(&str, Value)]) -> BTreeMap<String, Value> {
        pairs.iter().map(|(k, v)| (k.to_string(), v.clone())).collect()
    }

    #[test]
    fn two_nodes_that_cannot_reach_each_other_count_the_same_shelf() {
        let start = absorb(&Doc::default(), &stock(), &state(&[("onHand", json!(10))]), "origin", 1);
        // The stockroom receives five; the floor sells two. Neither has heard of the other.
        let stockroom = absorb(&start, &stock(), &state(&[("onHand", json!(15))]), "a", 2);
        let floor = absorb(&start, &stock(), &state(&[("onHand", json!(8))]), "b", 2);
        assert_eq!(view(&join(&stockroom, &floor))["onHand"], json!(13));
        assert_eq!(join(&stockroom, &floor), join(&floor, &stockroom));
        // Hearing the same thing twice changes nothing.
        assert_eq!(join(&join(&stockroom, &floor), &floor), join(&stockroom, &floor));
    }

    #[test]
    fn a_sale_that_two_nodes_made_is_counted_once_after_one_takes_it_back() {
        let start = absorb(&Doc::default(), &stock(), &state(&[("onHand", json!(10))]), "origin", 1);
        // The origin sold one and its answer was lost; the enrolled node sold the same one.
        let origin = absorb(&start, &stock(), &state(&[("onHand", json!(9))]), "origin", 2);
        let store = absorb(&start, &stock(), &state(&[("onHand", json!(9))]), "store", 2);
        let sold = wrote(&start, &origin, "origin");
        assert_eq!(sold, BTreeMap::from([("onHand".to_string(), -1.0)]));
        let back = take_back(&origin, &sold, "origin");
        assert_eq!(view(&join(&back, &store))["onHand"], json!(9));
        // Somebody who had merged both before hears of it later.
        assert_eq!(view(&join(&join(&origin, &store), &back))["onHand"], json!(9));
        // It was the store's that had to go: the origin's stands again, and the store's does not.
        let again = take_back(&back, &BTreeMap::from([("onHand".to_string(), 1.0)]), "origin");
        assert_eq!(view(&again)["onHand"], json!(9));
        assert_eq!(view(&join(&again, &take_back(&store, &wrote(&start, &store, "store"), "store")))["onHand"], json!(9));
    }

    #[test]
    fn each_field_of_an_object_is_its_last_writers() {
        let start = absorb(&Doc::default(), &stock(), &state(&[("reservations", json!({ "o1": 1 }))]), "origin", 1);
        let a = absorb(&start, &stock(), &state(&[("reservations", json!({ "o1": 1, "o2": 2 }))]), "a", 5);
        let b = absorb(&start, &stock(), &state(&[("reservations", json!({}))]), "b", 6);
        assert_eq!(view(&join(&a, &b))["reservations"], json!({ "o2": 2 }));
    }

    #[test]
    fn a_node_takes_nobodys_word_for_what_it_wrote_itself() {
        let mine = absorb(&Doc::default(), &stock(), &state(&[("onHand", json!(10))]), "origin", 1);
        let forged = absorb(&Doc::default(), &stock(), &state(&[("onHand", json!(1000))]), "origin", 1);
        assert_eq!(view(&join_from(&mine, &forged, "origin"))["onHand"], json!(10));
        let theirs = absorb(&mine, &stock(), &state(&[("onHand", json!(7))]), "a", 2);
        assert_eq!(view(&join_from(&mine, &theirs, "origin"))["onHand"], json!(7));
        assert_eq!((view(&without(&theirs, "origin"))["onHand"].clone(), view(&without(&theirs, "a"))["onHand"].clone()), (json!(-3), json!(10)));
    }

    #[test]
    fn what_was_absorbed_reads_back_as_it_was_written() {
        let s = state(&[("onHand", json!(4)), ("reservations", json!({ "o1": 2 })), ("note", json!("count on Friday")), ("peak", json!(9)), ("tags", json!(["a", "b"]))]);
        let doc = absorb(&Doc::default(), &stock(), &s, "a", 1);
        assert_eq!(view(&doc), s);
        let mut next = s.clone();
        next.remove("note");
        next.insert("onHand".into(), json!(1));
        assert_eq!(view(&absorb(&doc, &stock(), &next, "b", 1)), next);
    }

    fn a_value() -> impl Strategy<Value = Value> {
        prop_oneof![(0i64..20).prop_map(|n| json!(n)), "[a-c]{1,2}".prop_map(|s| json!(s))]
    }
    fn a_state() -> impl Strategy<Value = BTreeMap<String, Value>> {
        (0i64..30, prop::collection::btree_map("[a-c]", 0i64..5, 0..3), prop::option::of(a_value()), 0i64..30, prop::collection::vec("[a-c]", 0..3)).prop_map(|(on_hand, reservations, note, peak, tags)| {
            let mut s = state(&[("onHand", json!(on_hand)), ("reservations", json!(reservations)), ("peak", json!(peak)), ("tags", json!(tags))]);
            if let Some(note) = note {
                s.insert("note".into(), note);
            }
            s
        })
    }
    /// A record as some node might hold it: a few writes by a few nodes, joined in some order.
    fn a_doc() -> impl Strategy<Value = Doc> {
        prop::collection::vec((a_state(), "[a-c]", 1u64..6, any::<bool>()), 0..5).prop_map(|writes| {
            let mut docs = vec![Doc::default()];
            for (s, node, at, branch) in writes {
                let base = if branch { docs[0].clone() } else { docs[docs.len() - 1].clone() };
                docs.push(absorb(&base, &stock(), &s, &node, at));
            }
            docs.iter().fold(Doc::default(), |all, doc| join(&all, doc))
        })
    }

    proptest! {
        #[test]
        fn joining_is_commutative(a in a_doc(), b in a_doc()) {
            prop_assert_eq!(join(&a, &b), join(&b, &a));
        }

        #[test]
        fn joining_is_associative(a in a_doc(), b in a_doc(), c in a_doc()) {
            prop_assert_eq!(join(&join(&a, &b), &c), join(&a, &join(&b, &c)));
        }

        #[test]
        fn joining_is_idempotent(a in a_doc(), b in a_doc()) {
            prop_assert_eq!(join(&a, &a), a.clone());
            prop_assert_eq!(join(&join(&a, &b), &b), join(&a, &b));
        }

        #[test]
        fn a_write_is_what_is_read_back(doc in a_doc(), s in a_state(), at in 1u64..9) {
            let after = view(&absorb(&doc, &stock(), &s, "z", at));
            for key in ["onHand", "reservations", "note"] {
                prop_assert!(same(after.get(key), s.get(key)), "{}: {:?} is not {:?}", key, after.get(key), s.get(key));
            }
        }
    }
}
