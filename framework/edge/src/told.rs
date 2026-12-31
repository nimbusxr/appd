//! How a node tells the origin what was decided here without it, however slow the origin is (ADR 151).
//!
//! Two questions have an answer each. Whether somebody here waits for the origin is one: not for long (`ENROLLED_WAITS`,
//! `DEVICE_WAITS`), and where nobody is there within `THERE` they are answered here. Whether the origin can be told what was decided
//! is the other, and nobody waits for that but this node. An origin that takes three seconds for every answer is out of reach to
//! somebody at a counter, and has to hear all the same what was done there. So as long as people are answered here, the node asks
//! beside everything else whether anybody is there, and waits longer for the answer each time (`knock`). Once there is one, it catches
//! up as it always does, while people go on being answered here. How long it waits meanwhile goes by how long the origin takes.
//!
//! And it tells of several changes in one request (framework/core/src/told.rs), or a day's work would take as many times the way there
//! and back as somebody changed something. The next list goes when the answer to the last is in. Where a node is asked first it is
//! handed them one by one: that one is in the same building, and has its own to tell before them.
use crate::node::{Answered, Lost, Node, DEVICE_WAITS, ENROLLED_WAITS, TELLS};
use crate::os::{Instant, Mutex};
use crate::store::Queued;
use crate::waits::{Within, WAITS};
use appd_core::told::{lot, Became, Tells, Told, GOES_ON_MS, MUCH, TOLD};
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::Duration;

/// Whoever is asked something here waits no longer than this to hear whether the origin is there at all.
pub(crate) const THERE: Duration = if cfg!(test) { Duration::from_secs(1) } else { Duration::from_secs(2) };
/// How long the node itself waits for that at first, and for anything at most.
const KNOCKS: Duration = Duration::from_secs(4);
pub(crate) const PATIENT: Duration = Duration::from_secs(240);
/// Between two times it catches up with an origin that is slow it leaves it alone for as long as the last time took, and for no longer.
const RESTS_MS: u64 = 60_000;

/// How the origin is told: what this node has found out about it.
#[derive(Default)]
pub(crate) struct How {
    /// It does not know lists, or something on the way lets none through. For as long as the connection is there.
    one_by_one: AtomicBool,
    /// How long a list may be, where that is less than usual: one took longer than it was waited for.
    much: Mutex<Option<usize>>,
    /// It answers, and later than anybody here waits for it.
    slowly: AtomicBool,
    /// How long this node waits for an answer nobody else waits for, where that is longer than usual, and which took longest since it
    /// last caught up. In milliseconds.
    patience: AtomicU64,
    longest: AtomicU64,
    /// How long it is waited for the next time it is asked whether it is there, and when there is something to do again.
    knocks: Mutex<Option<Duration>>,
    next: AtomicU64,
}

impl How {
    /// The connection is another one from here on. The origin may be, too.
    pub(crate) fn anew(&self) {
        self.one_by_one.store(false, Ordering::SeqCst);
        *self.much.lock().unwrap() = None;
    }
    fn longer(&self) {
        let mut much = self.much.lock().unwrap();
        *much = much.map(|much| much * 4).filter(|much| *much < MUCH);
    }
    pub(crate) fn slowly(&self) -> bool {
        self.slowly.load(Ordering::SeqCst)
    }
    /// An answer nobody but this node waited for took so long. Or none came for all that time.
    pub(crate) fn took(&self, within: Within, took: Duration, came: bool) {
        let ms = |time: Duration| time.min(PATIENT).as_millis() as u64;
        if came {
            self.longest.fetch_max(ms(took), Ordering::SeqCst);
        } else if took >= within.silent.min(within.whole) {
            self.patience.fetch_max(ms(within.silent * 2), Ordering::SeqCst);
        }
    }
    /// It has caught up, with answers that took so long at most: it need not wait much longer the next time.
    pub(crate) fn caught_up(&self) {
        self.longer();
        self.patience.store((self.longest.swap(0, Ordering::SeqCst) * 2).min(PATIENT.as_millis() as u64), Ordering::SeqCst);
    }
}

impl Node {
    /// For an answer nobody waits for but this node: as long as that, or longer where the origin takes longer.
    pub(crate) fn by_itself(&self, within: impl Into<Within>) -> Within {
        within.into().by_itself(Duration::from_millis(self.how.patience.load(Ordering::SeqCst)), self.how.slowly())
    }

    /// What a node does beside its round (`tick`), and what that does not wait for: while people here are answered without the origin,
    /// find out whether it can be told all the same, and tell it.
    pub fn tells(&self) {
        if self.config.on_its_own() || self.is_cut_off() || self.online() || self.leaves() {
            self.how.slowly.store(false, Ordering::SeqCst);
            return;
        }
        if self.put_off() || self.time_until(&self.how.next) || !(self.how.slowly() || self.knock()) || !self.is_behind() {
            return;
        }
        let (began, heard) = (Instant::now(), self.times_answered());
        if self.sync().is_err() && heard == self.times_answered() {
            // Nobody said anything: is anybody there?
            self.how.slowly.store(false, Ordering::SeqCst);
        }
        self.rest(began.elapsed());
    }
    fn time_until(&self, at: &AtomicU64) -> bool {
        crate::os::now_ms() < at.load(Ordering::SeqCst)
    }
    fn rest(&self, took: Duration) {
        self.how.next.store(crate::os::now_ms() + (took.as_millis() as u64).min(RESTS_MS), Ordering::SeqCst);
    }
    /// Is anybody there, for whoever has time?
    fn knock(&self) -> bool {
        let (waits, began) = (self.how.knocks.lock().unwrap().unwrap_or(KNOCKS), Instant::now());
        let there = self.is_there(Within::from(waits).by_itself(waits, true));
        let took = began.elapsed();
        *self.how.knocks.lock().unwrap() = if there { None } else { Some(if took < waits { waits } else { (waits * 2).min(PATIENT) }) };
        // (Soon enough for whoever is asked something here: that is found out in a moment, and everything goes there again.)
        if !there || took < THERE {
            self.rest(took.max(Duration::from_secs(1)));
            return false;
        }
        self.how.anew();
        self.how.patience.fetch_max((took * 4).min(PATIENT).as_millis() as u64, Ordering::SeqCst);
        self.how.slowly.store(true, Ordering::SeqCst);
        self.is_back();
        true
    }

    /// Of what waits here, the next that goes to the origin in one request: only where it is the origin that would be asked. One alone
    /// goes to its own address. `None`: the rest is sent one by one.
    pub(crate) fn next_lot(&self, waiting: &[Queued], followed: &[Vec<String>], after: &[Vec<usize>], (todo, over): (&BTreeSet<usize>, &[bool]), made: &mut BTreeMap<usize, (Told, usize)>) -> Option<Vec<usize>> {
        if self.how.one_by_one.load(Ordering::SeqCst) || self.asks_others() {
            return None;
        }
        let much = self.how.much.lock().unwrap().unwrap_or(MUCH);
        Some(lot(todo, after, over, much, |i| made.entry(i).or_insert_with(|| {
            let (path, headers) = self.outgoing(&waiting[i], &followed[i]);
            let one = Told { method: waiting[i].method.clone(), path, headers: headers.into_iter().collect(), body: waiting[i].body.clone(), after: Vec::new() };
            let long = json!(one).to_string().len();
            (one, long)
        }).1))
    }
    /// Tell the origin these, and hear what became of each: none, where it was not begun. An error: nobody knows what became of any
    /// (`Some`), or nothing did, for it goes one by one from here on.
    pub(crate) fn tell_these(&self, told: Vec<Told>, since: Option<Instant>) -> Result<Vec<Option<Became>>, Option<String>> {
        let many = told.len();
        let within = since.map_or(GOES_ON_MS, |since| TELLS.saturating_sub(since.elapsed()).as_millis() as u64);
        let (path, body) = (format!("/{}/_edge/{TOLD}", self.config.app), json!(Tells { within, told }).to_string());
        let waits = since.map_or_else(|| self.by_itself(Within::for_much(body.len(), false)), |_| waits(self, since));
        let began = Instant::now();
        let answer: Answered = match self.ask_origin("POST", &path, &self.as_node(&path, &body), body.as_bytes(), waits) {
            Ok(answer) => answer,
            // Something else answered, and the origin is there: it is this that does not get through.
            Err(Lost { there: true, .. }) => return Err(self.goes_one_by_one()),
            Err(lost) => {
                // It may take too long to get there, or to be done with. A shorter one takes less.
                if began.elapsed() >= waits.silent.min(waits.whole) {
                    *self.how.much.lock().unwrap() = Some((body.len() / 4).max(1));
                }
                return Err(Some(lost.why));
            }
        };
        let said = answer.json();
        if answer.header("retry-after").is_some() {
            return Err(Some(format!("the origin could not do it yet (HTTP {})", answer.status)));
        }
        let became = serde_json::from_value::<Vec<Option<Became>>>(said["became"].clone()).ok().filter(|all| answer.status == 200 && all.len() == many);
        // It is the origin that says so (`its`): it does not know this address, or cannot do anything with what it was sent. Nothing of
        // it was done, or else each is known by its name.
        let Some(became) = became else { return Err(self.goes_one_by_one()) };
        if became.iter().all(Option::is_none) {
            return Err(Some("the origin began nothing of what it was told".into()));
        }
        self.how.longer();
        // (It is told that it was removed once it has handed in what was done here, or there would be nobody left to do it.)
        self.told_removed(&answer);
        Ok(became)
    }
    fn goes_one_by_one(&self) -> Option<String> {
        self.how.one_by_one.store(true, Ordering::SeqCst);
        None
    }
}

/// How long the node waits for the answer to one that it sends by itself.
pub(crate) fn waits(node: &Node, since: Option<Instant>) -> Within {
    let most = if node.config.enrolled() { ENROLLED_WAITS } else { DEVICE_WAITS };
    since.map_or_else(|| node.by_itself(WAITS), |since| most.saturating_sub(since.elapsed()).into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::node::Config;
    use crate::runtime::Exec;
    use serde_json::Value;
    use std::io::{BufRead, BufReader, Read, Write};
    use std::sync::Arc;

    /// What an origin was asked, in that order: the address, and what came with it.
    type Heard = Arc<Mutex<Vec<(String, Value)>>>;
    type Says = (u16, &'static str, String);
    const ITS: &str = "x-appd: 1\r\n";
    fn applied() -> Value {
        json!({ "status": 201, "answer": "{}", "is": "applied", "counted": null, "again": false })
    }
    /// The origin took longer than anybody here waited, so this node made the change as well. It says that it is still at it, and its copy of
    /// the record has the change by then: whoever took that, and did it again on top, would have it twice.
    #[test]
    fn what_the_origin_is_still_at_is_not_looked_for_in_its_copies() {
        let (loan, book, over) = ("app/main/loans/emma", "app/main/books/emma", Arc::new(AtomicBool::new(false)));
        let is_over = over.clone();
        let (at, _) = origin(Duration::ZERO, move |path, _| {
            let copy = |name: &str| json!({ "name": name, "schema": 1, "state": [{ "key": "reader", "value": "ada, there" }] });
            match path {
                "/app/main/lends" if !is_over.load(Ordering::SeqCst) => Some((503, "x-appd: 1\r\nretry-after: 1\r\n", json!({ "error": { "code": "RUNNING" } }).to_string())),
                "/app/_edge/replica" => Some((200, ITS, json!({ "generation": 1, "entities": [copy(loan), copy(book)], "refused": [] }).to_string())),
                _ => None,
            }
        });
        let node = node(&at);
        let reader = |name: &str| node.db.lock().state_get(name, "reader").unwrap().unwrap_or(Value::Null);
        node.db.lock().take_copy(&[(loan.into(), Some(1), vec![("reader".into(), json!("ada, here"))])], 1, Some(&Default::default()));
        done(&node, "lends", loan, "{}");
        node.sync().unwrap();
        assert_eq!((reader(loan), reader(book), is(&node, "lends").0.as_str()), (json!("ada, here"), json!("ada, there"), "pending"));
        // It says so for a while, and then what became of it: from there on its copy is the newest there is.
        over.store(true, Ordering::SeqCst);
        for _ in 0..100 {
            node.sync().unwrap();
            if is(&node, "lends").0 != "pending" {
                break;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        assert_eq!((reader(loan), is(&node, "lends").0.as_str()), (json!("ada, there"), "applied"));
    }

    /// Nor is a copy taken while the origin is asked for something and has not answered: it may be in that copy, and done here in the end.
    #[test]
    fn copies_wait_for_what_the_origin_is_being_asked_for() {
        let (loan, book) = ("app/main/loans/emma", "app/main/books/emma");
        let (at, _) = origin(Duration::ZERO, move |path, _| {
            let copy = |name: &str| json!({ "name": name, "schema": 1, "state": [{ "key": "reader", "value": "ada, there" }] });
            (path == "/app/_edge/replica").then(|| (200, ITS, json!({ "generation": 1, "entities": [copy(loan), copy(book)], "refused": [] }).to_string()))
        });
        let node = node(&at);
        let reader = |name: &str| node.db.lock().state_get(name, "reader").unwrap().unwrap_or(Value::Null);
        std::thread::scope(|all| {
            let passes = node.passes();
            let pulls = all.spawn(|| node.pull());
            std::thread::sleep(Duration::from_millis(300));
            assert!(!pulls.is_finished() && reader(book).is_null());
            // The origin does not answer, and it is done here. What it is asked for since then keeps nobody waiting.
            done(&node, "lends", loan, "{}");
            let id = node.waiting()[0].id.clone();
            node.unsure.lock().unwrap().insert(id);
            let _next = node.passes();
            drop(passes);
            pulls.join().unwrap().unwrap();
        });
        assert_eq!((reader(loan), reader(book)), (Value::Null, json!("ada, there")));
    }

    /// An origin that takes so long for each answer, whatever it is asked at the same time. `says`: what it answers, where that is not what
    /// one answers with which everything is well.
    fn origin(late: Duration, says: impl Fn(&str, &Value) -> Option<Says> + Send + Sync + 'static) -> (String, Heard) {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let (at, heard, says) = (format!("http://{}", listener.local_addr().unwrap()), Heard::default(), Arc::new(says));
        let hears = heard.clone();
        std::thread::spawn(move || for mut to in listener.incoming().flatten() {
            let (hears, says) = (hears.clone(), says.clone());
            std::thread::spawn(move || {
                let (mut from, mut head) = (BufReader::new(to.try_clone().unwrap()), String::new());
                while !head.ends_with("\r\n\r\n") && from.read_line(&mut head).unwrap_or(0) > 0 {}
                let mut body = vec![0; head.to_ascii_lowercase().lines().find_map(|line| line.strip_prefix("content-length:")?.trim().parse().ok()).unwrap_or(0)];
                let _ = from.read_exact(&mut body);
                let (path, body) = (head.split(' ').nth(1).unwrap_or_default().to_string(), serde_json::from_slice::<Value>(&body).unwrap_or(Value::Null));
                hears.lock().unwrap().push((path.clone(), body.clone()));
                std::thread::sleep(late);
                let (status, headers, said) = says(&path, &body).unwrap_or_else(|| match path.split("/_edge/").nth(1) {
                    Some("told") => (200, ITS, json!({ "became": body["told"].as_array().unwrap().iter().map(|_| applied()).collect::<Vec<_>>() }).to_string()),
                    Some("bundle") => (200, ITS, json!({ "current": true }).to_string()),
                    Some(_) => (200, ITS, json!({ "generation": 1, "entities": [] }).to_string()),
                    None => (200, "x-appd: 1\r\nx-appd-replay: applied\r\n", "{}".into()),
                });
                let _ = write!(to, "HTTP/1.1 {status} So\r\n{headers}content-length: {}\r\nconnection: close\r\n\r\n{said}", said.len());
            });
        });
        (at, heard)
    }
    fn node(at: &str) -> Arc<Node> {
        let config = Config { origin: at.into(), app: "app".into(), scopes: None, says: None, operator: None, pages: false, peers: Vec::new(), first: Vec::new(), authority: None, plain: true, key: None, alone: false, caches: None, remembers: false, carried: None, outside: Default::default() };
        let node = Node::open("a", config, None).unwrap();
        let nothing = serde_json::from_value(json!({ "episodes": {}, "routes": {}, "tables": {}, "splits": {} })).unwrap();
        *node.exec.write().unwrap() = Some(Arc::new(Exec::new("app", Default::default(), &node.key.public(), 1, nothing, node.db.clone(), None, false, Default::default()).unwrap()));
        node
    }
    /// Done here while the origin could not be reached, by somebody whose request wrote this record.
    fn done(node: &Node, id: &str, record: &str, body: &str) {
        node.db.lock().enqueue(&Queued { seq: 0, id: id.into(), key: None, made_at: 2, subject: None, scope: "main".into(), method: "POST".into(), path: format!("/{id}"), headers: json!({}), body: body.into(), mode: "ran".into(),
            state: String::new(), status: None, answer: None, attempts: 0, inputs: String::new(), presented: String::new(), touched: Some([(record.to_string(), true)].into()), via: None, counted: Default::default() }).unwrap();
    }
    fn lists(heard: &Heard) -> Vec<Vec<(String, Vec<u64>)>> {
        let read = |one: &Value| (one["headers"]["x-appd-replay"].as_str().unwrap().to_string(), one["after"].as_array().unwrap().iter().filter_map(Value::as_u64).collect());
        heard.lock().unwrap().iter().filter(|(path, _)| path.ends_with("/_edge/told")).map(|(_, body)| body["told"].as_array().unwrap().iter().map(read).collect()).collect()
    }
    fn alone(heard: &Heard) -> Vec<String> {
        heard.lock().unwrap().iter().filter_map(|(path, _)| path.strip_prefix("/app/main/").map(str::to_string)).collect()
    }
    fn is(node: &Node, id: &str) -> (String, u32) {
        node.db.lock().request(id).map(|q| (q.state, q.attempts)).unwrap()
    }
    fn unknown(path: &str) -> Says {
        (404, ITS, json!({ "error": { "code": "NOT_FOUND", "message": format!("no node operation POST {path}") } }).to_string())
    }

    #[test]
    fn a_days_work_on_one_record_takes_two_requests_and_keeps_its_order() {
        let (at, heard) = origin(Duration::ZERO, |_, _| None);
        let node = node(&at);
        for n in 0..250 {
            done(&node, &format!("n{n}"), "desk", "{}");
        }
        node.drain().unwrap();
        assert!(node.waiting().is_empty() && alone(&heard).is_empty());
        let lists = lists(&heard);
        assert_eq!(lists.iter().map(Vec::len).collect::<Vec<_>>(), [200, 50]);
        let expected = |from: usize, many: usize| (0..many).map(|at| (format!("n{}", from + at), at.checked_sub(1).map(|before| before as u64).into_iter().collect())).collect::<Vec<(String, Vec<u64>)>>();
        assert_eq!(lists, [expected(0, 200), expected(200, 50)]);
        // One alone goes to its own address.
        done(&node, "one", "desk", "{}");
        node.drain().unwrap();
        assert_eq!((alone(&heard), is(&node, "one").0.as_str()), (vec!["one".to_string()], "applied"));
    }

    /// Of six the first was refused, the second is being carried out still, and there was no time for the last. Two come after others.
    #[test]
    fn a_refusal_keeps_nothing_back_and_what_is_not_known_yet_only_what_comes_after_it() {
        let times = AtomicU64::new(0);
        let (at, heard) = origin(Duration::ZERO, move |path, _| (path.ends_with("/told") && times.fetch_add(1, Ordering::SeqCst) == 0).then(|| {
            let said = |is: Value, status: u16, again: bool| json!({ "status": status, "answer": "{}", "is": is, "counted": null, "again": again });
            (200, ITS, json!({ "became": [said(json!("refused"), 409, false), said(Value::Null, 503, true), applied(), Value::Null, said(Value::Null, 500, false), Value::Null] }).to_string())
        }));
        let node = node(&at);
        for (id, record) in [("refused", "emma"), ("goes-on", "persuasion"), ("after-refused", "emma"), ("after-goes-on", "persuasion"), ("broke", "ulysses"), ("no-time", "dracula")] {
            done(&node, id, record, "{}");
        }
        node.drain().unwrap();
        let states = |all: &[&str]| all.iter().map(|id| is(&node, id)).collect::<Vec<_>>();
        assert_eq!(states(&["refused", "after-refused", "no-time"]), ["refused", "applied", "applied"].map(|state| (state.into(), 0)));
        // Only of the one that broke down it counts how often it was sent.
        assert_eq!(states(&["goes-on", "after-goes-on", "broke"]), [("pending".into(), 0), ("pending".into(), 0), ("pending".into(), 1)]);
        assert_eq!((lists(&heard).len(), alone(&heard)), (1, vec!["no-time".to_string()]));
        node.put_nothing_off();
        node.drain().unwrap();
        assert_eq!(lists(&heard)[1], [("goes-on".to_string(), vec![]), ("after-goes-on".into(), vec![0]), ("broke".into(), vec![])]);
        assert!(node.waiting().is_empty());
    }

    #[test]
    fn an_origin_that_knows_no_lists_is_told_one_by_one_until_the_connection_is_another_one() {
        let new = Arc::new(AtomicBool::new(false));
        let is_new = new.clone();
        let (at, heard) = origin(Duration::ZERO, move |path, _| (path.ends_with("/told") && !is_new.load(Ordering::SeqCst)).then(|| unknown(path)));
        let node = node(&at);
        let three = |of: &str| for n in 0..3 { done(&node, &format!("{of}{n}"), "desk", "{}") };
        three("a");
        node.drain().unwrap();
        three("b");
        node.drain().unwrap();
        assert_eq!((lists(&heard).len(), alone(&heard)), (1, ["a0", "a1", "a2", "b0", "b1", "b2"].map(String::from).to_vec()));
        // It is another one now. The node finds out once the connection was gone.
        new.store(true, Ordering::SeqCst);
        node.is_gone();
        three("c");
        node.drain().unwrap();
        assert_eq!((lists(&heard).len(), alone(&heard).len()), (2, 6));
        assert!(node.waiting().is_empty());
    }

    /// Whoever stands between the two lets no list through, or answers with a page of its own that there is nothing here.
    #[test]
    fn what_something_on_the_way_says_of_a_list_is_not_taken_for_the_origins_word() {
        for status in [403, 404, 413] {
            let (at, heard) = origin(Duration::ZERO, move |path, _| path.ends_with("/told").then(|| (status, "", "<h1>no</h1>".into())));
            let node = node(&at);
            for n in 0..3 {
                done(&node, &format!("a{n}"), "desk", "{}");
            }
            node.drain().unwrap();
            assert_eq!((lists(&heard).len(), alone(&heard).len(), is(&node, "a0")), (1, 3, ("applied".into(), 0)), "HTTP {status}");
            // The whole way is closed: nothing was told, and it all waits.
            let (at, _) = origin(Duration::ZERO, move |_, _| Some((status, "", "<h1>no</h1>".into())));
            let node = self::node(&at);
            done(&node, "a", "desk", "{}");
            done(&node, "b", "desk", "{}");
            assert!(node.drain().is_err());
            assert_eq!((is(&node, "a"), is(&node, "b")), (("pending".into(), 0), ("pending".into(), 0)), "HTTP {status}");
        }
    }

    #[test]
    fn one_that_is_longer_than_a_list_may_be_goes_by_itself_and_in_its_place() {
        let (at, heard) = origin(Duration::ZERO, |_, _| None);
        let (node, long) = (node(&at), json!("x".repeat(MUCH)).to_string());
        for (id, body) in [("a", "1"), ("b", "2"), ("long", &long), ("c", "3"), ("d", "4")] {
            done(&node, id, "desk", body);
        }
        node.drain().unwrap();
        let order: Vec<usize> = heard.lock().unwrap().iter().map(|(_, body)| body["told"].as_array().map_or(1, Vec::len)).collect();
        assert_eq!((order, alone(&heard)), (vec![2, 1, 2], vec!["long".to_string()]));
        assert!(node.waiting().is_empty());
    }

    /// Every answer of this origin takes longer than anybody here waits to hear whether it is there. People are answered here, and it
    /// hears all of what they did.
    #[test]
    fn an_origin_that_is_slow_to_answer_is_told_everything_while_people_are_answered_here() {
        let (at, heard) = origin(THERE + Duration::from_millis(200), |_, _| None);
        let node = node(&at);
        node.is_gone();
        for n in 0..20 {
            done(&node, &format!("a{n}"), "desk", "{}");
        }
        // (In two threads, as in a program: the round goes on beside it.)
        let (over, round) = (Arc::new(AtomicBool::new(false)), node.clone());
        let ends = over.clone();
        let rounds = std::thread::spawn(move || while !ends.load(Ordering::SeqCst) {
            round.tick();
            assert!(!round.online(), "nobody here waits for it");
            std::thread::sleep(Duration::from_millis(50));
        });
        let began = Instant::now();
        while !node.waiting().is_empty() && began.elapsed() < Duration::from_secs(30) {
            node.tells();
            std::thread::sleep(Duration::from_millis(50));
        }
        over.store(true, Ordering::SeqCst);
        rounds.join().unwrap();
        assert!(node.waiting().is_empty() && node.how.slowly() && !node.online());
        assert_eq!((lists(&heard).len(), alone(&heard).len()), (1, 0));
    }

    /// Nor is it taken for that where the origin is slow besides: it is asked whether it is there with as much time as all else.
    #[test]
    fn a_slow_origin_that_no_list_gets_through_to_is_told_one_by_one() {
        let (at, heard) = origin(THERE + Duration::from_millis(200), |path, _| path.ends_with("/told").then(|| (413, "", "<h1>no</h1>".into())));
        let node = node(&at);
        node.is_gone();
        for n in 0..3 {
            done(&node, &format!("a{n}"), &format!("desk {n}"), "{}");
        }
        let began = Instant::now();
        while !node.waiting().is_empty() && began.elapsed() < Duration::from_secs(20) {
            node.tells();
            std::thread::sleep(Duration::from_millis(50));
        }
        assert_eq!((node.waiting().len(), lists(&heard).len(), alone(&heard).len()), (0, 1, 3));
    }

    /// The first two times nothing comes for as long as a node waits. It waits longer then, and makes shorter lists.
    #[test]
    fn a_list_that_takes_too_long_is_waited_for_longer_and_is_shorter_the_next_time() {
        let times = AtomicU64::new(0);
        let (at, heard) = origin(Duration::ZERO, move |path, _| {
            if path.ends_with("/told") && times.fetch_add(1, Ordering::SeqCst) < 2 {
                std::thread::sleep(Duration::from_millis(2_500));
            }
            None
        });
        let node = node(&at);
        for n in 0..64 {
            done(&node, &format!("a{n:02}"), &format!("book{n}"), "{}");
        }
        let began = Instant::now();
        assert!(node.drain().is_err());
        let first = began.elapsed();
        assert!(node.drain().is_err());
        assert!(began.elapsed() - first > first, "it waits longer: {first:?}, {:?}", began.elapsed() - first);
        node.drain().unwrap();
        let long: Vec<usize> = lists(&heard).iter().map(Vec::len).collect();
        assert!(long[0] == 64 && (10..=16).contains(&long[1]) && (2..=4).contains(&long[2]) && long[3] > 2 * long[2], "{long:?}");
        assert!(node.waiting().is_empty());
    }

    #[test]
    fn whoever_asks_something_does_not_wait_behind_a_list() {
        let (at, heard) = origin(Duration::ZERO, |path, _| { if path.ends_with("/told") { std::thread::sleep(Duration::from_millis(800)); } None });
        let node = node(&at);
        done(&node, "a", "desk", "{}");
        done(&node, "b", "desk", "{}");
        let tells = node.clone();
        let telling = std::thread::spawn(move || tells.drain());
        while lists(&heard).is_empty() {
            std::thread::sleep(Duration::from_millis(5));
        }
        let began = Instant::now();
        assert!(node.ask("GET", "/app/main/desk", &[], b"", Duration::from_secs(4).into()).is_ok_and(|answer| answer.status == 200));
        assert!(began.elapsed() < Duration::from_millis(500) && !telling.is_finished());
        telling.join().unwrap().unwrap();
    }
}
