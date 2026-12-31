//! Running components on a node, for the components the composition embedded here.
//!
//! What is decided about a request is decided by the core (framework/core/, the same code the origin
//! runs): which route serves it, what a component may ask of the world, what the answer looks
//! like. This file is what the core cannot be: running them, and the node's stored state.
//!
//! A component is a WebAssembly module that imports the five `appd` functions and nothing else.
//! What runs it is wasmtime, or the engine of the program this is a module in (`machine`). Each call gets
//! an instance of its own, a limit on how much it may compute and a limit on its memory, and no way out
//! except `appd.call`, which arrives at [`Exec::dispatch`].
//!
//! Nothing is activated here. Activation is structural only, so the published snapshot already
//! holds what it produced: every registration, route and view. A component that is not embedded
//! on this node is simply not here: a call to it fails with "offline", and its caller decides
//! what that means (a shell leaves the panel out).
use crate::machine;
use crate::outside::Asks;
use crate::os::{self, Mutex};
use crate::remembered::{self, Ran, Remembered, Text};
use crate::sign;
use crate::store::{Counts, Queued, Shared};
use appd_core::after;
use appd_core::conditions::{self, Ask};
use appd_core::browsers;
use appd_core::circles::ROUND;
use appd_core::context::{self, text, Step};
use appd_core::counts::Arms;
use appd_core::data::{self, Answer, Asked, Asking, Published, Routed};
use appd_core::nodes::Holder;
use appd_core::once::{promised_id, Promised};
use appd_core::outside::{self, AskedBefore, AskedOutside, Promise, Way};
pub use appd_core::data::Who;
use appd_core::present::{Presenter, Shown};
use appd_core::refusals;
use appd_core::registry;
use appd_core::replay::Touched;
use appd_engine::calculus::{installed_under, named};
use appd_engine::{Copying, EpisodeView, Share, Snapshot};
use serde_json::value::RawValue;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};

/// How deep components may call each other.
const DEPTH: u32 = 24;
/// How many things systems outside are asked from here for one request.
const QUESTIONS: usize = 50;
/// How long an answer may be that is handed on with the request though it only told something.
const LOOKED: usize = 4 * 1024;

pub use crate::os::now_ms;

#[derive(Clone)]
struct Frame {
    who: Who,
    /// The episode the running component is.
    episode: String,
    /// The entity whose state the component may touch, while it handles an entity request.
    entity: Option<String>,
    /// Somebody only looks: what is said may be said again. Since when they do (remembered.rs).
    looks: Option<u64>,
    /// What it asks that is not ready to run is noted here, and not waited for: whoever has it run has the database (`Exec::serve`). The same
    /// for what it asks a system outside.
    needs: Option<Arc<Mutex<Lacks>>>,
    depth: u32,
}

/// Whose call it is that a component is run for.
pub struct Call {
    exec: Arc<Exec>,
    frame: Frame,
    /// Why it is over before the component is done, once it is.
    over: Arc<Mutex<Option<String>>>,
    /// What it asks and is told, where that is to be known.
    course: Option<Arc<Mutex<Course>>>,
}

/// What a component that runs for somebody who only looks is told, one thing after the other.
#[derive(Default)]
struct Course {
    /// What it asked the last time, and is told now: it is given that for as long as it asks the same.
    handed: VecDeque<(Text, Text)>,
    steps: Vec<(Text, Text)>,
    never: bool,
}

/// What a component asks that is answered from what is known here, and asked again before what it said is said again. Whatever else it asks for
/// (a new id, the time to the millisecond, something that changes anything) makes it one that always runs.
fn asked_again(request: &Value) -> bool {
    match request["op"].as_str().unwrap_or("") {
        "now" => request["to"].as_u64().is_some_and(|to| to > 0),
        op => ["info", "subject", "presented", "log", "call", "own", "entries", "invokeEntry", "entity", "tool", "state.get", "state.list"].contains(&op),
    }
}

/// What a component is told: a value, or what another component answered, as that one wrote it.
enum Told {
    Value(Value),
    Text(Text),
}

impl Call {
    /// The component asks the host for something. What it is refused of an entity's state ends it,
    /// whatever it makes of that: it would go on as if it had been stored, or as if there were
    /// nothing, and tell somebody so. It is answered nothing more, and whoever called it is told why.
    /// The same where a request came back to a record it is in, which ends whoever called it as well, and
    /// so on up to the first: the request comes to nothing, and nothing of it is kept.
    /// (`run` in framework/host/src/shim.js.txt has the same for the origin.)
    pub fn asked(&self, request: &[u8]) -> Vec<u8> {
        let Some(course) = &self.course else { return self.tells(request).0.into_bytes() };
        let text: Text = String::from_utf8_lossy(request).into();
        let before = {
            let mut course = course.lock().unwrap();
            let same = course.handed.front().is_some_and(|(question, _)| *question == text);
            if !same {
                course.handed.clear();
            }
            course.handed.pop_front()
        };
        let (told, never) = before.map_or_else(|| { let (told, never) = self.tells(request); (told.into(), never) }, |(_, told)| (told, false));
        let mut course = course.lock().unwrap();
        course.never |= never;
        course.steps.push((text, told.clone()));
        told.as_bytes().to_vec()
    }
    /// What it is told, as it reads that. And whether it may be told something else the next time without anybody having asked again.
    fn tells(&self, request: &[u8]) -> (String, bool) {
        let over = self.over.lock().unwrap().clone();
        let mut never = over.is_some();
        let said = over.map_or(Ok(()), Err).and_then(|()| serde_json::from_slice::<Value>(request).map_err(|e| e.to_string())).and_then(|request| {
            never |= !asked_again(&request);
            self.exec.dispatch(&self.frame, &request).inspect_err(|why| {
                if request["op"].as_str().is_some_and(|op| op.starts_with("state.")) || why.starts_with(ROUND) {
                    never = true;
                    *self.over.lock().unwrap() = Some(why.clone());
                }
            })
        });
        (match said {
            Ok(Told::Value(value)) => format!("{{\"ok\":{value}}}"),
            Ok(Told::Text(text)) => format!("{{\"ok\":{text}}}"),
            Err(message) => refusals::told(&message).to_string(),
        }, never || self.frame.needs.as_ref().is_some_and(|needs| !needs.lock().unwrap().nothing()))
    }
}

/// The code of a component, by its digest, and what it may take.
type Code = (String, Share);
/// What was found lacking while a request ran.
#[derive(Default)]
struct Lacks {
    code: BTreeSet<Code>,
    /// What a system outside is to be asked first. (One at a time: what a component asks next may depend on what it was told.)
    asks: Option<Asks>,
}
impl Lacks {
    fn nothing(&self) -> bool {
        self.code.is_empty() && self.asks.is_none()
    }
}
/// What a request needs and is not ready to run yet, or what it asks a system outside. On a slow device the first takes seconds, and the second does
/// anywhere: whoever has the database gives it back first, and begins anew once this is there (`Node::gets`).
pub struct Needs {
    exec: Arc<Exec>,
    code: BTreeSet<Code>,
    asks: Option<Asks>,
    /// The request, if it changes something and is kept here.
    pub(crate) of: Option<Box<Queued>>,
}
impl Needs {
    /// Somebody else has to say something first.
    pub(crate) fn asks(&self) -> bool {
        self.asks.is_some()
    }
    /// The code is made ready to run, and what is still to be asked is handed out.
    pub(crate) fn made_ready(self) -> (Option<Asks>, Option<Box<Queued>>) {
        for code in &self.code {
            self.exec.ready(code, false);
        }
        (self.asks, self.of)
    }
}

/// The code of a component that is embedded here: made ready to run when it is first asked for.
struct Part {
    name: String,
    /// How much code that is.
    size: u64,
    ready: OnceLock<Result<machine::Ready, String>>,
}

/// One generation of the composition, as this node runs it.
pub struct Exec {
    pub app: String,
    /// What the origin takes this node for. The scopes it was enrolled for (none: nobody enrolled it, and it is given every
    /// scope's structure); which conditions hold for it, of those that decide what it holds, and which systems outside it was enrolled to
    /// ask: the origin's word, with the bundle.
    pub holder: Holder,
    /// This node's key: who it is as a writer of records that are settled by merge.
    pub me: String,
    pub generation: u64,
    /// The composition this node runs, as the core reads it.
    pub published: Published,
    parts: BTreeMap<Code, Part>,
    /// Where what was compiled is kept for the next start, if this node keeps it.
    kept: Option<Arc<machine::Kept>>,
    /// Which one since this node's start this is: said where code is kept.
    number: u64,
    /// Somebody was given an answer.
    answered: AtomicBool,
    /// What is embedded here and this engine cannot run (a browser may lack what a component was built
    /// with), and why: it is as if that were not embedded here, and the rest goes on.
    pub unfit: Mutex<Vec<String>>,
    /// digest -> what the component's team said to read ahead (`warm` in its manifest).
    ahead: HashMap<String, Vec<String>>,
    db: Shared,
    /// Entities written while handling the request under way.
    wrote: Mutex<Vec<String>>,
    /// Entities it has touched at all, and whether it wrote each; but for those that are settled
    /// by merge.
    touched: Mutex<Touched>,
    /// The clock readings and ids handed to components during the request under way, in
    /// order; and the ones to hand out first, when a request is run again as it ran before.
    made: Mutex<Inputs>,
    given: Mutex<Inputs>,
    /// The records settled by merge whose answers were given: this node's copy carries what the
    /// request did to them already, and should it be refused now, that is not undone.
    there: Mutex<HashSet<String>>,
    /// Another node did the request already, and this one took copies with that in them. In which records it is: what it writes
    /// there is there, and is not stored a second time.
    has: Mutex<Has>,
    /// What this node added to each counter of such records, where it is the first to run the request.
    counted: Mutex<Counts>,
    /// What the origin was told this request would be given, where it was passed on first: what
    /// is not in `given` is made of this, so that both runs make the same.
    promised: Mutex<Option<Promised>>,
    /// What the request's components said how to undo, should it come to nothing.
    undo: Mutex<Vec<(Frame, Promise)>>,
    /// The systems outside as they were set on this machine: where each is, and its key.
    own: Own,
    /// What the request under way asked outside.
    outside: Mutex<Outside>,
    /// In how many seconds this run is to be followed by another, if it is one that follows a change and asked for that.
    again: Mutex<Option<u32>>,
    /// What its components said to whoever looks at the moment.
    pub(crate) remembered: Remembered,
}

/// The systems outside that are asked from here, by name: where each is, and with which key. From a file on the server that this runs on, never from a request;
/// written down nowhere, and shown to nobody. The file may change while this runs: whatever was asked by then goes on as it began (`Asks::to`).
pub(crate) type Own = Arc<os::RwLock<BTreeMap<String, Value>>>;

/// What a run of a request here may ask systems outside. (None may where it was done before, or elsewhere: it comes to what it came to there.)
#[derive(Clone, Default)]
pub(crate) struct MayAsk {
    /// The run, by which its questions are named (`run_of`). None of one that only looks.
    pub(crate) run: String,
    /// The origin runs it as well, by itself.
    pub(crate) twice: bool,
}
/// Of what was asked outside for a request.
#[derive(Default)]
struct Outside {
    asking: Option<MayAsk>,
    /// Which of what is known already (`Inputs::outside`) was told again in this run.
    told: Vec<usize>,
    /// How many questions each component asked under a name, in each run: what undoes something is a run of its own.
    counts: HashMap<(String, String), usize>,
    /// Something it promised to undo could not be.
    stays: bool,
}

/// What is known here of a request that another node did: which one that was, and the records whose copies here have it in them,
/// with whether this run wrote there again.
#[derive(Default)]
struct Has {
    by: Option<String>,
    records: BTreeMap<String, bool>,
}

#[derive(Debug)]
pub struct Response {
    pub status: u16,
    pub content_type: String,
    pub body: Vec<u8>,
    pub headers: Vec<(String, String)>,
}

impl Response {
    pub fn json(status: u16, body: &Value) -> Response {
        Response { status, content_type: "application/json".into(), body: data::line(body).into_bytes(), headers: Vec::new() }
    }
    pub fn error(status: u16, code: &str, message: impl Into<String>) -> Response {
        Response::json(status, &json!({ "error": { "code": code, "message": message.into() } }))
    }
    pub fn with(mut self, name: &str, value: impl Into<String>) -> Response {
        self.headers.push((name.to_string(), value.into()));
        self
    }
    pub fn text(&self) -> String {
        String::from_utf8_lossy(&self.body).into_owned()
    }
    /// As it leaves this host. It says that it is appd's, and a browser is told that there is nothing in it to run,
    /// unless it says itself what may be, and to take it for nothing but what it says it is (framework/core/src/browsers.rs).
    pub fn shown(mut self) -> Response {
        let says = |name: &str| self.headers.iter().any(|(said, _)| said.eq_ignore_ascii_case(name));
        let data = self.content_type.starts_with("application/json") && !says("content-security-policy");
        let more: Vec<_> = browsers::SHOWN.into_iter().filter(|(name, _)| if *name == "vary" { data } else { !says(name) }).collect();
        self.headers.extend(more.into_iter().map(|(name, value)| (name.to_string(), value.to_string())));
        self
    }
}

/// A page or a file of one, asked for on a node that has no copy of it.
fn not_kept() -> Response {
    Response::error(503, "OFFLINE", "this node cannot reach the origin, and keeps no copy of this page")
}

impl From<Answer> for Response {
    fn from(answer: Answer) -> Response {
        Response { status: answer.status, content_type: answer.content_type, body: answer.body.into_bytes(), headers: answer.headers.into_iter().collect() }
    }
}

/// What a request is given where it runs, and is given again when it is run again: what a
/// component cannot make for itself (the time, a new id, the next number of a sequence), and
/// what a record that is settled by merge answered. That record's copy here carries what the
/// request did to it, so running the request again, here or at the origin, must not do it twice.
///
/// Each is kept by who was given it, in order: a component ("scope/name") its clock readings
/// and ids, a sequence its numbers, an entity's operation ("<entity>#<method>") its answers.
/// Where the request is run again, a component that could not run here (it is embedded
/// nowhere) then takes nothing that was another's.
#[derive(Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct Inputs {
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub now: BTreeMap<String, VecDeque<u64>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub uuid: BTreeMap<String, VecDeque<String>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub sequence: BTreeMap<String, VecDeque<u64>>,
    /// { "ok": <what it answered> } or { "error": "<message>" }.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub merged: BTreeMap<String, VecDeque<Value>>,
    /// The node whose copy of those records carries it: the one that ran it, or another, if that one
    /// ran it as well and its count is the one that stands (`Node::stands`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub counted: Option<String>,
    /// Which versions the request was given here: what comes of it is theirs, also when the
    /// origin runs it again after they are gone.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub arms: Arms,
    /// What systems outside were asked, in that order, and what they said: they are not asked again.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub outside: Vec<AskedOutside>,
    /// It came to nothing, and a person has to look at what it did outside (`Exec::unsettled`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unsettled: Option<String>,
}

impl MayAsk {
    /// `id`: that of a change.
    pub(crate) fn of(id: Option<&str>, twice: bool) -> MayAsk {
        MayAsk { run: id.map(run_of).unwrap_or_default(), twice }
    }
}

impl Inputs {
    /// What a run that is given this has been given before it asks for anything. A record that is
    /// settled by merge carries what the request did to it already, whether this run asks it again or
    /// not: so what it answered stays with the request, also where it is kept anew (another node did
    /// it, and handed it to this one). Without it the next run would do it a second time. The same goes for what was done outside.
    fn begun(&self, arms: Arms) -> Inputs {
        Inputs { arms, merged: self.merged.clone(), counted: self.counted.clone(), outside: self.outside.clone(), ..Inputs::default() }
    }
    /// As it goes to the origin. Of what somebody only looked at there, what is long is left out: it is asked for again.
    pub(crate) fn carried(&self) -> Inputs {
        let long = |asked: &AskedOutside| !asked.changes && json!(asked).to_string().len() > LOOKED;
        Inputs { outside: self.outside.iter().filter(|asked| !long(asked)).cloned().collect(), ..self.clone() }
    }
    /// It asked a system outside to change something, which that may have done.
    pub(crate) fn did_outside(&self) -> bool {
        self.outside.iter().any(|asked| asked.changes && !matches!(asked.heard, outside::Heard::Refusal { .. }))
    }
}

/// The run of a change at a node. All of them ask under the same names, which are those of the origin's first attempt: whoever was asked by one of the
/// two, and is asked again by the other, knows it again.
pub(crate) fn run_of(request: &str) -> String {
    format!("{request}#0.here")
}

/// The nth of something that one asker has been given in this run.
fn nth<T>(made: &BTreeMap<String, VecDeque<T>>, by: &str) -> usize {
    made.get(by).map(VecDeque::len).unwrap_or(0)
}

/// The next thing one asker was given, if anything is left of what it was.
fn again<T>(given: &mut BTreeMap<String, VecDeque<T>>, by: &str) -> Option<T> {
    given.get_mut(by).and_then(VecDeque::pop_front)
}

fn gave<T>(made: &mut BTreeMap<String, VecDeque<T>>, by: &str, value: T) {
    made.entry(by.to_string()).or_default().push_back(value);
}

/// A route the core chose for a request, as this node will run it.
pub struct Chosen {
    pub episode: String,
    pub entrypoint: String,
    pub args: Vec<Value>,
    pub who: Who,
    pub served: BTreeMap<String, String>,
    /// Which versions of what is split this request is given.
    pub arms: Arms,
    /// The version of its component, and the address as its manifest writes it: what the time
    /// its answer takes is kept by (framework/core/src/times.rs).
    pub version: String,
    pub address: Option<String>,
    /// What the route's component said about answering without the origin.
    pub offline: Option<String>,
    /// The component's entry, for messages.
    pub entry: String,
    /// Its component is embedded on this node, and its code is here.
    pub here: bool,
}

impl Exec {
    /// Take a bundle's snapshot and the artifacts stored for it.
    #[allow(clippy::too_many_arguments)]
    pub fn new(app: &str, holder: Holder, me: &str, generation: u64, snapshot: Snapshot, db: Shared, kept: Option<Arc<machine::Kept>>, remembers: bool, own: Own) -> Result<Exec, String> {
        let published = Published { snapshot, generation, grace: BTreeMap::new() };
        let mut exec = Exec { app: app.into(), holder, me: me.into(), generation, published, parts: BTreeMap::new(), number: kept.as_ref().map_or(0, |kept| kept.next()), kept, answered: AtomicBool::new(false), unfit: Mutex::default(), ahead: HashMap::new(), db, wrote: Mutex::new(Vec::new()), touched: Mutex::default(), made: Mutex::new(Inputs::default()), given: Mutex::new(Inputs::default()), there: Mutex::default(), has: Mutex::default(), counted: Mutex::default(), promised: Mutex::new(None), undo: Mutex::default(), own, outside: Mutex::default(), again: Mutex::default(), remembered: Remembered::new(if remembers { remembered::ROOM } else { 0 }) };
        let wanted: BTreeMap<Code, String> = exec.published.snapshot.episodes.values().filter(|ep| exec.placed(ep)).map(|ep| ((ep.artifact.digest.clone(), ep.limits), format!("{}@{}", ep.artifact.name, ep.artifact.version))).collect();
        for ((digest, may), name) in wanted {
            let Some(manifest) = exec.db.lock().manifest(&digest) else { continue };
            let warm = serde_json::from_str::<Value>(&manifest).ok().and_then(|m| m["warm"].as_array().cloned()).unwrap_or_default();
            exec.ahead.insert(digest.clone(), warm.iter().filter_map(|p| p.as_str().map(str::to_string)).collect());
            let size = exec.db.lock().artifact_size(&digest);
            exec.parts.insert((digest, may), Part { name, size, ready: OnceLock::new() });
        }
        Ok(exec)
    }

    /// A component's code, ready to run: whoever asks first waits for it, and whoever asks meanwhile waits with them. `ahead`: nobody
    /// asked for it yet.
    fn ready(&self, which: &Code, ahead: bool) -> Option<&machine::Ready> {
        let part = self.parts.get(which)?;
        if part.ready.get().is_none() {
            // Nobody waits here who has the database: everybody else would wait with them (`Needs`).
            #[cfg(all(debug_assertions, not(target_arch = "wasm32")))]
            assert!(!self.db.is_owned_by_current_thread(), "{} is made ready by whoever has the database", part.name);
            let wasm = self.db.lock().artifact(&which.0);
            // (It hears of each who asks: of whoever needs what is compiled ahead just now, too.)
            let made = wasm.ok_or_else(|| "its code is gone".to_string()).and_then(|wasm| machine::prepared(self.holder.scopes.is_some(), &which.0, &wasm, which.1, self.kept.as_deref(), ahead));
            part.ready.get_or_init(|| {
                made.inspect_err(|e| {
                    os::say(&format!("{} cannot run here: {e}", part.name));
                    self.unfit.lock().unwrap().push(format!("{}: {e}", part.name));
                })
            });
        }
        part.ready.get().and_then(|ready| ready.as_ref().ok())
    }
    /// All that nobody asked for yet, one after the other: first what takes longest, so that whoever needs one of them all of a sudden
    /// waits for little. All of it comes last: what somebody waits for goes first, at whichever node of this program. Each is kept for the next start as
    /// soon as it is there, and what somebody has had need of already before all others: an app may be closed at any moment.
    pub fn prepare(&self) {
        let mut all: Vec<_> = self.parts.iter().collect();
        all.sort_by_key(|(_, part)| (part.ready.get().is_none(), std::cmp::Reverse(part.size)));
        for (which, _) in all {
            os::give_way();
            if let (Some(ready), Some(kept)) = (self.ready(which, true), &self.kept) {
                machine::keep(self.holder.scopes.is_some(), self.number, &which.0, ready, kept);
            }
        }
    }
    /// What nobody asked for is made ready beside everything else, and of what was kept the rest goes. `there`: the origin has just been
    /// heard, and answers whoever asks until then, so it begins at once: a device may be cut off at any moment. Without it, it begins once
    /// somebody has their first page, which would come later for it.
    pub fn go_on(self: &Arc<Self>, there: bool) {
        let (when, exec) = (Arc::downgrade(self), Arc::downgrade(self));
        os::beside(move || there || when.upgrade().is_none_or(|exec| exec.answered.load(Ordering::SeqCst)), move || {
            let Some(exec) = exec.upgrade() else { return };
            exec.prepare();
            if let Some(kept) = &exec.kept {
                kept.only(exec.number, exec.parts.keys().map(|(digest, _)| digest.as_str()));
            }
        });
    }

    pub fn snapshot(&self) -> &Snapshot {
        &self.published.snapshot
    }

    /// Is this component embedded on this node?
    fn placed(&self, ep: &EpisodeView) -> bool {
        appd_core::nodes::embedded(ep, &self.holder)
    }
    /// Is it here: placed, its code arrived, and not known to be one that cannot run here?
    pub fn resident(&self, ep: &EpisodeView) -> bool {
        self.placed(ep) && self.parts.get(&(ep.artifact.digest.clone(), ep.limits)).is_some_and(|part| !matches!(part.ready.get(), Some(Err(_))))
    }
    /// What has yet to be made ready before this route can be run here.
    pub fn needs(self: &Arc<Self>, chosen: &Chosen) -> Option<Needs> {
        let ep = self.snapshot().episodes.get(&chosen.episode)?;
        self.lacks(ep).map(|code| Needs { exec: self.clone(), code: [code].into(), asks: None, of: None })
    }
    /// It is here, and not ready to run.
    fn lacks(&self, ep: &EpisodeView) -> Option<Code> {
        let code = (ep.artifact.digest.clone(), ep.limits);
        (self.placed(ep) && self.parts.get(&code).is_some_and(|part| part.ready.get().is_none())).then_some(code)
    }
    /// Where code is kept: of how many components it is ready, of how many of these an earlier start had kept it, and of how many the next one finds it kept.
    pub fn code(&self) -> Option<Value> {
        self.kept.as_ref()?;
        let ready: Vec<_> = self.parts.values().filter_map(|part| Some(machine::is_kept(part.ready.get()?.as_ref().ok()?))).collect();
        Some(json!({ "ready": ready.len(), "again": ready.iter().filter(|(again, _)| *again).count(), "kept": ready.iter().filter(|(_, kept)| *kept).count() }))
    }
    pub fn residents(&self) -> Vec<String> {
        let mut out: Vec<String> = self.snapshot().episodes.values().filter(|ep| self.resident(ep)).map(|ep| format!("{} {}@{}", ep.entry, ep.artifact.name, ep.artifact.version)).collect();
        out.sort();
        out
    }

    /// May this node hold a copy of the entity that its owner's device showed? One of a kind a
    /// person may hold their own of, whose component is here.
    pub fn may_be_shown(&self, name: &str) -> bool {
        let mut parts = name.splitn(4, '/');
        let (app, scope, kind) = (parts.next().unwrap_or(""), parts.next().unwrap_or(""), parts.next().unwrap_or(""));
        app == self.app && parts.next().is_some_and(|id| !id.is_empty())
            && self.snapshot().episodes.values().any(|ep| ep.scope == scope && self.resident(ep) && ep.entities.get(kind).is_some_and(|k| matches!(k.copy, Some(Copying::Own(_)))))
    }

    /// What the components embedded here asked to have read ahead: (scope, path), for the name
    /// each is installed under, with ":subject" still in it.
    pub fn ahead(&self) -> Vec<(String, String)> {
        let mut out = Vec::new();
        for ep in self.snapshot().episodes.values().filter(|ep| self.resident(ep)) {
            for path in self.ahead.get(&ep.artifact.digest).map(Vec::as_slice).unwrap_or_default() {
                out.push((ep.scope.clone(), named(path, installed_under(&ep.entry))));
            }
        }
        out.sort();
        out.dedup();
        out
    }

    pub fn who(&self, subject: Option<String>) -> Who {
        data::assigned(&self.published, Some(&Who { subject, generation: -1, ..Who::default() }))
    }

    /// The component a scope's requests are identified by, if it has one: the core's rule.
    pub fn identity(&self, scope: &str) -> Option<(&EpisodeView, String)> {
        let found = data::identity(&self.published, scope, 0)?;
        self.snapshot().episodes.get(&found.episode).map(|ep| (ep, found.entrypoint))
    }

    /// Does the component that says who people are in this scope run here? Then somebody can sign in here, too.
    pub fn tells(&self, scope: &str) -> bool {
        self.identity(scope).is_some_and(|(ep, _)| self.resident(ep))
    }

    /// Ask the scope's identity component who a session is. None: it is not here, or cannot say without the origin.
    pub fn resolve(self: &Arc<Self>, scope: &str, token: &str) -> Option<Asking> {
        let (ep, entrypoint) = self.identity(scope).filter(|(ep, _)| self.resident(ep))?;
        let frame = Frame { who: self.who(None), episode: ep.key.clone(), entity: None, looks: Some(self.remembered.now()), needs: None, depth: 0 };
        match self.invoke(ep, json!({ "kind": "call", "entrypoint": entrypoint, "method": "resolve", "args": [token] }), frame) {
            Ok(said) => Some(data::asking_of(&said)),
            Err(message) if message.starts_with("[503] offline") => None,
            Err(message) => Some(data::asking_failed(&message)),
        }
    }

    /// Ask a component that is here whether a condition holds. None: it is not here, or it
    /// cannot say without the origin.
    pub fn holds(self: &Arc<Self>, ask: &Ask, about: Value, subject: Option<String>, holds: Vec<String>) -> Option<bool> {
        let ep = self.snapshot().episodes.get(&ask.episode).filter(|ep| self.resident(ep))?;
        let frame = Frame { who: Who { holds, ..self.who(subject) }, episode: ep.key.clone(), entity: None, looks: Some(self.remembered.now()), needs: None, depth: 0 };
        match self.invoke(ep, json!({ "kind": "call", "entrypoint": ask.entrypoint, "method": "holds", "args": [about] }), frame) {
            Ok(said) => Some(said == json!(true)),
            Err(message) if message.starts_with("[503] offline") => None,
            Err(_) => Some(false),
        }
    }
    /// The scopes where a condition a request may depend on is answered by a component that is
    /// not here: this node goes by the origin's last word on those.
    pub fn relies(&self) -> Vec<String> {
        conditions::scopes(&self.published, 0).into_iter().filter(|scope| {
            let mut answered = BTreeMap::new();
            loop {
                let asks = conditions::next(&self.published, scope, false, &answered, 0);
                if asks.is_empty() {
                    return false;
                }
                if asks.iter().any(|ask| !self.snapshot().episodes.get(&ask.episode).is_some_and(|ep| self.resident(ep))) {
                    return true;
                }
                answered.extend(asks.into_iter().map(|ask| (ask.key, true)));
            }
        }).collect()
    }

    /// What the core says serves a request: an answer (nothing does, or the person must sign
    /// in first), or a route, and whether its component is here. `shown`: who someone's device
    /// showed they are, for this request. `run`: its name, where it follows a change.
    pub fn route(&self, asked: &Asked, asking: &Asking, shown: Option<Presenter>, run: Option<String>) -> Result<Chosen, Response> {
        // Whatever is asked here is asked without the origin: that is why it is asked here.
        match data::route(&self.published, &self.app, asked, asking, data::Entered { presented: shown, replay: run, away: true, at: self.me.clone(), ..data::Entered::default() }, 0) {
            Routed::Respond { answer } => Err(answer.into()),
            Routed::Page { web, base, served } => Err(self.file(&web.digest, "index.html", Some(&base)).map_or_else(not_kept, |mut page| {
                page.headers.extend(served);
                page
            })),
            Routed::File { digest, name } => Err(self.file(&digest, &name, None).unwrap_or_else(not_kept)),
            Routed::Invoke { episode, entrypoint, args, who, served, counted, address, offline } => {
                let ep = self.snapshot().episodes.get(&episode);
                Ok(Chosen { entry: ep.map(|ep| ep.entry.clone()).unwrap_or_default(), here: ep.is_some_and(|ep| self.resident(ep)), episode, entrypoint, args, who, served, arms: counted.arms, version: counted.version, address, offline })
            }
        }
    }

    /// A file of a web app that is kept here (ADR 84). `base`: it is a page, whose files are there.
    fn file(&self, digest: &str, name: &str, base: Option<&str>) -> Option<Response> {
        let (manifest, bytes) = { let db = self.db.lock(); (db.manifest(digest)?, db.artifact(digest)?) };
        let file = registry::web_file(&serde_json::from_str(&manifest).ok()?, name, base.is_some())?;
        let said = bytes.get(file.from..file.to)?;
        let mut out: Response = file.answer.into();
        out.body = match base {
            Some(base) => registry::based(&String::from_utf8_lossy(said), base, "").into_bytes(),
            None => said.to_vec(),
        };
        Some(out)
    }

    /// Are the people of the scope that knows this account people that what they ask for has to
    /// do with? The core's rule, and it is the router's as well: here it is asked before anyone
    /// is told whose device this is.
    pub fn knows(&self, shown: &Shown) -> bool {
        let (p, purpose) = (&self.published, &shown.purpose);
        data::find(p, &self.who(None), &purpose.method, &purpose.scope, &purpose.path, 0).is_none_or(|(_, ep, _)| data::knows(p, ep, &shown.scope, 0))
    }

    /// Does the scope's identity component serve this request (a badge and a PIN)?
    pub fn secret(&self, scope: &str, method: &str, path: &str) -> bool {
        appd_core::replay::secret(&self.published, scope, method, path, 0)
    }

    /// Run a route of a component embedded here, as the origin would. Returns the answer, the
    /// entities it wrote, and the clock readings and ids it was given. `has`: the records that have it in them already.
    /// Or what it needs first: then nothing of this counts. Whoever calls this has the database, and nobody else has it until this is over.
    /// `asking`: what it may ask systems outside.
    pub(crate) fn serve(self: &Arc<Self>, chosen: &Chosen, changes: bool, given: Option<Inputs>, promised: Option<Promised>, has: &BTreeMap<String, String>, asking: Option<MayAsk>) -> Result<(Response, Vec<String>, Inputs), Needs> {
        // (What is run again is given what it was given before, in the order in which it asks.)
        let looks = (!changes && given.is_none() && promised.is_none()).then(|| self.remembered.whose(&chosen.who.subject));
        self.wrote.lock().unwrap().clear();
        self.counted.lock().unwrap().clear();
        *self.again.lock().unwrap() = None;
        let given = given.unwrap_or_default();
        *self.made.lock().unwrap() = given.begun(chosen.arms.clone());
        *self.there.lock().unwrap() = given.merged.keys().filter_map(|on| on.rsplit_once('#')).map(|(name, _)| name.to_string()).collect();
        *self.given.lock().unwrap() = given;
        *self.promised.lock().unwrap() = promised;
        *self.has.lock().unwrap() = Has { by: has.values().next().cloned(), records: has.keys().map(|name| (name.clone(), false)).collect() };
        let run = asking.as_ref().map(|asking| asking.run.clone()).unwrap_or_default();
        *self.outside.lock().unwrap() = Outside { asking, ..Outside::default() };
        let needs = Arc::new(Mutex::new(Lacks::default()));
        let frame = Frame { who: chosen.who.clone(), episode: chosen.episode.clone(), entity: None, looks, needs: Some(needs.clone()), depth: 0 };
        let asked = json!({ "kind": "call", "entrypoint": chosen.entrypoint, "method": "fetch", "args": chosen.args });
        let answer = match self.snapshot().episodes.get(&chosen.episode).ok_or_else(|| format!("revoked: {} is no longer part of the composition", chosen.episode)).and_then(|ep| self.invoke(ep, asked, frame)) {
            Ok(out) => data::answer(&out, &chosen.served, changes, &self.me),
            Err(message) => data::refusal(&message, &chosen.served),
        };
        let undo = std::mem::take(&mut *self.undo.lock().unwrap());
        if answer.status >= 400 {
            let (frames, promises): (Vec<Frame>, Vec<Promise>) = undo.into_iter().unzip();
            // (Each is a change of its own, and what it asks outside is asked under the names that it has at the origin.)
            let names = outside::undone_as(&run, &promises);
            for ((frame, Promise { entrypoint, method, args, .. }), name) in frames.into_iter().zip(promises).zip(names).rev() {
                if !needs.lock().unwrap().nothing() {
                    break;
                }
                if let Some(asking) = &mut self.outside.lock().unwrap().asking {
                    asking.run = run_of(&name);
                }
                let asked = json!({ "kind": "call", "entrypoint": entrypoint, "method": method, "args": args });
                if let Some(Err(message)) = self.snapshot().episodes.get(&frame.episode).map(|ep| self.invoke(ep, asked, frame.clone())) {
                    self.outside.lock().unwrap().stays = true;
                    os::say(&format!("[{}] could not be undone here: {}", frame.episode, refusals::words(&message)));
                }
            }
        }
        let lacks = std::mem::take(&mut *needs.lock().unwrap());
        if !lacks.nothing() {
            return Err(Needs { exec: self.clone(), code: lacks.code, asks: lacks.asks, of: None });
        }
        self.answered.store(true, Ordering::SeqCst);
        let (wrote, has) = (std::mem::take(&mut *self.wrote.lock().unwrap()), std::mem::take(&mut *self.has.lock().unwrap()));
        for (name, written) in self.touched.lock().unwrap().iter_mut() {
            *written |= wrote.contains(name) || has.records.get(name) == Some(&true);
        }
        let mut made = std::mem::take(&mut *self.made.lock().unwrap());
        if !made.merged.is_empty() && (has.by.is_some() || self.there.lock().unwrap().is_empty()) {
            made.counted = has.by.or_else(|| Some(self.me.clone()));
        }
        Ok((answer.into(), wrote, made))
    }
    /// Why a person has to look at what the request that was just run, and came to nothing, did outside. `all`: that. `stays`: whatever became of it.
    pub(crate) fn unsettled(&self, all: &[AskedOutside], stays: bool) -> Option<String> {
        let outside = self.outside.lock().unwrap();
        outside::unsettled(all, &outside.told, stays || outside.stays)
    }
    /// In how many seconds what was just run asked to be run again.
    pub fn again(&self) -> Option<u32> {
        *self.again.lock().unwrap()
    }
    /// Whether something is run here after a change of this entity, while nobody else can: its component says so, and is here.
    pub fn follows(&self, name: &str) -> bool {
        let (scope, kind, _) = after::parts(name);
        after::there(&self.published, scope, kind).is_some_and(|ep| self.resident(ep))
    }
    /// What the request that was just run added to the counters of records settled by merge.
    pub fn counted(&self) -> Counts {
        self.counted.lock().unwrap().clone()
    }

    /// A request begins: what it touches is noted from here on. (Who it is from may have to be
    /// read from a record too.)
    pub fn begin(&self) {
        self.touched.lock().unwrap().clear();
    }
    /// What it has touched.
    pub fn touched(&self) -> Touched {
        self.touched.lock().unwrap().clone()
    }

    /// One request to a component, and what it answered.
    fn invoke(self: &Arc<Self>, ep: &EpisodeView, request: Value, frame: Frame) -> Result<Value, String> {
        serde_json::from_str(&self.said(ep, &request, frame)?).map_err(|e| e.to_string())
    }
    /// The same, as the component wrote it. Where somebody only looks it is run only if it is told something new.
    fn said(self: &Arc<Self>, ep: &EpisodeView, request: &Value, frame: Frame) -> Result<Text, String> {
        if frame.depth > DEPTH {
            return Err("components called each other too deeply".into());
        }
        if let Some((needs, code)) = frame.needs.as_ref().zip(self.lacks(ep)) {
            needs.lock().unwrap().code.insert(code);
            return Err(format!("[503] offline: {} is not ready to run yet", ep.entry));
        }
        let Some(module) = self.ready(&(ep.artifact.digest.clone(), ep.limits), false).filter(|_| self.placed(ep)) else {
            return Err(format!("[503] offline: {} does not run on this node", ep.entry));
        };
        let text = request.to_string();
        let Some(since) = frame.looks else { return self.run(module, ep, text, frame, None).0 };
        let what = format!("{}.{}", request.get("entrypoint").or(request.get("entity")).and_then(Value::as_str).unwrap_or(""), request["method"].as_str().unwrap_or(""));
        let asked = remembered::Asked { episode: &ep.key, build: &ep.artifact.digest, entity: frame.entity.as_deref(), what: &what, request: &text, since };
        let asks = Call { exec: self.clone(), frame: frame.clone(), over: Arc::default(), course: None };
        self.remembered.call(asked, |question| asks.tells(question.as_bytes()).0.into(), |handed| {
            let course = Arc::new(Mutex::new(Course { handed: handed.into(), ..Course::default() }));
            let (said, broke) = self.run(module, ep, text.clone(), frame.clone(), Some(course.clone()));
            let Course { steps, never, .. } = std::mem::take(&mut *course.lock().unwrap());
            Ran { said, steps, never: never || broke }
        })
    }
    /// A fresh instance: the request in, the answer out. And whether it broke, or was ended, which is no answer.
    fn run(self: &Arc<Self>, module: &machine::Ready, ep: &EpisodeView, request: String, frame: Frame, course: Option<Arc<Mutex<Course>>>) -> (Result<Text, String>, bool) {
        /// What a component answers: what it says is handed on as it wrote it.
        #[derive(serde::Deserialize)]
        struct Answered {
            #[serde(default)]
            ok: Option<Box<RawValue>>,
            #[serde(default)]
            error: Option<Value>,
        }
        let over = Arc::new(Mutex::new(None));
        let output = machine::run(module, Call { exec: self.clone(), frame, over: over.clone(), course }, request.into_bytes(), ep.limits);
        if let Some(why) = over.lock().unwrap().take() {
            return (Err(why), true);
        }
        match output.and_then(|output| serde_json::from_slice::<Answered>(&output).map_err(|e| format!("the component's response is not JSON: {e}"))) {
            Err(why) => (Err(why), true),
            Ok(Answered { error: Some(error), .. }) => (Err(refusals::refused(&error)), false),
            Ok(Answered { ok, .. }) => (Ok(ok.map_or_else(|| "null".into(), |ok| Box::<str>::from(ok).into())), false),
        }
    }

    /// Everything a component asks of the world arrives here. What this node answers from
    /// what it is (the time, an id, an entity's stored state) is answered here; everything
    /// else is the core's to decide, and this does what it says.
    fn dispatch(self: &Arc<Self>, frame: &Frame, request: &Value) -> Result<Told, String> {
        let op = request["op"].as_str().unwrap_or("");
        let me = self.snapshot().episodes.get(&frame.episode).ok_or_else(|| format!("revoked: {} is no longer part of the composition", frame.episode))?;
        let value = |it: Value| Ok(Told::Value(it));
        match op {
            "info" => return value(json!({ "app": self.app, "scope": me.scope, "name": me.name, "entry": me.entry, "artifact": format!("{}@{}", me.artifact.name, me.artifact.version), "config": appd_core::outside::given(&me.config) })),
            "now" => {
                let by = context::asker(&me.entry, &frame.who);
                let at = again(&mut self.given.lock().unwrap().now, &by).or_else(|| self.promised.lock().unwrap().as_ref().map(|promised| promised.at)).unwrap_or_else(now_ms);
                gave(&mut self.made.lock().unwrap().now, &by, at);
                // (Who asks for no more than the minute is told the same for a minute.)
                let to = request["to"].as_u64().filter(|to| *to > 0).unwrap_or(1);
                return value(json!(at - at % to));
            }
            "uuid" => {
                let by = context::asker(&me.entry, &frame.who);
                let n = nth(&self.made.lock().unwrap().uuid, &by);
                let id = again(&mut self.given.lock().unwrap().uuid, &by).or_else(|| self.promised.lock().unwrap().as_ref().map(|promised| promised_id(&promised.seed, promised.at, &by, n))).unwrap_or_else(sign::uuid);
                gave(&mut self.made.lock().unwrap().uuid, &by, id.clone());
                return value(json!(id));
            }
            "sleep" => {
                return os::rest(std::time::Duration::from_millis(request["ms"].as_u64().unwrap_or(0).min(5000))).map(|()| Told::Value(Value::Null));
            }
            "log" => {
                os::say(&format!("[{}] {}", me.entry, text(&request["message"])));
                return value(Value::Null);
            }
            "state.get" | "state.put" | "state.delete" | "state.list" => {
                let entity = frame.entity.as_ref().ok_or_else(|| format!("nothing is stored outside an entity: \"{op}\" is there only while an entity of this component handles a request"))?;
                let db = self.db.lock();
                let key = text(&request["key"]);
                let said = match op {
                    "state.get" => db.state_get(entity, &key).map(|had| had.unwrap_or(Value::Null)),
                    "state.put" if self.has(entity) => Ok(Value::Null),
                    "state.delete" if self.has(entity) => db.state_get(entity, &key).map(|had| json!(had.is_some())),
                    "state.put" => db.state_put(entity, &key, &request["value"]).map(|wrote| {
                        if wrote {
                            self.note(entity);
                        }
                        Value::Null
                    }),
                    "state.delete" => db.state_delete(entity, &key).map(|had| {
                        if had {
                            self.note(entity);
                        }
                        json!(had)
                    }),
                    _ => db.state_list(entity, &text(&request["prefix"])).map(|all| all.into_iter().map(|(key, value)| json!({ "key": key, "value": value })).collect()),
                };
                // A disk that is full, or broken: nothing of this can be done here.
                return said.map(Told::Value).map_err(|e| format!("[503] offline: what this needs could not be stored or read here: {e}"));
            }
            "connect" => return Err(format!("[503] offline: only the origin asks \"{}\" anything", text(&request["system"]))),
            "register" | "install" => return Err(format!("\"{op}\" is available only during activation, and a node activates nothing")),
            _ => {}
        }
        let next = |episode: &EpisodeView, who: Who| Frame { who, episode: episode.key.clone(), entity: None, looks: frame.looks, needs: frame.needs.clone(), depth: frame.depth + 1 };
        let episode = |key: &str| self.snapshot().episodes.get(key).ok_or_else(|| format!("revoked: {key} is no longer part of the composition"));
        match context::step(&self.published, &self.app, &frame.episode, Some(&frame.who), request, 0)? {
            Step::Value { value: is } => value(is),
            Step::Invoke { episode: key, entrypoint, method, args, who } => {
                let provider = episode(&key)?;
                self.said(provider, &json!({ "kind": "call", "entrypoint": entrypoint, "method": method, "args": args }), next(provider, who)).map(Told::Text)
            }
            Step::Entity { name, episode: key, kind, id, method, args, who, merge, .. } => {
                let owner = episode(&key)?;
                let declared = &owner.entities[&kind];
                // Settled by merge, and this is a node that takes part (an enrolled one): what the
                // entity answers is kept with the request, and when the request is run again
                // that is its answer. What it did is in this node's record already.
                let merge = merge.filter(|_| self.holder.scopes.is_some());
                let on = format!("{name}#{method}");
                if merge.is_some() {
                    if let Some(kept) = again(&mut self.given.lock().unwrap().merged, &on) {
                        return match kept["error"].as_str() {
                            Some(message) => Err(message.to_string()),
                            None => value(kept["ok"].clone()),
                        };
                    }
                }
                if merge.is_none() {
                    self.touched.lock().unwrap().entry(name.clone()).or_default();
                }
                // An entity this node holds no copy of is not an empty one: it is not here.
                // Unless its kind may begin here: then it begins, empty.
                let held = self.db.lock().holds(&name);
                let stored = match held {
                    Some(stored) => stored,
                    None if appd_core::nodes::begins(declared.begin.as_ref(), &self.holder.held, &owner.scope) => {
                        self.db.lock().begin(&name);
                        None
                    }
                    None => return Err(format!("[503] offline: {kind}/{id} is not held on this node")),
                };
                if let Some(schema) = stored.filter(|form| !appd_core::entity::can_read(declared.schema, &declared.reads, *form)) {
                    return Err(format!("{kind}/{id} is stored at schema {schema}, which {}@{} (schema {}) does not declare it can read", owner.artifact.name, owner.artifact.version, declared.schema));
                }
                // (Whoever did it has counted it, and their count comes with their copy.)
                if merge.is_some() {
                    let mut has = self.has.lock().unwrap();
                    if has.by.is_some() {
                        has.records.entry(name.clone()).or_default();
                    }
                }
                let asked = json!({ "kind": "entity", "entity": kind, "id": id, "method": method, "args": args });
                // It is not undone here: the component is answered, and nothing of it is stored.
                if merge.is_some() && who.undoes.is_some() && self.there.lock().unwrap().contains(&name) {
                    let wrote = self.wrote.lock().unwrap().len();
                    let db = self.db.lock();
                    db.aside()?;
                    let out = self.invoke(owner, asked, Frame { entity: Some(name.clone()), ..next(owner, who) });
                    self.wrote.lock().unwrap().truncate(wrote);
                    return db.as_before().and(out.map(Told::Value));
                }
                let frame = Frame { entity: Some(name.clone()), ..next(owner, who) };
                let out = self.invoke(owner, asked, frame);
                if self.wrote.lock().unwrap().contains(&name) {
                    let db = self.db.lock();
                    db.set_schema(&name, declared.schema);
                    // What the component left in the state is read as this node's writes.
                    if let Some(policies) = &merge {
                        let before = db.doc(&name).unwrap_or_default();
                        let now = db.state_list(&name, "").map_err(|e| format!("[503] offline: what is stored here could not be read: {e}"))?;
                        let doc = appd_core::merge::absorb(&before, policies, &now.into_iter().collect(), &self.me, now_ms());
                        if self.there.lock().unwrap().is_empty() {
                            let mut counted = self.counted.lock().unwrap();
                            for (key, n) in appd_core::merge::wrote(&before, &doc, &self.me) {
                                *counted.entry(name.clone()).or_default().entry(key).or_default() += n;
                            }
                        }
                        db.put_doc(&name, Some(declared.schema), &doc);
                    }
                }
                if merge.is_some() {
                    gave(&mut self.made.lock().unwrap().merged, &on, match &out {
                        Ok(value) => json!({ "ok": value }),
                        Err(message) => json!({ "error": message }),
                    });
                }
                out.map(Told::Value)
            }
            // The origin counts it, or keeps what happened, when it runs the request again.
            Step::Count { .. } | Step::Event { .. } => value(Value::Null),
            Step::Again { seconds, .. } => {
                *self.again.lock().unwrap() = Some(seconds);
                value(Value::Null)
            }
            // An obligation is the origin's to keep. The request that takes it on here is sent
            // to the origin later, and takes it on there.
            Step::Hold { .. } | Step::Release { .. } => value(Value::Null),
            Step::Input { .. } => value(Value::Null),
            Step::Outside { run, by, system, to, way, path, body, .. } => self.outside(frame, run, by, system, &to, way, path, body).map(Told::Value),
            Step::Connect { .. } => Err("[503] offline: only the origin is connected to anything outside".into()),
            Step::Assistants { .. } => Err("[503] offline: only the origin knows which assistants somebody let in".into()),
            Step::Undo { by, entrypoint, method, args, who, .. } => {
                let who = Who { undoes: Some(String::new()), ..who };
                self.undo.lock().unwrap().push((next(me, who), Promise { by, entrypoint, method, args: json!(args) }));
                value(Value::Null)
            }
            // The next of the numbers the origin gave this node to hand out. Run again, the
            // request is given the number it had.
            Step::Sequence { key, .. } => {
                let had = again(&mut self.given.lock().unwrap().sequence, &key)
                    .or_else(|| self.promised.lock().unwrap().as_mut().and_then(|promised| promised.numbers.get_mut(&key)).filter(|numbers| !numbers.is_empty()).map(|numbers| numbers.remove(0)));
                let number = match had {
                    Some(number) => number,
                    None => self.db.lock().draw(&key).ok_or_else(|| format!("[503] offline: this node has no numbers of {key} left to hand out, and cannot reach the origin for more"))?,
                };
                gave(&mut self.made.lock().unwrap().sequence, &key, number);
                value(json!(number))
            }
        }
    }

    /// A component asks a system outside (framework/core/src/outside.rs). What is known of it already it is told. The rest is asked by whoever has it
    /// run, if it may be asked from here at all, and then the request begins anew: nobody waits for a printer while they have the database.
    #[allow(clippy::too_many_arguments)]
    fn outside(&self, frame: &Frame, run: Option<String>, by: String, system: String, to: &Value, way: Way, path: String, body: Value) -> Result<Value, String> {
        let offline = |why: String| Err(format!("[503] offline: {why}"));
        let mut mine = self.outside.lock().unwrap();
        let asking = mine.asking.clone();
        let name = run.zip(asking.as_ref()).map(|(_, MayAsk { run, .. })| {
            let n = mine.counts.entry((run.clone(), by.clone())).or_default();
            *n += 1;
            outside::name(run, &by, *n - 1)
        });
        let (changes, print) = (!way.looks(), outside::print(&system, way, &path, &body));
        let given = self.given.lock().unwrap();
        match outside::before(&given.outside, &mine.told, &by, &system, &print, changes, false) {
            AskedBefore::Answer { at, value } => {
                mine.told.push(at);
                return Ok(value);
            }
            AskedBefore::Refusal { at, message } => {
                mine.told.push(at);
                return Err(message);
            }
            AskedBefore::Otherwise { message } => return Err(message),
            // (What nobody knows of was asked again already, if that does no harm: `Node::asks_outside`.)
            AskedBefore::Again { .. } | AskedBefore::No => {}
        }
        let at = outside::asked_here(&system, to, self.own.read().unwrap().get(&system), way)?.clone();
        let Some((needs, asking)) = frame.needs.as_ref().zip(asking) else {
            return offline(format!("\"{system}\" is asked nothing for this"));
        };
        if changes && asking.twice && to["origin"] == true {
            return offline(format!("the origin does this as well, and is the one that asks \"{system}\""));
        }
        if given.outside.len() >= QUESTIONS {
            return offline(format!("systems outside were asked {QUESTIONS} things for this one request already"));
        }
        let idempotent = to["idempotent"] == true;
        needs.lock().unwrap().asks.get_or_insert(Asks { by, system: system.clone(), way, path, body, to: at, print, name: name.unwrap_or_default(), idempotent });
        offline(format!("\"{system}\" has yet to be asked"))
    }

    /// Where the origin has this node ask a system.
    pub(crate) fn asked_at(&self, scope: &str, system: &str) -> Result<Value, String> {
        if !self.holder.asks.iter().any(|one| one == system) {
            return Err(format!("is not enrolled to ask \"{system}\""));
        }
        let told = || self.published.snapshot.episodes.values().filter(|ep| ep.scope == scope).map(|ep| &ep.config["outside"][system]).find(|to| to["url"].is_string());
        self.own.read().unwrap().get(system).or_else(told).cloned().ok_or_else(|| format!("does not know where \"{system}\" is: that is set in a file on it"))
    }

    /// Whether what the request writes in this record is there already.
    fn has(&self, entity: &str) -> bool {
        self.has.lock().unwrap().records.get_mut(entity).map(|again| *again = true).is_some()
    }
    fn note(&self, entity: &str) {
        let mut wrote = self.wrote.lock().unwrap();
        if !wrote.iter().any(|e| e == entity) {
            wrote.push(entity.to_string());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The same cases are asked of the host in workerd: framework/host/remembered.test.mjs.
    #[test]
    fn what_a_component_asks_decides_whether_it_may_be_said_again_as_at_the_origin() {
        let cases: Vec<Value> = serde_json::from_str(include_str!("../../core/tests/looks.json")).unwrap();
        assert!(cases.len() > 10);
        for case in cases {
            assert_eq!(asked_again(&case["asks"]), case["again"] == true, "{}", case["asks"]);
        }
    }

    /// A change is run again from what was kept of the run before, and that one may have been given
    /// what it did by another. However often that goes on, a bell is rung once.
    #[test]
    fn what_a_merged_record_answered_stays_with_the_request_however_often_it_is_run_again() {
        let mut first = Inputs::default().begun(Arms::default());
        gave(&mut first.merged, "app/main/bell/one#ring", json!({ "ok": 5 }));
        gave(&mut first.uuid, "main/turns", "an id".to_string());
        // Kept, handed to another node, and kept there: with what that run asked for, and with what
        // it did not come to ask for.
        let mut given: Inputs = serde_json::from_value(json!(first)).unwrap();
        let mut second = given.begun(Arms::default());
        assert_eq!(second.merged, first.merged);
        assert!(second.uuid.is_empty(), "an id is kept when it is asked for again");
        assert_eq!(again(&mut given.merged, "app/main/bell/one#ring"), Some(json!({ "ok": 5 })));
        // What it asks beyond that is new, and comes after it.
        assert_eq!(again(&mut given.merged, "app/main/bell/one#ring"), None);
        gave(&mut second.merged, "app/main/bell/one#ring", json!({ "ok": 6 }));
        assert_eq!(second.begun(Arms::default()).merged["app/main/bell/one#ring"], VecDeque::from([json!({ "ok": 5 }), json!({ "ok": 6 })]));
    }
}
