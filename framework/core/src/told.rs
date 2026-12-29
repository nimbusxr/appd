//! What a node decided while the origin could not be asked, and tells it now: several changes in one request (ADR 151).
//!
//!   POST /{app}/_edge/told   { "within": 5000, "told": [{ "method": "POST", "path": "/library/main/loans", "headers": { … }, "body": "…", "after": [0] }, …] }
//!   200                      { "became": [{ "status": 201, "answer": "…", "is": "applied", "counted": "…" }, null, …], "gone": { … } }
//!
//! Each of them is what it would be if it had come by itself, to its own address and with its own headers: signed by the node that made it,
//! as whoever made it, known by its id (replay.rs), and with its own answer. So it does not matter how the changes come to be in lists, how
//! often one is in a list, or whether a list is sent again while the one before is still being done.
//!
//! `after` says which of the list have to be over before it is begun, by their places: those that touched the same records. That one was
//! refused is an outcome like any other, and what comes after it is begun. One that came to nothing yet keeps back what comes after it.
//! The others have nothing to do with it and are done at the same time.
//!
//! There may be fewer outcomes than changes (`null`: it was not begun). Whoever sent the list sends the rest in the next one. So an origin
//! answers after a few seconds, however much there is to do.
//!
//! An origin that does not know the address says so (404 `NOT_FOUND`) and has done nothing: then they are sent one by one.
use crate::carries::CARRIES;
use crate::data::Answer;
use crate::method::looks;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use ts_rs::TS;

/// What stands behind `/{app}/_edge/`.
pub const TOLD: &str = "told";
/// So many in one list, and so much in all, as it is sent. One that is longer than that by itself is sent to its own address.
pub const MOST: usize = 200;
pub const MUCH: usize = 2_000_000;
/// For so long another one of a list is begun, unless whoever sends it says less.
pub const GOES_ON_MS: u64 = 5_000;

/// One of them.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct Told {
    pub method: String,
    /// The whole address, as it was signed: "/library/main/loans?desk=2".
    pub path: String,
    pub headers: BTreeMap<String, String>,
    #[serde(default)]
    pub body: String,
    /// Which of those before it in the list it comes after.
    #[serde(default)]
    pub after: Vec<usize>,
}

/// All of them. `within`: for how many milliseconds another one is begun.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct Tells {
    #[serde(default = "goes_on")]
    #[ts(type = "number")]
    pub within: u64,
    pub told: Vec<Told>,
}
fn goes_on() -> u64 {
    GOES_ON_MS
}

/// A list as it was read, or why it is none.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct ToldRead {
    pub list: Option<Tells>,
    pub refused: Option<Answer>,
}

/// What became of one that was begun.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
pub struct Became {
    pub status: u16,
    pub answer: String,
    /// The origin's word on it, as it says it to one that comes by itself (`x-appd-replay`). None: nothing yet.
    #[serde(default)]
    pub is: Option<String>,
    /// Whose count of it stands (`x-appd-counted`).
    #[serde(default)]
    pub counted: Option<String>,
    /// It is known in a moment, or something could not be reached: that it came to nothing says nothing of the change.
    #[serde(default)]
    pub again: bool,
}

/// What a node says with a change that it made (framework/edge/src/node.rs, `outgoing`). Nothing else counts for one in a list.
fn said_with(name: &str) -> bool {
    name.starts_with("x-appd-") || ["content-type", "authorization", "x-subject"].contains(&name)
}

/// Read what a node tells the origin of this application.
pub fn read(app: &str, body: &str) -> ToldRead {
    match list(app, body) {
        Ok(list) => ToldRead { list: Some(list), refused: None },
        Err(why) => ToldRead { list: None, refused: Some(Answer::error(400, "BAD_LIST", why)) },
    }
}
fn list(app: &str, body: &str) -> Result<Tells, String> {
    let mut list: Tells = serde_json::from_str(body).map_err(|e| format!("this is no list of changes, {{ \"told\": [{{ \"method\", \"path\", \"headers\", \"body\", \"after\" }}] }}: {e}"))?;
    if list.told.is_empty() || list.told.len() > MOST {
        return Err(format!("a list has 1 to {MOST} changes"));
    }
    list.within = list.within.min(GOES_ON_MS);
    for (n, one) in list.told.iter_mut().enumerate() {
        let wrong = |why: &str| Err(format!("\"told.{n}\" {why}"));
        if looks(&one.method) || one.method.is_empty() || !one.method.bytes().all(|b| b.is_ascii_uppercase()) {
            return wrong("changes nothing");
        }
        // (What is the node's own to ask has addresses of its own, and so has what is outside every scope.)
        let own = one.path.split(['?', '#']).next().unwrap_or("");
        let mut parts = own.split('/').skip(1);
        let here = own.starts_with('/') && parts.next().and_then(crate::data::part).as_deref() == Some(app);
        if !here || parts.next().and_then(crate::data::part).is_none_or(|scope| scope.is_empty() || scope.starts_with('_') || scope == ".well-known") {
            return wrong("is for no scope of this application");
        }
        if own.split('/').any(|part| crate::data::part(part).is_none_or(|part| part == "." || part == "..")) {
            return wrong("has an address that is read in more than one way");
        }
        if one.after.iter().any(|before| *before >= n) {
            return wrong("comes after one that is not before it in the list");
        }
        if one.body.len() > CARRIES {
            return wrong("is longer than a request may be");
        }
        one.headers = std::mem::take(&mut one.headers).into_iter().map(|(name, said)| (name.to_ascii_lowercase(), said)).filter(|(name, _)| said_with(name)).collect();
        if one.headers.get("x-appd-replay").is_none_or(|id| id.is_empty()) {
            return wrong("does not say which change it is (\"x-appd-replay\")");
        }
    }
    Ok(list)
}

/// One of them was answered like this, as it would have been by itself.
pub fn came(status: u16, is: Option<String>, headers: &BTreeMap<String, String>, answer: String) -> Became {
    let again = is.is_none() && ["retry-after", "x-appd-away"].iter().any(|name| headers.contains_key(*name));
    Became { status, answer, is, counted: headers.get("x-appd-counted").cloned(), again }
}

/// Which of the changes that wait go in the next list, in their order. `waits`: those that are still to be sent. `after`: which each
/// comes after (`replay::behind`). `over`: nobody waits for that one any longer. `long`: how long one is as it is sent, and `much` how
/// long all of a list may be.
///
/// One that comes after another goes with it or later, and never before it. What is longer than a list may be is given alone, once it
/// is the first that may go.
pub fn lot(waits: &BTreeSet<usize>, after: &[Vec<usize>], over: &[bool], much: usize, mut long: impl FnMut(usize) -> usize) -> Vec<usize> {
    let (mut lot, mut has): (Vec<usize>, usize) = (Vec::new(), 0);
    for &one in waits {
        // (In their order: whatever it comes after is in the list by now, or it is not in this one.)
        if after[one].iter().any(|before| !over[*before] && lot.binary_search(before).is_err()) {
            continue;
        }
        let long = long(one);
        if !lot.is_empty() && has + long > much {
            continue;
        }
        lot.push(one);
        has += long;
        if has >= much || lot.len() == MOST {
            break;
        }
    }
    lot
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;
    use serde_json::{json, Value};

    fn one(id: &str, after: &[usize]) -> Value {
        json!({ "method": "POST", "path": "/library/main/loans?desk=2", "headers": { "X-Appd-Replay": id, "authorization": "Bearer ada", "content-length": "9", "x-then": "/desk" }, "body": "{\"book\":7}", "after": after })
    }
    fn why(list: Value) -> String {
        let said = read("library", &list.to_string());
        assert_eq!((said.list, said.refused.as_ref().unwrap().status), (None, 400));
        said.refused.unwrap().body
    }

    #[test]
    fn a_list_is_read_with_what_a_node_says_of_each_and_nothing_else() {
        let list = read("library", &json!({ "told": [one("a", &[]), one("b", &[0])], "within": 60_000 }).to_string()).list.unwrap();
        assert_eq!((list.within, list.told[1].after.clone(), list.told[0].body.as_str()), (GOES_ON_MS, vec![0], "{\"book\":7}"));
        assert_eq!(list.told[0].headers.keys().collect::<Vec<_>>(), ["authorization", "x-appd-replay"]);
        assert_eq!(read("library", &json!({ "told": [one("a", &[])], "within": 700 }).to_string()).list.unwrap().within, 700);
    }

    #[test]
    fn what_is_no_change_of_this_application_made_at_a_node_makes_no_list() {
        let but = |name: &str, is: Value| { let mut it = one("a", &[]); it[name] = is; json!({ "told": [one("b", &[]), it] }) };
        assert!(why(json!({ "told": [] })).contains("1 to 200"));
        assert!(why(json!({ "told": vec![one("a", &[]); MOST + 1] })).contains("1 to 200"));
        assert!(why(json!([])).contains("no list of changes"));
        for method in ["GET", "HEAD", "QUERY", "post", ""] {
            assert!(why(but("method", json!(method))).contains("told.1\\\" changes nothing"), "{method}");
        }
        for path in ["/other/main/loans", "/library/_edge/told", "/library/%5Fedge/told", "/library", "/library/", "library/main/loans", "https://library.example/library/main", ""] {
            assert!(why(but("path", json!(path))).contains("no scope of this application"), "{path}");
        }
        for path in ["/library/main/../_edge/told", "/library/main/%2E%2e/loans", "/library/main/./loans", "/library/main/%zz"] {
            assert!(why(but("path", json!(path))).contains("in more than one way"), "{path}");
        }
        for after in [json!([1]), json!([0, 7])] {
            assert!(why(but("after", after)).contains("not before it"));
        }
        assert!(why(but("headers", json!({ "content-type": "application/json" }))).contains("x-appd-replay"));
        assert!(why(but("body", json!("x".repeat(CARRIES + 1)))).contains("longer than a request may be"));
    }

    proptest! {
        /// Lists that are made one after another until nothing waits, whatever becomes of each: nothing is sent before what it comes after,
        /// none is too long, and everything has its turn.
        #[test]
        fn every_change_has_its_turn_and_none_before_what_it_comes_after(all in proptest::collection::vec((prop_oneof![9 => 1usize..60_000, 1 => 1usize..3 * MUCH], proptest::collection::vec(any::<prop::sample::Index>(), 0..3), 1usize..9), 1..400)) {
            let long: Vec<usize> = all.iter().map(|(long, ..)| *long).collect();
            let after: Vec<Vec<usize>> = all.iter().enumerate().map(|(i, (_, on, _))| if i == 0 { vec![] } else { on.iter().map(|on| on.index(i)).collect() }).collect();
            let (mut waits, mut over): (BTreeSet<usize>, Vec<bool>) = ((0..all.len()).collect(), vec![false; all.len()]);
            while !waits.is_empty() {
                let lot = lot(&waits, &after, &over, MUCH, |i| long[i]);
                prop_assert!(!lot.is_empty() && lot.len() <= MOST && lot.is_sorted());
                prop_assert!(lot.len() == 1 || lot.iter().map(|i| long[*i]).sum::<usize>() <= MUCH);
                for (at, i) in lot.iter().enumerate() {
                    prop_assert!(after[*i].iter().all(|before| over[*before] || lot[..at].contains(before)));
                }
                // The origin had time for the first few of them.
                let begun = lot.len().min(all[lot[0]].2);
                for i in &lot[..begun] {
                    waits.remove(i);
                    over[*i] = true;
                }
            }
        }
    }
}
