//! Asking another node first.
//!
//! The operator may say that a node asks other nodes before it asks the origin (`first`): the
//! handhelds of a building, the machine in it. Then that machine is, for whoever asks through it,
//! where things are decided. While it can reach the origin it passes on what it is asked, as it
//! came, and the origin answers. While it cannot, it answers by itself, for all of them: so they
//! do not each decide for themselves although they could have asked each other.
//!
//! In order: the first of those nodes that can be reached, the origin, this node by itself. As long as one
//! answers, nobody looks after the others, and one that was away may be back. So before it is taken that
//! nobody is there, each of them has been asked since the last answer any of them gave.
//!
//! For whoever uses this node nothing is different while one of them answers, whether that one reaches the origin or not. They are
//! told that they are offline only where this node decides by itself (`link` in node.rs).
//!
//! Both have to be nodes the operator enrolled for a scope they share, and each goes by the list
//! the origin signed of those, not by what the other says. What is asked is signed by whoever
//! asks and sealed for the one node it is for (framework/core/src/seal.rs), and the answer is sealed for
//! whoever asked: nobody between them reads a session or a record, whatever the network is. Each
//! message is answered once: one that was recorded and is sent again is refused, whatever became of it
//! the first time.
//!
//! What such a node decided by itself has two holders until the origin has it: it, and whoever
//! asked. If it breaks for good, the ones that asked still have what they asked for, and give it
//! to the next node that decides, or to the origin. It has one name wherever it is sent from
//! (framework/core/src/once.rs), so it is one change.
//!
//! One such node may have several machines (an edge server, ADR 87), each at an address of its own. If
//! the one that has it dies, another says that it changes hands, and has it when the lease of the first
//! has run out. That is not a node that is gone: what somebody changes waits for it, and is not decided
//! here meanwhile. The origin is asked instead if it can be, and if that node had told it everything it
//! decided. What people look at does not wait.
//!
//! And if none of its machines says anything, although it owes the origin something? They may all stand still, and go on in a
//! moment. It is taken for one that changes hands, for as long after its last answer as somebody waits for that. Then it has gone.
use crate::node::{Answered, Forms, Incoming, Lost, Node, CLOCK_SLACK_MS};
use crate::outside::Runs;
use crate::runtime::{now_ms, Inputs, Response};
use crate::sign;
use crate::store::{Counts, Grant, Queued};
use crate::waits::Within;
use appd_core::after::{self, Brings};
use appd_core::method::looks;
use appd_core::nodes::{self, Enrolled, Holder, LastSaid, NodeAsked};
use appd_core::once::{self, Promised};
use appd_core::replay::{self, Replayed};
use crate::os::{self, Instant, Mutex};
use crate::seal;
use appd_core::conditions;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;

/// How much longer than the node that asked for it waits for the origin, whoever asks waits for
/// that node: it may give up on the origin and then answer by itself.
const MORE: Duration = Duration::from_secs(4);
/// How long until a node that did not answer is asked whether it is back, and one that does what
/// is new there.
const ASKS_AGAIN_MS: u64 = 1_500;
/// Through how many nodes something is asked. More is a circle.
const HOPS: u64 = 3;
/// For how long a change waits for a node that changes hands, and how often it is asked meanwhile.
pub(crate) const CHANGES_HANDS: Duration = Duration::from_millis(nodes::CHANGES_HANDS_MS);
/// (At first sooner, and each time twice as long as before: a server that leaves hands over in a moment, and one that died is
/// missed for ten seconds.)
pub(crate) const MEANWHILE: Duration = Duration::from_millis(700);
pub(crate) const SOON: Duration = Duration::from_millis(100);
const HOPPED: &str = "x-appd-hops";
/// What goes between the two of them, and is nobody else's: with what a change ran.
const MADE: [&str; 5] = ["x-appd-inputs", "x-appd-touched", "x-appd-as", "x-appd-docs", "x-appd-by"];

/// A node this one asks before it asks the origin.
pub(crate) struct First {
    pub(crate) url: String,
    /// It answered the last time it was asked.
    up: AtomicBool,
    /// It decides by itself: it cannot reach the origin, or has not told it yet of everything it decided
    /// while it could not. As it last said, at whichever of its addresses.
    alone: AtomicBool,
    /// When it last answered, if only that it changes hands.
    heard: Mutex<Option<Instant>>,
    /// When it was last not there, in the order of what became of all that was asked (`Node::asks`).
    failed: AtomicU64,
    /// Which node that is, by the key it last said it has.
    is: Mutex<Option<String>>,
    /// How often something had changed there when it was last asked.
    mark: AtomicU64,
    asked: AtomicU64,
    who: Mutex<Option<Who>>,
    problem: Mutex<Option<String>>,
}
/// Who it is, by the origin's list, and what is sealed for it with what.
#[derive(Clone)]
struct Who { name: String, key: String, seal: String, since: String }

/// The node somebody asks this one through.
#[derive(Clone)]
pub(crate) struct Asker {
    pub(crate) node: Enrolled,
    /// The origin's word on who asks there, for that node.
    pub(crate) grant: Option<Grant>,
    /// What it said this change is to be given.
    pub(crate) promised: Option<Promised>,
    /// What the origin is sent with it, should it be decided here: `{ "node", "asked" }`, proof that
    /// this node asked; or `{ "node", "made" }`, the request as that node itself sends it.
    pub(crate) via: Value,
    /// The records after whose change it has made a run already, and brings it next.
    pub(crate) followed: Vec<String>,
}

/// Whose count of a request stands, as far as this node knows.
pub(crate) fn counted_by(q: &Queued) -> Option<String> {
    serde_json::from_str::<Inputs>(&q.inputs).ok()?.counted
}

/// None of the nodes that are asked first could say.
#[derive(Default)]
pub(crate) struct NoneSaid {
    /// One of them may have heard it.
    pub(crate) sent: bool,
    /// One is there, and between two of its machines. Or it says nothing, and is taken for one that is (`waited_for`).
    pub(crate) moves: bool,
    /// And had decided things by itself that the origin does not know of: to ask the origin instead would
    /// be to ask somebody who knows less.
    pub(crate) owes: bool,
}

/// It is there, and between two of its machines: what one of the others answers then (framework/host/src/server.ts).
fn moves(there: &Value) -> bool {
    there["error"]["code"] == json!("MOVING")
}
/// The same, where it is this node whose server leaves.
pub(crate) fn moving() -> Response {
    Response::error(503, "MOVING", "this node does not answer just now: ask again in a moment").with("retry-after", "1")
}

fn away(why: &str) -> Response {
    Response::error(503, "AWAY", why).with("x-appd-away", "1")
}

impl Node {
    // ------------------------------------------------------------------ whoever asks

    /// Say which nodes this one asks before the origin, in that order.
    pub fn set_first(&self, urls: Vec<String>) {
        self.db.lock().set_meta("first", &json!(urls).to_string());
        let mut all = self.first.write().unwrap();
        *all = urls.into_iter().map(|url| all.iter().find(|had| had.url == url).cloned().unwrap_or_else(|| Arc::new(First::new(url)))).collect();
    }

    /// Whether one of the nodes that are asked first may be there: one was the last time, or one of them has
    /// not been asked since any of them last answered.
    pub(crate) fn leaning(&self) -> bool {
        self.config.enrolled() && !self.apart.load(Ordering::SeqCst) && self.first.read().unwrap().iter().any(|one| self.may_be_there(one))
    }
    fn may_be_there(&self, one: &First) -> bool {
        one.up.load(Ordering::SeqCst) || one.failed.load(Ordering::SeqCst) <= self.answered.load(Ordering::SeqCst)
    }
    /// The node that is asked first now, if one is there.
    pub(crate) fn leans(&self) -> Option<Arc<First>> {
        if !self.config.enrolled() || self.apart.load(Ordering::SeqCst) {
            return None;
        }
        self.first.read().unwrap().iter().find(|one| one.up.load(Ordering::SeqCst)).cloned()
    }
    /// Whether somebody else decides who cannot reach the origin, and neither can this node.
    pub(crate) fn leans_alone(&self) -> bool {
        !self.reaches() && self.leans().is_some_and(|one| one.alone.load(Ordering::SeqCst))
    }

    /// Whether anybody else is asked before the origin just now, or knows more than it (`ask`).
    pub(crate) fn asks_others(&self) -> bool {
        !self.first.read().unwrap().is_empty() && (self.leaning() || self.nobody(NoneSaid::default(), true).owes)
    }

    /// Ask the nodes that are asked first, one after the other. `Err`: none of them could say.
    pub(crate) fn ask_first(&self, method: &str, path: &str, headers: &[(String, String)], body: &[u8], within: Within) -> Result<Answered, NoneSaid> {
        let mut none = NoneSaid::default();
        if !self.leaning() {
            return Err(self.nobody(none, true));
        }
        // Those that were there the last time, and only if none of them is, the others.
        let (up, not): (Vec<Arc<First>>, Vec<Arc<First>>) = self.first.read().unwrap().iter().cloned().partition(|one| one.up.load(Ordering::SeqCst));
        let mut there = false;
        for (one, was) in up.iter().map(|one| (one, true)).chain(not.iter().map(|one| (one, false))) {
            if !was && (there || !self.may_be_there(one)) {
                continue;
            }
            match self.ask_one(one, method, path, headers, body, within.through(MORE)) {
                Ok(answer) if answer.header("x-appd-away").is_none() => return Ok(answer),
                Ok(_) => there = true,
                Err(lost) => {
                    there |= lost.moves;
                    none.sent |= lost.sent;
                    none.moves |= lost.moves;
                }
            }
        }
        Err(self.nobody(none, !there))
    }
    /// None of them could say. What does that mean for who is asked next? `silent`: none of them said even that.
    fn nobody(&self, mut none: NoneSaid, silent: bool) -> NoneSaid {
        let said: Vec<LastSaid> = self.first.read().unwrap().iter().map(|one| LastSaid { owes: one.alone.load(Ordering::SeqCst), ago: one.heard.lock().unwrap().map(|at| at.elapsed().as_millis() as u64) }).collect();
        // (Where the origin is not there either, nobody is waited for: this node decides.)
        none.moves = none.moves || silent && nodes::waited_for(&said) && self.still_reaches();
        // Whoever has it next has what the last one had. One that has not answered yet cannot say so, and
        // nor can the address that says it changes hands: what counts is what was last said of it anywhere.
        none.owes = none.moves && said.iter().any(|one| one.owes);
        none
    }

    fn ask_one(&self, one: &First, method: &str, path: &str, headers: &[(String, String)], body: &[u8], within: Within) -> Result<Answered, Lost> {
        let _awaits = self.awaits(&one.url, path, headers);
        self.ask_that(one, method, path, headers, body, within, false)
    }
    /// `again`: it had started anew since it said who it is, did nothing with what it was sent, and
    /// was asked who it is once more.
    #[allow(clippy::too_many_arguments)]
    fn ask_that(&self, one: &First, method: &str, path: &str, headers: &[(String, String)], body: &[u8], within: Within, again: bool) -> Result<Answered, Lost> {
        one.asked.store(now_ms(), Ordering::SeqCst);
        let began = Instant::now();
        // (Changing hands, it is there.)
        let not = |why: String, sent: bool, moves: bool| {
            // It has answered somebody else since this was asked: it is there, and only this one got no answer.
            if sent && !moves && one.heard.lock().unwrap().is_some_and(|at| at > began) {
                return Lost::new(why, sent);
            }
            *one.problem.lock().unwrap() = Some(why.clone());
            let link = self.link();
            let now = self.asks.fetch_add(1, Ordering::SeqCst) + 1;
            if moves {
                self.answered.fetch_max(now, Ordering::SeqCst);
                *one.heard.lock().unwrap() = Some(Instant::now());
            } else {
                // Asked again, it says who it is first: that is not waited for as long as an answer is.
                one.failed.store(now, Ordering::SeqCst);
                *one.who.lock().unwrap() = None;
            }
            let turned = one.up.swap(moves, Ordering::SeqCst) != moves;
            if turned && !moves {
                os::say(&format!("[{}] does not ask {} any more for now: {why}", self.name, one.url));
            }
            // (The last of several, which was not there before either: from here on this node decides.)
            if turned || self.link() != link {
                self.tell();
            }
            Lost { moves, ..Lost::new(why, sent) }
        };
        let lost = |why: String, sent: bool| not(why, sent, false);
        let who = match self.meet(one) {
            Ok(Some(who)) => who,
            Ok(None) => return Err(not(format!("{} changes hands", one.url), false, true)),
            // (Who it is, is all that it was asked so far.)
            Err(e) => return Err(Lost { sent: false, ..lost(e.why, e.sent) }),
        };
        let hops = headers.iter().find(|(name, _)| name == HOPPED).and_then(|(_, n)| n.parse::<u64>().ok()).unwrap_or(0) + 1;
        let said_with: Vec<(&str, &str)> = headers.iter().filter(|(name, _)| name != HOPPED).map(|(name, value)| (name.as_str(), value.as_str())).collect();
        let id = sign::uuid();
        let said = self.said(json!({
            "time": now_ms(), "app": self.config.app, "to": who.key, "since": who.since, "id": id, "under": seal::answer_key(&self.key, &id), "hops": hops, "within": within.told(),
            "method": method, "path": path, "headers": said_with, "body": sign::b64(body),
        }));
        let mut entropy = [0u8; 64];
        os::random(&mut entropy).map_err(|e| lost(e, false))?;
        let sealed = seal::seal(&who.seal, said.to_string().as_bytes(), entropy).ok_or_else(|| lost("nothing can be sealed for it".into(), false))?;
        let there = self.say_to(&one.url, &json!({ "sealed": sealed }), within).map_err(|e| lost(e.why, e.sent))?.json();
        let read = there["answer"].as_str().and_then(|sealed| seal::read_answer(&self.key, [id.as_str()].into_iter(), sealed)).and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok());
        let Some(read) = read else {
            // Whichever of its machines has it next, that one started anew as well. Whether the last one
            // had heard this nobody can say.
            if moves(&there) {
                *one.who.lock().unwrap() = None;
                return Err(not(format!("{} changes hands", one.url), true, true));
            }
            // It may have a new key: who it is is asked again.
            *one.who.lock().unwrap() = None;
            if there["error"]["code"] == json!("AGAIN") && !again {
                return self.ask_that(one, method, path, headers, body, within, true);
            }
            return Err(lost(format!("{} refused: {}", one.url, there["error"]["message"].as_str().unwrap_or("what it answered cannot be read")), there["error"].is_null()));
        };
        *one.problem.lock().unwrap() = None;
        let now = self.asks.fetch_add(1, Ordering::SeqCst) + 1;
        self.answered.fetch_max(now, Ordering::SeqCst);
        *one.heard.lock().unwrap() = Some(Instant::now());
        let alone = read["alone"] == json!(true);
        let (was_alone, was_up) = (one.alone.swap(alone, Ordering::SeqCst), one.up.swap(true, Ordering::SeqCst));
        for other in self.first.read().unwrap().iter().filter(|other| other.is.lock().unwrap().as_ref() == Some(&who.key)) {
            other.alone.store(alone, Ordering::SeqCst);
        }
        if was_alone != alone || !was_up {
            self.dirty.store(true, Ordering::SeqCst);
            self.tell();
        }
        // What is new there is new here; what this node asks for itself it hears anyway.
        let mark = read["mark"].as_u64().unwrap_or(0);
        if path == "/_mark" && one.mark.swap(mark, Ordering::SeqCst) != mark {
            self.dirty.store(true, Ordering::SeqCst);
            self.tell();
        }
        Ok(Answered { status: read["status"].as_u64().unwrap_or(502) as u16, headers: serde_json::from_value(read["headers"].clone()).unwrap_or_default(), body: read["body"].as_str().and_then(sign::unb64).unwrap_or_default() })
    }

    /// Who is there? It says its key, and what to seal with, signed; and the origin said, signed,
    /// which nodes the operator enrolled for a scope this one holds.
    /// (`None`: it changes hands.)
    fn meet(&self, one: &First) -> Result<Option<Who>, Lost> {
        if let Some(who) = one.who.lock().unwrap().clone() {
            return Ok(Some(who));
        }
        let there = self.say_to(&one.url, &Value::Null, Duration::from_secs(3).into())?.json();
        if moves(&there) {
            return Ok(None);
        }
        let (key, said) = Self::heard(&there["word"]).ok_or_else(|| Lost::new(format!("{} does not say who it is", one.url), false))?;
        let node = self.enrolled().into_iter().find(|node| node.key == key && said["app"] == json!(self.config.app)).ok_or_else(|| Lost::new(format!("{} is not a node the operator enrolled for a scope this one holds, as far as the origin has said", one.url), false))?;
        let who = Who { name: node.name, key, seal: said["seal"].as_str().unwrap_or_default().into(), since: said["since"].as_str().unwrap_or_default().into() };
        *one.is.lock().unwrap() = Some(who.key.clone());
        *one.who.lock().unwrap() = Some(who.clone());
        Ok(Some(who))
    }

    /// Now and then: is one that was gone back, and what is new at the one that is asked?
    pub(crate) fn look_first(&self) {
        if !self.config.enrolled() || self.apart.load(Ordering::SeqCst) || self.exec.read().unwrap().is_none() {
            return;
        }
        let all = self.first.read().unwrap().clone();
        for one in all {
            let up = one.up.load(Ordering::SeqCst);
            if now_ms().saturating_sub(one.asked.load(Ordering::SeqCst)) >= ASKS_AGAIN_MS || (up && one.who.lock().unwrap().is_none()) || (!up && self.may_be_there(&one)) {
                let _ = self.ask_one(&one, "GET", "/_mark", &[], b"", Duration::from_secs(2).into());
            }
            if one.up.load(Ordering::SeqCst) {
                return;
            }
        }
    }

    /// A node that decides by itself did what was asked: this one keeps it too, as it would be sent
    /// from here, until the origin has it.
    pub(crate) fn keep_too(&self, answer: &Answered, mut q: Queued, both: bool) {
        let (Some(id), Some(inputs)) = (answer.header("x-appd-pending"), answer.header("x-appd-inputs").and_then(sign::unb64).and_then(|bytes| String::from_utf8(bytes).ok())) else { return };
        q.id = id.to_string();
        q.inputs = inputs;
        q.subject = answer.header("x-appd-as").map(str::to_string);
        q.touched = answer.header("x-appd-touched").and_then(|text| serde_json::from_str(text).ok());
        self.take_sent(answer);
        let said = answer.json();
        let (status, body) = if both { (said["status"].as_u64().unwrap_or(200) as u16, said["answer"].to_string()) } else { (answer.status, String::from_utf8_lossy(&answer.body).into_owned()) };
        let db = self.db.lock();
        let keeps = || {
            let whole = db.whole()?;
            db.enqueue(&q)?;
            db.say(&q.id, status, &body);
            db.lacks(&q.id)?;
            whole.commit()
        };
        if keeps().is_ok() {
            self.lacking.store(true, Ordering::SeqCst);
        }
    }
    /// What another node wrote in records that are settled by merge, as it sent it with its answer.
    /// That is no guess, and nothing that is done again makes up for it.
    pub(crate) fn take_sent(&self, answer: &Answered) {
        if let Some(by) = answer.header("x-appd-by").and_then(|key| self.enrolled().into_iter().find(|node| node.key == key)) {
            self.take_docs(Some(&by), &answer.header("x-appd-docs").and_then(|text| serde_json::from_str::<Vec<Value>>(text).ok()).unwrap_or_default());
        }
    }
    /// The other side of it: this node's copies of those of them a request wrote.
    pub(crate) fn with_docs(&self, response: Response, to: &Enrolled, made: &Inputs) -> Response {
        let wrote: BTreeSet<&str> = made.merged.keys().filter_map(|on| on.rsplit_once('#')).map(|(name, _)| name).collect();
        let docs: Vec<Value> = self.docs_for(Some(to)).into_iter().filter(|doc| doc["name"].as_str().is_some_and(|name| wrote.contains(name))).collect();
        response.with("x-appd-by", self.key.public()).with("x-appd-docs", json!(docs).to_string())
    }
    /// Is this header between the two nodes only?
    pub(crate) fn between_two(name: &str) -> bool {
        MADE.contains(&name)
    }

    /// Of what waits here, what this node has to send: not what a node that decides has already,
    /// and has not been able to pass on. What became of that is asked of it.
    pub(crate) fn to_send(&self) -> Vec<Queued> {
        let (with, mut mine): (Vec<Queued>, Vec<Queued>) = self.waiting().into_iter().partition(|q| q.mode == "with" && q.state == "pending");
        let Some(one) = self.leans().filter(|_| !with.is_empty()) else {
            mine.extend(with);
            mine.sort_by_key(|q| q.seq);
            return mine;
        };
        let path = format!("/{}/_edge/became", self.config.app);
        let body = json!({ "ids": with.iter().map(|q| q.id.as_str()).collect::<Vec<_>>() }).to_string();
        let Ok(answer) = self.ask_one(&one, "POST", &path, &self.as_node(&path, &body), body.as_bytes(), Within::for_much(body.len(), false)) else { return mine };
        let said = answer.json();
        for q in with {
            let one = &said["became"][&q.id];
            self.stands(&q, one["counted"].as_str());
            match one["state"].as_str() {
                Some("pending") => {}
                Some(state) => self.db.lock().settle(&q.id, state, one["status"].as_u64().unwrap_or(0) as u16, one["answer"].as_str().unwrap_or(""), now_ms()),
                // It is not there (any more): another machine, or it lost what it had.
                None if answer.status == 200 => mine.push(q),
                None => {}
            }
        }
        mine.sort_by_key(|q| q.seq);
        mine
    }

    /// The nodes this one asks first, for whoever looks at how it is doing.
    pub(crate) fn asks_first(&self) -> Value {
        let now = self.leans().map(|one| one.url.clone());
        json!(self.first.read().unwrap().iter().map(|one| json!({
            "url": one.url, "node": one.who.lock().unwrap().as_ref().map(|who| who.name.clone()), "asked": now.as_ref() == Some(&one.url), "alone": one.alone.load(Ordering::SeqCst), "problem": *one.problem.lock().unwrap(),
        })).collect::<Vec<_>>())
    }

    // ------------------------------------------------------------------ whoever is asked

    /// What another node asks of this one, sealed for it.
    pub(crate) fn asked(&self, sealed: &str) -> Response {
        let read = seal::unseal(&self.key, sealed).and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok()).and_then(|envelope| Self::heard(&envelope));
        let Some((sender, said)) = read.filter(|(_, said)| said["to"] == json!(self.key.public()) && said["app"] == json!(self.config.app)) else {
            return Response::error(400, "UNREADABLE", "what a node asks another is signed by its key, said just now, and sealed for the node that is asked");
        };
        if self.shut().is_some_and(|refused| refused.status == 403) {
            return Response::error(403, "REMOVED", "this node was removed from the application by its operator");
        }
        if !self.config.enrolled() || !self.enrolled().iter().any(|node| node.key == sender) {
            return Response::error(403, "NOT_ENROLLED", "a node asks through another only if the operator enrolled both for the same scope");
        }
        // Once. What was said to this program before it started is not known here any more, nor what was
        // refused above, so it is said for this start of it and this list of nodes; and what is older than
        // the clocks may differ is refused anyway.
        if said["since"] != json!(self.said_for()) {
            return Response::error(409, "AGAIN", "this node has started anew, or knows others than it did: ask it who it is");
        }
        {
            let (mut heard_of, now) = (self.heard_of.lock().unwrap(), now_ms());
            heard_of.retain(|_, until| *until > now);
            if heard_of.insert(format!("{sender} {}", said["id"]), now + 2 * CLOCK_SLACK_MS).is_some() {
                return Response::error(409, "SAID_BEFORE", "each message is answered once, and this one was");
            }
        }
        let answer = self.answer_node(&said);
        if answer.status == 503 && self.leaves() {
            return moving();
        }
        let mut headers = answer.headers;
        headers.push(("content-type".into(), answer.content_type));
        let text = json!({ "status": answer.status, "headers": headers, "body": sign::b64(&answer.body), "alone": !self.online() || self.db.lock().ahead(false), "mark": self.told.load(Ordering::SeqCst) }).to_string();
        let mut salt = [0u8; 32];
        if os::random(&mut salt).is_err() {
            return Response::error(500, "FAILED", "this system has no source of randomness");
        }
        match seal::answer(said["under"].as_str().unwrap_or(""), said["id"].as_str().unwrap_or(""), text.as_bytes(), salt) {
            Some(sealed) => Response::json(200, &json!({ "answer": sealed })),
            None => Response::error(400, "UNREADABLE", "whoever asks says under which key it wants the answer"),
        }
    }

    fn answer_node(&self, said: &Value) -> Response {
        let text = |key: &str| said[key].as_str().unwrap_or("").to_string();
        let whole = text("path");
        if whole == "/_mark" {
            return Response::json(200, &json!({}));
        }
        let hops = said["hops"].as_u64().unwrap_or(0);
        if hops > HOPS {
            return away("this was asked through too many nodes: do they ask each other?");
        }
        let (path, query) = whole.split_once('?').map(|(p, q)| (p.to_string(), q.to_string())).unwrap_or((whole.clone(), String::new()));
        let mut headers: Vec<(String, String)> = serde_json::from_value(said["headers"].clone()).unwrap_or_default();
        headers.push((HOPPED.into(), hops.to_string()));
        let incoming = Incoming { method: text("method"), path, query, headers, body: said["body"].as_str().and_then(sign::unb64).unwrap_or_default() };
        let within = Within::said(&said["within"]);
        if let Some(what) = incoming.path.strip_prefix(&format!("/{}/_edge/", self.config.app)) {
            return self.pass_on(&incoming, &whole, what, within);
        }
        if incoming.header("x-appd-replay").is_some() && !looks(&incoming.method) {
            return self.handed(&incoming, &whole, within);
        }
        // Who asks is who signed the request itself, whichever node it came by.
        let Some(asker) = self.asker(&incoming, &whole) else {
            return Response::error(401, "UNSIGNED", "what is asked through a node is signed by the node it was asked at, enrolled for the same scope");
        };
        let answer = self.answer(&incoming, Some(&asker));
        // What cannot be done here without the origin was not done: whoever asks may know more.
        let code = if answer.status == 503 { serde_json::from_slice::<Value>(&answer.body).unwrap_or(Value::Null)["error"]["code"].clone() } else { Value::Null };
        if code == json!("OFFLINE") || code == json!("LOCKED") { answer.with("x-appd-away", "1") } else { answer }
    }

    /// The enrolled node that signed this request where it was made.
    fn asker(&self, incoming: &Incoming, whole: &str) -> Option<Asker> {
        let said = |name: &str| incoming.header(name).unwrap_or("").to_string();
        let (key, time, signature) = (said("x-appd-node"), said("x-appd-time").parse::<u64>().ok()?, said("x-appd-asks"));
        let asked = NodeAsked { key: key.clone(), time, method: incoming.method.clone(), path: whole.to_string(), body: String::from_utf8_lossy(&incoming.body).into_owned(), signature: signature.clone() };
        let node = self.enrolled().into_iter().find(|node| node.key == key).filter(|_| nodes::signed(&asked, now_ms()))?;
        let scope = appd_core::data::part(incoming.path.split('/').nth(2).unwrap_or(""))?;
        let promised = incoming.header("idempotency-key").and_then(|name| once::promised(incoming.header("x-appd-promise")?, &key, &scope, name, incoming.header("x-appd-signature")?, Some(&node.scopes), now_ms()));
        let proof = sign::b64(json!({ "key": key, "time": time, "signature": signature }).to_string().as_bytes());
        Some(Asker { grant: self.granted_to(&node, &scope, &incoming.session(), incoming.header("x-appd-grant")), promised, via: json!({ "node": node, "asked": proof }), node, followed: Vec::new() })
    }

    /// The origin's word on who a session is, as another node was given it: read as that node
    /// would, and for that node only.
    fn granted_to(&self, node: &Enrolled, scope: &str, session: &Value, envelope: Option<&str>) -> Option<Grant> {
        let text = String::from_utf8(sign::unb64(envelope?)?).ok()?;
        let envelope: Value = serde_json::from_str(&text).ok()?;
        let (origin, said) = nodes::granted(&envelope, &self.config.app, scope, &node.key)?;
        let theirs = self.trusts_origin(&self.db.lock(), origin) && said["token"] == json!(sign::sha256hex(crate::node::token_of(session).as_bytes()));
        let expires = said["expires"].as_u64().unwrap_or(0);
        (theirs && expires > self.time()).then(|| Grant { scope: scope.into(), token: String::new(), subject: said["subject"].as_str().map(str::to_string), closed: said["closed"] == json!(true), expires, envelope: text, headers: session.clone(), pass: None })
    }

    /// What a node asks the origin for as itself. The origin's to answer, and signed by it where it
    /// matters: this node only passes it on. But for what became of what is kept here, and copies
    /// of records, while this node knows more than the origin does.
    fn pass_on(&self, incoming: &Incoming, whole: &str, what: &str, within: Within) -> Response {
        let body: Value = serde_json::from_slice(&incoming.body).unwrap_or(Value::Null);
        if what == "became" {
            let ids: Vec<String> = serde_json::from_value(body["ids"].clone()).unwrap_or_default();
            let kept: BTreeMap<String, Value> = ids.iter().filter_map(|id| self.db.lock().request(id)).map(|q| (q.id.clone(), json!({ "state": q.state, "status": q.status, "answer": q.answer, "counted": counted_by(&q) }))).collect();
            return Response::json(200, &json!({ "became": kept }));
        }
        let copies = what == "replica";
        if self.online() && !(copies && self.db.lock().ahead(false)) {
            if let Ok(answer) = self.ask(&incoming.method, whole, &incoming.headers, &incoming.body, within) {
                return answer.into();
            }
            if self.leaves() {
                return moving();
            }
        }
        if !copies || self.shut().is_some() {
            return away("this node cannot reach the origin, and this is the origin's to say");
        }
        let said = |name: &str| incoming.header(name).unwrap_or("").to_string();
        let asked = NodeAsked { key: said("x-appd-node"), time: said("x-appd-time").parse().unwrap_or(0), method: incoming.method.clone(), path: whole.into(), body: String::from_utf8_lossy(&incoming.body).into_owned(), signature: said("x-appd-signature") };
        match self.enrolled().into_iter().find(|node| node.key == asked.key).filter(|_| nodes::signed(&asked, now_ms())) {
            Some(node) => self.copies_for(node, &body),
            None => Response::error(401, "UNSIGNED", "a node signs what it asks"),
        }
    }

    /// This node's copies of what another's reads touch, as the origin gives them (framework/host/src/edge.ts,
    /// `replica`): by the same rule, and only what this one has. What it does not have it says
    /// nothing of, so that nobody lets go of a record because of it. And it says which changes are in them that the origin has
    /// yet to hear of, by their names: whoever is handed one of those does not do it again on top (`has` in runtime.rs).
    fn copies_for(&self, node: Enrolled, body: &Value) -> Response {
        let Some(exec) = self.exec.read().unwrap().clone() else { return away("this node has nothing to run yet") };
        let asker = Asker { grant: None, promised: None, via: Value::Null, node, followed: Vec::new() };
        self.take_docs(Some(&asker.node), body["docs"].as_array().map(Vec::as_slice).unwrap_or_default());
        let session = |scope: &str| if body["sessions"][scope].is_object() { body["sessions"][scope].clone() } else { json!({}) };
        let mut held = conditions::Held::new();
        for scope in conditions::scopes(&exec.published, 0).into_iter().filter(|scope| asker.node.scopes.contains(scope)) {
            let who = match self.signed_in(&exec, &scope, &session(&scope), Some(&asker), false) {
                Ok(who) => who,
                Err(untold) => return *untold,
            };
            held.insert(scope.clone(), self.hold(&exec, &scope, &session(&scope), &who, Some(&asker), true));
        }
        let mut names: BTreeSet<String> = serde_json::from_value::<Vec<String>>(body["entities"].clone()).unwrap_or_default().into_iter().take(2_000).collect();
        for read in body["reads"].as_array().map(Vec::as_slice).unwrap_or_default().iter().take(200) {
            let (scope, whole) = (read["scope"].as_str().unwrap_or(""), read["path"].as_str().unwrap_or(""));
            let (path, query) = whole.split_once('?').unwrap_or((whole, ""));
            if !asker.node.scopes.iter().any(|s| s == scope) || path.starts_with("/_") {
                continue;
            }
            let _one = self.one();
            self.here("GET", scope, path, query, &session(scope), Forms::default(), "", Runs { quiet: true, ..Runs::default() }, None, Some(&asker), false, &mut None);
            names.extend(exec.touched().into_keys());
        }
        let copies = nodes::copies(&exec.published, &self.config.app, &Holder { scopes: Some(asker.node.scopes.clone()), held, asks: Vec::new() }, &[], &names.into_iter().collect::<Vec<_>>());
        let db = self.db.lock();
        let made_there = self.written_there_too(&db);
        let entities: Vec<Value> = copies.allowed.into_iter().filter_map(|copy| {
            let schema = db.holds(&copy.name)?;
            if copy.merge.is_some() {
                return Some(json!({ "name": copy.name, "schema": schema, "doc": db.doc(&copy.name)?, "unsent": db.unsent(&copy.name), "unsure": made_there.contains(&copy.name) }));
            }
            let state: Vec<Value> = db.state_list(&copy.name, "").ok()?.into_iter().map(|(key, value)| json!({ "key": key, "value": value })).collect();
            Some(json!({ "name": copy.name, "schema": schema, "state": state, "unsent": db.unsent(&copy.name), "owed": db.owed(&copy.name).filter(|owed| owed.brought.is_none()).and_then(|owed| owed.at) }))
        }).collect();
        Response::json(200, &json!({ "entities": entities }))
    }

    /// A request another node carried out by itself, now that it can reach this one. While this one
    /// reaches the origin it is the origin's, as it came. While it does not, it is done here as
    /// well, with what it was given there, so that whoever asks here next knows of it; and it is
    /// kept, as it came, for the origin to decide.
    fn handed(&self, incoming: &Incoming, whole: &str, within: Within) -> Response {
        let (mut passes, mut there) = (None, false);
        if self.online() && !self.db.lock().ahead(false) {
            passes = Some(self.passes());
            match self.ask(&incoming.method, whole, &incoming.headers, &incoming.body, within) {
                Ok(answer) => {
                    self.dirty.store(true, Ordering::SeqCst);
                    return answer.into();
                }
                Err(lost) => there = lost.sent,
            }
        }
        let said = |name: &str| incoming.header(name).unwrap_or("").to_string();
        let (id, key) = (said("x-appd-replay"), said("x-appd-node"));
        let mut parts = incoming.path.splitn(4, '/').skip(2);
        let (scope, rest) = (appd_core::data::part(parts.next().unwrap_or("")).unwrap_or_default(), format!("/{}", parts.next().unwrap_or("")));
        let node = self.enrolled().into_iter().find(|node| node.key == key && node.scopes.contains(&scope));
        let body = String::from_utf8_lossy(&incoming.body).into_owned();
        let made = Replayed { id: id.clone(), node: Some(key.clone()), made_at: said("x-appd-made-at").parse().unwrap_or(0), method: incoming.method.clone(), path: whole.into(), body: body.clone(), signature: said("x-appd-signature"),
            inputs: said("x-appd-inputs"), presented: said("x-appd-presented"), grant: said("x-appd-grant"), claimed: incoming.header("x-appd-as").map(str::to_string), followed: said("x-appd-followed") };
        let origin = self.db.lock().meta("origin-key").unwrap_or_default();
        let opened = match replay::open(&made, &self.config.app, &scope, &origin, node.as_ref()) {
            Ok(opened) => opened,
            // (It may be enrolled since, and only the origin knows.)
            Err(refused) if node.is_none() && refused.status == 403 => return away("this node does not know that one, and cannot reach the origin"),
            Err(refused) => return refused.into(),
        };
        let _alone = self.alone(std::slice::from_ref(&id));
        let waiting = || Response::json(202, &json!({ "pending": true, "id": id })).with("x-appd-replay", "waiting");
        if let Some(q) = self.db.lock().request(&id) {
            // Both may have done it, neither knowing of the other: one count of it stands.
            let (counted, made) = (counted_by(&q), serde_json::from_str::<Inputs>(&q.inputs).unwrap_or_default());
            let mut said = if q.state == "pending" { waiting() } else {
                Response { status: q.status.unwrap_or(200), content_type: "application/json".into(), body: q.answer.unwrap_or_default().into_bytes(), headers: vec![("x-appd-replay".into(), q.state)] }
            };
            if let Some(counted) = counted {
                said = said.with("x-appd-counted", counted);
                if let Some(node) = self.enrolled().into_iter().find(|node| node.key == key) {
                    said = self.with_docs(said, &node, &made);
                }
            }
            return said;
        }
        let exec = self.exec.read().unwrap().clone();
        let (Some(node), Some(exec), None) = (node, exec, self.shut()) else { return away("this node cannot take that, and cannot reach the origin") };
        let session = incoming.session();
        let headers: BTreeMap<&str, &str> = incoming.headers.iter().filter(|(name, _)| name != HOPPED).map(|(name, value)| (name.as_str(), value.as_str())).collect();
        let asker = Asker { grant: self.granted_to(&node, &scope, &session, incoming.header("x-appd-grant")), promised: None, via: json!({ "node": node, "made": { "path": whole, "headers": headers } }), node, followed: opened.followed.clone() };
        // What follows a change that was brought here before: it is made here as the run that waits for it. If none does, this
        // node has made its own, and that one counts. (Where such a thing is not run here at all it is the origin's to say. And one that
        // is in this node's copy of the record is made at the origin as it was there.)
        let after = opened.after.as_ref().map(|(kind, one)| format!("{}/{scope}/{kind}/{one}", self.config.app)).filter(|name| exec.follows(name) && !self.db.lock().having(&id).contains_key(name));
        if let Some(name) = &after {
            let db = self.db.lock();
            match after::brings(db.owed(name).as_ref(), &id, false, self.time()) {
                Brings::Run { owed } => db.owe(name, Some(&owed)),
                Brings::Later => return Response::error(503, "RUNNING", "what came before this is not over: ask again in a moment").with("retry-after", "1"),
                Brings::No => return Response::json(200, &json!({})).with("x-appd-replay", "applied").with("x-appd-counted", self.key.public()),
            }
        }
        let asking = self.asking_on(&exec, &scope, &session, Some(&asker), false);
        // Not by whoever is signed in now, or on the strength of what somebody showed there: that is
        // the origin's to look at.
        if replay::held(&opened, &asking).is_none() && made.presented.is_empty() {
            let given = opened.inputs.clone().and_then(|inputs| serde_json::from_value(inputs).ok());
            // (What it asked systems outside it is told again, and nobody is asked anything more.)
            let mut runs = Runs { keep: true, given, named: Some((&id, None)), quiet: true, ..Runs::default() };
            let said = self.in_turn(&mut runs, |runs| self.here_now(&incoming.method, &scope, &rest, &incoming.query, &session, incoming.forms(), &body, runs, None, Some(&asker), false, &mut None));
            self.failed(after.as_deref(), &said);
        }
        if there {
            self.unsure.lock().unwrap().insert(id.clone());
        }
        drop(passes);
        {
            let db = self.db.lock();
            // Not done here (it is not embedded here, or somebody else had done it already).
            if db.request(&id).is_none() {
                let q = Queued { seq: 0, id: id.clone(), key: None, made_at: made.made_at, subject: opened.made_as, scope, method: made.method, path: if incoming.query.is_empty() { rest } else { format!("{rest}?{}", incoming.query) }, headers: incoming.forms().with(&session), body, mode: "queue".into(),
                    state: String::new(), status: None, answer: None, attempts: 0, inputs: String::new(), presented: String::new(), touched: None, via: Some(asker.via), counted: Counts::new() };
                if let Err(e) = db.enqueue(&q) {
                    return away(&format!("this could not be kept here: {e}"));
                }
            }
        }
        self.tell();
        waiting()
    }
}

impl First {
    pub(crate) fn new(url: String) -> First {
        First { url, up: AtomicBool::new(true), alone: AtomicBool::new(false), heard: Mutex::new(None), failed: AtomicU64::new(0), is: Mutex::new(None), mark: AtomicU64::new(0), asked: AtomicU64::new(0), who: Mutex::new(None), problem: Mutex::new(None) }
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use crate::front;
    use crate::node::{bundle_of, question, Config};
    use crate::together::OFFLINE;
    use appd_core::data::Asking;

    /// The origin's word on who somebody is: a node takes the one that is for it, and one that is asked by another node the one that is for that.
    #[test]
    fn who_the_origin_says_somebody_is_counts_for_one_node_and_one_session() {
        let config = Config { origin: "http://127.0.0.1:9".into(), app: "app".into(), scopes: None, says: None, operator: None, pages: false, peers: Vec::new(), first: Vec::new(), authority: None, plain: true, key: None, alone: false, carried: None, caches: None, remembers: false, outside: Default::default() };
        let (node, origin, other) = (Node::open("a", config, None).unwrap(), sign::Key::from_seed([2; 32]), sign::Key::from_seed([7; 32]));
        node.db.lock().set_meta("origin-key", &origin.public());
        let (me, asker) = (node.key.public(), Enrolled { name: "b".into(), key: other.public(), scopes: vec!["main".into()], alone: None, asks: vec![], left: Default::default() });
        let session = json!({ "authorization": "Bearer key-robin" });
        let word = |app: &str, scope: &str, to: &str, token: &str, by: &sign::Key, says: &sign::Key| {
            let word = nodes::grant(app, scope, &Asking { subject: Some("robin".into()), ..Asking::default() }, to, now_ms(), 60_000, token);
            json!({ "payload": word.payload, "key": says.public(), "signature": by.sign(&word.message) })
        };
        let taken = |word: &Value| node.take_word("main", &session, word, 0).and_then(|grant| grant.subject);
        let heard = |word: &Value| node.granted_to(&asker, "main", &session, Some(&sign::b64(word.to_string().as_bytes()))).and_then(|grant| grant.subject);
        assert_eq!(taken(&word("app", "main", &me, "key-robin", &origin, &origin)).as_deref(), Some("robin"));
        assert_eq!(heard(&word("app", "main", &asker.key, "key-robin", &origin, &origin)).as_deref(), Some("robin"));
        for (to, reads) in [(&me, &taken as &dyn Fn(&Value) -> Option<String>), (&asker.key, &heard)] {
            let elsewhere = if *to == me { &asker.key } else { &me };
            for (word, why) in [
                (word("other", "main", to, "key-robin", &origin, &origin), "another application"), (word("app", "other", to, "key-robin", &origin, &origin), "another scope"),
                (word("app", "main", elsewhere, "key-robin", &origin, &origin), "another node"), (word("app", "main", to, "key-ada", &origin, &origin), "another session"),
                (word("app", "main", to, "key-robin", &other, &origin), "somebody else signed it"), (word("app", "main", to, "key-robin", &other, &other), "another origin"),
            ] {
                assert_eq!(reads(&word), None, "{why}");
            }
        }
    }

    /// Between two nodes that cannot reach the origin. One of them may have been enrolled since the other last heard who is: that one
    /// takes nothing from it, and does not say no in the origin's place either.
    #[test]
    fn what_a_node_ran_by_itself_is_not_refused_by_one_that_does_not_know_it() {
        let config = Config { origin: "http://127.0.0.1:9".into(), app: "app".into(), scopes: None, says: None, operator: None, pages: false, peers: Vec::new(), first: Vec::new(), authority: None, plain: true, key: None, alone: false, carried: None, caches: None, remembers: false, outside: Default::default() };
        let (node, other, id) = (Node::open("a", config, None).unwrap(), sign::Key::from_seed([7; 32]), sign::uuid());
        let hands = |signed: &str| {
            let path = "/app/main/_after/loan/7";
            node.answer_node(&json!({ "method": "POST", "path": path, "headers": [["x-appd-replay", id], ["x-appd-node", other.public()], ["x-appd-made-at", "5"],
                ["x-appd-signature", other.sign(&sign::replay_message(signed, 5, "POST", path, "", "", ""))]] }))
        };
        let answer = hands(&id);
        assert!(answer.status == 503 && answer.headers.iter().any(|(name, _)| name == "x-appd-away"), "{} {}", answer.status, String::from_utf8_lossy(&answer.body));
        assert_eq!(hands("another").status, 400);
    }

    /// A machine that has yet to tell the origin what it decided says nothing any more, and the origin is there. The origin is given nothing
    /// in its place until the machine has said nothing for long enough.
    #[test]
    fn a_machine_that_owes_and_says_nothing_is_waited_for_and_the_origin_is_not_asked_meanwhile() {
        let here = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let (origin, asked) = (format!("http://{}", here.local_addr().unwrap()), Arc::new(Mutex::new(Vec::<String>::new())));
        let (hears, gone) = (asked.clone(), Arc::new(AtomicBool::new(false)));
        let goes = gone.clone();
        std::thread::spawn(move || for mut one in here.incoming().flatten() {
            let mut bytes = [0; 4096];
            let n = std::io::Read::read(&mut one, &mut bytes).unwrap_or(0);
            let line = String::from_utf8_lossy(&bytes[..n]).lines().next().unwrap_or_default().to_string();
            hears.lock().unwrap().push(line.split(' ').take(2).collect::<Vec<_>>().join(" "));
            if !goes.load(Ordering::SeqCst) {
                let _ = std::io::Write::write_all(&mut one, format!("HTTP/1.1 200 OK\r\n{}: {}\r\ncontent-type: application/json\r\ncontent-length: 2\r\nconnection: close\r\n\r\n{{}}", appd_core::browsers::OURS.0, appd_core::browsers::OURS.1).as_bytes());
            }
        });
        // (Nobody has this address any more.)
        let nobody = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap();
        let config = Config { origin, app: "app".into(), scopes: Some(vec!["main".into()]), says: None, operator: None, pages: false, peers: Vec::new(), first: vec![format!("http://{nobody}/_mesh/box")], authority: None, plain: true, key: None, alone: false, carried: None, caches: None, remembers: false, outside: Default::default() };
        let node = Node::open("a", config, None).unwrap();
        let machine = node.first.read().unwrap()[0].clone();
        let last_said = |owes: bool, ago: u64| {
            machine.alone.store(owes, Ordering::SeqCst);
            *machine.heard.lock().unwrap() = Instant::now().checked_sub(Duration::from_millis(ago));
            asked.lock().unwrap().clear();
        };
        let changes = || node.ask("POST", "/app/main/loans", &[], b"{}", Duration::from_secs(2).into());
        let heard = || asked.lock().unwrap().iter().filter(|line| !line.ends_with("/_health")).cloned().collect::<Vec<_>>();
        for ago in [0, 25_000] {
            last_said(true, ago);
            for _ in 0..2 {
                assert!(changes().is_err_and(|lost| lost.moves), "{ago}");
            }
            assert_eq!(heard(), Vec::<String>::new());
        }
        // Nobody has said no, so catching up is tried as often as ever, however long it has failed: it may be over any moment.
        last_said(true, 0);
        for _ in 0..8 {
            assert!(node.sync().is_err());
        }
        assert!(node.rests.load(Ordering::SeqCst) < now_ms() + 1_000);
        assert_eq!(heard(), Vec::<String>::new());
        // It has said nothing for too long, or it owes nothing: the origin is asked, as before.
        for (owes, ago) in [(true, nodes::CHANGES_HANDS_MS + 1), (false, 0)] {
            last_said(owes, ago);
            assert!(changes().is_ok_and(|answer| answer.status == 200), "{owes} {ago}");
            assert_eq!(heard(), ["POST /app/main/loans"]);
        }
        // The origin has gone as well, which nobody has noticed: then nobody is waited for.
        last_said(true, 0);
        gone.store(true, Ordering::SeqCst);
        node.last_probe.store(0, Ordering::SeqCst);
        assert!(changes().is_err_and(|lost| !lost.moves) && !node.reaches());
        assert_eq!(heard(), Vec::<String>::new());
    }

    /// A component that writes something down anew in its record "one" and says "here", with 201. (Its record is asked with "entity" in the question.)
    fn writes() -> Vec<u8> {
        let (goes, puts, asks) = (r#"{"op":"state.delete","key":"n"}"#, r#"{"op":"state.put","key":"n","value":1}"#, r#"{"op":"entity","kind":"list","id":"one","method":"add","args":[]}"#);
        let says = r#"{"ok":{"status":201,"body":"here"}}"#;
        let data = |text: &str| text.replace('"', "\\22");
        wat::parse_str(format!(
            r#"(module
                (import "appd" "input_len" (func $length (result i32))) (import "appd" "input_read" (func $read (param i32)))
                (import "appd" "call" (func $call (param i32 i32) (result i32))) (import "appd" "output" (func $output (param i32 i32)))
                (memory (export "memory") 1) (data (i32.const 0) "{}") (data (i32.const 128) "{}") (data (i32.const 256) "{}") (data (i32.const 512) "{}")
                (func (export "appd_handle") (local $at i32)
                    (local.set $at (i32.add (i32.const 1024) (call $length)))
                    (call $read (i32.const 1024))
                    (call $output (i32.const 512) (i32.const {}))
                    (loop $next
                        (if (i64.eq (i64.load (local.get $at)) (i64.const {})) (then (drop (call $call (i32.const 0) (i32.const {}))) (drop (call $call (i32.const 128) (i32.const {}))) return))
                        (local.set $at (i32.sub (local.get $at) (i32.const 1)))
                        (br_if $next (i32.ge_u (local.get $at) (i32.const 1024))))
                    (drop (call $call (i32.const 256) (i32.const {})))))"#,
            data(goes), data(puts), data(asks), data(says), says.len(), i64::from_le_bytes(*b"\"entity\""), goes.len(), puts.len(), asks.len(),
        )).unwrap()
    }

    /// A machine "box" and a device "a" that asks it first, and then another, which is never there. The origin gave both a component, that
    /// they are enrolled, and that they know each other.
    fn a_machine_and_a_device(machine: &std::net::TcpListener, origin: &std::net::TcpListener) -> (Arc<Node>, Arc<Node>) {
        let at = |of: &std::net::TcpListener| format!("http://{}", of.local_addr().unwrap());
        let open = |name: &str, first: Vec<String>| Node::open(name, Config { origin: at(origin), app: "app".into(), scopes: Some(vec!["main".into()]), says: None, operator: None, pages: false, peers: Vec::new(), first, authority: None, plain: true, key: None, alone: false, carried: None, caches: None, remembers: false, outside: Default::default() }, None).unwrap();
        let (decides, device) = (open("box", Vec::new()), open("a", vec![format!("{}/_mesh/box", at(machine)), "http://127.0.0.1:9/_mesh/spare".into()]));
        let signs = sign::Key::from_seed([2; 32]);
        let mut bundle: Value = serde_json::from_str(bundle_of(&signs, 1, &[("keys", &writes())])["payload"].as_str().unwrap()).unwrap();
        (bundle["scopes"], bundle["snapshot"]["episodes"]["keys"]["entities"]) = (json!(["main"]), json!({ "list": { "schema": 1, "reads": [1], "copy": true, "begin": true } }));
        let is = |node: &Node| Enrolled { name: node.name.clone(), key: node.key.public(), scopes: vec!["main".into()], alone: None, asks: vec![], left: Default::default() };
        for (node, other) in [(&decides, &device), (&device, &decides)] {
            bundle["nodes"] = json!([is(other)]);
            node.take(&bundle, &signs.public(), false).unwrap();
            let word = appd_core::present::enrolment("app", &is(node), now_ms(), 60_000);
            node.db.lock().set_meta("enrolment", &json!({ "payload": word.payload, "key": signs.public(), "signature": signs.sign(&word.message) }).to_string());
        }
        (decides, device)
    }
    /// What a machine says to whoever asked it that.
    fn says(machine: &Arc<Node>, (head, body): (String, Vec<u8>), mut to: &std::net::TcpStream) {
        let said = front::mesh(machine, head.split(' ').next().unwrap(), &body).body;
        let _ = std::io::Write::write_all(&mut to, &[format!("HTTP/1.1 200 So\r\nx-appd: 1\r\ncontent-length: {}\r\nconnection: close\r\n\r\n", said.len()).into_bytes(), said].concat());
    }

    /// One question gets no answer from the machine, and another that was asked at the same time does. So it is there, and whoever asks next
    /// is answered by it. Where nobody is answered, it is gone.
    #[test]
    fn a_question_without_an_answer_says_nothing_of_a_machine_that_answers_others_meanwhile() {
        for others in [true, false] {
            let (machine, origin) = (std::net::TcpListener::bind("127.0.0.1:0").unwrap(), std::net::TcpListener::bind("127.0.0.1:0").unwrap());
            let (decides, device) = a_machine_and_a_device(&machine, &origin);
            decides.force(false, false);
            device.force(false, false);
            let (busy, (holds, held)) = (Arc::new(AtomicBool::new(false)), std::sync::mpsc::channel());
            let (asked, is_busy) = (decides.clone(), busy.clone());
            std::thread::spawn(move || for to in machine.incoming().flatten() {
                let heard = question(&to);
                if is_busy.swap(false, Ordering::SeqCst) { holds.send(to).unwrap() } else { says(&asked, heard, &to) }
            });
            let asks = || device.ask_first("GET", "/_mark", &[], b"", Duration::from_secs(60).into());
            assert!(asks().is_ok());
            busy.store(true, Ordering::SeqCst);
            std::thread::scope(|all| {
                let lost = all.spawn(|| asks().err().is_some_and(|none| none.sent));
                let to = held.recv().unwrap();
                assert!(!others || asks().is_ok());
                drop(to);
                assert!(lost.join().unwrap());
            });
            assert_eq!((device.leans().is_some(), device.link()), (others, if others { "up" } else { "down" }));
        }
    }

    /// A device asks a machine first, and then another, which is never there. For whoever uses the device it is offline where it decides by
    /// itself, and nowhere else: an app shows what it says of its link, of what waits and with each answer.
    #[test]
    fn whoever_uses_a_device_is_told_that_it_is_offline_where_it_decides_by_itself_and_not_where_a_machine_does() {
        let there = Arc::new(AtomicBool::new(true));
        let (machine, origin) = (std::net::TcpListener::bind("127.0.0.1:0").unwrap(), std::net::TcpListener::bind("127.0.0.1:0").unwrap());
        let (decides, device) = a_machine_and_a_device(&machine, &origin);
        let (asked, up) = (decides.clone(), there.clone());
        std::thread::spawn(move || for to in machine.incoming().flatten() {
            let heard = question(&to);
            if up.load(Ordering::SeqCst) {
                says(&asked, heard, &to);
            }
        });
        std::thread::spawn(move || for mut to in origin.incoming().flatten() {
            question(&to);
            let _ = std::io::Write::write_all(&mut to, b"HTTP/1.1 200 So\r\nx-appd: 1\r\ncontent-length: 2\r\nconnection: close\r\n\r\n{}");
        });
        let (tells, told) = std::sync::mpsc::channel();
        device.watch(tells);
        // What an app hears that was told of a change, and what it asks for then.
        let last = || told.try_iter().last().map(|said| serde_json::from_str::<Value>(&said).unwrap()["link"].clone());
        let shown = || { let status = device.status(); (status["link"].as_str().unwrap().to_string(), status["outbox"]["pending"].as_u64().unwrap()) };
        let press = |key: &str| {
            let answer = device.handle(&Incoming { method: "POST".into(), path: "/app/main/keys".into(), query: String::new(), headers: vec![("idempotency-key".into(), key.into())], body: b"{}".to_vec() });
            let has = |name: &str| answer.headers.iter().any(|(had, _)| had == name);
            (answer.status, has(OFFLINE), has("x-appd-pending"))
        };
        let looks = || { device.first.read().unwrap().iter().for_each(|one| one.asked.store(0, Ordering::SeqCst)); device.look_first(); };

        // The origin answers, through the machine.
        assert_eq!((press("one"), shown()), ((200, false, false), ("up".into(), 0)));
        // It is gone, and the machine decides for both. The device has a copy of that, which is the machine's to send.
        decides.force(false, false);
        device.force(false, false);
        for _ in 0..2 {
            assert_eq!((press("two"), shown()), ((201, false, true), ("up".into(), 0)));
        }
        assert_eq!(last(), Some(json!("up")));
        assert_eq!((device.db.lock().outbox(Some("pending")).len(), decides.status()["link"].clone(), decides.status()["outbox"]["pending"].clone()), (1, json!("down"), json!(1)));
        // The machine is gone too, twice. The device decides, and what it did is what will be sent.
        for (n, (key, next)) in [("three", None), ("four", Some("five"))].into_iter().enumerate() {
            there.store(false, Ordering::SeqCst);
            looks();
            assert_eq!((last(), shown()), (Some(json!("down")), ("down".into(), 0)), "{key}");
            assert_eq!((press(key), press(key), shown()), ((201, true, true), (201, true, true), ("down".into(), 1)));
            // Back, it is given that.
            there.store(true, Ordering::SeqCst);
            looks();
            assert_eq!((last(), shown().0), (Some(json!("up")), "up".into()));
            // (At the latest when somebody does the next thing, which the machine decides. That catching up took long and failed, and is
            // put off for that, is so for the origin.)
            if let Some(next) = next {
                device.rests.store(now_ms() + 60_000, Ordering::SeqCst);
                assert_eq!(press(next), (201, false, true));
            } else {
                device.sync().unwrap();
            }
            assert_eq!((shown(), decides.status()["outbox"]["pending"].clone()), (("up".into(), 0), json!(n + 2 + usize::from(next.is_some()))));
        }
        // It is gone for good, and the origin is back: now all of it is the device's to send.
        there.store(false, Ordering::SeqCst);
        looks();
        assert_eq!(shown(), ("down".into(), 0));
        device.force(true, false);
        assert_eq!(shown(), ("up".into(), 4));
    }

    /// The origin hears everything and answers nothing. Whatever a node asks it for through another, the other says so before the
    /// first has waited long enough to take it for gone, and it is the one that decides then: for every question there is.
    #[test]
    fn whoever_passes_a_question_on_waits_shorter_than_whoever_asked() {
        let silent = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let origin = format!("http://{}", silent.local_addr().unwrap());
        std::thread::spawn(move || silent.incoming().flatten().collect::<Vec<_>>());
        // All that the origin takes from a node, as its host lists it.
        let host = include_str!("../../host/src/edge.ts");
        let listed = host.split_once("if (method !== \"POST\" || ![").unwrap().1.split_once(']').unwrap().0;
        let mut questions: Vec<(String, Vec<[&str; 2]>)> = listed.split(", ").map(|what| (format!("/app/_edge/{}", what.trim_matches('"')), vec![])).collect();
        assert!(questions.len() >= 6, "{listed}");
        questions.push(("/app/_edge/relay".into(), vec![]));
        questions.push(("/app/main/loans".into(), vec![["x-appd-replay", "one"], ["x-appd-node", "somebody"]]));
        std::thread::scope(|all| for (path, headers) in &questions {
            let origin = origin.clone();
            all.spawn(move || {
                let config = Config { origin, app: "app".into(), scopes: Some(vec!["main".into()]), says: None, operator: None, pages: false, peers: Vec::new(), first: Vec::new(), authority: None, plain: true, key: None, alone: false, carried: None, caches: None, remembers: false, outside: Default::default() };
                let (node, began) = (Node::open("a", config, None).unwrap(), std::time::Instant::now());
                // Whoever asks waits for 1.5 seconds, of which one is this node's.
                let (theirs, more) = (Duration::from_millis(1_500), Duration::from_millis(500));
                let answer = node.answer_node(&json!({ "method": "POST", "path": path, "headers": headers, "body": sign::b64(b"{}"), "within": Within::from(theirs - more).through(more).told() }));
                assert!(began.elapsed() >= theirs - more && began.elapsed() < theirs, "{path}: {:?}", began.elapsed());
                assert!(answer.status >= 400, "{path}: {}", answer.status);
            });
        });
        // And where it asks a third one first, that says nothing either: both together have no longer than that.
        let config = Config { origin: origin.clone(), app: "app".into(), scopes: Some(vec!["main".into()]), says: None, operator: None, pages: false, peers: Vec::new(), first: vec![format!("{origin}/_mesh/c")], authority: None, plain: true, key: None, alone: false, carried: None, caches: None, remembers: false, outside: Default::default() };
        let (node, began, within) = (Node::open("b", config, None).unwrap(), std::time::Instant::now(), Duration::from_millis(3_500));
        let answer = node.answer_node(&json!({ "method": "POST", "path": "/app/_edge/lease", "headers": [], "body": sign::b64(b"{}"), "within": Within::from(within).told() }));
        assert!(began.elapsed() >= within && began.elapsed() < within + Duration::from_millis(500) && answer.status >= 400, "{:?} {}", began.elapsed(), answer.status);
        // Whoever passes it on has nothing to show before it has all of it. A slow origin is no reason to give up on them.
        let much = Within::for_much(0, false).through(MORE);
        assert!(much.silent == much.whole && much.told() == json!([60_000, 1_000]), "{}", much.told());
    }
}
