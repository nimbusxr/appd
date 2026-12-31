//! Systems outside that this node asks: the printer in the same building, or a service that needs no key. What may be asked from here, and what may
//! be asked twice, the core says (framework/core/src/outside.rs). Here it is done.
//!
//! A component runs while its node has the database, and nobody waits for a printer with that. So a question ends the run (`Needs`), and is asked once
//! everybody else can go on. Then the request runs anew, on what is here by then, and is told what was said (`Inputs::outside`), which goes to the
//! origin with it.
//!
//! What may do something there is written down before it is asked. Should this node stop in between, it goes on with that change when it is there
//! again (`resumes`), and asks once more only where the system does a thing once that is asked for twice.
//!
//! Where they are and with which key they are asked is in a file on the server that this runs on (`own`), and may change while it runs (`hears`). A question
//! ends by what it began with. Should this node stop in between, it is asked again only where it was asked before: another address may be another system,
//! which knows nothing of the first question.
//!
//! While the origin is there it decides, and has this node ask what it cannot: this node waits at the origin for such questions (`takes_questions`).
use crate::node::{Forms, Node, OURS};
use crate::os::{self, now_ms, Mutex};
use crate::runtime::{MayAsk, Inputs, Needs, Own, Response};
use crate::sign;
use crate::store::Queued;
use crate::waits::Within;
use crate::wire::Wire;
use appd_core::after;
use appd_core::once::Promised;
use appd_core::outside::{self, AskedOutside, Heard, Passed, Untaken, Way};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::OnceLock;
use std::time::Duration;

/// How long a system may take for an answer, as at the origin (framework/host/src/outside.ts), and how long is waited before it is asked again.
const CHANGES: Duration = Duration::from_secs(8);
const LOOKS: Duration = Duration::from_secs(3);
const AGAIN: [Duration; 2] = [Duration::from_millis(200), Duration::from_millis(800)];
/// How a refusal begins where nobody was asked: it can be asked for again.
const OFFLINE: &str = "[503] offline:";
/// How long the origin is waited for that has no question yet, and how much longer until it has said so.
const POLLS_MS: u64 = 10_000;
const POLLED: Duration = Duration::from_secs(5);
/// When it is asked for questions again that did not answer, or has none for this node.
const RESTS_MS: u64 = 1_000;
const NOT_ASKED_MS: u64 = 15_000;
/// How many of its questions are asked at once.
const AT_ONCE: usize = 4;
/// Under which name the print of the file that it goes by is kept.
const GOES_BY: &str = "goes-by";

/// What the helper beside an edge server is told, which makes the connections that take a certificate or an authority of the operator's own
/// (framework/tls, framework/host/src/server.ts).
fn through(url: &str, tls: &outside::Tls) -> String {
    let to = url.split('/').take(3).collect::<Vec<_>>().join("/");
    let told = json!({ "to": to, "certificate": tls.certificate, "own": tls.own.then(Vec::<String>::new) }).to_string();
    // (A header takes nothing but plain characters: whatever else stands in the text around a certificate is written with its number.)
    let mut plain = String::with_capacity(told.len());
    for c in told.chars() { if c.is_ascii() { plain.push(c) } else { c.encode_utf16(&mut [0; 2]).iter().for_each(|n| plain.push_str(&format!("\\u{n:04x}"))) } }
    plain
}

/// What a component asks, once nobody waits for it who has the database.
pub(crate) struct Asks {
    pub(crate) by: String,
    pub(crate) system: String,
    pub(crate) way: Way,
    pub(crate) path: String,
    pub(crate) body: Value,
    /// Where the system is, and its key if it has one.
    pub(crate) to: Value,
    pub(crate) print: String,
    /// None, if nothing depends on whether it is asked twice.
    pub(crate) name: String,
    pub(crate) idempotent: bool,
}
impl Asks {
    fn asked(&self, heard: Heard) -> AskedOutside {
        AskedOutside { by: self.by.clone(), system: self.system.clone(), print: self.print.clone(), changes: !self.way.looks(), name: self.name.clone(), heard }
    }
}

/// How a request is run here. It may begin anew several times (`Node::gets`), each time with what is known by then.
#[derive(Clone, Default)]
pub(crate) struct Runs<'a> {
    /// What it does is kept here, for the origin.
    pub(crate) keep: bool,
    pub(crate) given: Option<Inputs>,
    /// The id of a change, and the key that it was sent with.
    pub(crate) named: Option<(&'a str, Option<&'a str>)>,
    pub(crate) promised: Option<Promised>,
    /// No system outside is asked anything for it.
    pub(crate) quiet: bool,
    /// The origin runs it as well, by itself.
    pub(crate) twice: bool,
}
impl Runs<'_> {
    pub(crate) fn asking(&self) -> Option<MayAsk> {
        (!self.quiet).then(|| MayAsk::of(self.named.map(|(id, _)| id), self.twice))
    }
    /// Something may have been done outside for it.
    pub(crate) fn did_outside(&self) -> bool {
        self.given.as_ref().is_some_and(Inputs::did_outside)
    }
}

/// Something that nobody waits for here, and that asks a system outside: what follows a change of a record, or is run every so often. The node's own
/// round (`Node::tick`) leaves it for whoever has the time (`Node::errands`).
#[derive(Clone, PartialEq, Debug)]
pub(crate) enum Errand {
    /// Of this record.
    After(String),
    Every { scope: String, path: String },
}

/// What this node knows of the systems that it asks.
#[derive(Default)]
pub(crate) struct Outward {
    pub(crate) own: Own,
    /// What is wrong with the file that this is from, or which servers have another.
    problem: Mutex<Option<String>>,
    wire: OnceLock<Result<Wire, String>>,
    errands: Mutex<VecDeque<Errand>>,
    /// The records whose run is one, until it is over.
    after: Mutex<BTreeSet<String>>,
    polling: os::Turn,
    rests: AtomicU64,
}
impl Outward {
    pub(crate) fn puts(&self, errand: Errand) {
        if let Errand::After(name) = &errand {
            self.after.lock().unwrap().insert(name.clone());
        }
        let mut all = self.errands.lock().unwrap();
        if !all.contains(&errand) {
            all.push_back(errand);
        }
    }
    pub(crate) fn problem(&self) -> Option<String> {
        self.problem.lock().unwrap().clone()
    }
    /// The records whose run waits for a system outside.
    pub(crate) fn waits_for(&self) -> Vec<String> {
        self.after.lock().unwrap().iter().cloned().collect()
    }
}

/// The id of what is run at this node after the nth change of a record: the same whenever it is begun again, until it has come to something.
pub(crate) fn run_after(node: &str, record: &str, n: u64) -> String {
    format!("once:{}", &sign::sha256hex(json!(["appd-after", node, after::name(record, n)]).to_string().as_bytes())[..40])
}

impl Node {
    /// What this server goes by from here on of the file with the systems outside, as whoever looks after it says (framework/relay/src/outside.rs). The
    /// node was in another server a moment ago, maybe, which had heard more: so it keeps which file it went by last.
    pub fn hears(&self, set: &outside::Set) {
        let last = self.db.lock().meta(GOES_BY);
        let by = set.by(last.as_deref());
        let (systems, wrong) = match by.map(|file| outside::own(&json!(file.systems))) {
            Some(Ok(systems)) => (systems, None),
            Some(Err(why)) => (self.outward.own.read().unwrap().clone(), Some(format!("the systems outside that it asks by itself: {why}"))),
            None => Default::default(),
        };
        if let Some(file) = by.filter(|file| wrong.is_none() && last.as_deref().unwrap_or_default() != file.print) {
            os::say(&match systems.keys().cloned().collect::<Vec<_>>().join(", ") {
                none if none.is_empty() => "it asks no system outside by itself".into(),
                named => format!("where these systems are, and with which key they are asked, is said anew: {named}"),
            });
            self.db.lock().set_meta(GOES_BY, &file.print);
        }
        *self.outward.own.write().unwrap() = systems;
        let problem = wrong.or(set.problem.clone());
        if std::mem::replace(&mut *self.outward.problem.lock().unwrap(), problem.clone()) != problem {
            // The origin is told (`bundle`), and shows it to whoever looks after this node there.
            self.dirty.store(true, Ordering::SeqCst);
        }
    }

    /// See to what a request needs, while everybody else goes on: what is not ready to run is made ready, or a system outside is asked. An error: this
    /// server is about to leave, and whoever asked is told to ask again.
    pub(crate) fn gets(&self, needs: Needs, runs: &mut Runs) -> Result<(), Box<Response>> {
        let (asks, of) = needs.made_ready();
        let Some(asks) = asks else { return Ok(()) };
        // The time and the ids that it makes may be in what it asks, and what it asks is known again by that. So from here on each run has the same.
        if runs.promised.is_none() {
            runs.promised = Some(match runs.named.filter(|_| of.is_some()) {
                Some((id, _)) => self.promise(id),
                None => Promised { at: now_ms(), seed: format!("{}{}", sign::uuid(), sign::uuid()), numbers: BTreeMap::new() },
            });
            return Ok(());
        }
        let given = runs.given.get_or_insert_default();
        let asked = self.asks_once(&asks, of.as_deref(), given.outside.iter().any(|had| !had.name.is_empty() && had.name == asks.name));
        given.outside.push(asked.ok_or_else(|| Box::new(crate::first::moving()))?);
        Ok(())
    }

    /// Ask this, unless it was asked before. `of`: the change it is for, if that is done here. `known`: what was asked under this name before was told
    /// already. None: this server leaves, and whoever has the node next asks it.
    fn asks_once(&self, asks: &Asks, of: Option<&Queued>, known: bool) -> Option<AskedOutside> {
        let no = |why: &str| Some(asks.asked(Heard::Refusal { message: format!("{OFFLINE} \"{}\" {why}", asks.system) }));
        if asks.name.is_empty() {
            return self.asks_it(asks).map(|heard| asks.asked(heard));
        }
        // (The origin may have passed on the same question, or somebody asks for the same change again.)
        let _alone = self.alone(std::slice::from_ref(&asks.name));
        let (asked, before) = (asks.asked(Heard::Nothing), self.db.lock().asked(&asks.name));
        let place = sign::sha256hex(asks.to["url"].as_str().unwrap_or_default().as_bytes())[..16].to_string();
        // It knows a question that it was asked before, if it is the one that was asked.
        let again = asks.idempotent && self.db.lock().asked_where(&asks.name).is_none_or(|before| before == place);
        match before {
            Some((before, _)) if before.print != asked.print && before.changes => {
                // It asked for something else then, which may have been done. Whoever asks hears that, and in the end a person does.
                return Some(if known { asks.asked(Heard::Refusal { message: format!("[409] \"{}\" was asked something else under this name", asks.system) }) } else { before });
            }
            // (The origin asks once more where that does no harm.)
            Some((before, true)) if before.print == asked.print && !(of.is_none() && again && before.heard == Heard::Nothing) => return Some(before),
            // It was asked, and this node was stopped before it had heard anything.
            Some((before, false)) if before.print == asked.print && before.changes && !again => {
                self.db.lock().heard(&before);
                return Some(before);
            }
            _ => {}
        }
        let begins = of.filter(|q| asked.changes && !self.db.lock().is_begun(&q.id));
        if let Err(e) = self.db.lock().asks(&asked, &place, of, now_ms()) {
            return no(&format!("was asked nothing: that could not be kept here ({e})"));
        }
        // What this follows is followed at the origin as well, unless that is told to wait for this run, with the change itself.
        let nobody_waits = begins.filter(|q| self.follows_what(q).is_some_and(|name| !self.brings_what_follows(&name)));
        if let Some(q) = nobody_waits {
            let db = self.db.lock();
            db.unasked(&asks.name);
            db.over(&q.id, None);
            drop(db);
            return no("is asked by the origin, which knows of that change");
        }
        if asked.changes {
            os::keep();
        }
        let heard = self.asks_it(asks);
        let db = self.db.lock();
        let Some(heard) = heard else {
            db.unasked(&asks.name);
            return None;
        };
        let asked = AskedOutside { heard, ..asked };
        // (Nobody was there. Whoever sends the same change again has it asked then.)
        match &asked.heard {
            Heard::Refusal { message } if message.starts_with(OFFLINE) => db.unasked(&asks.name),
            _ => db.heard(&asked),
        }
        Some(asked)
    }
    /// Whether a change of this record waits here, and the origin will be told with it that what follows it comes too. (From now on: that is noted.)
    fn brings_what_follows(&self, name: &str) -> bool {
        !self.sends_now() && self.waiting().iter().any(|q| self.follows_what(q).as_deref() == Some(name) || q.touched.as_ref().is_some_and(|touched| touched.get(name) == Some(&true)))
    }

    /// Ask it, and again where that does no harm. Nothing heard: it was asked, and did not say. None: this server leaves, and it was not asked.
    fn asks_it(&self, asks: &Asks) -> Option<Heard> {
        let refused = |message: String| Some(Heard::Refusal { message });
        let question = |to: &Value| outside::question(None, &asks.by, 0, asks.way, &asks.system, to, &asks.path, &asks.body);
        let mut question_now = match question(&asks.to) {
            Ok(question) => question,
            Err(message) => return refused(message),
        };
        // (A program or an app on a device is given no certificate, and has no helper that would show one.)
        if cfg!(feature = "system") && question_now.tls.is_some() {
            return refused(format!("{OFFLINE} \"{}\" is asked with a certificate, or shows one from an authority of your own: a server in a building does that, and no other device", asks.system));
        }
        let wire = match self.outward.wire.get_or_init(|| Wire::new(None)) {
            Ok(wire) => wire,
            Err(why) => return refused(format!("{OFFLINE} nothing outside can be asked from here: {why}")),
        };
        // With the next one of its keys or certificates, now that it did not take this one: the same, for nothing was done there. None: there is none left.
        let mut untaken = Untaken::default();
        let mut another = |key: Option<String>, certificate: Option<String>| {
            if key.is_none() && certificate.is_none() { return None; }
            untaken.keys.extend(key);
            untaken.certificates.extend(certificate);
            let next = outside::next(&asks.system, &asks.to, &BTreeMap::new(), &BTreeMap::new(), &untaken)?;
            let question = question(&next.to).ok()?;
            os::say(&format!("[{}] {}", asks.by, next.says));
            Some(question)
        };
        let looks = asks.way.looks();
        let within = if looks { LOOKS.into() } else { Within::for_what_is_done(CHANGES) };
        let (mut asked, mut why, mut first, mut again) = (false, String::new(), None, AGAIN.into_iter());
        loop {
            let q = &question_now;
            let headers: Vec<(String, String)> = q.headers.clone().into_iter()
                .chain(q.content_type.clone().map(|kind| ("content-type".into(), kind)))
                .chain(Some(("idempotency-key".into(), asks.name.clone())).filter(|_| !asks.name.is_empty()))
                .chain(q.tls.as_ref().map(|tls| ("x-appd-tls".into(), through(&q.url, tls)))).collect();
            match wire.request(&q.method, &q.url, &headers, q.body.as_deref().unwrap_or_default().as_bytes(), within) {
                Ok(answer) => {
                    let text = (answer.body.len() <= appd_core::carries::carries("/").most).then(|| String::from_utf8_lossy(&answer.body));
                    let heard = outside::heard(asks.way, answer.status, text.as_deref());
                    if q.untaken_at == Some(answer.status) {
                        // (Where it takes none of them, the component hears what it said of the first.)
                        let said = first.get_or_insert(heard).clone();
                        match another(q.key.clone(), None) {
                            Some(next) => { question_now = next; continue }
                            None => return Some(said),
                        }
                    }
                    match heard {
                        Heard::Nothing => asked = true,
                        heard => return Some(heard),
                    }
                }
                Err(lost) => {
                    if let Some(next) = lost.ours.then(|| q.tls.as_ref()?.certificate.clone()).flatten().and_then(|certificate| another(None, Some(certificate))) {
                        question_now = next;
                        continue;
                    }
                    (asked, why) = (asked || lost.sent, lost.why)
                }
            }
            if asked && !looks && !asks.idempotent {
                break;
            }
            if self.leaves() && !asked {
                return None;
            }
            match again.next() {
                Some(rest) => os::nap(rest),
                None => break,
            }
        }
        if asked { Some(Heard::Nothing) } else { refused(format!("{OFFLINE} \"{}\" could not be reached: {why}", asks.system)) }
    }

    // ------------------------------------------------------------------ what nobody waits for here

    /// What goes on beside the node's own round and is waited for by nobody, as long as it may take. Several of these at once.
    pub fn errands(&self) {
        if self.leaves() || self.shut().is_some() || self.exec.read().unwrap().is_none() || self.resumes() {
            return;
        }
        let next = self.outward.errands.lock().unwrap().pop_front();
        match next {
            Some(Errand::After(name)) => {
                self.follows(&name, true);
                self.outward.after.lock().unwrap().remove(&name);
            }
            Some(Errand::Every { scope, path }) => self.wakes(&scope, &path, true),
            None => self.takes_questions(),
        }
    }

    /// Go on with a change that asked something outside and is not over, though nobody is at it any more: this node was stopped. Says whether there was one.
    fn resumes(&self) -> bool {
        let left = self.db.lock().begun();
        let Some(q) = left.into_iter().find(|q| !self.is_going(&q.id)) else { return false };
        let _alone = self.alone(std::slice::from_ref(&q.id));
        if !self.db.lock().is_begun(&q.id) {
            return true;
        }
        let record = self.follows_what(&q);
        self.outward.after.lock().unwrap().extend(record.clone());
        let (path, query) = q.path.split_once('?').unwrap_or((&q.path, ""));
        let on = self.asked_through(&q);
        let shows = self.showed_for(&q);
        let mut runs = Runs { keep: true, named: Some((&q.id, q.key.as_deref())), promised: Some(self.promise(&q.id)), ..Runs::default() };
        let said = self.in_turn(&mut runs, |runs| self.here_now(&q.method, &q.scope, path, query, &q.headers, Forms::of(&q.headers), &q.body, runs, shows.as_ref(), on.as_ref(), false, &mut None));
        self.failed(record.as_deref(), &said);
        if let Some(name) = &record {
            self.outward.after.lock().unwrap().remove(name);
        }
        os::say(&format!("[{}{}] was begun before this node was started again, and came to {}", q.scope, q.path, said.status));
        if self.leaves() {
            return true;
        }
        // (What does it is not here any more, say.)
        let db = self.db.lock();
        if db.is_begun(&q.id) {
            let done = db.asked_for(&q.id);
            self.came_to_nothing(&db, &q, &said, Inputs { unsettled: outside::unsettled(&done, &[], true), outside: done, ..Inputs::default() });
        }
        true
    }

    /// A change came to nothing here, and asked a system outside something: whoever sends it again hears the same. And where nobody knows whether something was
    /// done there, or it was and stays so, the origin keeps it for a person to look at (`replay::held`).
    pub(crate) fn came_to_nothing(&self, db: &crate::store::Db, q: &Queued, said: &Response, made: Inputs) {
        // (Nothing was done there: it is asked for again as if it had not been.)
        if !made.did_outside() {
            return db.forgets(&q.id);
        }
        let body = String::from_utf8_lossy(&said.body);
        if made.unsettled.is_some() && !self.config.on_its_own() {
            let claim = Queued { mode: "queue".into(), inputs: serde_json::to_string(&made).unwrap_or_default(), touched: None, ..q.clone() };
            match db.enqueue(&claim) {
                Ok(()) => {
                    db.say(&q.id, said.status, &body);
                    return db.over(&q.id, None);
                }
                Err(e) => os::say(&format!("[{}{}] nobody will hear that a person has to look at it: {e}", q.scope, q.path)),
            }
        }
        db.over(&q.id, Some((said.status, &body)));
    }

    // ------------------------------------------------------------------ what the origin asks through this node

    /// Wait at the origin for something that this node is to ask (`outside::whom`), ask it, and say what was heard.
    fn takes_questions(&self) {
        loop {
            let enrolled = self.config.enrolled() && self.exec.read().unwrap().as_ref().is_some_and(|exec| !exec.holder.asks.is_empty());
            if !enrolled || self.leaves() || !self.online() || now_ms() < self.outward.rests.load(Ordering::SeqCst) {
                return;
            }
            let questions = {
                let Some(_polls) = self.outward.polling.take_within(Duration::ZERO) else { return };
                self.polls()
            };
            // (Nothing for a while: there may be something else to do. If not, it waits again in a moment. And what comes after somebody cut
            // this node off would not have come.)
            if questions.is_empty() || self.forced_down.load(Ordering::SeqCst) {
                return;
            }
            let (many, left) = (questions.len().min(AT_ONCE), Mutex::new(questions));
            os::together(many, &|| loop {
                let Some(next) = left.lock().unwrap().pop() else { return };
                // What was sent into a line that is gone came to nobody, as far as the origin knows, and whoever waited has been told so.
                if !next.way.looks() && !self.may_do(&next.name) {
                    continue;
                }
                // It is given a question again that takes long. Whoever asks it already says what they hear.
                if self.is_going(&next.name) {
                    continue;
                }
                // (If nobody says, the origin asks for it again.)
                let Some(heard) = self.asked_by_the_origin(&next) else { return };
                let _ = self.asks(&format!("/{}/_edge/answered", self.config.app), &json!({ "name": next.name, "heard": heard }).to_string(), CHANGES);
            });
        }
    }
    /// (It says nothing of the origin that this takes long: that is what it is for.)
    fn polls(&self) -> Vec<Passed> {
        let (path, body) = (format!("/{}/_edge/asked", self.config.app), json!({ "wait": POLLS_MS }).to_string());
        let answer = self.wire.request("POST", &format!("{}{path}", self.config.origin), &self.as_node(&path, &body), body.as_bytes(), Within::from(Duration::from_millis(POLLS_MS) + POLLED));
        let said = answer.ok().filter(|answer| answer.header(OURS.0).is_some());
        let questions = said.as_ref().filter(|answer| answer.status == 200).and_then(|answer| serde_json::from_value(answer.json()["questions"].clone()).ok());
        questions.unwrap_or_else(|| {
            // (An origin that is older does not know what it is asked.)
            let rests = if said.is_some_and(|answer| answer.status < 500) { NOT_ASKED_MS } else { RESTS_MS };
            self.outward.rests.store(now_ms() + rests, Ordering::SeqCst);
            Vec::new()
        })
    }
    /// Tell the origin that this node has a question that changes something. Does anybody wait for it still?
    fn may_do(&self, name: &str) -> bool {
        self.asks(&format!("/{}/_edge/takes", self.config.app), &json!({ "name": name }).to_string(), CHANGES).is_ok_and(|answer| answer.status == 200)
    }
    fn asked_by_the_origin(&self, it: &Passed) -> Option<Heard> {
        let at = self.exec.read().unwrap().as_ref().ok_or("runs nothing yet".to_string()).and_then(|exec| exec.asked_at(&it.scope, &it.system));
        let to = match at {
            Ok(to) => to,
            Err(why) => return Some(Heard::Refusal { message: format!("{OFFLINE} {} {why}", self.name) }),
        };
        let asks = Asks { by: it.by.clone(), system: it.system.clone(), way: it.way, path: it.path.clone(), body: it.body.clone(), to, print: outside::print(&it.system, it.way, &it.path, &it.body), name: if it.way.looks() { String::new() } else { it.name.clone() }, idempotent: it.idempotent };
        let asked = self.asks_once(&asks, None, false)?;
        // (Something else was asked under this name.)
        Some(if asked.print == asks.print { asked.heard } else { Heard::Refusal { message: format!("[409] \"{}\" was asked something else under this name", it.system) } })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::node::{question, Config, Incoming};
    use crate::runtime::Exec;
    use appd_core::nodes::{Enrolled, Holder};
    use std::io::Write;
    use std::sync::Arc;

    /// What a system is asked: its path, the name the question has, and its body.
    type Asked = (String, String, Value);
    /// A printer, which answers each question with the next of these: a status and a body, or nothing (0): it hangs up.
    struct Printer {
        at: String,
        says: Arc<Mutex<VecDeque<(u16, Value)>>>,
        heard: Arc<Mutex<Vec<Asked>>>,
        /// With which key it was asked each time.
        keys: Arc<Mutex<Vec<String>>>,
    }
    impl Printer {
        fn new() -> Printer {
            let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
            let it = Printer { at: format!("http://{}", listener.local_addr().unwrap()), says: Default::default(), heard: Default::default(), keys: Default::default() };
            let (says, heard, keys) = (it.says.clone(), it.heard.clone(), it.keys.clone());
            std::thread::spawn(move || {
                for mut to in listener.incoming().flatten() {
                    let (head, body) = question(&to);
                    let name = head.to_ascii_lowercase().lines().find_map(|line| line.strip_prefix("idempotency-key:").map(|name| name.trim().to_string())).unwrap_or_default();
                    keys.lock().unwrap().extend(head.lines().find_map(|line| line.strip_prefix("authorization: Bearer ").map(String::from)));
                    heard.lock().unwrap().push((head.split(' ').nth(1).unwrap_or_default().into(), name, serde_json::from_slice(&body).unwrap_or(Value::Null)));
                    let (status, body) = says.lock().unwrap().pop_front().unwrap_or((201, json!({ "printed": true })));
                    if status > 0 {
                        let body = body.to_string();
                        let _ = write!(to, "HTTP/1.1 {status} So\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}", body.len());
                    }
                }
            });
            it
        }
        fn says(&self, all: &[(u16, Value)]) {
            *self.says.lock().unwrap() = all.iter().cloned().collect();
        }
        fn heard(&self) -> Vec<Asked> {
            std::mem::take(&mut *self.heard.lock().unwrap())
        }
    }

    /// Whatever it is asked, it asks this first, and says what it hears; or, if it `refuses`, that it does not want to after all.
    fn asking(asks: &Value, refuses: bool) -> Vec<u8> {
        let (asks, no) = (asks.to_string(), json!({ "error": { "message": "the book is lent", "status": 409 } }).to_string());
        let text = |it: &str| it.replace('\\', "\\5c").replace('"', "\\22");
        let says = if refuses { format!("(call $output (i32.const 2048) (i32.const {}))", no.len()) } else { "(call $result (i32.const 4096)) (call $output (i32.const 4096) (local.get $long))".into() };
        wat::parse_str(format!(
            r#"(module (import "appd" "call" (func $call (param i32 i32) (result i32))) (import "appd" "result_read" (func $result (param i32))) (import "appd" "output" (func $output (param i32 i32))) (memory (export "memory") 1) (data (i32.const 0) "{}") (data (i32.const 2048) "{}")
                (func (export "appd_handle") (local $long i32) (local.set $long (call $call (i32.const 0) (i32.const {}))) {says}))"#,
            text(&asks), text(&no), asks.len(),
        )).unwrap()
    }

    /// A node with a component "slips" that asks this, told so of the systems outside, and with this in its own file. It is cut off.
    fn node(data: Option<&str>, asks: &Value, refuses: bool, told: Value, own: Value) -> Arc<Node> {
        remembering(data, asks, refuses, told, own, false)
    }
    fn remembering(data: Option<&str>, asks: &Value, refuses: bool, told: Value, own: Value, remembers: bool) -> Arc<Node> {
        let node = Node::open("desk", Config { origin: "http://127.0.0.1:9".into(), app: "app".into(), scopes: Some(vec!["main".into()]), says: None, operator: None, pages: false, peers: Vec::new(), first: Vec::new(), authority: None, plain: true, key: Some(sign::b64(&[7; 32])), alone: false, carried: None, caches: None, remembers: false }, data).unwrap();
        let (manifest, code) = (json!({ "name": "slips", "version": "1.0.0" }).to_string(), asking(asks, refuses));
        let digest = sign::digest(&manifest, &code);
        node.db.lock().put_artifact(&digest, &manifest, &code);
        let holder = Holder { scopes: Some(vec!["main".into()]), asks: told.as_object().unwrap().iter().filter(|(_, to)| to["asks"] == true).map(|(name, _)| name.clone()).collect(), ..Holder::default() };
        let episode = json!({ "key": "slips", "entry": "main/slips", "scope": "main", "name": "slips", "family": "main/slips", "arm": "main/slips", "seq": 1, "state": "active", "artifact": { "name": "slips", "version": "1.0.0", "digest": digest }, "config": { "outside": told }, "view": {}, "provides": {}, "entities": { "slip": { "schema": 1, "reads": [], "after": { "run": "Serves" } } }, "embed": true });
        let routes: Vec<_> = ["GET", "POST"].map(|method| json!({ "method": method, "path": "/slips", "episode": "slips", "entrypoint": "Serves", "phase": "service", "open": true })).into();
        let snapshot = serde_json::from_value(json!({ "episodes": { "slips": episode }, "routes": { "main": routes }, "tables": {}, "splits": {} })).unwrap();
        let exec = Exec::new("app", holder, &node.key.public(), 1, snapshot, node.db.clone(), None, remembers, node.outward.own.clone()).unwrap();
        node.hears(&set("first", own));
        *node.exec.write().unwrap() = Some(Arc::new(exec));
        // (The origin's word that it is enrolled.)
        let (signs, is) = (sign::Key::from_seed([2; 32]), Enrolled { name: node.name.clone(), key: node.key.public(), scopes: vec!["main".into()], alone: None, asks: vec![], left: Default::default() });
        let word = appd_core::present::enrolment("app", &is, now_ms(), 60_000);
        let db = node.db.lock();
        db.set_meta("origin-key", &signs.public());
        db.set_meta("enrolment", &json!({ "payload": word.payload, "key": signs.public(), "signature": signs.sign(&word.message) }).to_string());
        drop(db);
        node.force(false, false);
        node
    }
    /// The file on that server has this in it.
    fn set(print: &str, own: Value) -> outside::Set {
        outside::Set { now: Some(outside::OwnFile { print: print.into(), systems: serde_json::from_value(own).unwrap_or_default() }), ..Default::default() }
    }
    fn press(node: &Node, method: &str, key: &str) -> (u16, Value) {
        let said = node.handle(&Incoming { method: method.into(), path: "/app/main/slips".into(), query: String::new(), headers: vec![("idempotency-key".into(), key.into())], body: b"{}".to_vec() });
        (said.status, serde_json::from_slice(&said.body).unwrap_or(Value::Null))
    }
    /// What waits for the origin: how, and what was asked outside for it.
    fn waits(node: &Node) -> Vec<(String, Inputs)> {
        node.waiting().into_iter().map(|q| (q.mode, serde_json::from_str(&q.inputs).unwrap())).collect()
    }

    fn prints() -> Value {
        json!({ "op": "outside", "system": "printer", "path": "/slips", "body": { "book": "Emma" } })
    }

    /// A server in a building has its printer's address, and prints while it is cut off. The origin hears what the printer said. A press
    /// that is sent again prints nothing more, and another one does.
    #[test]
    fn what_is_done_outside_from_here_is_done_once_and_the_origin_hears_what_was_said() {
        let printer = Printer::new();
        let node = node(None, &prints(), false, json!({ "printer": { "asks": true } }), json!({ "printer": { "url": printer.at } }));
        let first = press(&node, "POST", "emma");
        assert!(first.0 < 300, "{first:?}");
        let heard = printer.heard();
        assert!(heard.len() == 1 && heard[0].0 == "/slips" && heard[0].1.len() == 48 && heard[0].2 == json!({ "book": "Emma" }), "{heard:?}");
        assert_eq!(press(&node, "POST", "emma"), first);
        assert_eq!(printer.heard(), []);
        let waiting = waits(&node);
        assert_eq!((waiting.len(), waiting[0].0.as_str(), waiting[0].1.outside.len()), (1, "run", 1));
        assert_eq!((waiting[0].1.outside[0].name.clone(), waiting[0].1.outside[0].changes), (heard[0].1.clone(), true));
        assert!(matches!(&waiting[0].1.outside[0].heard, Heard::Answer { value } if value["body"] == json!({ "printed": true })));
        assert!(press(&node, "POST", "persuasion").0 < 300);
        let again = printer.heard();
        assert!(again.len() == 1 && again[0].1 != heard[0].1);
        assert!(node.db.lock().begun().is_empty());
    }

    /// What follows a change of a record prints as well, once, and in the node's own round nothing waits for the printer. What the origin
    /// knows of already it has followed there.
    #[test]
    fn what_follows_a_change_is_done_outside_from_here_once() {
        for waits in [true, false] {
            let (printer, slip) = (Printer::new(), "app/main/slip/emma");
            let node = node(None, &prints(), false, json!({ "printer": { "asks": true } }), json!({ "printer": { "url": printer.at } }));
            let lent = Queued { seq: 0, id: "once:lent".into(), key: None, made_at: now_ms(), subject: None, scope: "main".into(), method: "POST".into(), path: "/loans".into(), headers: json!({}), body: "{}".into(), mode: "run".into(), state: "pending".into(), status: Some(200), answer: None, attempts: 0, inputs: String::new(), presented: String::new(), touched: Some([(slip.to_string(), true)].into()), via: None, counted: Default::default() };
            node.db.lock().owe(slip, Some(&appd_core::after::changed(None, false, None, &[], slip, now_ms()).unwrap()));
            if waits {
                node.db.lock().enqueue(&lent).unwrap();
            }
            let owed = || node.db.lock().owed(slip).map(|owed| owed.failed);
            node.follow();
            assert_eq!((printer.heard().len(), owed()), (0, Some(0)));
            node.errands();
            assert_eq!((printer.heard().len(), owed()), if waits { (1, None) } else { (0, Some(1)) });
            node.follow();
            node.errands();
            assert_eq!(printer.heard(), []);
        }
    }

    /// It was asked, and the line broke. It may have printed: it is not asked again, nor by whoever presses once more, and a person looks at it.
    #[test]
    fn a_system_that_did_not_say_is_not_asked_again_and_a_person_has_to_look() {
        let printer = Printer::new();
        let node = node(None, &prints(), false, json!({ "printer": { "asks": true } }), json!({ "printer": { "url": printer.at } }));
        printer.says(&[(0, Value::Null)]);
        let said = press(&node, "POST", "emma");
        assert!(said.0 == 504 && said.1.to_string().contains("nobody knows whether it was done"), "{said:?}");
        assert_eq!(printer.heard().len(), 1);
        assert_eq!((press(&node, "POST", "emma"), printer.heard().len()), (said, 0));
        let waiting = waits(&node);
        assert_eq!((waiting.len(), waiting[0].0.as_str()), (1, "queue"));
        assert!(waiting[0].1.unsettled.as_ref().is_some_and(|why| why.contains("nobody knows whether it did it")), "{:?}", waiting[0].1.unsettled);
    }

    /// Only a server in a building shows a certificate (inside workerd, with the helper beside it). Here nobody is asked, and it is said why.
    #[test]
    fn a_certificate_is_shown_by_no_device() {
        let pem = "-----BEGIN CERTIFICATE-----\nmade-up\n-----END CERTIFICATE-----\n-----BEGIN PRIVATE KEY-----\nmade-up\n-----END PRIVATE KEY-----\n";
        let node = node(None, &prints(), false, json!({ "printer": { "asks": true } }), json!({ "printer": { "url": "https://127.0.0.1:9", "certificate": pem } }));
        let said = press(&node, "POST", "emma");
        assert!(said.0 == 503 && said.1.to_string().contains("no other device") && !said.1.to_string().contains("made-up"), "{said:?}");
        let told = through("https://bank.example:8443/payments?of=1", &outside::Tls { certificate: Some(format!("of Müller 📚\n{pem}")), own: true });
        assert!(told.is_ascii() && !told.contains('\n'));
        assert_eq!(serde_json::from_str::<Value>(&told).unwrap(), json!({ "to": "https://bank.example:8443", "certificate": format!("of Müller 📚\n{pem}"), "own": [] }));
    }

    /// The composition says that the system does a thing once that is asked for twice under the same name: it is asked until it says something.
    #[test]
    fn a_system_that_knows_what_it_was_asked_is_asked_again_under_the_same_name() {
        let printer = Printer::new();
        let node = node(None, &prints(), false, json!({ "printer": { "asks": true, "idempotent": true } }), json!({ "printer": { "url": printer.at } }));
        printer.says(&[(0, Value::Null), (503, json!({}))]);
        assert!(press(&node, "POST", "emma").0 < 300);
        let heard = printer.heard();
        assert!(heard.len() == 3 && heard.iter().all(|one| one.1 == heard[0].1), "{heard:?}");
    }

    /// It does not take the key: it is asked the same with the next one of the list, and once with each. Only where it takes none does the component hear of it, and what
    /// it says of anything else has nothing to do with a key.
    #[test]
    fn a_key_that_a_system_does_not_take_is_followed_by_the_next_one() {
        let no = |why: &str| (401, json!({ "error": why }));
        let keyed = |says: &[(u16, Value)], keys: Value| {
            let printer = Printer::new();
            let node = node(None, &prints(), false, json!({ "printer": { "asks": true } }), json!({ "printer": { "url": printer.at, "key": keys } }));
            printer.says(says);
            let (status, body) = press(&node, "POST", "emma");
            let (heard, keys) = (printer.heard(), std::mem::take(&mut *printer.keys.lock().unwrap()));
            assert!(heard.iter().all(|one| *one == heard[0]), "the same, under the same name: {heard:?}");
            (status, body.to_string(), keys.join(" "))
        };
        let done = |(status, _, keys): (u16, String, String)| (status < 300, keys);
        assert_eq!(done(keyed(&[], json!(["new", "old"]))), (true, "new".into()));
        assert_eq!(done(keyed(&[no("not this one")], json!(["new", "old"]))), (true, "new old".into()));
        assert_eq!(done(keyed(&[no("not this one"), no("nor this one")], json!(["new", "old", "older"]))), (true, "new old older".into()));
        for (says, keys, asked) in [(&[no("the first"), no("the second")][..], json!(["new", "old"]), "new old"), (&[no("the first")], json!("new"), "new"), (&[no("the first")], json!(["new", "new"]), "new")] {
            let (status, body, keys) = keyed(says, keys);
            assert!(status == 401 && body.contains("the first") && keys == asked, "{status} {body} {keys}");
        }
        // (What it says of a question it was asked says nothing of a key, and one that did not answer may have done it.)
        for status in [400, 403, 404, 409, 429, 500, 0] {
            assert_eq!(done(keyed(&[(status, json!({ "error": "no" }))], json!(["new", "old"]))), (false, "new".into()), "{status}");
        }
    }

    /// Nobody is there: that is no answer, and nothing was done. The same press prints once somebody has switched it on.
    #[test]
    fn a_system_that_cannot_be_reached_is_asked_when_the_same_is_sent_again() {
        let printer = Printer::new();
        let at = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().to_string();
        let node = node(None, &prints(), false, json!({ "printer": { "asks": true } }), json!({ "printer": { "url": format!("http://{at}") } }));
        let said = press(&node, "POST", "emma");
        assert!(said.0 == 503 && said.1.to_string().contains("could not be reached"), "{said:?}");
        assert!(waits(&node).is_empty() && node.db.lock().begun().is_empty());
        let on = std::net::TcpListener::bind(&at).unwrap();
        std::thread::spawn(move || {
            let (mut to, _) = on.accept().unwrap();
            question(&to);
            let _ = write!(to, "HTTP/1.1 201 So\r\ncontent-length: 2\r\nconnection: close\r\n\r\n{{}}");
        });
        assert!(press(&node, "POST", "emma").0 < 300);
        assert_eq!(printer.heard(), []);
    }

    /// Who may not ask does not, and says who would. Who may only look something up has no key, and does.
    #[test]
    fn a_device_asks_only_what_it_was_told_the_address_of_and_changes_nothing_there() {
        let printer = Printer::new();
        for (told, own) in [(json!({ "printer": {} }), json!({ "printer": { "url": printer.at } })), (json!({ "printer": { "url": printer.at } }), Value::Null), (json!({ "printer": { "url": printer.at, "asks": true, "origin": true } }), Value::Null)] {
            let said = press(&node(None, &prints(), false, told.clone(), own), "POST", "emma");
            assert!(said.0 == 503 && said.1.to_string().contains("only the origin"), "{told}: {said:?}");
        }
        assert_eq!(printer.heard(), []);
        let looks = json!({ "op": "outside", "system": "weather", "path": "/today", "method": "GET", "looks": true });
        // (A phone remembers what its components said, and asks again all the same.)
        for remembers in [false, true] {
            let node = remembering(None, &looks, false, json!({ "weather": { "url": printer.at } }), Value::Null, remembers);
            printer.says(&[3, 3, 4].map(|rain| (200, json!({ "rain": rain }))));
            for rain in [3, 3, 4] {
                let said = press(&node, "GET", "");
                assert!(said.0 == 200 && said.1.to_string().contains(&format!("\"rain\":{rain}")), "{said:?}");
            }
            assert_eq!(printer.heard().iter().map(|one| (one.0.as_str(), one.1.as_str())).collect::<Vec<_>>(), [("/today", ""); 3]);
        }
    }

    /// It printed, and then came to a no. Whoever sends it again hears that no, and nothing is printed for it.
    #[test]
    fn what_came_to_nothing_after_something_was_done_outside_comes_to_the_same_again() {
        let printer = Printer::new();
        let node = node(None, &prints(), true, json!({ "printer": { "asks": true } }), json!({ "printer": { "url": printer.at } }));
        let said = press(&node, "POST", "emma");
        assert_eq!((said.0, printer.heard().len()), (409, 1), "{said:?}");
        assert_eq!((press(&node, "POST", "emma"), printer.heard().len()), (said, 0));
        assert!(waits(&node).is_empty() && node.db.lock().begun().is_empty());
    }

    /// The server is killed while the printer has the question. Started again it goes on with that change by itself: it says that nobody knows, and asks again
    /// only a system that does the same thing once. Not where that system has another address by now: that may be another one, which knows of nothing.
    #[test]
    fn what_was_being_asked_when_a_server_was_stopped_is_gone_on_with() {
        for (idempotent, place) in [(false, Some("")), (true, Some("")), (true, None), (true, Some("/elsewhere"))] {
            let (printer, folder) = (Printer::new(), std::env::temp_dir().join(format!("appd-outside-{}", sign::uuid())));
            std::fs::create_dir_all(&folder).unwrap();
            let open = || node(folder.to_str(), &prints(), false, json!({ "printer": { "asks": true, "idempotent": idempotent } }), json!({ "printer": { "url": printer.at } }));
            // As it stands there when the question has just gone out.
            let (node, id) = (open(), format!("once:{}", "ab".repeat(20)));
            let of = Queued { seq: 0, id: id.clone(), key: Some("emma".into()), made_at: now_ms(), subject: None, scope: "main".into(), method: "POST".into(), path: "/slips".into(), headers: json!({}), body: "{}".into(), mode: "run".into(), state: "pending".into(), status: None, answer: None, attempts: 0, inputs: String::new(), presented: String::new(), touched: None, via: None, counted: Default::default() };
            let asks = prints();
            let name = outside::name(&crate::runtime::run_of(&id), "main/slips", 0);
            let asked = AskedOutside { by: "main/slips".into(), system: "printer".into(), print: outside::print("printer", Way::Changes, "/slips", &asks["body"]), changes: true, name: name.clone(), heard: Heard::Nothing };
            let place = place.map(|more| sign::sha256hex(format!("{}{more}", printer.at).as_bytes())[..16].to_string());
            node.db.lock().asks(&asked, place.as_deref().unwrap_or_default(), Some(&of), now_ms()).unwrap();
            if place.is_none() {
                // As an earlier appd kept it.
                node.db.lock().0.execute("UPDATE asked SET place = NULL", []).unwrap();
            }
            let again = idempotent && place.is_none_or(|place| place == sign::sha256hex(printer.at.as_bytes())[..16]);
            drop(node);

            let node = open();
            node.errands();
            let (heard, waiting) = (printer.heard(), waits(&node));
            assert!(node.db.lock().begun().is_empty());
            if again {
                assert_eq!((heard.len(), heard[0].1.clone(), waiting.len(), waiting[0].0.as_str()), (1, name, 1, "run"));
            } else {
                assert_eq!((heard.len(), waiting.len(), waiting[0].0.as_str(), waiting[0].1.unsettled.is_some()), (0, 1, "queue", true));
            }
            // That was all.
            node.errands();
            assert_eq!((printer.heard().len(), waits(&node).len()), (0, 1));
            drop(node);
            std::fs::remove_dir_all(&folder).unwrap();
        }
    }

    /// The operator writes another address into the file while somebody prints: what was being asked ends where it began, and the next slip comes out there.
    #[test]
    fn where_a_system_is_may_change_while_it_is_asked() {
        let (printer, other) = (Printer::new(), Printer::new());
        let node = node(None, &prints(), false, json!({ "printer": { "asks": true, "idempotent": true } }), json!({ "printer": { "url": printer.at } }));
        // It hangs up the first time, and is asked again a moment later.
        printer.says(&[(0, Value::Null)]);
        std::thread::scope(|both| {
            let emma = both.spawn(|| press(&node, "POST", "emma"));
            while printer.heard.lock().unwrap().is_empty() {
                std::thread::sleep(Duration::from_millis(1));
            }
            node.hears(&set("second", json!({ "printer": { "url": other.at } })));
            assert!(emma.join().unwrap().0 < 300);
        });
        assert_eq!((printer.heard().len(), other.heard().len()), (2, 0));
        assert!(press(&node, "POST", "persuasion").0 < 300);
        assert_eq!((printer.heard().len(), other.heard().len()), (0, 1));
        // The origin has it ask there as well. And without a file it asks nothing any more.
        let passed = Passed { name: "4f".repeat(24), scope: "main".into(), by: "main/lending".into(), system: "printer".into(), way: Way::Changes, path: "/slips".into(), body: json!({}), idempotent: false };
        assert!(matches!(node.asked_by_the_origin(&passed), Some(Heard::Answer { .. })));
        assert_eq!((printer.heard().len(), other.heard().len()), (0, 1));
        node.hears(&set("", json!({})));
        assert_eq!((press(&node, "POST", "sanditon").0, node.status()["asks"].clone()), (503, json!({ "printer": false })));
        assert_eq!((printer.heard().len(), other.heard().len()), (0, 0));
    }

    /// The node was in another server, which had heard already that all have the new file. This one has it as well, and hears so a moment later.
    #[test]
    fn a_node_never_goes_by_a_file_from_before_the_one_that_it_went_by() {
        let (old, new) = (Printer::new(), Printer::new());
        let folder = std::env::temp_dir().join(format!("appd-outside-{}", sign::uuid()));
        std::fs::create_dir_all(&folder).unwrap();
        let file = |print: &str, at: &Printer| set(print, json!({ "printer": { "url": at.at } })).now;
        let of = |now, next: Option<outside::OwnFile>, problem: Option<&str>| outside::Set { now, next: next.into_iter().collect(), problem: problem.map(String::from) };
        let open = || node(folder.to_str(), &prints(), false, json!({ "printer": { "asks": true } }), json!({}));
        let node = open();
        // Until all have it, it goes by the one before, and whoever looks at it sees for whom that waits.
        node.hears(&of(file("old", &old), file("new", &new), Some("not on 10.0.0.2:7000 yet")));
        assert!(press(&node, "POST", "emma").0 < 300 && node.status()["problem"] == "not on 10.0.0.2:7000 yet", "{}", node.status());
        node.hears(&of(file("new", &new), None, None));
        assert!(press(&node, "POST", "persuasion").0 < 300 && node.status()["problem"].is_null());
        assert_eq!((old.heard().len(), new.heard().len()), (1, 1));
        drop(node);

        // (Opened by a test, a node has heard of an empty file first.)
        let node = open();
        node.db.lock().set_meta(GOES_BY, "new");
        for now in [file("old", &old), None] {
            node.hears(&of(now, file("new", &new), None));
            assert!(press(&node, "POST", &sign::uuid()).0 < 300);
            assert_eq!((old.heard().len(), new.heard().len()), (0, 1));
        }
        // It does not have the one by which the others go: it asks nobody.
        node.hears(&of(None, file("third", &old), Some("another outside.json")));
        assert_eq!((press(&node, "POST", "sanditon").0, old.heard().len()), (503, 0));
        // What is no file of this kind changes nothing, and is said without what is in it.
        node.hears(&of(file("new", &new), None, None));
        node.hears(&set("odd", json!({ "printer": { "url": "http://10.0.0.8", "key": "made-up-1" } })));
        let problem = node.status()["problem"].as_str().unwrap().to_string();
        assert!(problem.contains("its address is not https") && !problem.contains("made-up"), "{problem}");
        assert!(press(&node, "POST", "lady-susan").0 < 300 && new.heard().len() == 1);
        drop(node);
        std::fs::remove_dir_all(&folder).unwrap();
    }

    /// The origin has this node ask something. If the answer does not get there, it asks for the same again, and hears the same.
    #[test]
    fn what_the_origin_asks_through_a_node_is_done_once_as_well() {
        let printer = Printer::new();
        let node = node(None, &prints(), false, json!({ "printer": { "asks": true }, "mail": {} }), json!({ "printer": { "url": printer.at }, "mail": { "url": printer.at } }));
        let passed = |system: &str, book: &str| Passed { name: "4f".repeat(24), scope: "main".into(), by: "main/lending".into(), system: system.into(), way: Way::Changes, path: "/slips".into(), body: json!({ "book": book }), idempotent: false };
        let first = node.asked_by_the_origin(&passed("printer", "Emma")).unwrap();
        assert!(matches!(&first, Heard::Answer { .. }));
        assert_eq!(node.asked_by_the_origin(&passed("printer", "Emma")).unwrap(), first);
        assert_eq!(printer.heard().iter().map(|one| one.1.clone()).collect::<Vec<_>>(), ["4f".repeat(24)]);
        let refused = |heard: Option<Heard>, with: &str| matches!(heard, Some(Heard::Refusal { message }) if message.starts_with(with));
        assert!(refused(node.asked_by_the_origin(&passed("printer", "Persuasion")), "[409] "), "something else under the same name");
        assert!(refused(node.asked_by_the_origin(&passed("mail", "Emma")), OFFLINE), "it is not enrolled for that");
        assert_eq!(printer.heard(), []);
    }
}
