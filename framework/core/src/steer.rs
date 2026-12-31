//! Who else may look at this application's releases, and steer them: another application, say,
//! where the people who answer for several of them see how each is doing.
//!
//! Nobody is handed a key. The host of whoever asks signs each question and says which of its
//! components asks; the operator of the application that is asked says which component of which
//! application, at which host, may look at what and steer what. What is not said is a no. To
//! steer is to change whom a version that is there already is offered to, to take it away, and
//! to make it everybody's. It never brings in code: that is publishing and composing, which is
//! the operator's.
use appd_engine::Json;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use ts_rs::TS;

use crate::nodes::Enrolled;
use crate::sign;

/// How far two hosts' clocks may be apart, and how long a question that was overheard is of use.
const SLACK_MS: u64 = 60_000;

/// One the operator lets in, under a name they give it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct Steerer {
    /// The public key of the host it runs at (`GET /_admin/key` there).
    pub key: String,
    /// The component that asks: "<application>/<scope>/<component>".
    pub component: String,
    /// The components it may look at, and those it may steer (and look at): "<scope>/<name>",
    /// "<scope>/*" or "*".
    #[serde(default)]
    pub look: Vec<String>,
    #[serde(default)]
    pub steer: Vec<String>,
    /// The scopes whose enrolled nodes it may see: "<scope>" or "*". Left out: none.
    #[serde(default)]
    pub nodes: Vec<String>,
}

/// A question another host signed, as it arrived.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct SteerAsked {
    pub key: String,
    pub time: u64,
    /// What it is asked under, however often.
    pub name: String,
    pub component: String,
    /// Whoever used that component, as its application knows them. Written down, not believed.
    pub person: String,
    pub host: String,
    pub path: String,
    pub body: String,
    pub signature: String,
}

impl SteerAsked {
    pub fn message(&self) -> String {
        sign::question_message(self.time, &self.name, &self.component, &self.person, &self.host, &self.path, &self.body)
    }
}

/// Is what the operator said something that can be held to?
pub fn steerer(said: &Json) -> Result<Steerer, String> {
    let s: Steerer = serde_json::from_value(said.clone()).map_err(|e| format!("whoever may steer is {{ \"key\", \"component\", \"look\", \"steer\", \"nodes\" }}: {e}"))?;
    let part = |p: &str| !p.is_empty() && p.chars().all(|c| c.is_ascii_alphanumeric() || "-_.>~".contains(c));
    if s.key.is_empty() || s.component.split('/').count() != 3 || !s.component.split('/').all(part) {
        return Err("whoever may steer is named by its host's public key and as \"<application>/<scope>/<component>\"".into());
    }
    let place = |p: &String| p == "*" || p.split_once('/').is_some_and(|(scope, name)| part(scope) && (name == "*" || part(name)));
    if let Some(odd) = s.nodes.iter().find(|scope| *scope != "*" && !part(scope)) {
        return Err(format!("\"{odd}\" names no scope: \"<scope>\" or \"*\""));
    }
    match s.look.iter().chain(&s.steer).find(|p| !place(p)) {
        Some(odd) => Err(format!("\"{odd}\" names no component: \"<scope>/<name>\", \"<scope>/*\" or \"*\"")),
        None if s.look.is_empty() && s.steer.is_empty() && s.nodes.is_empty() => Err("it says neither what may be looked at nor what may be steered".into()),
        None => Ok(s),
    }
}

/// Which of those let in is asking. `None`: nobody the operator let in, or not by its own word.
pub fn asking<'a>(steerers: &'a [Steerer], asked: &SteerAsked, now: u64) -> Option<Vec<&'a Steerer>> {
    let them: Vec<&Steerer> = steerers.iter().filter(|s| s.key == asked.key && s.component == asked.component).collect();
    (!them.is_empty() && now.abs_diff(asked.time) <= SLACK_MS && sign::verify(&asked.key, &asked.message(), &asked.signature)).then_some(them)
}

fn covers(places: &[String], entry: &str) -> bool {
    places.iter().any(|p| p == "*" || p == entry || p.strip_suffix('*').is_some_and(|scope| scope.ends_with('/') && entry.starts_with(scope)))
}
pub fn may_steer(them: &[&Steerer], entry: &str) -> bool {
    them.iter().any(|s| covers(&s.steer, entry))
}
pub fn may_look(them: &[&Steerer], entry: &str) -> bool {
    may_steer(them, entry) || them.iter().any(|s| covers(&s.look, entry))
}

/// What whoever asks may do here.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
pub struct Steering {
    pub known: bool,
    pub look: Vec<String>,
    pub steer: Vec<String>,
    /// The scopes whose enrolled nodes it may see, as the operator named them.
    pub nodes: Vec<String>,
}
pub fn steering(steerers: &[Steerer], asked: &SteerAsked, entries: Vec<String>, now: u64) -> Steering {
    let Some(them) = asking(steerers, asked, now) else { return Steering::default() };
    Steering { known: true, look: entries.iter().filter(|e| may_look(&them, e)).cloned().collect(), steer: entries.into_iter().filter(|e| may_steer(&them, e)).collect(), nodes: them.iter().flat_map(|s| s.nodes.iter().cloned()).collect() }
}

/// When a node last asked the origin for what it should hold, and which composition it said it had.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct Contact {
    pub has: Option<u64>,
    pub asked: u64,
}
/// An enrolled node, as somebody sees it who may see the nodes of these scopes.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct NodeSeen {
    pub name: String,
    /// Of the scopes it was enrolled for, those one may see.
    pub scopes: Vec<String>,
    /// When it last asked. None: it never did. A node that asks all the time is written down once
    /// a minute, so this may be a minute behind.
    pub asked: Option<u64>,
    /// It had, when it last asked, the composition that is published now.
    pub current: bool,
}
/// The enrolled nodes one may see. Of any other nothing is said, not that it is there; and of one
/// that is seen neither its key nor a scope one may not see. People's own nodes are nobody's to list.
pub fn nodes_seen(may: &[String], enrolled: Vec<Enrolled>, contacts: &BTreeMap<String, Contact>, generation: u64) -> Vec<NodeSeen> {
    let sees = |scope: &String| may.iter().any(|m| m == "*" || m == scope);
    let mut seen: Vec<NodeSeen> = enrolled.into_iter().filter(|node| node.scopes.iter().any(sees)).map(|node| {
        let contact = contacts.get(&node.key);
        NodeSeen { name: node.name, scopes: node.scopes.into_iter().filter(sees).collect(), asked: contact.map(|c| c.asked), current: contact.is_some_and(|c| c.has == Some(generation)) }
    }).collect();
    seen.sort_by(|a, b| a.name.cmp(&b.name));
    seen
}

/// Is this entry one of these components, or a variant of one?
pub(crate) fn sees(look: &[String], entry: &str) -> bool {
    look.iter().any(|l| l == entry.split(['~', '>']).next().unwrap_or(entry))
}

/// What was counted (`counts` of the ledger), for somebody who may look at these components:
/// nothing of any other, also not that a count is split by one.
pub fn shown(look: &[String], mut counts: Json) -> Json {
    let sees = |entry: &str| sees(look, entry);
    if let Some(all) = counts.as_object_mut() {
        all.retain(|entry, _| sees(entry));
        for arms in all.values_mut().filter_map(Json::as_object_mut).flat_map(|names| names.values_mut()).filter_map(|c| c["arms"].as_object_mut()) {
            arms.retain(|split, _| sees(split));
        }
    }
    counts
}

/// What can be done to a release that runs already.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "do", rename_all = "lowercase", deny_unknown_fields)]
pub enum Steer {
    /// Offer it to this share of people. `seen`: the state of the component this was decided on.
    Share { percent: u32, seen: String },
    /// Take it away. `seen`: the state of the variant itself, its version and configuration. If
    /// that is what runs it goes, whatever else changed since: nothing keeps a bad version up.
    Pull { seen: String },
    /// Make it everybody's.
    Promote { seen: String },
}

pub fn steer(body: &str) -> Result<Steer, String> {
    match serde_json::from_str(body) {
        Ok(Steer::Share { percent, .. }) if percent > 100 => Err("a share is 0 to 100".into()),
        Ok(steer) => Ok(steer),
        Err(e) => Err(format!("a release is steered with {{ \"do\": \"share\", \"percent\", \"seen\" }}, {{ \"do\": \"pull\", \"seen\" }} or {{ \"do\": \"promote\", \"seen\" }}: {e}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sign::Key;
    use serde_json::json;

    fn asked(by: &Key, component: &str, time: u64) -> SteerAsked {
        let mut a = SteerAsked { key: by.public(), time, name: "q1".into(), component: component.into(), person: "robin".into(), host: "store.internal".into(), path: "/store/_steer/look".into(), body: "{}".into(), signature: String::new() };
        a.signature = by.sign(&a.message());
        a
    }

    #[test]
    fn only_a_component_the_operator_named_is_let_in_and_only_at_its_own_host() {
        let (host, other) = (Key::from_seed([1; 32]), Key::from_seed([2; 32]));
        let in_ = vec![steerer(&json!({ "key": host.public(), "component": "mission/main/cart-panel", "look": ["main/*"], "steer": ["main/cart"] })).unwrap()];
        let them = asking(&in_, &asked(&host, "mission/main/cart-panel", 5), 5).unwrap();
        assert!(may_steer(&them, "main/cart") && !may_steer(&them, "main/orders") && !may_steer(&them, "main/cart2"));
        assert!(may_look(&them, "main/orders") && !may_look(&them, "mainly/orders"));
        assert!(asking(&in_, &asked(&host, "mission/main/other-panel", 5), 5).is_none(), "another component there");
        assert!(asking(&in_, &asked(&other, "mission/main/cart-panel", 5), 5).is_none(), "another host that says it is that component");
        assert!(asking(&in_, &asked(&host, "mission/main/cart-panel", 5), 5 + SLACK_MS + 1).is_none(), "overheard, and used later");
    }

    #[test]
    fn a_question_is_good_for_nothing_but_what_was_asked() {
        let host = Key::from_seed([1; 32]);
        let in_ = vec![steerer(&json!({ "key": host.public(), "component": "mission/main/panel", "steer": ["*"] })).unwrap()];
        let good = asked(&host, "mission/main/panel", 5);
        for changed in [
            SteerAsked { host: "other.internal".into(), ..good.clone() }, SteerAsked { path: "/store/_steer/main/cart/next".into(), ..good.clone() },
            SteerAsked { body: "{\"do\":\"pull\"}".into(), ..good.clone() }, SteerAsked { name: "q2".into(), ..good.clone() }, SteerAsked { person: "kim".into(), ..good.clone() },
        ] {
            assert!(asking(&in_, &changed, 5).is_none(), "{changed:?}");
        }
    }

    #[test]
    fn numbers_say_nothing_of_a_component_one_may_not_look_at() {
        let counts = json!({ "main/orders": { "finished": { "total": 3, "arms": { "main/cart": { "main/cart~next@2.0.0": 1 }, "main/pay": { "main/pay@1.0.0": 3 } } } }, "main/pay": { "paid": { "total": 3, "arms": {} } } });
        let seen = shown(&["main/orders".into(), "main/cart".into()], counts);
        assert_eq!(seen, json!({ "main/orders": { "finished": { "total": 3, "arms": { "main/cart": { "main/cart~next@2.0.0": 1 } } } } }));
    }

    #[test]
    fn nodes_are_seen_in_the_scopes_that_were_named_and_say_nothing_of_others() {
        let node = |name: &str, scopes: &[&str]| Enrolled { name: name.into(), key: format!("key-{name}"), scopes: scopes.iter().map(|s| s.to_string()).collect(), alone: None, asks: vec![], left: Default::default() };
        let all = || vec![node("west-2", &["west"]), node("both", &["west", "east"]), node("east-1", &["east"]), node("new", &["west"])];
        let contacts = BTreeMap::from([("key-west-2".to_string(), Contact { has: Some(6), asked: 100 }), ("key-both".to_string(), Contact { has: Some(7), asked: 200 }), ("key-east-1".to_string(), Contact { has: Some(7), asked: 300 })]);
        let seen = |may: &[&str]| nodes_seen(&may.iter().map(|m| m.to_string()).collect::<Vec<_>>(), all(), &contacts, 7);
        let one = |name: &str, scopes: &[&str], asked: Option<u64>, current: bool| NodeSeen { name: name.into(), scopes: scopes.iter().map(|s| s.to_string()).collect(), asked, current };
        assert_eq!(seen(&["west"]), vec![one("both", &["west"], Some(200), true), one("new", &["west"], None, false), one("west-2", &["west"], Some(100), false)]);
        assert_eq!(seen(&["*"]).len(), 4);
        assert!(seen(&[]).is_empty() && seen(&["we"]).is_empty());
    }

    #[test]
    fn nodes_are_for_whoever_was_told_so_and_not_for_whoever_may_look() {
        let host = Key::from_seed([1; 32]);
        let let_in = |said: Json| vec![steerer(&json!({ "key": host.public(), "component": "mission/main/panel" }).as_object().unwrap().clone().into_iter().chain(said.as_object().unwrap().clone()).collect::<serde_json::Map<_, _>>().into()).unwrap()];
        let may = |said: Json| steering(&let_in(said), &asked(&host, "mission/main/panel", 5), vec!["west/cart".into()], 5);
        assert_eq!(may(json!({ "look": ["*"], "steer": ["*"] })).nodes, Vec::<String>::new());
        let only = may(json!({ "nodes": ["west"] }));
        assert!(only.known && only.look.is_empty() && only.nodes == ["west"]);
    }

    #[test]
    fn what_an_operator_says_is_read_strictly() {
        for odd in [json!({ "key": "k", "component": "mission/main/p" }), json!({ "key": "k", "component": "mission", "look": ["*"] }), json!({ "key": "k", "component": "a/b/c", "look": ["cart"] }), json!({ "key": "k", "component": "a/b/c", "nodes": ["west/cart"] }), json!({ "key": "k", "component": "a/b/c", "look": ["*"], "write": ["*"] })] {
            assert!(steerer(&odd).is_err(), "{odd}");
        }
        assert!(steer(r#"{ "do": "share", "percent": 101, "seen": "x" }"#).is_err());
        assert!(steer(r#"{ "do": "share", "percent": 50 }"#).is_err(), "it does not say what it was decided on");
        assert_eq!(steer(r#"{ "do": "pull", "seen": "a1" }"#), Ok(Steer::Pull { seen: "a1".into() }));
    }
}
