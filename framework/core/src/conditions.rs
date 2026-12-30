//! Conditions: what a component says must hold, and which component of the application answers.
//!
//! A component names a condition in its manifest: `when`, what must hold each time it is used,
//! and `embed`, what must hold of a node for it to be embedded there. What the name means is
//! the application's. Whichever component provides it, in the scope or by import, is asked, and
//! says yes or no. The core has no idea what was asked: only who answers, in which order, and
//! what follows from the answer.
//!
//! Everything short of a yes is a no: nobody answers, the one that answers fails or says
//! something else, or it is itself a component whose own condition does not hold.
//!
//! A host asks in rounds. It is told what can be asked now ([`next`]), asks, and comes back
//! with the answers, until there is nothing left to ask. What an answering component uses may
//! have conditions of its own, and those are asked first.
use crate::data::Published;
use appd_engine::calculus::{cap_key, name_in};
use appd_engine::{Allow, EpisodeView, Lifecycle};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use ts_rs::TS;

/// scope -> the conditions that hold there, by key ("scope/cap:name"), for one node with the
/// sessions it has.
pub type Held = BTreeMap<String, Vec<String>>;

/// One condition to ask, and whom.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct Ask {
    pub key: String,
    /// The condition as whoever named it wrote it.
    pub name: String,
    pub episode: String,
    pub entrypoint: String,
}

/// Do all of these hold?
pub fn hold(when: &[String], held: &[String]) -> bool {
    when.iter().all(|key| held.contains(key))
}

/// Do all of these hold in a scope of a node?
pub fn hold_in(when: &[String], held: &Held, scope: &str) -> bool {
    when.is_empty() || held.get(scope).is_some_and(|held| hold(when, held))
}

/// Conditions by name, for a sentence: `"a"` or `"a" and "b"`.
pub fn named(when: &[String]) -> String {
    when.iter().map(|key| format!("\"{}\"", name_in(key))).collect::<Vec<_>>().join(" and ")
}

/// The component that answers a condition, if there is one: whoever provides the capability of
/// that name in that scope now.
fn answers<'a>(p: &'a Published, key: &str) -> Option<&'a EpisodeView> {
    let (scope, name) = key.split_once("/cap:")?;
    p.snapshot.episodes.values().filter(|ep| ep.scope == scope && ep.provides.contains_key(name)).max_by_key(|ep| (ep.state == Lifecycle::Active, ep.seq))
}

/// These episodes and everything they use, and what those use.
fn used<'a>(p: &'a Published, from: Vec<&'a EpisodeView>, now: u64) -> BTreeMap<&'a str, &'a EpisodeView> {
    let (mut out, mut todo) = (BTreeMap::new(), from);
    while let Some(ep) = todo.pop() {
        if out.insert(ep.key.as_str(), ep).is_none() {
            todo.extend(ep.view.values().filter_map(|target| p.episode(&target.episode, now)));
        }
    }
    out
}

/// The conditions a request to a scope may come to depend on: those of the scope's components,
/// of what they use, and of whoever registered something with any of these.
pub fn of_requests(p: &Published, scope: &str, now: u64) -> BTreeSet<String> {
    let mut reached = used(p, p.snapshot.episodes.values().filter(|ep| ep.scope == scope).collect(), now);
    loop {
        let tables = reached.values().flat_map(|ep| ep.provides.keys().map(move |name| cap_key(&ep.scope, name)));
        let owners: Vec<&EpisodeView> = tables.filter_map(|key| p.snapshot.tables.get(&key)).flatten().filter_map(|entry| p.snapshot.episodes.get(&entry.episode)).filter(|ep| !reached.contains_key(ep.key.as_str())).collect();
        if owners.is_empty() {
            break;
        }
        reached.extend(used(p, owners, now));
    }
    reached.values().flat_map(|ep| ep.when.iter().cloned()).collect()
}

fn conditions(allow: Option<&Allow>) -> &[String] {
    allow.and_then(Allow::conditions).unwrap_or_default()
}

/// What a component says must hold of a node: for its code, for copies of its records, and for what the node asks outside.
fn of_node(ep: &EpisodeView) -> impl Iterator<Item = &String> {
    let records = ep.entities.values().flat_map(|kind| {
        let copy = match &kind.copy {
            Some(appd_engine::Copying::Allow(allow)) => conditions(Some(allow)),
            _ => &[],
        };
        copy.iter().chain(conditions(kind.begin.as_ref()))
    });
    let asked = ep.outside.values().flat_map(|allow| conditions(Some(allow)));
    conditions(ep.embed.as_ref()).iter().chain(conditions(ep.keyed.as_ref().map(|keyed| &keyed.embed))).chain(asked).chain(records)
}

/// The conditions in a scope that decide what a node holds, rather than who may use it.
pub fn of_nodes(p: &Published, scope: &str) -> BTreeSet<String> {
    p.snapshot.episodes.values().filter(|ep| ep.scope == scope).flat_map(of_node).cloned().collect()
}

/// The scopes in which anything depends on a condition: a node is asked about those only.
pub fn scopes(p: &Published, now: u64) -> Vec<String> {
    let all: BTreeSet<&String> = p.snapshot.episodes.values().map(|ep| &ep.scope).collect();
    all.into_iter().filter(|scope| !of_nodes(p, scope).is_empty() || !of_requests(p, scope, now).is_empty()).cloned().collect()
}

/// What to ask next, given what was answered. Empty: there is nothing more to ask, and what was
/// not answered with a yes does not hold. `node`: also what decides what a node holds.
pub fn next(p: &Published, scope: &str, node: bool, answered: &BTreeMap<String, bool>, now: u64) -> Vec<Ask> {
    next_with(p, scope, node, BTreeSet::new(), answered, now)
}
/// The same, and `more` are asked for too.
pub fn next_with(p: &Published, scope: &str, node: bool, more: BTreeSet<String>, answered: &BTreeMap<String, bool>, now: u64) -> Vec<Ask> {
    let mut todo: Vec<String> = of_requests(p, scope, now).into_iter().chain(more).collect();
    if node {
        todo.extend(of_nodes(p, scope));
    }
    // For each condition, those that have to be known before whoever answers it can be asked.
    let mut before: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    while let Some(key) = todo.pop() {
        if before.contains_key(&key) {
            continue;
        }
        let first: BTreeSet<String> = answers(p, &key).map(|ep| used(p, vec![ep], now).values().flat_map(|ep| ep.when.iter().cloned()).collect()).unwrap_or_default();
        todo.extend(first.iter().cloned());
        before.insert(key, first);
    }
    // A no that nobody has to be asked for: there is no one to ask, or whoever it is may not be used.
    let mut known = answered.clone();
    loop {
        let no: Vec<String> = before.keys().filter(|key| !known.contains_key(*key) && answers(p, key).is_none_or(|ep| ep.when.iter().any(|when| known.get(when) == Some(&false)))).cloned().collect();
        if no.is_empty() {
            break;
        }
        known.extend(no.into_iter().map(|key| (key, false)));
    }
    before.iter().filter(|(key, first)| !known.contains_key(*key) && first.iter().all(|key| known.contains_key(key))).filter_map(|(key, _)| {
        let (ep, name) = (answers(p, key)?, name_in(key));
        Some(Ask { key: key.clone(), name: name.into(), episode: ep.key.clone(), entrypoint: ep.provides[name].entrypoint.clone() })
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};

    fn ep(scope: &str, name: &str, more: Value) -> Value {
        let mut ep = json!({
            "key": format!("{scope}/{name}#1"), "entry": format!("{scope}/{name}"), "scope": scope, "name": name, "family": format!("{scope}/{name}"), "arm": format!("{scope}/{name}"),
            "seq": 1, "state": "active", "artifact": { "name": name, "version": "1.0.0", "digest": name }, "config": null, "view": {}, "provides": {}, "entities": {},
        });
        for (key, value) in more.as_object().unwrap() {
            ep[key] = value.clone();
        }
        ep
    }
    fn published(all: Vec<Value>, tables: Value) -> Published {
        let episodes: serde_json::Map<String, Value> = all.into_iter().map(|ep| (ep["key"].as_str().unwrap().to_string(), ep)).collect();
        serde_json::from_value(json!({ "episodes": episodes, "routes": {}, "tables": tables, "splits": {}, "generation": 1, "grace": {} })).unwrap()
    }
    fn answering(name: &str) -> Value {
        json!({ name: { "entrypoint": "Answers" } })
    }
    fn asked(p: &Published, scope: &str, node: bool, answered: &[(&str, bool)]) -> Vec<String> {
        next(p, scope, node, &answered.iter().map(|(key, yes)| (key.to_string(), *yes)).collect(), 0).into_iter().map(|ask| format!("{} of {}", ask.name, ask.episode)).collect()
    }

    /// A host remembers these, and whom a scope's people are known by, once nothing that has left may still finish its work
    /// (`always` in framework/host/src/core.ts).
    #[test]
    fn once_nothing_is_left_to_finish_the_time_makes_no_difference() {
        let mut p = published(vec![
            ep("a", "garden", json!({ "when": ["b/cap:daytime"], "view": { "identity": { "episode": "b/gate#1", "entrypoint": "Gate" } } })),
            ep("b", "clock", json!({ "provides": answering("daytime"), "when": ["a/cap:open"], "view": { "gate": { "episode": "b/gate#1", "entrypoint": "Gate" } } })),
            ep("a", "door", json!({ "provides": answering("open") })),
        ], json!({}));
        let gate = published(vec![ep("b", "gate", json!({ "provides": answering("identity"), "when": ["a/cap:open"] }))], json!({})).snapshot.episodes.remove("b/gate#1").unwrap();
        p.grace.insert("b/gate#1".into(), crate::data::Graced { episode: gate, expires_at: 100, registered: BTreeMap::new() });
        let answers = |now: u64| {
            let mut all = vec![format!("{:?}", scopes(&p, now))];
            for scope in ["a", "b", "nowhere"] {
                all.push(format!("{:?}", crate::data::identity(&p, scope, now)));
                for node in [false, true] {
                    for answered in [json!({}), json!({ "a/cap:open": true }), json!({ "a/cap:open": false })] {
                        all.push(format!("{:?}", next(&p, scope, node, &serde_json::from_value(answered).unwrap(), now).iter().map(|ask| (&ask.key, &ask.episode)).collect::<Vec<_>>()));
                    }
                }
            }
            all
        };
        assert_ne!(answers(99), answers(100));
        assert_eq!(answers(100), answers(u64::MAX));
    }

    #[test]
    fn what_nothing_depends_on_is_not_asked() {
        let p = published(vec![ep("a", "plain", json!({})), ep("a", "clock", json!({ "provides": answering("daytime") }))], json!({}));
        assert!(asked(&p, "a", true, &[]).is_empty());
        assert!(scopes(&p, 0).is_empty());
    }

    #[test]
    fn a_condition_is_asked_of_whoever_provides_it_and_once() {
        let p = published(vec![ep("a", "garden", json!({ "when": ["b/cap:daytime"] })), ep("a", "patch", json!({ "when": ["b/cap:daytime"] })), ep("b", "clock", json!({ "provides": answering("daytime") }))], json!({}));
        assert_eq!(asked(&p, "a", false, &[]), ["daytime of b/clock#1"]);
        assert!(asked(&p, "a", false, &[("b/cap:daytime", true)]).is_empty());
        assert!(asked(&p, "b", false, &[]).is_empty());
        assert_eq!(scopes(&p, 0), ["a"]);
    }

    #[test]
    fn what_decides_what_a_node_holds_is_asked_for_nodes_only() {
        let kind = json!({ "bed": { "schema": 1, "reads": [], "copy": { "when": ["a/cap:shed"] }, "begin": { "when": ["a/cap:dry"] } } });
        let p = published(vec![ep("a", "garden", json!({ "embed": { "when": ["a/cap:daytime"] }, "entities": kind })), ep("a", "clock", json!({ "provides": { "daytime": answering("x")["x"], "shed": answering("x")["x"], "dry": answering("x")["x"] } }))], json!({}));
        assert!(asked(&p, "a", false, &[]).is_empty());
        assert_eq!(asked(&p, "a", true, &[]), ["daytime of a/clock#1", "dry of a/clock#1", "shed of a/clock#1"]);
        assert_eq!(scopes(&p, 0), ["a"]);
    }

    #[test]
    fn a_request_may_reach_what_its_scope_uses_and_whoever_put_something_there() {
        // "page" uses the board of another scope, on which "secret", of a third, pinned something.
        let p = published(vec![
            ep("a", "page", json!({ "view": { "board": { "episode": "b/board#1", "entrypoint": "Board" } } })),
            ep("b", "board", json!({ "provides": answering("board") })),
            ep("c", "secret", json!({ "when": ["c/cap:member"], "view": { "board": { "episode": "b/board#1", "entrypoint": "Board" } } })),
            ep("c", "club", json!({ "provides": answering("member") })),
        ], json!({ "b/cap:board": [{ "owner": "c/secret", "op": "note", "id": "n", "data": {}, "handler": null, "episode": "c/secret#1", "phase": "offer" }] }));
        assert_eq!(asked(&p, "a", false, &[]), ["member of c/club#1"]);
    }

    #[test]
    fn what_whoever_answers_depends_on_is_asked_first() {
        // "member" is answered by a club that uses a ledger, which is used in the daytime only.
        let p = published(vec![
            ep("a", "secret", json!({ "when": ["a/cap:member"] })),
            ep("a", "club", json!({ "provides": answering("member"), "view": { "ledger": { "episode": "a/ledger#1", "entrypoint": "Ledger" } } })),
            ep("a", "ledger", json!({ "provides": answering("ledger"), "when": ["a/cap:daytime"] })),
            ep("a", "clock", json!({ "provides": answering("daytime") })),
        ], json!({}));
        assert_eq!(asked(&p, "a", false, &[]), ["daytime of a/clock#1"]);
        // At night the club is still asked: that it cannot open its ledger is its to deal with.
        assert_eq!(asked(&p, "a", false, &[("a/cap:daytime", false)]), ["member of a/club#1"]);
        assert_eq!(asked(&p, "a", false, &[("a/cap:daytime", true)]), ["member of a/club#1"]);
    }

    #[test]
    fn everything_short_of_an_answer_is_a_no() {
        // Nobody answers "ghost"; "member" is answered by something that may be used only where it holds.
        let p = published(vec![
            ep("a", "attic", json!({ "when": ["a/cap:ghost"] })),
            ep("a", "secret", json!({ "when": ["a/cap:member"] })),
            ep("a", "club", json!({ "provides": answering("member"), "when": ["a/cap:ghost"] })),
        ], json!({}));
        assert!(asked(&p, "a", false, &[]).is_empty());
        // Two that wait for each other are never asked, and never hold.
        let p = published(vec![ep("a", "x", json!({ "provides": answering("one"), "when": ["a/cap:two"] })), ep("a", "y", json!({ "provides": answering("two"), "when": ["a/cap:one"] }))], json!({}));
        assert!(asked(&p, "a", false, &[]).is_empty());
        assert!(!hold(&["a/cap:one".to_string()], &[]));
        assert!(!hold_in(&["a/cap:one".to_string()], &Held::new(), "a"));
        assert!(hold_in(&[], &Held::new(), "a"));
    }

    #[test]
    fn one_on_its_way_out_does_not_answer_for_the_one_that_replaced_it() {
        let mut old = ep("a", "clock", json!({ "provides": answering("daytime"), "state": "unloading", "seq": 1 }));
        old["key"] = json!("a/clock#1");
        let mut new = ep("a", "clock", json!({ "provides": answering("daytime"), "seq": 2 }));
        new["key"] = json!("a/clock#2");
        let p = published(vec![old, new, ep("a", "garden", json!({ "when": ["a/cap:daytime"] }))], json!({}));
        assert_eq!(asked(&p, "a", false, &[]), ["daytime of a/clock#2"]);
    }
}
