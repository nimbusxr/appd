//! Several changes in one request (framework/core/src/together.rs), asked at a node.
//!
//! The origin does them all, where it can be asked: whoever asks through a node waits on the same slow line, and one of them after
//! the other would be a way there and back for each. Otherwise each is done as if it had come by itself: here, where there is no
//! connection, or by the machine of the building, which is asked first and is told of one at a time (first.rs).
use crate::node::{token_of, Incoming, Node, DEVICE_WAITS, ENROLLED_WAITS};
use crate::os::Instant;
use crate::runtime::Response;
use crate::sign;
use appd_core::data;
use appd_core::once;
use appd_core::together::{came, read, Together, TogetherRead, TOGETHER};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::time::Duration;

/// What is said with the list and is of the list alone, or is said for each.
const ITS_OWN: [&str; 5] = ["x-then", "content-length", "content-type", "idempotency-key", "x-appd-replay"];
const OFFLINE: &str = "x-appd-offline";

impl Node {
    pub(crate) fn together(&self, incoming: &Incoming) -> Response {
        let list = match read(&String::from_utf8_lossy(&incoming.body)) {
            TogetherRead { list: Some(list), .. } => list,
            TogetherRead { refused, .. } => return refused.map_or_else(|| Response::error(400, "BAD_LIST", "this is no list of changes"), Response::from),
        };
        self.all_at_once(incoming, &list).unwrap_or_else(|unheard| self.one_by_one(incoming, &list, unheard))
    }

    /// Have the origin do them. An error: it cannot be asked, or it is not for it to say first; or, and then this is true, it was asked and did not
    /// answer. Then nobody here takes it for known that any of them was done, or was not.
    fn all_at_once(&self, incoming: &Incoming, list: &Together) -> Result<Response, bool> {
        let (began, own, session, scope) = (Instant::now(), !self.config.enrolled(), incoming.session(), data::part(&list.scope).ok_or(false)?);
        self.tell_first(true);
        let ids: Vec<String> = list.asks.iter().filter_map(|one| Some(once::once(&scope, &token_of(&session), &one.key, "", "", "")?.id)).collect();
        // (Whoever sends them again while they are being done waits, as with one: what became of them is one thing.)
        let _alone = self.alone(&ids);
        // What the device of somebody who is there showed is good for one request, which has to be looked at.
        let shown = incoming.header("x-appd-presented").is_some_and(|said| !said.is_empty());
        if shown || !self.online() || !self.first.read().unwrap().is_empty() || ids.len() < list.asks.len() {
            return Err(false);
        }
        {
            let db = self.db.lock();
            // The origin has yet to hear of what was done here before these. And one of them may have been done here already.
            if db.ahead(own) || ids.iter().any(|id| db.said(id).is_some()) {
                return Err(false);
            }
        }
        // As with one: an enrolled node says what each is to be given, should it have to do it itself after all.
        let promised: Vec<_> = ids.iter().map(|id| self.promise(id)).collect();
        let mut sent = list.clone();
        for (one, promised) in sent.asks.iter_mut().zip(&promised) {
            one.headers.clear();
            if !own {
                let text = serde_json::to_string(promised).unwrap_or_default();
                one.headers.insert("x-appd-signature".into(), self.key.sign(&sign::promise_message(&scope, one.key.trim(), &text)));
                one.headers.insert("x-appd-promise".into(), sign::b64(text.as_bytes()));
            }
        }
        let asked = Incoming { method: incoming.method.clone(), path: incoming.path.clone(), query: incoming.query.clone(), headers: incoming.headers.clone(), body: json!(sent).to_string().into_bytes() };
        let before: Vec<bool> = { let db = self.db.lock(); ids.iter().map(|id| db.passing(id, true)).collect() };
        let answer = self.through(&asked, &scope, &format!("/{TOGETHER}"), &session, None, None, None, None, if own { DEVICE_WAITS.saturating_sub(began.elapsed()) } else { ENROLLED_WAITS });
        let said = answer.as_ref().ok().and_then(|answer| serde_json::from_slice::<Value>(&answer.body).ok()).unwrap_or(Value::Null);
        let answers = said["answers"].as_array().map(Vec::as_slice).unwrap_or_default();
        // The origin may be in the middle of the first that has no answer. Those after it nobody has begun.
        let unsure = match &answer {
            Ok(answer) if said["answers"].is_array() || answer.headers.iter().any(|(name, _)| name == "retry-after") => answers.len() + 1,
            Ok(_) | Err(false) => 0,
            Err(true) => ids.len(),
        };
        let db = self.db.lock();
        for (n, id) in ids.iter().enumerate().rev() {
            let Some(told) = answers.get(n) else {
                if n >= unsure && !before[n] {
                    db.passing(id, false);
                }
                continue;
            };
            db.passing(id, false);
            // It says which of the numbers it used, and the others are free.
            if let Some(took) = told["headers"]["x-appd-took"].as_str().filter(|_| !own).and_then(|said| serde_json::from_str::<BTreeMap<String, Vec<u64>>>(said).ok()) {
                self.took(&db, id, &promised[n], &took);
            }
        }
        answer.map_err(|_| true)
    }

    fn one_by_one(&self, incoming: &Incoming, list: &Together, unheard: bool) -> Response {
        let (began, app) = (Instant::now(), incoming.path.split('/').nth(1).unwrap_or_default());
        let headers: Vec<(String, String)> = incoming.headers.iter().filter(|(name, _)| !ITS_OWN.contains(&name.to_ascii_lowercase().as_str())).cloned().collect();
        let asks = |method: &str, path: &str, more: Vec<(String, String)>, body: Vec<u8>| {
            let (path, query) = path.split_once('?').unwrap_or((path, ""));
            self.answer_after(&Incoming { method: method.into(), path: format!("/{app}/{}{path}", list.scope), query: query.into(), headers: headers.iter().cloned().chain(more).collect(), body }, None, unheard)
        };
        let (mut answers, mut alone, mut then) = (Vec::new(), false, incoming.header("x-then"));
        for one in &list.asks {
            let more = [("idempotency-key", Some(one.key.as_str())), ("content-type", one.body.as_ref().map(|_| "application/json"))];
            let answer = asks(&one.method, &one.path, more.into_iter().filter_map(|(name, said)| Some((name.to_string(), said?.to_string()))).collect(), one.body.clone().unwrap_or_default().into_bytes());
            let said: BTreeMap<String, String> = answer.headers.iter().map(|(name, said)| (name.to_ascii_lowercase(), said.clone())).collect();
            if answers.is_empty() && said.contains_key("retry-after") {
                return answer;
            }
            alone |= said.contains_key(OFFLINE);
            let came = came(answer.status, &said, &answer.text(), millis(began.elapsed()));
            // (Whoever is to ask again does so at once, and the screen comes with that.)
            then = then.filter(|_| came.told.is_some());
            answers.extend(came.told.map(|told| json!(told)));
            if !came.goes_on {
                break;
            }
        }
        let then = then.map(|then| asks("GET", &format!("/{}", then.trim_start_matches('/')), Vec::new(), Vec::new())).filter(|screen| screen.status < 400);
        alone |= then.as_ref().is_some_and(|screen| screen.headers.iter().any(|(name, _)| name == OFFLINE));
        let all = Response::json(200, &json!({ "answers": answers, "then": then.and_then(|screen| serde_json::from_slice::<Value>(&screen.body).ok()) }));
        if alone { all.with(OFFLINE, "true") } else { all }
    }
}

fn millis(time: Duration) -> u64 {
    u64::try_from(time.as_millis()).unwrap_or(u64::MAX)
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use crate::node::Config;
    use std::io::{BufRead, BufReader, Read, Write};
    use std::sync::{Arc, Mutex};

    type Heard = Arc<Mutex<Vec<(String, Value)>>>;
    /// An origin that answers each request, by its address and what was in it, with a status and a body: or hears it, and the line breaks.
    fn origin(says: impl Fn(&str, &Value) -> Option<(u16, Value)> + Send + 'static) -> (String, Heard) {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let (at, heard) = (format!("http://{}", listener.local_addr().unwrap()), Heard::default());
        let all = heard.clone();
        std::thread::spawn(move || {
            for mut to in listener.incoming().flatten() {
                let (mut from, mut head) = (BufReader::new(to.try_clone().unwrap()), String::new());
                while !head.ends_with("\r\n\r\n") && from.read_line(&mut head).unwrap_or(0) > 0 {}
                let length = head.to_ascii_lowercase().lines().find_map(|line| line.strip_prefix("content-length:")?.trim().parse().ok()).unwrap_or(0);
                let mut body = vec![0; length];
                let _ = from.read_exact(&mut body);
                let (path, body) = (head.split(' ').nth(1).unwrap_or_default().to_string(), serde_json::from_slice(&body).unwrap_or(Value::Null));
                let answer = says(&path, &body);
                all.lock().unwrap().push((path, body));
                if let Some((status, body)) = answer {
                    let body = body.to_string();
                    let _ = write!(to, "HTTP/1.1 {status} So\r\nx-appd: 1\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}", body.len());
                }
            }
        });
        (at, heard)
    }
    fn node(origin: &str, enrolled: bool) -> Arc<Node> {
        opens(origin, enrolled.then(|| vec!["main".to_string()]), false)
    }
    fn opens(origin: &str, scopes: Option<Vec<String>>, alone: bool) -> Arc<Node> {
        let node = Node::open("a", Config { origin: origin.into(), app: "app".into(), scopes, says: None, operator: None, pages: false, peers: Vec::new(), first: Vec::new(), authority: None, plain: true, key: None, alone, carried: None, caches: None, remembers: false }, None).unwrap();
        node.force(true, false);
        node
    }
    fn asks(body: Value) -> Incoming {
        Incoming { method: "POST".into(), path: "/app/_together".into(), query: String::new(), headers: vec![("x-then".into(), "desk?have=1".into())], body: body.to_string().into_bytes() }
    }
    fn two() -> Value {
        json!({ "scope": "main", "asks": [{ "key": "a", "method": "POST", "path": "/keys?of=1", "body": "{\"key\":1}" }, { "key": "b", "method": "DELETE", "path": "/loans/emma" }] })
    }
    fn paths(heard: &Heard) -> Vec<String> {
        heard.lock().unwrap().iter().map(|(path, _)| path.clone()).filter(|path| !path.contains("/_edge/")).collect()
    }
    fn passed(node: &Node, key: &str) -> bool {
        node.db.lock().was_passed(&once::once("main", &token_of(&json!({})), key, "", "", "").unwrap().id)
    }
    fn said(answer: &Response) -> Value {
        serde_json::from_slice(&answer.body).unwrap()
    }

    #[test]
    fn the_origin_does_them_all_and_what_it_says_is_handed_on() {
        for enrolled in [false, true] {
            let all = json!({ "answers": [{ "status": 200, "headers": {}, "answer": { "n": 1 } }, { "status": 204, "headers": {}, "answer": null }], "then": { "panels": [] } });
            let says = all.clone();
            let (at, heard) = origin(move |_, _| Some((200, says.clone())));
            let node = node(&at, enrolled);
            let answer = node.answer(&asks(two()), None);
            assert_eq!((answer.status, said(&answer), paths(&heard)), (200, all, vec!["/app/_together".to_string()]));
            assert!(!passed(&node, "a") && !passed(&node, "b"));
            // What each was, letter for letter; and an enrolled node says for each what it would be given here.
            let sent = heard.lock().unwrap().iter().find(|(path, _)| path == "/app/_together").unwrap().1.clone();
            assert_eq!((&sent["asks"][0]["body"], &sent["asks"][0]["path"], &sent["scope"]), (&json!("{\"key\":1}"), &json!("/keys?of=1"), &json!("main")));
            let promised = |n: usize| sent["asks"][n]["headers"]["x-appd-promise"].as_str().map(str::to_string);
            assert_eq!((promised(0).is_some(), promised(1).is_some(), sent["asks"][0]["headers"]["x-appd-signature"].is_string()), (enrolled, enrolled, enrolled));
            assert!(!enrolled || promised(0) != promised(1));
        }
    }

    #[test]
    fn nobody_knows_what_became_of_them_once_they_were_sent_and_whoever_asks_is_told_to_ask_again() {
        let (at, heard) = origin(|_, _| None);
        let node = node(&at, false);
        let answer = node.answer(&asks(two()), None);
        assert_eq!((answer.status, said(&answer)["error"]["code"].clone(), answer.headers.iter().any(|(name, _)| name == "retry-after")), (503, json!("UNKNOWN"), true));
        assert!(paths(&heard).contains(&"/app/_together".to_string()) && passed(&node, "a") && passed(&node, "b"));
    }

    #[test]
    fn of_those_that_the_origin_did_not_begin_it_is_known() {
        let (at, _) = origin(|_, _| Some((200, json!({ "answers": [{ "status": 200, "headers": {}, "answer": {} }], "then": null }))));
        let (node, mut three) = (node(&at, false), two());
        three["asks"].as_array_mut().unwrap().push(json!({ "key": "c", "method": "POST", "path": "/keys" }));
        assert_eq!(said(&node.answer(&asks(three), None))["answers"].as_array().unwrap().len(), 1);
        // It may be in the middle of the second.
        assert_eq!((passed(&node, "a"), passed(&node, "b"), passed(&node, "c")), (false, true, false));
    }

    #[test]
    fn an_older_origin_says_that_nothing_is_there_and_so_does_the_node() {
        let (at, heard) = origin(|_, _| Some((404, json!({ "error": { "code": "NO_ROUTE" } }))));
        let node = node(&at, false);
        assert_eq!((node.answer(&asks(two()), None).status, paths(&heard).len()), (404, 1));
        assert!(!passed(&node, "a") && !passed(&node, "b"));
    }

    #[test]
    fn where_another_node_is_asked_first_each_goes_by_itself() {
        let (at, heard) = origin(|path, _| Some(if path.contains("/keys") { (422, json!({ "error": { "code": "REFUSED" } })) } else { (200, json!({ "at": path })) }));
        let node = node(&at, true);
        node.set_first(vec!["http://127.0.0.1:9".into()]);
        let said = said(&node.answer(&asks(two()), None));
        assert_eq!(paths(&heard), ["/app/main/keys?of=1", "/app/main/loans/emma", "/app/main/desk?have=1"]);
        assert_eq!((&said["answers"][0]["status"], &said["answers"][0]["answer"]["error"]["code"]), (&json!(422), &json!("REFUSED")));
        assert_eq!((&said["answers"][1]["answer"]["at"], &said["then"]["at"]), (&json!("/app/main/loans/emma"), &json!("/app/main/desk?have=1")));
    }

    #[test]
    fn with_no_connection_it_ends_at_what_cannot_be_done_here() {
        let node = node("http://127.0.0.1:9", false);
        node.force(false, false);
        let answer = node.answer(&asks(two()), None);
        assert_eq!((answer.status, said(&answer)["answers"].as_array().unwrap().len(), said(&answer)["answers"][0]["status"].clone()), (200, 1, json!(503)));
        assert!(!passed(&node, "a") && !passed(&node, "b"));
    }

    #[test]
    fn a_node_that_is_alone_tells_nobody_of_them() {
        let (at, heard) = origin(|_, _| Some((200, json!({ "answers": [] }))));
        let node = opens(&at, None, true);
        let answer = node.answer(&asks(two()), None);
        // (It has nothing to run yet, so it ends at the first.)
        assert_eq!((answer.status, said(&answer)["answers"][0]["answer"]["error"]["code"].clone()), (200, json!("OFFLINE")));
        assert_eq!((paths(&heard), node.waiting().len()), (Vec::<String>::new(), 0));
    }

    #[test]
    fn what_is_no_list_is_refused_here() {
        let (at, heard) = origin(|_, _| Some((200, json!({}))));
        assert_eq!((node(&at, false).answer(&asks(json!({ "scope": "main", "asks": [] })), None).status, paths(&heard).len()), (400, 0));
    }
}
