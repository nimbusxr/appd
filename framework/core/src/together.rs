//! What somebody pressed while an answer was on its way to them, in one request (ADR 141).
//!
//!   POST /{app}/_together    { "scope": "main", "asks": [{ "key": "…", "method": "POST", "path": "/loans", "body": "{\"book\":7}" }, …] }
//!   200                      { "answers": [{ "status": 201, "headers": { … }, "answer": { … } }, …], "then": { … } }
//!
//! Each of them is what it would be if it had come by itself: a change with its own key, its own answer, and nothing to do with
//! whether another was refused. They are done one after the other, in their order, and none begins before the one before it has its
//! answer. So a list that is sent again, because nobody heard what became of it, comes to the same: what was done is answered from
//! what was kept, and the rest is begun (once.rs). `then` is the screen that was asked for with it (`x-then`), read once, after the last.
//!
//! There may be fewer answers than were asked for, never others. Whoever asked sends the rest in their next request.
//!
//! The address is outside every scope, for a component may serve any within one. A host that does not know it takes "_together" for a
//! scope's name, which none has, and says that nothing is there (404 `NO_ROUTE`): then nothing was done, and they are sent one by one.
use crate::data::{part, parts, Answer};
use crate::method::looks;
use appd_engine::Json;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use ts_rs::TS;

/// What stands where a scope's name does.
pub const TOGETHER: &str = "_together";
/// So many in one request. (How much it carries is limited as with any other: carries.rs.)
pub const MOST: usize = 32;
/// For so long another one is begun. Whoever has much to do is told what is done by then, and does not wait for all of it.
pub const GOES_ON_MS: u64 = 500;

/// One of them. `body`: the text it would have come with, letter for letter: by that a change is known again (once.rs).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct Pressed {
    pub key: String,
    pub method: String,
    /// Within the scope, with its query: "/loans?desk=2".
    pub path: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub body: Option<String>,
    /// What a node says with one of them, and with no other (`SAID_WITH`).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    #[ts(as = "Option<BTreeMap<String, String>>", optional)]
    pub headers: BTreeMap<String, String>,
}

/// All of them. `scope`: as it stands in an address.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct Together {
    pub scope: String,
    pub asks: Vec<Pressed>,
}

/// A list as it was read, or why it is none.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct TogetherRead {
    pub list: Option<Together>,
    pub refused: Option<Answer>,
}

/// What an enrolled node says a change is to be given, for each its own (once.rs, `Promised`).
const SAID_WITH: [&str; 2] = ["x-appd-promise", "x-appd-signature"];
/// What of an answer's headers comes with it: what somebody who asked for that one alone would go by.
const TOLD_WITH: [&str; 7] = ["idempotency-replayed", "x-appd-offline", "x-appd-pending", "x-appd-took", "x-generation", "x-served-by", "x-variant"];

pub fn read(body: &str) -> TogetherRead {
    match list(body) {
        Ok(list) => TogetherRead { list: Some(list), refused: None },
        Err(why) => TogetherRead { list: None, refused: Some(Answer::error(400, "BAD_LIST", why)) },
    }
}
fn list(body: &str) -> Result<Together, String> {
    let mut list: Together = serde_json::from_str(body).map_err(|e| format!("this is no list of changes, {{ \"scope\", \"asks\": [{{ \"key\", \"method\", \"path\", \"body\" }}] }}: {e}"))?;
    if part(&list.scope).is_none_or(|scope| scope.is_empty()) || list.scope.contains(['/', '?', '#']) {
        return Err("\"scope\" is the name of one, as it stands in an address".into());
    }
    if list.asks.is_empty() || list.asks.len() > MOST {
        return Err(format!("a list has 1 to {MOST} changes"));
    }
    for (n, one) in list.asks.iter_mut().enumerate() {
        let wrong = |why: &str| Err(format!("\"asks.{n}\" {why}"));
        if looks(&one.method) || !one.method.bytes().all(|b| b.is_ascii_uppercase()) || one.method.is_empty() {
            return wrong("changes nothing: what only looks is asked for by itself");
        }
        if one.key.trim().is_empty() || one.key.trim().len() > 200 {
            return wrong("has no key of 1 to 200 characters");
        }
        if !as_sent(&one.path) {
            return wrong("has a path that is not one within the scope, as an address is sent");
        }
        one.headers.retain(|name, _| SAID_WITH.contains(&name.as_str()));
    }
    Ok(list)
}

/// Is this the rest of an address as whoever asks for it alone would send it? Then it says the same here and wherever it is put behind the
/// scope: nothing in it that somebody who reads addresses would write in another way, and nothing that leads out of the scope.
fn as_sent(path: &str) -> bool {
    let own = path.split('?').next().unwrap_or("");
    path.starts_with('/') && path.bytes().all(|b| b.is_ascii_graphic() && !b"\\#\"'<>^`{|}".contains(&b)) && parts(own).is_some_and(|all| all.iter().all(|one| one != "." && one != ".."))
}

/// One of them, answered.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct TogetherTold {
    pub status: u16,
    pub headers: BTreeMap<String, String>,
    pub answer: Json,
}

/// What comes of it. `told`: the answer, unless it is none and this is to be asked again. `goes_on`: the next one is begun.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TogetherCame {
    pub told: Option<TogetherTold>,
    pub goes_on: bool,
}

/// One of them has come to this, `took` milliseconds after the first was begun.
///
/// Whoever is told to ask again has no answer, and what was pressed after it waits, or it would be done before it. So it does where
/// something cannot be reached (503), and where whoever asks has to sign in first (401): it was pressed by somebody who took
/// themselves to be signed in, and the app hears that they are not before anything more is done as nobody.
pub fn came(status: u16, headers: &BTreeMap<String, String>, answer: &str, took: u64) -> TogetherCame {
    if headers.contains_key("retry-after") {
        return TogetherCame { told: None, goes_on: false };
    }
    let headers = headers.iter().filter(|(name, _)| TOLD_WITH.contains(&name.as_str())).map(|(name, said)| (name.clone(), said.clone())).collect();
    TogetherCame { told: Some(TogetherTold { status, headers, answer: serde_json::from_str(answer).unwrap_or(Value::Null) }), goes_on: took < GOES_ON_MS && status != 401 && status != 503 }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn one(key: &str) -> Value {
        json!({ "key": key, "method": "POST", "path": "/loans?desk=2", "body": "{\"book\":7}" })
    }
    fn why(said: Value) -> String {
        let TogetherRead { list, refused } = read(&said.to_string());
        assert_eq!(list, None);
        let refused = refused.unwrap();
        assert_eq!(refused.status, 400);
        serde_json::from_str::<Value>(&refused.body).unwrap()["error"]["message"].as_str().unwrap().to_string()
    }

    #[test]
    fn a_list_is_some_changes_of_one_scope_each_as_it_would_have_come_by_itself() {
        let list = read(&json!({ "scope": "main%20street", "asks": [one("a"), { "key": "b", "method": "DELETE", "path": "/loans/7" }] }).to_string()).list.unwrap();
        assert_eq!((list.scope.as_str(), list.asks.len()), ("main%20street", 2));
        // Its body is a text, and stays letter for letter what it is: a change is known again by it.
        assert_eq!((list.asks[0].path.as_str(), list.asks[0].body.as_deref()), ("/loans?desk=2", Some("{\"book\":7}")));
        assert_eq!((list.asks[1].body.as_deref(), list.asks[1].headers.len()), (None, 0));
        assert_eq!(read(&json!({ "scope": "main", "asks": vec![one("a"); MOST] }).to_string()).list.unwrap().asks.len(), 32);
    }

    #[test]
    fn what_is_no_such_list_is_refused_and_nothing_of_it_is_done() {
        assert!(why(json!([])).starts_with("this is no list of changes"));
        assert!(why(json!({ "scope": "main" })).starts_with("this is no list of changes"));
        for scope in ["", "a/b", "a?b", "%zz"] {
            assert!(why(json!({ "scope": scope, "asks": [one("a")] })).starts_with("\"scope\" is"), "{scope}");
        }
        assert_eq!(why(json!({ "scope": "main", "asks": [] })), "a list has 1 to 32 changes");
        assert_eq!(why(json!({ "scope": "main", "asks": vec![one("a"); MOST + 1] })), "a list has 1 to 32 changes");
        let second = |more: Value| { let mut it = one("b"); it.as_object_mut().unwrap().extend(more.as_object().unwrap().clone()); why(json!({ "scope": "main", "asks": [one("a"), it] })) };
        for method in ["GET", "HEAD", "QUERY", "", "post", "PO ST"] {
            assert!(second(json!({ "method": method })).starts_with("\"asks.1\" changes nothing"), "{method}");
        }
        for key in ["", "  ", &"k".repeat(201)] {
            assert!(second(json!({ "key": key })).starts_with("\"asks.1\" has no key"), "{key}");
        }
        for path in ["", "loans", "/%zz", "/loans#a", "https://elsewhere.example/", "/../other/loans", "/loans/%2E%2e/%2e.", "/loans\\..\\x", "/a b", "/a?b='c'", "/{a}", "/.\t./x", "/büro"] {
            assert!(second(json!({ "path": path })).starts_with("\"asks.1\" has a path that"), "{path}");
        }
    }

    #[test]
    fn one_of_them_says_for_itself_only_what_a_node_says_of_each() {
        let mut it = one("a");
        it["headers"] = json!({ "x-appd-promise": "p", "x-appd-signature": "s", "authorization": "Bearer somebody", "x-appd-replay": "once:1", "x-subject": "ada" });
        let list = read(&json!({ "scope": "main", "asks": [it] }).to_string()).list.unwrap();
        assert_eq!(list.asks[0].headers.keys().collect::<Vec<_>>(), ["x-appd-promise", "x-appd-signature"]);
    }

    #[test]
    fn the_next_is_begun_when_one_has_its_answer_whatever_that_is() {
        let of = |status: u16, headers: &[(&str, &str)], took| came(status, &headers.iter().map(|(n, v)| (n.to_string(), v.to_string())).collect(), "{\"ok\":1}\n", took);
        for status in [200, 201, 202, 403, 404, 409, 422, 500, 502, 508] {
            let TogetherCame { told, goes_on } = of(status, &[], 499);
            assert_eq!((told.unwrap().status, goes_on), (status, true));
        }
        // It has its answer, and nothing more is begun.
        for (status, took) in [(200, 500), (422, 30_000), (401, 0), (503, 0)] {
            let TogetherCame { told, goes_on } = of(status, &[], took);
            assert_eq!((told.unwrap().status, goes_on), (status, false));
        }
        // To be told to ask again is no answer.
        assert_eq!(of(503, &[("retry-after", "1")], 0), TogetherCame { told: None, goes_on: false });
        // What comes with it is what somebody goes by who asked for this alone.
        let told = of(202, &[("x-appd-pending", "once:1"), ("content-type", "application/json"), ("x-appd-vouched", "w"), ("x-appd-offline", "true")], 0).told.unwrap();
        assert_eq!(told, TogetherTold { status: 202, headers: BTreeMap::from([("x-appd-offline".into(), "true".into()), ("x-appd-pending".into(), "once:1".into())]), answer: json!({ "ok": 1 }) });
        assert_eq!(came(200, &BTreeMap::new(), "", 0).told.unwrap().answer, Value::Null);
    }
}
