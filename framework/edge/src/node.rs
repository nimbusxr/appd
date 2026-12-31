//! A node: a node the operator enrolled, or somebody's own node.
//!
//! While it can reach the origin a node is a pipe: every request goes there and the answer
//! comes back, so nothing behaves differently for being asked through a node. What it adds
//! happens beside that: it keeps the bundle the origin signed (the composition and the code
//! embedded here), a copy of the stored state its own reads touch, and the origin's signed word
//! on who each session is.
//!
//! When it cannot reach the origin it answers by itself. A route of a component embedded here
//! runs here, against the copy. If that wrote anything, the request is kept in the outbox.
//! A route marked `offline: queue` is kept without being run. Everything else is refused as
//! offline.
//!
//! When the origin is back, the outbox is sent in order: each request through the same route,
//! as the same person, to be checked there as if it had been made there. Then the origin's
//! copy is taken again, and whatever this node had guessed is dropped. A request the origin
//! refuses stays in the outbox as refused, with the reason: it is shown, not forgotten. Somebody's
//! own node asks the origin for nothing else before that has been sent: what they see has what they
//! did in it, and what they do next comes after it.
//!
//! Two things end that. The operator removes a node: the next time it asks anything, the origin
//! says so, signed, and it lets go of the code, the records and the sessions at once. What was
//! done on it and not sent yet it hands in first, and nothing of that goes through by itself.
//! Or an enrolled node does not reach the origin for as long as it may go without: then it
//! answers nothing until it has.
//!
//! That is a tree: every node under the origin. A node may also be told of other nodes it can
//! reach directly (`peers`), and then it is part of a mesh as well. While it cannot reach the
//! origin it turns to them, for two things:
//!
//!   - Records that are settled by merge (framework/core/src/merge.rs). Nodes the operator enrolled
//!     for the same scope exchange their copies, and agree without the origin.
//!   - Carrying. It hands a peer the requests it is waiting to send, sealed for the origin
//!     (framework/core/src/seal.rs). The peer cannot read or change them; if it can reach the origin it
//!     passes them on, and brings back what became of each, sealed for this node and signed
//!     by the origin. Any node may carry for any other: a carrier is trusted with nothing.
//!
//! And the operator may say that a node asks another node before it asks the origin: whoever is
//! in one building is then answered in one place, also while the building is cut off (first.rs).
//!
//! And two nodes that share nothing, somebody's own phone and a device the operator enrolled, can
//! deal with each other with no network at all: present.rs.
use crate::first::{counted_by, moving, Asker, First, CHANGES_HANDS, MEANWHILE, SOON};
use crate::present::{self, Done, Shows};
use crate::runtime::{run_of, now_ms, Exec, Inputs, Needs, Response};
use crate::sign::{self, Key};
use crate::store::{at_once, Counts, Db, Grant, Queued, Shared, Unsent, CARRIED_BYTES, TRIES};
use crate::times::{Measuring, Served};
use crate::together::OFFLINE;
use crate::told::{self, How, THERE};
use crate::waits::{Awaited, Within, WAITS};
use crate::machine;
use crate::os::{self, Condvar, Held, Instant, Mutex, RwLock, Turn};
use crate::seal;
use crate::outside::{run_after, Errand, Outward, Runs};
use crate::wire::{self, Wire};
use appd_core::after::{self, Owed, Ran, Run, AFTER};
use appd_core::browsers::HANDED_ON;
pub(crate) use appd_core::browsers::OURS;
use appd_core::carries::carries;
use appd_core::conditions;
use appd_core::counts::Counted;
use appd_core::data::{self, Asked, Asking};
use appd_core::entity::can_read;
use appd_core::follows::{self, follower, one_more, Follower};
use appd_core::merge::{self, Doc};
use appd_core::method::looks;
use appd_core::nodes::{self, newer, Enrolled, Holder, Taken, Written};
use appd_core::once::{self, Promised};
use appd_core::together::TOGETHER;
use appd_core::told::{came, Became, Told};
use appd_core::{replay, sequence, tools};
use appd_engine::Snapshot;
use serde_json::{json, Value};
use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::mpsc::Sender;
use std::sync::Arc;
use std::time::Duration;

/// For so long at a time a node makes the runs that are owed after changes, before it looks after everything else once more.
const FOLLOWS: Duration = Duration::from_millis(250);
/// What was sent to the origin and did not become anything is sent again after a second, and each time after twice as long,
/// up to a minute: what broke there, or on the way, may be whole again.
const AGAIN_MS: (u64, u64) = (1_000, 60_000);
/// How far apart two nodes' clocks may be for one to take the other's word as just said.
pub(crate) const CLOCK_SLACK_MS: u64 = 5 * 60_000;
/// How long somebody at this node waits for the origin before the node answers by itself. A line
/// that has gone dead says nothing: whoever waits for it to waits a minute. Nothing is done
/// twice if the origin was only slow (framework/core/src/once.rs). A building's line is better than a phone's.
pub(crate) const ENROLLED_WAITS: Duration = Duration::from_secs(4);
pub(crate) const DEVICE_WAITS: Duration = Duration::from_secs(10);
/// How long somebody at their own device waits for the origin to be told what was done there while it
/// was out of reach. When it takes longer, the device goes on by itself until that is done.
pub(crate) const TELLS: Duration = Duration::from_secs(4);
/// How many records an enrolled node asks for again each time though nothing was done to them
/// here and nobody looked at them, and how many it asks for in one request.
const ANEW: usize = 20;
const IN_ONE: usize = 200;
/// How much a change was given here that is sent to the origin by itself.
const IN_HEADERS: usize = 4 * 1024;
/// Of how many records it is known at most which copy was the last to be taken.
const TAKEN: usize = 5_000;
/// With a change it passes on a node asks for its copies of what that wrote, and says whether it is enrolled. They come behind the answer, in
/// the same body, and there it says how long the answer is (framework/host/src/edge.ts).
const COPIES: &str = "x-appd-copies";
/// How long the session that is read ahead with stands, before that of somebody who asks through
/// another node takes its place.
const SESSION_MS: u64 = 5 * 60_000;
const SESSION_HEADERS: [&str; 2] = ["authorization", "x-subject"];
/// Answers that are data, and not how something looks. What they are made of is copied here, so that this node can give the
/// same when it is cut off.
const DATA: [&str; 4] = ["application/json", "application/x-ndjson", "text/event-stream", "text/plain"];
fn is_data(kind: &str) -> bool {
    DATA.iter().any(|one| kind.starts_with(one))
}

#[derive(Clone, Debug)]
pub struct Config {
    /// Where the origin is: https://host, or http:// where the wire allows it (wire.rs).
    pub origin: String,
    pub app: String,
    /// The scopes the operator is about to enroll this node for: a node started with some
    /// says it is enrolled when it asks, and is refused until it is. Which it holds the origin says from
    /// then on (`Node::scopes`), whatever is here. None: nobody
    /// enrols it, and it is somebody's own (a phone with the application's app on it).
    pub scopes: Option<Vec<String>>,
    /// What this node calls itself when it asks the origin for what it should hold: the
    /// program it is part of and its version, "Library for iOS 2.3". The origin shows it to
    /// the operator and decides nothing by it.
    pub says: Option<String>,
    /// The operator's public key. With it, the node runs only what the operator's trust
    /// document vouches for: signed by a team it names, sent by the origin it names. Without
    /// it the node takes what the first origin it meets sends (for development).
    pub operator: Option<String>,
    /// It hands out pages: whoever comes to it may be a browser. A phone's own node, which draws what
    /// it shows itself, and a browser's, which has the page already, are not sent any.
    pub pages: bool,
    /// Other nodes this one can reach directly: where each takes what nodes say to it,
    /// "http://host:port/_mesh/{node}". None: the node is under the origin and nothing else.
    pub peers: Vec<String>,
    /// The nodes this one asks before the origin, in this order (first.rs), named the same way. Both
    /// have to be enrolled for a scope they share.
    pub first: Vec<String>,
    /// The file (PEM) of the only authority whose certificates this node believes. Without it:
    /// those this system trusts.
    pub authority: Option<String>,
    /// Plain HTTP to another machine is allowed. For development, and nothing else.
    pub plain: bool,
    /// The secret half of this node's key, from whoever keeps it better than a file does (a
    /// phone's keychain). It is not written down here. Without it, the node keeps its own.
    pub key: Option<String>,
    /// Everything is answered here, whether anybody can be reached or not, and what is done here is done: nothing of it is
    /// sent anywhere. The origin is asked for the application, and for newer versions of it, and for nothing else.
    pub alone: bool,
    /// For a node that is alone, and is to run before it ever had a connection: a file that its program brings along, which is
    /// what a host answers at `/{app}/_edge/bundle` to somebody's own device. The `origin` may be missing then (""): newer versions
    /// come with a newer version of the program.
    pub carried: Option<String>,
    /// A folder for caches, from whoever hands in a key as well: what was compiled is kept there (kept.rs).
    pub caches: Option<String>,
    /// What components said is remembered (remembered.rs). It is one person's: for a phone, and not for a computer that several people use in turn.
    pub remembers: bool,
}

impl Config {
    /// Nothing that is done here is anybody else's business (`alone`), as it is where its program brings the application along.
    pub fn on_its_own(&self) -> bool {
        self.alone || self.carried.is_some()
    }
    /// The operator enrolled this node, as far as it knows: see [`Config::scopes`].
    pub fn enrolled(&self) -> bool {
        self.scopes.is_some()
    }
}

/// How often a node that is on its own asks for a newer version of what it runs, while its program does. Nobody waits for one,
/// and there may be very many of them.
const NEWER: Duration = Duration::from_secs(60);
/// What whoever asks for a change is told that another node did, of which no more is known here than that.
const DONE_THERE: &str = "This was done already, where it cannot be asked for now. It is kept on this device as well, and what came of it is known when it is back online.";

/// An HTTP request as the node is handed it.
pub struct Incoming {
    pub method: String,
    /// "/{app}/{scope}/..." without the query.
    pub path: String,
    /// The query, without "?".
    pub query: String,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

impl Incoming {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.iter().find(|(n, _)| n.eq_ignore_ascii_case(name)).map(|(_, v)| v.as_str())
    }
    pub(crate) fn forms(&self) -> Forms<'_> {
        Forms { sent: self.header("content-type"), takes: self.header("accept"), told: self.header(follows::FOLLOWS) }
    }
    /// Whether the rest is asked for of an answer that goes on (follows.rs). Who asks and what they read was noted when it began.
    fn goes_on(&self) -> bool {
        self.header(follows::FOLLOWS).is_some()
    }
    /// The headers that say who is asking.
    pub(crate) fn session(&self) -> Value {
        Value::Object(self.headers.iter().filter(|(n, _)| SESSION_HEADERS.contains(&n.to_ascii_lowercase().as_str())).map(|(n, v)| (n.to_ascii_lowercase(), json!(v))).collect())
    }
}

/// What a request says of the forms things have: what its body is, and what answer it takes. And up to where whoever
/// asks was told, where that goes on.
#[derive(Clone, Copy, Default)]
pub(crate) struct Forms<'a> {
    pub sent: Option<&'a str>,
    pub takes: Option<&'a str>,
    pub told: Option<&'a str>,
}

impl<'a> Forms<'a> {
    /// Of a request that was kept: what its body is, is kept with it, beside who made it.
    pub(crate) fn of(headers: &'a Value) -> Forms<'a> {
        Forms { sent: headers["content-type"].as_str(), ..Forms::default() }
    }
    /// What is kept of a request's headers.
    pub(crate) fn with(self, session: &Value) -> Value {
        let mut kept = session.clone();
        if let Some(sent) = self.sent {
            kept["content-type"] = json!(sent);
        }
        kept
    }
}

/// The session a set of headers carries: the core's rule.
pub(crate) fn token_of(headers: &Value) -> String {
    data::token_of(headers["authorization"].as_str())
}

pub struct Node {
    pub name: String,
    pub config: Config,
    pub(crate) db: Shared,
    pub(crate) key: Key,
    pub(crate) exec: RwLock<Option<Arc<Exec>>>,
    kept: Option<Arc<machine::Kept>>,
    /// Someone has told this node to behave as if the origin were out of reach.
    pub(crate) forced_down: AtomicBool,
    /// The origin answered the last time it was asked.
    reachable: AtomicBool,
    /// Something else did, in its place: with which status. (That is of whichever was answered last, for whoever looks at the node.
    /// What became of one request its own answer says: several are under way at once.)
    instead: Mutex<Option<u16>>,
    /// The copy is behind: something was written at the origin through this node.
    pub(crate) dirty: AtomicBool,
    pub(crate) last_sync: AtomicU64,
    /// How often whoever used this node has left it (`leave`): what was asked for them before, and
    /// comes after, is not kept.
    left: AtomicU64,
    /// One request at a time runs here.
    pub(crate) serial: Turn,
    /// The copies here may lack something that was done already (`Db::lacked`), which `one` looks for: another node did it for whoever uses
    /// this one, or this node ended before it had done it again on copies that had come.
    pub(crate) lacking: AtomicBool,
    /// Changes made here, by name, that the origin may have made as well: it was asked for them and did not answer, or says that it is
    /// still at them. (On no disk: of what waits when a node starts nobody knows, until it is sent.)
    pub(crate) unsure: Mutex<BTreeSet<String>>,
    /// The changes that the origin is being asked for, each by a number of its own, and the last number there was; and word that one of them is
    /// answered, or done here (`passes`).
    passed_on: (Mutex<(u64, BTreeSet<u64>)>, Condvar),
    /// The changes somebody is being answered about, by name; and word that one of them is over.
    going: (Mutex<BTreeSet<String>>, Condvar),
    /// One catch-up at a time.
    catching_up: Turn,
    /// Whoever has this sends what waits: two at once would send the same request twice. Since when the
    /// origin is being told on somebody's own device (`tell_first`), and how much it was told of.
    sending: Turn,
    telling: Mutex<Option<Instant>>,
    sent: AtomicU64,
    /// How often this node took copies, and of each record the one it took last (framework/core/src/nodes.rs, `newer`).
    taken: Mutex<(u64, BTreeMap<String, Taken>)>,
    again: Mutex<Again>,
    pub(crate) how: How,
    pub(crate) wire: Wire,
    /// What this node asks systems outside (outside.rs).
    pub(crate) outward: Outward,
    /// The operator removed this node: it answers nothing, and has let go of what it had.
    removed: AtomicBool,
    /// What time it is at least, and since when: see `time`.
    clock: Mutex<(Instant, u64)>,
    watchers: Mutex<Vec<Sender<String>>>,
    /// The answers that go on here, by a number of their own, and whose each is (framework/core/src/follows.rs).
    following: Mutex<BTreeMap<u32, Option<String>>>,
    problem: Mutex<Option<String>>,
    /// What was asked and is not answered yet, by a number of its own, and whether that an answer is late was said (waits.rs).
    pub(crate) awaited: Mutex<BTreeMap<u64, Awaited>>,
    pub(crate) questions: AtomicU64,
    pub(crate) late: AtomicBool,
    /// Until when this node leaves the origin be, after catching up with it failed.
    pub(crate) rests: AtomicU64,
    /// Whose bundle and which generation was not taken here although its code came along, and how often in a row: see `turned_down`.
    declined: Mutex<(Value, u32)>,
    /// How often in a row catching up failed although somebody answered.
    failed: AtomicU32,
    /// How often somebody answered what this node asked, whatever it was that they said.
    answers: AtomicU64,
    /// The server this runs on was told to stop (`stops`).
    stopping: AtomicBool,
    forwarding: Turn,
    meshing: Turn,
    peers: RwLock<Vec<String>>,
    pub(crate) first: RwLock<Vec<Arc<First>>>,
    /// How often one of them answered or did not, and which of these was the last answer.
    pub(crate) asks: AtomicU64,
    pub(crate) answered: AtomicU64,
    /// Someone has told this node to behave as if no other node were in reach either.
    pub(crate) apart: AtomicBool,
    /// How often whoever is looking was told to look again.
    pub(crate) told: AtomicU64,
    /// One name for as long as this program runs, how often the origin has listed other nodes than before
    /// meanwhile, and what it was asked by them: each message is answered once (first.rs).
    pub(crate) since: String,
    lists: AtomicU64,
    pub(crate) heard_of: Mutex<BTreeMap<String, u64>>,
    last_mesh: AtomicU64,
    /// When it last asked whether anybody is at the origin at all, while it thought nobody was.
    pub(crate) last_probe: AtomicU64,
    /// When the origin last answered, in time for somebody who waits here.
    spoke: Mutex<Option<Instant>>,
    /// How many times it began to ask that because somebody was about to hear that something cannot be done here (`is_there_again`).
    looked: AtomicU64,
    /// What was run here every so often, and which time was the last (`wake`).
    woken: Mutex<BTreeMap<String, u64>>,
    /// How long the answers took that this node gave by itself (times.rs).
    pub(crate) measuring: Mutex<Measuring>,
}

/// What had happened here when somebody was asked for copies: who had left, what the origin had been told, and which copies had been taken.
struct Since {
    left: u64,
    sent: u64,
    taken: u64,
}

/// What was sent to the origin and is not settled: it waits here, and is sent again later on.
#[derive(Default)]
struct Again {
    /// Up to which of all that waits here (`Queued::seq`) that is so. What comes after it is new, and sent at once.
    tried: i64,
    /// When it is sent again, and how long that was put off.
    at: u64,
    after: u64,
    /// Why it was not settled the last time.
    why: Option<String>,
}

/// What waits here, while it is sent, by the places it has among all that does.
pub(crate) struct Sending {
    /// Still to be sent.
    pub(crate) todo: BTreeSet<usize>,
    going: usize,
    /// Those after it wait for it no longer.
    pub(crate) over: Vec<bool>,
    /// Why one of them did not become anything, and why nobody knows what became of one: then no other is sent now.
    why: Option<String>,
    lost: Option<String>,
}

/// Whoever has this is the only one working on a change, or on several. Dropped, the next may.
pub(crate) struct Alone<'a> { node: &'a Node, ids: Vec<String> }
impl Drop for Alone<'_> {
    fn drop(&mut self) {
        self.node.going.0.lock().unwrap_or_else(|e| e.into_inner()).retain(|id| !self.ids.contains(id));
        self.node.going.1.notify_all();
    }
}

/// As long as somebody has this, nobody knows whether the origin did what it was asked for (`Node::passes`).
pub(crate) struct Passes<'a> { node: &'a Node, number: u64 }
impl Drop for Passes<'_> {
    fn drop(&mut self) {
        self.node.passed_on.0.lock().unwrap_or_else(|e| e.into_inner()).1.remove(&self.number);
        self.node.passed_on.1.notify_all();
    }
}

pub(crate) struct Answered {
    pub(crate) status: u16,
    pub(crate) headers: Vec<(String, String)>,
    pub(crate) body: Vec<u8>,
}

/// No answer. `sent`: the origin may have heard what was asked, and may have done it.
/// `moves`: a node that is asked first is there, and between two of its machines (first.rs).
/// `elsewhere`: something else answered this in the origin's place. `there`: and the origin is there, so it was only this.
/// `ours`: it was the certificate that is shown there, and with another one there may be an answer.
pub(crate) struct Lost {
    pub(crate) why: String,
    pub(crate) sent: bool,
    pub(crate) moves: bool,
    pub(crate) elsewhere: bool,
    pub(crate) there: bool,
    pub(crate) ours: bool,
}
impl Lost {
    pub(crate) fn new(why: impl Into<String>, sent: bool) -> Lost {
        Lost { why: why.into(), sent, moves: false, elsewhere: false, there: false, ours: false }
    }
}

impl Answered {
    pub(crate) fn header(&self, name: &str) -> Option<&str> {
        self.headers.iter().find(|(n, _)| n.eq_ignore_ascii_case(name)).map(|(_, v)| v.as_str())
    }
    pub(crate) fn json(&self) -> Value {
        serde_json::from_slice(&self.body).unwrap_or(Value::Null)
    }
    /// The copies that came behind it, and how long it is itself.
    fn copies(&self) -> Option<(usize, Value)> {
        let long = self.header(COPIES)?.parse::<usize>().ok()?.min(self.body.len());
        Some((long, serde_json::from_slice(&self.body[long..]).unwrap_or(Value::Null)))
    }
}

/// As it came.
impl From<Answered> for Response {
    fn from(answer: Answered) -> Response {
        let content_type = answer.header("content-type").unwrap_or("application/json").to_string();
        let headers = answer.headers.into_iter().filter(|(name, _)| name.starts_with("x-") || HANDED_ON.contains(&name.as_str())).collect();
        Response { status: answer.status, content_type, body: answer.body, headers }
    }
}

impl Node {
    /// Make a node, or open the one already stored under this name: its key and what it last
    /// ran are kept, so a device that starts with no connection starts with what it had.
    pub fn open(name: &str, config: Config, data: Option<&str>) -> Result<Arc<Node>, String> {
        let alone = config.on_its_own();
        if config.carried.is_none() || !config.origin.is_empty() {
            wire::may(&config.origin, config.plain)?;
        }
        let wire = Wire::new(config.authority.as_deref())?;
        let path = data.map(|dir| format!("{dir}/{name}.sqlite"));
        let db = Db::open(path.as_deref()).map_err(|e| e.to_string())?;
        let key = sign::own_key(&db, config.key.as_deref(), data.map(|dir| format!("{dir}/{name}.key")))?;
        // What the origin signed for another key is no use with this one: the storage of one
        // device put back on another, say.
        if db.meta("self").is_some_and(|had| had != key.public()) {
            db.forget_vouching();
        }
        db.set_meta("self", &key.public());
        // (Alone, it has handed nothing in anywhere, and goes by the key that it knows, whatever the address: the program's next version may say another.)
        let moved = !alone && db.meta("origin").is_some_and(|origin| origin != config.origin);
        if moved || db.meta("app").is_some_and(|app| app != config.app) {
            return Err(format!("node \"{name}\" is already enrolled with another application or origin; it keeps what it has"));
        }
        db.set_meta("app", &config.app);
        db.set_meta("origin", &config.origin);
        // The peers it was last told of are kept; being told again replaces them.
        let peers = if config.peers.is_empty() { db.meta("peers").and_then(|p| serde_json::from_str(&p).ok()).unwrap_or_default() } else { config.peers.clone() };
        db.set_meta("peers", &json!(peers).to_string());
        let first: Vec<String> = if config.first.is_empty() { db.meta("first").and_then(|f| serde_json::from_str(&f).ok()).unwrap_or_default() } else { config.first.clone() };
        db.set_meta("first", &json!(first).to_string());
        let removed = db.meta("removed").is_some();
        if removed {
            // It may have been stopped halfway through letting go.
            db.let_go()?;
        }
        let latest = db.meta("latest").and_then(|at| at.parse().ok()).unwrap_or(0);
        let reachable = !alone;
        // (Only beside a key that is no file here: kept.rs.)
        let kept = config.caches.as_deref().filter(|_| config.key.is_some()).and_then(|caches| machine::kept(caches, name, &key));
        if let Some(kept) = kept.as_ref().filter(|_| removed) {
            kept.nothing();
        }
        let unsure = Mutex::new(db.waiting().into_iter().map(|q| q.id).collect());
        let node = Arc::new(Node {
            name: name.to_string(), config, db: Arc::new(Held::new(db)), key, kept, exec: RwLock::new(None), forced_down: AtomicBool::new(false), reachable: AtomicBool::new(reachable), instead: Mutex::new(None),
            dirty: AtomicBool::new(reachable), last_sync: AtomicU64::new(if alone { now_ms() } else { 0 }), how: Default::default(), awaited: Default::default(), questions: Default::default(), late: Default::default(), left: AtomicU64::new(0), serial: Turn::default(), lacking: AtomicBool::new(true), unsure, passed_on: Default::default(), going: Default::default(), catching_up: Turn::default(), sending: Turn::default(), telling: Mutex::new(None), sent: AtomicU64::new(0), taken: Mutex::default(), again: Mutex::default(), wire, outward: Outward::default(), removed: AtomicBool::new(removed), clock: Mutex::new((Instant::now(), latest)), watchers: Mutex::new(Vec::new()), following: Mutex::default(), problem: Mutex::new(None), rests: AtomicU64::new(0), declined: Default::default(), failed: Default::default(), answers: Default::default(), stopping: AtomicBool::new(false), forwarding: Turn::default(), meshing: Turn::default(), peers: RwLock::new(peers), first: RwLock::new(first.into_iter().map(|url| Arc::new(First::new(url))).collect()), asks: AtomicU64::new(0), answered: AtomicU64::new(0), apart: AtomicBool::new(false), told: AtomicU64::new(0), since: sign::uuid(), lists: AtomicU64::new(0), heard_of: Mutex::default(), last_mesh: AtomicU64::new(0), last_probe: AtomicU64::new(0), spoke: Mutex::new(None), looked: AtomicU64::new(0), woken: Mutex::default(), measuring: Mutex::default(),
        });
        if !removed {
            node.load();
        }
        node.unpack()?;
        Ok(node)
    }

    /// What time it is, for what the origin's word lasts: never earlier than it was before,
    /// whatever this machine's clock is set to.
    pub(crate) fn time(&self) -> u64 {
        let (since, latest) = *self.clock.lock().unwrap();
        now_ms().max(latest + since.elapsed().as_millis() as u64)
    }

    /// Why this node answers nothing by itself, if it does not: the operator removed it, or it
    /// was enrolled and has not reached the origin for as long as it may go without.
    pub(crate) fn shut(&self) -> Option<Response> {
        if self.removed.load(Ordering::SeqCst) {
            return Some(Response::error(403, "REMOVED", "this device was removed from the application by its operator"));
        }
        (self.config.enrolled() && self.exec.read().unwrap().is_some() && self.enrolment().is_none())
            .then(|| Response::error(503, "LOCKED", "this device has not been connected for too long: it opens again once it has").with("x-appd-offline", "true"))
    }

    /// Is this the origin's word that the operator removed this node? Said just now, about this
    /// one: then it lets go of everything at once, but for what was done here and not sent yet.
    pub(crate) fn told_removed(&self, answer: &Answered) {
        let said = answer.json();
        let gone = &said["gone"];
        let (Some(payload), Some(origin), Some(signature)) = (gone["payload"].as_str(), gone["key"].as_str(), gone["signature"].as_str()) else { return };
        let word: Value = serde_json::from_str(payload).unwrap_or(Value::Null);
        let mine = word["app"] == json!(self.config.app) && word["node"] == json!(self.key.public()) && word["at"].as_u64().is_some_and(|at| now_ms().abs_diff(at) <= CLOCK_SLACK_MS);
        if !mine || self.removed.load(Ordering::SeqCst) || !sign::verify(origin, &sign::gone_message(payload), signature) || !self.trusts_origin(&self.db.lock(), origin) {
            return;
        }
        self.removed.store(true, Ordering::SeqCst);
        *self.exec.write().unwrap() = None;
        // (Whatever is being answered here ends first; nothing new begins.)
        let _one = self.serial.take();
        let db = self.db.lock();
        db.set_meta("removed", &word["at"].to_string());
        if let Err(e) = db.let_go() {
            *self.problem.lock().unwrap() = Some(format!("this device was removed, and what it had could not all be deleted: {e}"));
        }
        if let Some(kept) = &self.kept {
            kept.nothing();
        }
        drop(db);
        self.tell();
    }

    pub fn key(&self) -> String {
        self.key.public()
    }

    /// Say which other nodes this one can reach directly.
    pub fn set_peers(&self, peers: Vec<String>) {
        self.db.lock().set_meta("peers", &json!(peers).to_string());
        *self.peers.write().unwrap() = peers;
    }

    /// The origin can be reached from here, as far as this node knows. (It is nothing to one that is on its own.)
    pub fn reaches(&self) -> bool {
        !self.config.on_its_own() && !self.forced_down.load(Ordering::SeqCst) && self.reachable.load(Ordering::SeqCst)
    }

    /// Somebody else answers, and this node does not have to by itself: the origin, or a node that
    /// is asked first.
    pub fn online(&self) -> bool {
        self.leaning() || self.reaches()
    }
    /// What people here see of that: "down" is that this device decides by itself, and keeps what they do. Where a node that is
    /// asked first takes it, whatever that one reaches, nothing is different for them from the origin being there. On
    /// their own device, "up" is that the origin has heard of what they did as well.
    pub(crate) fn link(&self) -> &'static str {
        if self.config.on_its_own() || self.is_a_server() || self.online() && (self.config.enrolled() || !self.tells_now()) { "up" } else { "down" }
    }
    /// It is no device of anybody's, but an edge server that the operator enrolled: whoever is answered by it has reached the node that is asked first.
    fn is_a_server(&self) -> bool {
        os::server() && self.config.enrolled()
    }

    /// Behave as if the origin were out of reach, or stop doing so. `apart`: and every other node. It holds while this runs, and is
    /// written down nowhere: started anew, a node asks the origin again and sends what is waiting.
    pub fn force(&self, up: bool, apart: bool) {
        self.forced_down.store(!up, Ordering::SeqCst);
        self.apart.store(!up && apart, Ordering::SeqCst);
        if up {
            self.reachable.store(true, Ordering::SeqCst);
            self.dirty.store(true, Ordering::SeqCst);
            self.put_nothing_off();
        }
        self.tell();
    }

    /// The origin's own watch of something: see `wire`.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn watches(&self, path: &str, wait: Duration) -> Result<tungstenite::WebSocket<wire::Stream>, String> {
        self.wire.watch(&self.config.origin, path, wait)
    }

    fn generation(&self) -> u64 {
        self.exec.read().unwrap().as_ref().map(|e| e.generation).unwrap_or(0)
    }

    /// Tell every open client that what it shows may have changed.
    pub fn tell(&self) {
        self.told.fetch_add(1, Ordering::SeqCst);
        let message = json!({ "link": self.link() }).to_string();
        self.watchers.lock().unwrap().retain(|w| w.send(message.clone()).is_ok());
    }
    pub fn watch(&self, sender: Sender<String>) {
        self.watchers.lock().unwrap().push(sender);
    }

    // ------------------------------------------------------------------ talking to the origin

    pub(crate) fn send(&self, method: &str, path: &str, headers: &[(String, String)], body: &[u8]) -> Result<Answered, String> {
        self.ask(method, path, headers, body, self.by_itself(WAITS)).map_err(|lost| lost.why)
    }
    /// Whether the origin is there for this node's application: asked while it was not, before
    /// anything that takes long. Its own address, so that the process its application lives in
    /// answers, and not any other: while that one is moving, another cell's would say yes.
    fn there(&self) -> bool {
        self.is_there(THERE.into())
    }
    pub(crate) fn is_there(&self, within: Within) -> bool {
        let began = Instant::now();
        let is = self.its(self.wire.request("GET", &format!("{}/{}/_health", self.config.origin, self.config.app), &[], &[], within)).is_ok();
        is && { self.spoke_in_time(within, began); true }
    }
    /// The origin answered what it was asked then. Was that in time? (One that came later than anybody here waits for it says that the
    /// origin can be told, and not that it can be asked.)
    fn spoke_in_time(&self, within: Within, asked: Instant) -> bool {
        let in_time = !within.by_itself || asked.elapsed() < THERE;
        if in_time {
            *self.spoke.lock().unwrap() = Some(Instant::now());
        }
        in_time
    }
    /// Has it answered anything since then? Then it is there, whatever became of one question.
    fn spoke_since(&self, then: Instant) -> bool {
        self.spoke.lock().unwrap().is_some_and(|at| at > then)
    }
    /// From here on the node answers by itself.
    pub(crate) fn is_gone(&self) {
        if self.reachable.swap(false, Ordering::SeqCst) {
            self.how.anew();
            self.tell();
        }
    }
    /// The origin can be told again. What this node did meanwhile, and what changed there, is caught up next.
    pub(crate) fn is_back(&self) {
        self.put_nothing_off();
        self.failed.store(0, Ordering::SeqCst);
        self.dirty.store(true, Ordering::SeqCst);
    }
    /// The origin was out of reach. Whether it is there now.
    fn finds_it(&self) -> bool {
        if self.there() && !self.reachable.swap(true, Ordering::SeqCst) {
            self.is_back();
            self.tell();
        }
        self.reaches()
    }
    /// The same, for somebody who wants what cannot be done here, before they are told so. What was so a moment ago says little: a phone takes an
    /// app's connection away while another app is in front of it, and gives it back together with the app. (However many want to know, it
    /// is asked once: whoever finds it being asked goes by that, if it began after they came. `since`: how many times it had been asked then.)
    fn is_there_again(&self, since: u64) -> bool {
        if self.config.on_its_own() || self.forced_down.load(Ordering::SeqCst) || self.leaves() {
            return false;
        }
        let _one = self.alone(&["/_health".into()]);
        if self.reaches() || self.looked.load(Ordering::SeqCst) > since {
            return self.reaches();
        }
        self.looked.fetch_add(1, Ordering::SeqCst);
        self.finds_it()
    }
    /// Whether the origin can be reached, asked now if that is only what was so when something was last asked there: as long as others
    /// answer first, nobody finds out that it has gone. (Once a second, however many want to know.)
    pub(crate) fn still_reaches(&self) -> bool {
        let now = now_ms();
        if self.reaches() && now.saturating_sub(self.last_probe.load(Ordering::SeqCst)) >= 1_000 {
            self.last_probe.store(now, Ordering::SeqCst);
            let began = Instant::now();
            if !self.there() && !self.spoke_since(began) {
                self.is_gone();
            }
        }
        self.reaches()
    }
    /// The origin's own answer, or none. Whatever stands where it should be answers as well: a page to sign in at, a
    /// proxy that does not let something through, a balancer with nobody behind it, a page that says when everything
    /// is back. That says nothing of what was asked, whatever its status is; what appd answers says that it does. (And an
    /// origin that cannot reach what it needs says that it is away.)
    fn its(&self, answer: Result<Answered, Lost>) -> Result<Answered, Lost> {
        let instead = answer.as_ref().ok().filter(|answer| answer.header(OURS.0).is_none()).map(|answer| answer.status);
        *self.instead.lock().unwrap() = instead;
        match answer {
            // (Whoever it was may have passed on what was asked.)
            Ok(answer) if instead.is_some() => Err(Lost { elsewhere: true, ..Lost::new(elsewhere(answer.status), true) }),
            Ok(answer) if answer.header("x-appd-away").is_some() => Err(Lost::new(format!("the origin is not there (HTTP {})", answer.status), true)),
            Ok(answer) => Ok(answer),
            Err(lost) => Err(Lost { why: format!("the origin could not be reached: {}", lost.why), ..lost }),
        }
    }
    /// Ask the nodes this one asks first, and then the origin.
    pub(crate) fn ask(&self, method: &str, path: &str, headers: &[(String, String)], body: &[u8], within: Within) -> Result<Answered, Lost> {
        let first = !self.first.read().unwrap().is_empty();
        let none = match self.ask_first(method, path, headers, body, within) {
            Ok(answer) => {
                self.answers.fetch_add(1, Ordering::SeqCst);
                if answer.status == 403 {
                    self.told_removed(&answer);
                }
                return Ok(answer);
            }
            Err(none) => none,
        };
        let (heard, moves) = (none.sent, none.moves);
        // (Where others are asked first, whether the origin is there is found out beside this: `tick`.)
        if first && none.owes {
            return Err(Lost { moves, ..Lost::new("the node this one asks first changes hands, and has yet to tell the origin what it decided", heard) });
        }
        if first && !self.reaches() && !(within.by_itself && self.how.slowly()) {
            return Err(Lost { moves, ..Lost::new("neither the origin nor a node this one asks first can be reached", heard) });
        }
        self.ask_origin(method, path, headers, body, within).map_err(|lost| Lost { sent: lost.sent || heard, moves, ..lost })
    }
    pub(crate) fn ask_origin(&self, method: &str, path: &str, headers: &[(String, String)], body: &[u8], within: Within) -> Result<Answered, Lost> {
        if self.forced_down.load(Ordering::SeqCst) {
            return Err(Lost::new("this node is cut off from the origin", false));
        }
        let within = within.left();
        if within.whole.is_zero() {
            return Err(Lost::new("whoever asked this node waits no longer", false));
        }
        let (_awaits, began) = (self.awaits("the origin", path, headers), Instant::now());
        let answer = self.wire.request(method, &format!("{}{}", self.config.origin, path), headers, body, within);
        // (Nobody said no, neither the origin nor this machine.)
        let silent = answer.as_ref().is_err_and(|lost| lost.sent);
        let answer = self.its(answer);
        if within.by_itself && !self.leaves() {
            self.how.took(within, began.elapsed(), answer.is_ok());
        }
        match answer {
            Ok(answer) => {
                if self.spoke_in_time(within, began) {
                    self.reachable.store(true, Ordering::SeqCst);
                }
                self.answers.fetch_add(1, Ordering::SeqCst);
                if answer.status == 403 {
                    self.told_removed(&answer);
                }
                Ok(answer)
            }
            // Nobody waited for it any longer: that says nothing of the origin.
            Err(lost) if self.leaves() => Err(lost),
            Err(lost) => {
                // Something else answered: is that so for all that is asked, or did it only not let this one through?
                // (Whoever has time to wait for an answer has it for this one.)
                let there = lost.elsewhere && self.is_there(if within.by_itself { self.by_itself(THERE) } else { THERE.into() });
                // (Others that were asked at the same time may have been answered: then it is there, and only this one got no answer.)
                if !there && !(silent && self.spoke_since(began)) {
                    self.is_gone();
                }
                Err(Lost { there, ..lost })
            }
        }
    }

    /// The headers that prove a request is from this node, as it is.
    pub(crate) fn as_node(&self, path: &str, body: &str) -> Vec<(String, String)> {
        let time = now_ms();
        vec![
            ("x-appd-node".into(), self.key.public()),
            ("x-appd-time".into(), time.to_string()),
            ("x-appd-signature".into(), self.key.sign(&sign::node_message(time, "POST", path, body.as_bytes()))),
            ("content-type".into(), "application/json".into()),
        ]
    }
    /// Ask the origin for something as this node: signed, all of it.
    pub(crate) fn asks(&self, path: &str, body: &str, within: impl Into<Within>) -> Result<Answered, String> {
        self.goes_on()?;
        self.ask("POST", path, &self.as_node(path, body), body.as_bytes(), self.by_itself(within)).map_err(|lost| lost.why)
    }

    // ------------------------------------------------------------------ the bundle

    /// What this node last ran, from its own storage: a node that starts cut off starts here.
    fn load(&self) {
        let (snapshot, generation) = {
            let db = self.db.lock();
            (db.meta("snapshot"), db.meta("generation").and_then(|g| g.parse::<u64>().ok()).unwrap_or(0))
        };
        let said = |what: &str| self.db.lock().meta(what);
        let holder = Holder {
            // What the operator said last, and before the origin was ever asked what it was started with.
            scopes: self.config.scopes.clone().map(|first| said("scopes").and_then(|scopes| serde_json::from_str(&scopes).ok()).unwrap_or(first)),
            held: said("held").and_then(|held| serde_json::from_str(&held).ok()).unwrap_or_default(),
            asks: said("asks").and_then(|asks| serde_json::from_str(&asks).ok()).unwrap_or_default(),
        };
        let Some(snapshot) = snapshot.and_then(|text| serde_json::from_str::<Snapshot>(&text).ok()) else { return };
        match Exec::new(&self.config.app, holder, &self.key.public(), generation, snapshot, self.db.clone(), self.kept.clone(), self.config.remembers, self.outward.own.clone()) {
            Ok(exec) => self.begin(exec, false),
            Err(e) => *self.problem.lock().unwrap() = Some(e),
        }
    }

    /// This is what runs here from now on. `there`: the origin sent it just now.
    fn begin(&self, exec: Exec, there: bool) {
        let exec = Arc::new(exec);
        *self.exec.write().unwrap() = Some(exec.clone());
        exec.go_on(there);
    }

    /// The application that this node's program brings along: taken as the origin's bundle is, whenever it is another than the one
    /// taken last. What was done with the one before stays. (Where there is an origin, a newer version may have come from there
    /// since. The program's counts if it is newer still, or signed with another key: whoever made the program answers for that.)
    fn unpack(&self) -> Result<(), String> {
        let Some(file) = &self.config.carried else { return Ok(()) };
        let text = std::fs::read_to_string(file).map_err(|e| format!("the application this node carries cannot be read: {e}"))?;
        let digest = sign::sha256hex(text.as_bytes());
        if self.exec.read().unwrap().is_some() && self.db.lock().meta("unpacked").as_ref() == Some(&digest) {
            return Ok(());
        }
        let (bundle, signer) = signed(&serde_json::from_str(&text).map_err(|e| format!("the application this node carries is not JSON: {e}"))?)?;
        let had = Some(self.generation()).filter(|_| !self.config.origin.is_empty() && self.exec.read().unwrap().is_some() && self.db.lock().meta("origin-key").as_ref() == Some(&signer));
        if had.is_none_or(|had| bundle["generation"].as_u64().unwrap_or(0) > had) {
            self.take(&bundle, &signer, true)?;
        }
        self.db.lock().set_meta("unpacked", &digest);
        Ok(())
    }

    /// What this node is to run on its own, for the first time or because there is a newer version. Where nobody can be asked, or
    /// what comes cannot run here, it goes on with what it has, and asks again: soon, and each time later, up to `NEWER`. With
    /// nothing to run yet somebody waits for it, so it is always soon.
    fn newer(&self) -> Result<(), String> {
        if self.config.origin.is_empty() {
            return Ok(());
        }
        let _one = self.catching_up.take();
        let runs = || self.exec.read().unwrap().as_ref().map(Arc::as_ptr);
        let (had, out, now) = (runs(), self.bundle(), now_ms());
        let since = now.saturating_sub(self.last_sync.load(Ordering::SeqCst));
        let wait = if runs().is_none() { 3_000 } else if out.is_ok() { NEWER.as_millis() as u64 } else { since.clamp(5_000, NEWER.as_millis() as u64) };
        if out.is_ok() {
            self.last_sync.store(now, Ordering::SeqCst);
        }
        self.rests.store(now + about(wait).max(self.turned_down()), Ordering::SeqCst);
        *self.problem.lock().unwrap() = out.clone().err();
        if runs() != had {
            self.tell();
        }
        out
    }

    /// Ask the origin for the composition and the code embedded here.
    pub fn bundle(&self) -> Result<(), String> {
        // What it says of itself goes with what it asks, and is signed with it: that the operator
        // enrolled it, where it believes so, and what it calls itself. And who is using it: what
        // it is given may depend on that.
        let body = {
            let db = self.db.lock();
            let whole = self.exec.read().unwrap().is_some();
            // (On its own, it says nothing of whoever is using it.)
            let sessions = if self.config.on_its_own() { BTreeMap::new() } else { db.sessions().into_iter().collect::<BTreeMap<_, _>>() };
            let mut body = json!({
                "enrolled": self.config.enrolled(), "says": self.config.says, "pages": self.config.pages, "have": whole.then(|| self.generation()), "listed": db.meta("listed").filter(|_| whole),
                "known": db.digests(), "sessions": sessions,
            });
            // (That it holds other scopes from now on may be all that there is to tell it: nothing may run there yet.)
            if let Some(scopes) = self.scopes().filter(|_| whole) {
                body["scopes"] = json!(scopes);
            }
            // What an operator has to see to there, who sees it at the origin as well.
            if let Some(problem) = self.outward.problem().filter(|_| self.config.enrolled()) {
                body["problem"] = json!(problem);
            }
            body.to_string()
        };
        let within = Within::for_much(body.len(), self.exec.read().unwrap().is_none());
        let answer = self.asks(&format!("/{}/_edge/bundle", self.config.app), &body, within)?;
        let envelope = answer.json();
        if answer.status != 200 {
            return Err(format!("the origin refused this node its bundle: {}", envelope["error"]["message"].as_str().unwrap_or("no reason given")));
        }
        if envelope["current"] == json!(true) {
            return Ok(());
        }
        let out = signed(&envelope).and_then(|(bundle, signer)| self.take(&bundle, &signer, false));
        let bundle: Value = if out.is_err() { envelope["payload"].as_str().and_then(|text| serde_json::from_str(text).ok()).unwrap_or_default() } else { Value::Null };
        let whole = bundle["artifacts"].as_array().is_some_and(|all| all.iter().any(|one| one["wasm"].is_string()));
        let (which, mut declined) = (json!([envelope["key"], bundle["generation"]]), self.declined.lock().unwrap());
        *declined = if !whole { Default::default() } else if declined.0 == which { (which, declined.1 + 1) } else { (which, 1) };
        out
    }

    /// The scopes the operator enrolled this node for, as far as it has heard. None: nobody did.
    fn scopes(&self) -> Option<Vec<String>> {
        self.exec.read().unwrap().as_ref().and_then(|exec| exec.holder.scopes.clone()).or_else(|| self.config.scopes.clone())
    }

    /// For how long the origin is not asked for a bundle, because of what came the last times. Where one is refused before its code
    /// is kept (another key signed it, say), all of the code comes again with each question, for nothing as long as the origin has
    /// nothing else. So from the second time on about a minute goes by, and twice as long each time, up to an hour. Another
    /// generation begins anew, and so does the program when it is started. What only cannot run here is kept: nearly nothing
    /// comes the next time, and it is asked for as ever.
    fn turned_down(&self) -> u64 {
        let times = self.declined.lock().unwrap().1;
        if times < 2 { 0 } else { about((60_000 << (times - 2).min(6)).min(3_600_000) * 2 / 3) }
    }

    /// Check everything about a bundle that can be checked, and only then run it. `origin`: the key it is signed with.
    /// `brought`: this node's program brought it along.
    pub(crate) fn take(&self, bundle: &Value, origin: &str, brought: bool) -> Result<(), String> {
        if bundle["app"] != json!(self.config.app) || bundle["scopes"].is_null() == self.config.enrolled() {
            return Err("the bundle is for another application, or for a node the origin takes for another than this one is".into());
        }
        let mut db = self.db.lock();

        // Whose word is this? With an operator's key: the origin and the teams the operator's
        // trust document names, and nobody else. Without: the first origin met, from then on.
        let mut teams: Option<Vec<String>> = None;
        match &self.config.operator {
            Some(operator) => {
                let trust = &bundle["trust"];
                let text = trust["payload"].as_str().ok_or("this node runs only what its operator vouches for, and the application has no trust document")?;
                if trust["signer"] != json!(operator) || !sign::verify(operator, &sign::trust_message(text), trust["signature"].as_str().unwrap_or("")) {
                    return Err("the trust document is not signed by this node's operator".into());
                }
                let doc: Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
                if doc["app"] != json!(self.config.app) || doc["origin"] != json!(origin) {
                    return Err("the operator's trust document names another application or another origin than the one that sent this".into());
                }
                let version = doc["version"].as_u64().unwrap_or(0);
                if db.meta("trust-version").and_then(|v| v.parse::<u64>().ok()).is_some_and(|had| version < had) {
                    return Err(format!("the trust document is older (version {version}) than one this node has already taken"));
                }
                db.set_meta("trust-version", &version.to_string());
                db.set_meta("origin-key", origin);
                teams = Some(doc["teams"].as_object().map(|t| t.values().filter_map(|k| k.as_str().map(str::to_string)).collect()).unwrap_or_default());
            }
            None => match db.meta("origin-key") {
                // (What came with the program is the program's: whoever signed that one answers for it, and for what comes after it.)
                Some(pinned) if pinned != origin && !brought => return Err("the origin's key is not the one this node first met".into()),
                _ => db.set_meta("origin-key", origin),
            },
        }

        // Never go back: an old bundle, however validly signed, may be one with a known hole.
        let generation = bundle["generation"].as_u64().unwrap_or(0);
        if !brought && db.meta("generation").and_then(|g| g.parse::<u64>().ok()).is_some_and(|had| generation < had) {
            return Err(format!("the bundle is older (generation {generation}) than what this node already runs"));
        }

        let mut wanted = Vec::new();
        for artifact in bundle["artifacts"].as_array().cloned().unwrap_or_default() {
            let (name, version, digest, manifest) = (artifact["name"].as_str().unwrap_or(""), artifact["version"].as_str().unwrap_or(""), artifact["digest"].as_str().unwrap_or(""), artifact["manifest"].as_str().unwrap_or(""));
            let wasm = match artifact["wasm"].as_str() {
                Some(text) => sign::unb64(text).ok_or_else(|| format!("{name}@{version} did not arrive whole"))?,
                None => db.artifact(digest).ok_or_else(|| format!("{name}@{version} was not sent, and this node does not have it"))?,
            };
            // Its digest is worked out as the origin does it: the rule is the core's.
            if sign::digest(manifest, &wasm) != digest {
                return Err(format!("{name}@{version} is not what its digest says"));
            }
            let said: Value = serde_json::from_str(manifest).map_err(|e| e.to_string())?;
            if said["name"] != json!(name) || said["version"] != json!(version) {
                return Err(format!("{name}@{version} carries the manifest of something else"));
            }
            if let Some(teams) = &teams {
                let signer = artifact["signer"].as_str().unwrap_or("");
                if !teams.iter().any(|t| t == signer) || !sign::verify(signer, &sign::artifact_message(name, version, manifest, &wasm), artifact["signature"].as_str().unwrap_or("")) {
                    return Err(format!("{name}@{version} is not signed by a team this node's operator trusts"));
                }
            }
            db.put_artifact(digest, manifest, &wasm);
            wanted.push(digest.to_string());
        }
        let snapshot: Snapshot = serde_json::from_value(bundle["snapshot"].clone()).map_err(|e| format!("the bundle's composition is unreadable: {e}"))?;
        let held: conditions::Held = serde_json::from_value(bundle["held"].clone()).map_err(|e| format!("what the bundle says holds for this node is unreadable: {e}"))?;
        // (An origin that knows of none names none.)
        let asks: Vec<String> = serde_json::from_value(bundle["asks"].clone()).unwrap_or_default();
        // Which scopes it holds is the operator's to say, whatever it was started with, and they may say otherwise at any time.
        let scopes: Option<Vec<String>> = serde_json::from_value(bundle["scopes"].clone()).map_err(|e| format!("which scopes this node is enrolled for is unreadable: {e}"))?;
        let holder = Holder { scopes, held, asks };
        let made = || Exec::new(&self.config.app, holder.clone(), &self.key.public(), generation, snapshot.clone(), self.db.clone(), self.kept.clone(), self.config.remembers, self.outward.own.clone());
        // Where nobody else answers, what cannot run here is not taken while something runs, which goes on.
        let mut tried = None;
        if self.config.on_its_own() && !brought && self.exec.read().unwrap().is_some() {
            drop(db);
            let exec = made()?;
            exec.prepare();
            if let Some(why) = exec.unfit.lock().unwrap().first() {
                return Err(format!("the newer version cannot run here: {why}"));
            }
            tried = Some(exec);
            db = self.db.lock();
        }
        db.set_meta("snapshot", &bundle["snapshot"].to_string());
        db.set_meta("generation", &generation.to_string());
        // What is sealed for the origin is sealed with this: it is in what the origin has signed.
        db.set_meta("origin-seal", bundle["seal"].as_str().unwrap_or(""));
        db.set_meta("verified", if teams.is_some() { "true" } else { "false" });
        // The other nodes the operator enrolled for a scope this one holds: the origin's word.
        let nodes = bundle["nodes"].to_string();
        if db.meta("nodes").as_ref() != Some(&nodes) || db.meta("removed").is_some() {
            self.lists.fetch_add(1, Ordering::SeqCst);
        }
        db.set_meta("nodes", &nodes);
        db.set_meta("held", &json!(holder.held).to_string());
        db.set_meta("asks", &json!(holder.asks).to_string());
        db.set_meta("scopes", &json!(holder.scopes).to_string());
        db.set_meta("listed", bundle["listed"].as_str().unwrap_or(""));
        // Given something again: the operator enrolled it anew.
        db.unset_meta("removed");
        drop(db);
        let exec = tried.map_or_else(made, Ok)?;
        if self.exec.read().unwrap().is_some() {
            // Until all of it is ready, what runs goes on: nobody waits because there is something new.
            exec.prepare();
        }
        // (Where nobody else answers, somebody may be waiting for their first page.)
        self.begin(exec, !brought && !self.config.on_its_own());
        // (Now, and not before: what ran until here may still have had to compile some of what is gone.)
        self.db.lock().keep_artifacts(&wanted);
        self.removed.store(false, Ordering::SeqCst);
        Ok(())
    }

    // ------------------------------------------------------------------ who is asking

    /// The name a session's grant is kept under: the session, and in a scope where nobody says who
    /// people are, whoever the request says it is from as well.
    pub(crate) fn granted_as(&self, scope: &str, headers: &Value) -> String {
        let stated = self.exec.read().unwrap().as_ref().is_some_and(|exec| exec.identity(scope).is_none()).then(|| headers["x-subject"].as_str()).flatten();
        let token = token_of(headers);
        sign::sha256hex(stated.map_or(token.clone(), |who| format!("{token}\n{who}")).as_bytes())
    }

    /// Ask the origin who a session is, for later: again before its word runs out. (The first time it
    /// comes with what somebody asked: see `through`.) An error: it did not say, which is not that it is nobody's.
    pub(crate) fn grant(&self, scope: &str, headers: &Value, within: impl Into<Within>) -> Result<Option<Grant>, String> {
        let left = self.left.load(Ordering::SeqCst);
        let path = format!("/{}/_edge/grant/{scope}", self.config.app);
        let mut all = self.as_node(&path, "{}");
        for name in SESSION_HEADERS {
            if let Some(value) = headers[name].as_str() {
                all.push((name.to_string(), value.to_string()));
            }
        }
        let answer = self.ask("POST", &path, &all, b"{}", within.into()).map_err(|lost| lost.why)?;
        if answer.status >= 500 {
            return Err(format!("the origin could not say whose session it is (HTTP {})", answer.status));
        }
        Ok(if answer.status == 200 { self.take_word(scope, headers, &answer.json(), left) } else { None })
    }

    /// The origin's word on who a session is, checked and kept. `left`: how often somebody had left when
    /// it was asked for: one of whoever left meanwhile is not kept.
    pub(crate) fn take_word(&self, scope: &str, headers: &Value, envelope: &Value, left: u64) -> Option<Grant> {
        let token = sign::sha256hex(token_of(headers).as_bytes());
        let (origin, said) = nodes::granted(envelope, &self.config.app, scope, &self.key.public())?;
        // It is worth what the origin's key is, and nothing else.
        let db = self.db.lock();
        if !self.trusts_origin(&db, origin) || said["token"] != json!(token) {
            return None;
        }
        let grant = Grant { scope: scope.into(), token: self.granted_as(scope, headers), subject: said["subject"].as_str().map(str::to_string), closed: said["closed"] == json!(true), expires: said["expires"].as_u64().unwrap_or(0), envelope: json!({ "payload": envelope["payload"], "key": origin, "signature": envelope["signature"] }).to_string(), headers: headers.clone(),
            // And the same for whoever this person shows it to, if the origin gave it.
            pass: serde_json::from_value(envelope["pass"].clone()).ok() };
        if left == self.left.load(Ordering::SeqCst) {
            db.put_grant(&grant);
        }
        db.set_meta(&format!("closed:{scope}"), if grant.closed { "true" } else { "false" });
        Some(grant)
    }

    /// Is this the key of the origin whose bundle this node runs? Where there is an operator, their document named
    /// it when the bundle was taken: before that, nobody is.
    pub(crate) fn trusts_origin(&self, db: &Db, origin: &str) -> bool {
        (self.config.operator.is_none() || db.meta("snapshot").is_some()) && db.meta("origin-key").is_none_or(|pinned| pinned == origin)
    }

    /// Who a request is from, without asking the origin: its signed word if this node has it
    /// and it has not run out; else the scope's identity component, if it is embedded here; else
    /// nobody, in a scope taken to be closed unless the origin has said otherwise.
    /// `on`: it is asked at another node, which was given the origin's word itself. `unheard`: the origin was just asked with
    /// this, and did not answer. It may know whose session it is, where nobody here does.
    /// An error: it cannot be told right now, which is not that it is nobody. It is what whoever asked is answered.
    /// Nor is it nobody (`alone`) where this node was never told whose session it is and nobody can sign in here: they would be told
    /// to, and could not.
    pub(crate) fn signed_in(&self, exec: &Arc<Exec>, scope: &str, headers: &Value, on: Option<&Asker>, unheard: bool) -> Result<Asking, Box<Response>> {
        if exec.identity(scope).is_none() {
            return Ok(data::stated(headers["x-subject"].as_str()));
        }
        let token = token_of(headers);
        let (granted, closed) = {
            let db = self.db.lock();
            (db.grant(scope, &sign::sha256hex(token.as_bytes())).filter(|g| g.expires > self.time()), db.meta(&format!("closed:{scope}")).is_none_or(|c| c == "true"))
        };
        if let Some(grant) = on.and_then(|on| on.grant.clone()).or(granted) {
            return Ok(Asking { subject: grant.subject, closed: grant.closed, ..Asking::default() });
        }
        let who = exec.resolve(scope, &token);
        if who.as_ref().map_or(unheard && !token.is_empty(), |who| who.untold) {
            return Err(Box::new(data::ask_again().into()));
        }
        let alone = !token.is_empty() && !exec.tells(scope);
        Ok(who.unwrap_or(Asking { closed, untold: alone && closed, alone, ..Asking::default() }))
    }

    /// The same, and which of the application's conditions hold for them, asked anew: of
    /// whoever answers each, if that component is here. For one that is not, or that cannot say
    /// without the origin, the origin's last signed word counts for as long as it lasts. Which
    /// are asked, and in which order, is the core's to say (framework/core/src/conditions.rs). And so is what is
    /// done for somebody who cannot be told right now (`route`, `held`).
    pub(crate) fn asking_on(&self, exec: &Arc<Exec>, scope: &str, headers: &Value, on: Option<&Asker>, unheard: bool) -> Asking {
        let Ok(who) = self.signed_in(exec, scope, headers, on, unheard) else { return Asking { closed: true, untold: true, ..Asking::default() } };
        if who.refused.is_some() || who.untold {
            return who;
        }
        Asking { holds: self.hold(exec, scope, headers, &who, on, false), ..who }
    }

    /// The conditions that hold for somebody. `node`: also those that decide what a node holds.
    pub(crate) fn hold(&self, exec: &Arc<Exec>, scope: &str, headers: &Value, who: &Asking, on: Option<&Asker>, node: bool) -> Vec<String> {
        let mut answered: BTreeMap<String, bool> = BTreeMap::new();
        let mut asks = conditions::next(&exec.published, scope, node, &answered, 0);
        if asks.is_empty() {
            return Vec::new();
        }
        let token = token_of(headers);
        let word = match on {
            Some(on) => on.grant.clone(),
            None => self.db.lock().grant(scope, &self.granted_as(scope, headers)),
        };
        let said = word.filter(|g| g.subject == who.subject).map(|g| g.holds(self.time())).unwrap_or_default();
        let (me, key) = match on {
            Some(on) => (Some(on.node.name.clone()), on.node.key.clone()),
            None => (self.enrolment().map(|(_, node)| node.name), self.key.public()),
        };
        // (An assistant asks as the person who let it in, and has no session of theirs.)
        let session = Some(&token).filter(|token| !token.is_empty() && !tools::assistants(token));
        let yes = |answered: &BTreeMap<String, bool>| answered.iter().filter(|(_, yes)| **yes).map(|(key, _)| key.clone()).collect::<Vec<_>>();
        while !asks.is_empty() {
            let holds = yes(&answered);
            for ask in asks {
                let about = json!({ "condition": ask.name, "scope": scope, "session": session, "subject": who.subject, "device": { "key": key, "name": me, "registered": me.is_some() } });
                let holds = exec.holds(&ask, about, who.subject.clone(), holds.clone()).unwrap_or_else(|| said.contains(&ask.key));
                answered.insert(ask.key, holds);
            }
            asks = conditions::next(&exec.published, scope, node, &answered, 0);
        }
        yes(&answered)
    }

    // ------------------------------------------------------------------ a request

    /// Answer a business request: through the origin while it can be reached, here otherwise.
    pub fn handle(&self, incoming: &Incoming) -> Response {
        self.answer(incoming, None)
    }
    /// What was answered to this is to go on: the number it is known by until it `ends`. Or what whoever asked is told, where
    /// they, or all together, have as many of them open here as there is room for.
    pub(crate) fn begins(&self, asked: &Incoming) -> Result<u32, Response> {
        let (exec, session) = (self.exec.read().unwrap().clone(), asked.session());
        let scope = asked.path.split('/').nth(2).and_then(data::part).unwrap_or_default();
        let subject = exec.as_ref().and_then(|exec| self.signed_in(exec, &scope, &session, None, false).ok()?.subject);
        // (Whoever asks here is on this machine: an address says nothing of who that is.)
        let Follower { whose, room } = follower(exec.map(|exec| exec.snapshot().follows).unwrap_or_default(), subject.as_deref(), &token_of(&session), "");
        let mut open = self.following.lock().unwrap();
        let mine = open.values().filter(|one| whose.is_some() && **one == whose).count();
        if let Some(no) = one_more(room, mine as u32, open.len() as u32) {
            return Err(no.into());
        }
        let n = open.last_key_value().map_or(1, |(n, _)| n + 1);
        open.insert(n, whose);
        Ok(n)
    }
    pub(crate) fn ends(&self, n: u32) {
        self.following.lock().unwrap().remove(&n);
    }
    /// The same. `on`: it is asked at another node, which asks this one.
    pub(crate) fn answer(&self, incoming: &Incoming, on: Option<&Asker>) -> Response {
        self.answer_after(incoming, on, false)
    }
    /// The same. `unheard`: the origin was just asked with this already, and did not answer.
    pub(crate) fn answer_after(&self, incoming: &Incoming, on: Option<&Asker>, unheard: bool) -> Response {
        let (since, online) = (self.looked.load(Ordering::SeqCst), self.online());
        let answer = self.answer_now(incoming, on, unheard);
        // Somebody wants something done that cannot be done here, and the origin was taken for unreachable before they came. (Whoever only
        // looks is not kept waiting for that: a screen is asked for again as soon as the origin is back. If it was found out meanwhile, they go
        // by it. Nor is another node, which has others to ask.)
        let asked = || !looks(&incoming.method) || self.looked.load(Ordering::SeqCst) > since;
        let refused = answer.status == 503 && asked() && answer.headers.iter().any(|(name, _)| name == OFFLINE);
        let mut answer = if refused && !online && !unheard && on.is_none() && self.is_there_again(since) { self.answer_now(incoming, on, unheard) } else { answer };
        if on.is_none() && self.is_a_server() {
            answer.headers.retain(|(name, _)| name != OFFLINE);
        }
        answer
    }
    fn answer_now(&self, incoming: &Incoming, on: Option<&Asker>, unheard: bool) -> Response {
        let (began, since) = (Instant::now(), self.looked.load(Ordering::SeqCst));
        // What the origin would not take in, it is not told of afterwards either.
        let may = carries(&incoming.path);
        if incoming.body.len() > may.most {
            return may.refusal.into();
        }
        let mut parts = incoming.path.splitn(4, '/').skip(1);
        let (app, scope, rest) = (parts.next().unwrap_or(""), parts.next().unwrap_or(""), format!("/{}", parts.next().unwrap_or("")));
        let (app, Some(scope)) = (data::part(app), data::part(scope)) else { return Response::error(400, "BAD_REQUEST", "this address cannot be read") };
        if app.as_ref() != Some(&self.config.app) || scope.is_empty() {
            return Response::error(404, "NOT_FOUND", format!("this node runs \"{}\": use /{}/{{scope}}/...", self.config.app, self.config.app));
        }
        // What is run every so often is this node's to begin, and nobody else's; and what is run after a record was changed is
        // the origin's.
        if rest.starts_with(data::EVERY) || rest.starts_with(AFTER) {
            return Response::error(404, "NO_ROUTE", format!("nothing serves {} {rest}", incoming.method));
        }
        let session = incoming.session();
        // Removed, it answers nothing at all; locked, nothing that it would answer by itself.
        if let Some(refused) = self.shut().filter(|refused| refused.status == 403 || !self.online()) {
            return refused;
        }
        if on.is_none() && scope == TOGETHER && rest == "/" && incoming.method == "POST" {
            return self.together(incoming);
        }
        if on.is_some_and(|on| !on.node.scopes.contains(&scope)) && !self.online() {
            return Response::error(503, "OFFLINE", "this node cannot reach the origin, and decides for others only in scopes they hold");
        }
        if let Some(response) = self.between(&incoming.method, &scope, &rest, &session, &incoming.body).filter(|_| on.is_none()) {
            return response;
        }
        // What the device of someone who is there showed for this, if anything. A request that
        // does something is refused if it is not to be believed; one that only looks goes on
        // without it.
        let changes = !looks(&incoming.method);
        let shown = || match incoming.header("x-appd-presented").filter(|said| !said.is_empty()).map(|said| self.shows(said, changes)) {
            None => Ok(None),
            Some(Ok(shows)) => Ok(Some(shows)),
            Some(Err(reason)) if changes => Err(present::not_shown(reason)),
            Some(Err(_)) => Ok(None),
        };
        let mut shows = match shown() {
            Ok(shows) => shows,
            Err(refused) => return refused,
        };
        let done = |shows: &Option<Shows>, response: &Response, answer: &Value, request: &str, settled: bool| {
            if let Some(shows) = shows.as_ref().filter(|_| changes && response.status < 400) {
                self.did(shows, &Done { scope: &scope, method: &incoming.method, status: response.status, answer, request, settled });
            }
        };
        // On somebody's own device the origin hears first of what was done here without it: what they see
        // now has it in it, and what they do now comes after it.
        let own = !self.config.enrolled();
        if own || changes && on.is_none() {
            self.tell_first(true);
        }
        // A change has a key, its sender's or one of this node's, and the key names the request
        // everywhere (framework/core/src/once.rs). If the origin gets it and no answer comes back, it is
        // run here and sent again later under that name, and the origin knows whether it had
        // already been done.
        let theirs = incoming.header("idempotency-key").filter(|key| !key.trim().is_empty()).map(str::to_string);
        let online = self.online();
        let key = if changes { theirs.clone().or_else(|| online.then(sign::uuid)) } else { None };
        let named = key.as_ref().and_then(|key| once::once(&scope, &token_of(&session), key, "", "", "")).map(|once| once.id);
        // Asked for again while it is still being done (its sender has given up on the first
        // answer, not on the change): that is one change. Whoever asks second waits, and hears
        // what became of the first.
        let _alone = self.alone(named.as_slice());
        // The origin was asked with this request, and did not answer.
        let unheard = Cell::new(unheard);
        // A request that changes something may name a path to read afterwards: both at once.
        let with_then = |first: Response, shows: Option<&Shows>| -> Response {
            let Some(then) = incoming.header("x-then").filter(|_| changes) else { return first };
            let (path, query) = then.split_once('?').unwrap_or((then, ""));
            let (mut served, began): (Served, _) = (None, Instant::now());
            let second = self.here("GET", &scope, &format!("/{}", path.trim_start_matches('/')), query, &session, Forms { sent: None, ..incoming.forms() }, "", Runs::default(), shows, on, unheard.get(), &mut served);
            self.measured(served, second.status, began);
            let parsed = |r: &Response| serde_json::from_slice::<Value>(&r.body).unwrap_or(Value::Null);
            let mut both = Response::json(first.status, &json!({ "status": first.status, "answer": parsed(&first), "then": if second.status < 400 { parsed(&second) } else { Value::Null } }));
            both.headers = first.headers.iter().filter(|(n, _)| n.starts_with("x-") || n == "idempotency-replayed").cloned().collect();
            both
        };
        if let Some(said) = named.as_ref().filter(|_| theirs.is_some()).and_then(|id| self.db.lock().said(id)) {
            // Run here already, and its sender did not hear the answer. Or only kept here, and
            // whoever asks again wants to know what became of it: that is the origin's answer,
            // once there is one.
            let again = |status: u16, body: &str, more: Vec<(String, String)>| with_then(Response { status, content_type: "application/json".into(), body: body.as_bytes().to_vec(), headers: more.into_iter().chain([("idempotency-replayed".into(), "true".into())]).collect() }, shows.as_ref());
            let status = said["status"].as_u64().unwrap_or(200) as u16;
            if let Some((status, body)) = named.as_ref().filter(|_| status == 202).and_then(|id| self.db.lock().became(id)) {
                return again(status, &body, Vec::new());
            }
            // (Another node did it, which is still there: then this device is not by itself.)
            let theirs = self.leaning() && named.as_ref().and_then(|id| self.db.lock().request(id)).is_some_and(|q| q.mode == "with");
            let alone = Some((OFFLINE.to_string(), "true".to_string())).filter(|_| !theirs);
            // (It came to nothing, if none waits.)
            let waits = named.filter(|id| self.db.lock().request(id).is_some()).map(|id| ("x-appd-pending".to_string(), id));
            return again(status, said["body"].as_str().unwrap_or(""), alone.into_iter().chain(waits).collect());
        }
        // An enrolled node says beforehand what the change is given: if it has to carry it out
        // itself after all, it is given the same here (framework/core/src/once.rs).
        // Asked at another node, it is given what that one said: should it have to do this itself
        // after all, it does the same.
        let promised = match on {
            Some(on) => named.as_ref().and_then(|id| on.promised.clone().map(|promised| self.db.lock().pass(id, || promised, now_ms()))),
            None => named.as_ref().filter(|_| online).map(|id| self.promise(id)).filter(|_| self.config.enrolled()),
        };
        // (By this it is known again what it asks systems outside.)
        let id = named.clone().or_else(|| changes.then(sign::uuid));
        let _mine = id.as_ref().filter(|_| named.is_none()).map(|id| self.alone(std::slice::from_ref(id)));
        let mut runs = Runs { keep: true, named: id.as_deref().map(|id| (id, theirs.as_deref())), promised: promised.clone(), ..Runs::default() };
        let (mut served, outside): (Served, _) = (None, Cell::new(false));
        let mut run = |shows: &mut Option<Shows>| -> Result<Response, Response> {
            loop {
                let one = self.one();
                // Asked again now that nothing else runs here: what was shown is good for one request.
                if shows.is_some() {
                    *shows = shown()?;
                }
                let done = self.here_now(&incoming.method, &scope, &rest, &incoming.query, &session, incoming.forms(), &String::from_utf8_lossy(&incoming.body), &runs, shows.as_ref(), on, unheard.get(), &mut served);
                drop(one);
                let needs = match done {
                    Ok(said) => return Ok(said),
                    Err(needs) => needs,
                };
                // To make that ready may take seconds. The origin says it at once, if it is there after all (`answer_after` asks it).
                if !online && !unheard.get() && on.is_none() && !outside.get() && self.is_there_again(since) {
                    served = None;
                    return Ok(Response::error(503, "OFFLINE", "the origin is there, and is asked instead").with(OFFLINE, "true"));
                }
                self.gets(needs, &mut runs).map_err(|moving| *moving)?;
                outside.set(runs.did_outside());
            }
        };
        let passed = |response: &Response| changes && response.status >= 400 && response.status != 401 && named.as_ref().is_some_and(|id| self.db.lock().was_passed(id));
        // The origin is back, and has not been told yet of everything this node did without it:
        // here is where it is known what there is, and here it goes on until it has. Something that
        // is closed at the origin before the last changes to it have arrived there would refuse them.
        // What cannot be done here is the origin's all the same. (And what is only kept here, if it
        // can be asked.) So does somebody's own device where telling the origin takes too long. What it
        // refuses the origin may know better: it has everything.
        let ahead = online && self.db.lock().ahead(own);
        let (mut first, mut kept) = (None, None);
        if ahead {
            match run(&mut shows) {
                Err(refused) => return refused,
                Ok(response) if response.status == 202 && !own => kept = Some(response),
                Ok(response) => first = Some(response).filter(|response| outside.get() || response.status < if own { 400 } else { 500 } && !passed(response)),
            }
        }
        if own && ahead && changes && first.is_none() && self.tells_now() {
            return Response::error(503, "NOT_TOLD", "the origin has yet to hear what was done on this device while it could not be reached, and this may depend on that").with("retry-after", "1").with("x-appd-offline", "true");
        }
        let passes = (online && first.is_none() && changes).then(|| self.passes());
        if online && first.is_none() {
            let waits = if own { DEVICE_WAITS.saturating_sub(began.elapsed()) } else { ENROLLED_WAITS };
            if let Ok(response) = self.through(incoming, &scope, &rest, &session, shows.as_ref(), key.as_deref(), named.as_deref().zip(promised.as_ref()), on, waits) {
                let said = serde_json::from_slice::<Value>(&response.body).unwrap_or(Value::Null);
                let waits = response.headers.iter().find(|(name, _)| name == "x-appd-pending").map(|(_, id)| id.clone());
                done(&shows, &response, if incoming.header("x-then").is_some() { &said["answer"] } else { &said }, waits.as_deref().unwrap_or(""), waits.is_none());
                return response;
            }
            // Whoever has this node next asks the origin, under the same name.
            if self.leaves() {
                return moving();
            }
            unheard.set(true);
        }
        let left = self.left.load(Ordering::SeqCst);
        let first = match first.or(kept).map_or_else(|| run(&mut shows), Ok) {
            Ok(first) => first,
            Err(refused) => return refused,
        };
        drop(passes);
        if on.is_none() && first.status < 400 && !incoming.goes_on() && left == self.left.load(Ordering::SeqCst) {
            self.recognised(incoming, &scope, &rest, &session, shows.is_none() && is_data(&first.content_type));
        }
        // It was passed on, nobody knows what became of it, and it cannot be done here: that is
        // not a no. The origin may have done it, or may be about to. Whoever asks is told to
        // ask again, under the same key, until the origin can say.
        if passed(&first) {
            self.measured(served, 503, began);
            return Response::error(503, "UNKNOWN", "this was sent to the origin, and the connection went before it answered: whether it was done is known when the origin is back".to_string()).with("retry-after", "1").with("x-appd-offline", "true");
        }
        // (A node that asked this one goes on to ask elsewhere, where this cannot be done here. And nobody waits for the
        // rest of an answer.)
        if (on.is_none() || first.status != 503) && !incoming.goes_on() {
            self.measured(served, first.status, began);
        }
        let kept = first.headers.iter().find(|(name, _)| name == "x-appd-pending").map(|(_, id)| id.clone());
        if let Some(id) = kept {
            done(&shows, &first, &serde_json::from_slice(&first.body).unwrap_or(Value::Null), &id, false);
        }
        with_then(first, shows.as_ref())
    }

    /// Somebody was answered here, without the origin. If this node knows who they are, they are who
    /// uses it now, as they would be if the origin had answered: what they need is fetched as soon as it
    /// does, and not when they next ask for something.
    fn recognised(&self, incoming: &Incoming, scope: &str, rest: &str, session: &Value, reads: bool) {
        if session.as_object().is_none_or(|carried| carried.is_empty()) {
            return;
        }
        let noted = self.db.lock().sessions().iter().any(|(s, had)| s == scope && had == session);
        if !noted {
            let Some(exec) = self.exec.read().unwrap().clone() else { return };
            if !self.signed_in(&exec, scope, session, None, false).is_ok_and(|who| who.subject.is_some()) {
                return;
            }
            self.db.lock().note_session(scope, session, now_ms());
            self.dirty.store(true, Ordering::SeqCst);
        }
        if reads && incoming.method == "GET" {
            let read = if incoming.query.is_empty() { rest.to_string() } else { format!("{rest}?{}", incoming.query) };
            self.db.lock().note_read(scope, &read, now_ms());
        }
    }

    /// Wait until nobody is working on any of the changes of these names, and be the one who is. (On all or none: two that had some each
    /// would wait for each other.)
    pub(crate) fn alone(&self, ids: &[String]) -> Alone<'_> {
        let mut going = self.going.0.lock().unwrap_or_else(|e| e.into_inner());
        while ids.iter().any(|id| going.contains(id)) {
            going = os::wait(&self.going.1, &self.going.0, going);
        }
        going.extend(ids.iter().cloned());
        Alone { node: self, ids: ids.to_vec() }
    }

    /// Somebody is working on this change.
    pub(crate) fn is_going(&self, id: &str) -> bool {
        self.going.0.lock().unwrap_or_else(|e| e.into_inner()).contains(id)
    }

    /// What a change is to be given, here or at the origin: the time, a seed for its ids, and
    /// a number of each sequence this node has a block of.
    pub(crate) fn promise(&self, id: &str) -> Promised {
        let exec = self.exec.read().unwrap().clone();
        let sequences = exec.map(|exec| sequence::sequences(&exec.published, &exec.holder)).unwrap_or_default();
        let db = self.db.lock();
        db.pass(id, || Promised { at: now_ms(), seed: format!("{}{}", sign::uuid(), sign::uuid()), numbers: sequences.into_keys().filter_map(|key| db.draw(&key).map(|n| (key, vec![n]))).collect() }, now_ms())
    }

    /// Of what a change was promised the origin used this. The rest is free, and nothing of it is kept any more.
    pub(crate) fn took(&self, db: &Db, id: &str, promised: &Promised, took: &BTreeMap<String, Vec<u64>>) {
        for (key, n) in promised.numbers.iter().flat_map(|(key, numbers)| numbers.iter().map(move |n| (key, *n))) {
            if !took.get(key).is_some_and(|used| used.contains(&n)) {
                db.give_back(key, n);
            }
        }
        db.passed(id);
    }

    /// Pass a request to the origin and its answer back. Err when the origin did not answer within
    /// this time: whether it may have heard it.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn through(&self, incoming: &Incoming, scope: &str, rest: &str, session: &Value, shows: Option<&Shows>, key: Option<&str>, promised: Option<(&str, &Promised)>, on: Option<&Asker>, waits: Duration) -> Result<Response, bool> {
        let (since, changes) = (self.since(), !looks(&incoming.method));
        let left = since.left;
        let path = if incoming.query.is_empty() { incoming.path.clone() } else { format!("{}?{}", incoming.path, incoming.query) };
        let mut headers: Vec<(String, String)> = incoming.headers.iter().filter(|(n, _)| !["host", "connection", "content-length", "accept-encoding", "upgrade", "x-appd-presented", "x-appd-node", "x-appd-time", "x-appd-asks", "x-appd-signature", "x-appd-promise", "x-appd-vouch", COPIES, "idempotency-key"].contains(&n.to_ascii_lowercase().as_str())).cloned().collect();
        // An assistant that somebody let in asks for them, and is not who uses this node: nothing of who it
        // is or what it read is remembered here. Nor is it a second time, for the rest of an answer.
        let unnoted = tools::assistants(&token_of(session)) || incoming.goes_on();
        // The origin's word on who this is, for when this node has to answer by itself: it has none, or one
        // that runs out. It comes with the answer: whoever asks does not wait for a question of its own.
        let vouched = on.is_none() && !unnoted && self.exec.read().unwrap().as_ref().is_some_and(|e| e.identity(scope).is_some() || e.relies().iter().any(|s| s == scope));
        let unknown = vouched && self.db.lock().grant(scope, &self.granted_as(scope, session)).is_none_or(|g| g.expires < now_ms() + 60_000);
        headers.extend(unknown.then(|| ("x-appd-vouch".to_string(), "1".to_string())));
        // And its copies of what this changes: should the connection go right after the answer, what was changed is here. Not on the strength of
        // what somebody showed: that is not this node's.
        let copies = changes && on.is_none() && !unnoted && shows.is_none() && self.exec.read().unwrap().is_some();
        headers.extend(copies.then(|| (COPIES.to_string(), if self.config.enrolled() { "enrolled" } else { "own" }.to_string())));
        if on.is_some() {
            // Asked at another node: as that one signed it, and said what it is to be given.
            headers = incoming.headers.iter().filter(|(n, _)| !["host", "connection", "content-length", "accept-encoding", "upgrade"].contains(&n.to_ascii_lowercase().as_str())).cloned().collect();
        } else {
            // It is made on this node: whoever answers a condition may go by that.
            let time = now_ms();
            headers.push(("x-appd-node".into(), self.key.public()));
            headers.push(("x-appd-time".into(), time.to_string()));
            headers.push(("x-appd-asks".into(), self.key.sign(&sign::node_message(time, &incoming.method, &path, &incoming.body))));
            // Whole, not by the name it has here: the origin checks it for itself.
            headers.extend(shows.map(|shows| ("x-appd-presented".to_string(), shows.text.clone())));
            headers.extend(key.map(|key| ("idempotency-key".to_string(), key.to_string())));
            if let (Some((_, promised)), Some(key)) = (promised, key) {
                let text = serde_json::to_string(promised).unwrap_or_default();
                headers.push(("x-appd-signature".into(), self.key.sign(&sign::promise_message(scope, key, &text))));
                headers.push(("x-appd-promise".into(), sign::b64(text.as_bytes())));
            }
            // The origin's word on who this is, for a node that may have to answer by itself.
            if self.leaning() {
                headers.extend(self.db.lock().grant(scope, &self.granted_as(scope, session)).filter(|g| g.expires > self.time()).map(|g| ("x-appd-grant".to_string(), sign::b64(g.envelope.as_bytes()))));
            }
        }
        let named = key.and_then(|key| once::once(scope, &token_of(session), key, "", "", "")).map(|once| once.id);
        let before = named.as_ref().map(|id| self.db.lock().passing(id, true));
        let (began, mut heard, mut rests) = (Instant::now(), false, SOON);
        let mut answer = loop {
            let moves = match self.ask(&incoming.method, &path, &headers, &incoming.body, waits.into()) {
                Ok(answer) => break answer,
                Err(lost) => {
                    heard |= lost.sent;
                    lost.moves
                }
            };
            // Whoever decides here is there, and changes hands: a change waits for that (first.rs). It goes
            // by what was answered to this one. The node may be there again since, and somebody else may have
            // heard so: then this is asked again all the more.
            if key.is_some() && on.is_none() && moves && began.elapsed() < CHANGES_HANDS && os::rest(rests).is_ok() {
                rests = (rests * 2).min(MEANWHILE);
                continue;
            }
            if let Some(id) = named.filter(|_| !heard && before == Some(false)) {
                self.db.lock().passing(&id, false);
            }
            return Err(heard);
        };
        if let Some(id) = named.filter(|_| answer.header("retry-after").is_none()) {
            self.db.lock().passing(&id, false);
        }
        // Answered: the origin says which of the numbers it used, and the others are free.
        // (Whoever asked through this node hears it: they are its numbers.)
        if let (Some((id, _)), Some(_)) = (promised, on) {
            self.db.lock().passed(id);
        } else if let (Some((id, promised)), Some(took)) = (promised, answer.header("x-appd-took").and_then(|said| serde_json::from_str::<BTreeMap<String, Vec<u64>>>(said).ok())) {
            self.took(&self.db.lock(), id, promised, &took);
        }
        let content_type = answer.header("content-type").unwrap_or("application/json").to_string();
        // (Asked at another node, they go on to that one as they are.)
        let came = answer.copies().map(|(long, came)| {
            if on.is_none() {
                answer.body.truncate(long);
            }
            came
        });
        // What is remembered for later: who is asking here, what they read, and that the copy
        // is behind once they have changed something.
        let kept = answer.header("x-appd-pending").is_some() && changes;
        // Not who was using this node until now, or no longer anyone the origin knows: what it
        // is given may be something else.
        // (Of several in one request, which have keys of their own, each has its own answer.)
        let unknown_to_it = answer.status == 401 || (changes && key.is_none() && answer.json()["answers"].as_array().is_some_and(|all| all.iter().any(|one| one["status"] == json!(401))));
        if on.is_none() && !unnoted && (unknown_to_it || (session.as_object().is_some_and(|carried| !carried.is_empty()) && !self.db.lock().sessions().iter().any(|(s, had)| s == scope && had == session))) {
            self.dirty.store(true, Ordering::SeqCst);
        }
        // The operator removed it: it hears so from the origin itself, next.
        if answer.status == 403 && answer.json()["error"]["code"] == json!("REMOVED") {
            self.dirty.store(true, Ordering::SeqCst);
        }
        // (Nor one that was under way when whoever made it left.)
        if left == self.left.load(Ordering::SeqCst) && !unnoted {
            let db = self.db.lock();
            // A request that carried no session, or one the origin did not accept, is not
            // somebody using this node: whoever was is still who reads ahead are made as.
            // (Many ask through this node. One of them is enough to read ahead as.)
            let stands = on.is_some() && db.session_at(scope).is_some_and(|at| now_ms().saturating_sub(at) < SESSION_MS);
            if session.as_object().is_some_and(|carried| !carried.is_empty()) && !unknown_to_it && !stands {
                db.note_session(scope, session, now_ms());
            }
            // Nor what was read on the strength of what somebody showed: it is not this
            // node's to read again. And nothing of a QUERY: what it asks is in its body, which is to be on no disk.
            if incoming.method == "GET" && shows.is_none() && answer.status == 200 && is_data(&content_type) {
                let read = if incoming.query.is_empty() { rest.to_string() } else { format!("{rest}?{}", incoming.query) };
                db.note_read(scope, &read, now_ms());
            }
        }
        let word = || serde_json::from_slice(&sign::unb64(answer.header("x-appd-vouched")?)?).ok();
        if unknown && word().and_then(|word: Value| self.take_word(scope, session, &word, left)).is_none() {
            // It did not say: it is asked when this node next catches up.
            self.dirty.store(true, Ordering::SeqCst);
        }
        if let Some(came) = came.filter(|came| came["generation"] == json!(self.generation())) {
            let list = |what: &str| came[what].as_array().cloned().unwrap_or_default();
            let (mut entities, mut refused) = (list("entities"), list("refused"));
            if on.is_some() {
                // They are for the node that asked here. Of what this one may hold as well it takes its own copy: should the way out go now,
                // whoever asked is answered here.
                let names: Vec<String> = entities.iter().filter_map(|e| e["name"].as_str().map(str::to_string)).collect();
                let may = self.exec.read().unwrap().as_ref().map(|exec| nodes::copies(&exec.published, &self.config.app, &exec.holder, &[], &names).allowed).unwrap_or_default();
                entities.retain(|e| may.iter().any(|copy| e["name"] == json!(copy.name)));
                refused.clear();
            } else if !self.db.lock().sessions().iter().all(|(at, had)| at == scope && had == session) {
                // The origin went by the session of this change alone. What it says is not for this node may be for somebody who is signed in here besides.
                refused.clear();
            }
            if let Err(why) = self.takes(&since, entities, refused, None) {
                os::say(&format!("[appd-edge] the copies that came with an answer could not be kept: {why}"));
            }
        }
        // (With them or without, it catches up as ever: they are of some records only.)
        if changes && answer.status < 400 {
            self.dirty.store(true, Ordering::SeqCst);
        }
        // Decided by a node that could not ask the origin either: it is kept here as well.
        if kept && on.is_none() {
            let path = if incoming.query.is_empty() { rest.to_string() } else { format!("{rest}?{}", incoming.query) };
            let q = Queued { seq: 0, id: String::new(), key: incoming.header("idempotency-key").map(str::to_string), made_at: promised.map(|(_, promised)| promised.at).unwrap_or_else(now_ms), subject: None, scope: scope.into(), method: incoming.method.clone(), path, headers: incoming.forms().with(session), body: String::from_utf8_lossy(&incoming.body).into_owned(), mode: "with".into(),
                state: String::new(), status: None, answer: None, attempts: 0, inputs: String::new(), presented: shows.map(|shows| shows.text.clone()).unwrap_or_default(), touched: None, via: None, counted: Counts::new() };
            self.keep_too(&answer, q, incoming.header("x-then").is_some());
        }
        let mut response = Response { status: answer.status, content_type, body: answer.body, headers: Vec::new() };
        for (name, value) in &answer.headers {
            // (That it is to be asked again is part of the answer: without it, "this is being
            // done right now" would read as a refusal. That a node which is asked first cannot reach the origin is nothing to
            // whoever is here: it answered them.)
            if (name.starts_with("x-") && (on.is_some() || (!["x-appd-took", "x-appd-vouched", COPIES, OFFLINE].contains(&name.as_str()) && !Self::between_two(name)))) || HANDED_ON.contains(&name.as_str()) {
                response.headers.push((name.clone(), value.clone()));
            }
        }
        Ok(response)
    }

    /// Answer a request here, with what this node has. `served` is told which component did, if
    /// one was run: what is only kept for the origin to decide has not been answered. `unheard`: as for `signed_in`.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn here(&self, method: &str, scope: &str, path: &str, query: &str, session: &Value, forms: Forms, body: &str, mut runs: Runs, shows: Option<&Shows>, on: Option<&Asker>, unheard: bool, served: &mut Served) -> Response {
        loop {
            let needs = match self.here_now(method, scope, path, query, session, forms, body, &runs, shows, on, unheard, served) {
                Ok(said) => return said,
                Err(needs) => needs,
            };
            if let Err(moving) = self.gets(needs, &mut runs) {
                return *moving;
            }
        }
    }
    /// The same, unless it needs something first: a component that is not ready to run yet, or what a system outside says. Then nothing was done, and it
    /// is asked again once that is there (`gets`): whoever has the turn here gives it back until then.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn here_now(&self, method: &str, scope: &str, path: &str, query: &str, session: &Value, forms: Forms, body: &str, runs: &Runs, shows: Option<&Shows>, on: Option<&Asker>, unheard: bool, served: &mut Served) -> Result<Response, Needs> {
        let Runs { keep, named, .. } = *runs;
        let offline = |message: String| Response::error(503, "OFFLINE", message).with("x-appd-offline", "true");
        if let Some(refused) = self.shut() {
            return Ok(refused);
        }
        let Some(exec) = self.exec.read().unwrap().clone() else {
            return Ok(offline("this node cannot reach the origin, and has not yet been given anything to run".into()));
        };
        exec.begin();
        let asking = self.asking_on(&exec, scope, session, on, unheard);
        let subject = asking.subject.clone();
        let changes = !looks(method);
        let queued = |mode: &str| Queued {
            seq: 0, id: named.map(|(id, _)| id.to_string()).unwrap_or_else(sign::uuid), key: named.and_then(|(_, key)| key).map(str::to_string), made_at: now_ms(), subject: subject.clone(), scope: scope.to_string(), method: method.to_string(),
            path: if query.is_empty() { path.to_string() } else { format!("{path}?{query}") }, headers: forms.with(session), body: body.to_string(), mode: mode.to_string(),
            state: "pending".into(), status: None, answer: None, attempts: 0, inputs: String::new(), presented: shows.map(|s| s.text.clone()).unwrap_or_default(), touched: None, via: on.map(|on| on.via.clone()), counted: Counts::new(),
        };
        // Kept without being run: the person is told it is waiting, not that it happened.
        let waits = |id: &str, message: &str| Response::json(202, &json!({ "pending": true, "id": id, "message": message }));
        let wait = |message: &str| {
            let q = queued("queue");
            let response = waits(&q.id, message);
            let db = self.db.lock();
            if let Err(e) = db.enqueue(&q) {
                return offline(format!("this could not be kept here: {e}"));
            }
            db.say(&q.id, response.status, &String::from_utf8_lossy(&response.body));
            response.with("x-appd-pending", q.id.clone()).with("x-appd-offline", "true")
        };
        // It is what follows a change of a record.
        let record = after::asked(path).filter(|_| changes).map(|(kind, id)| format!("{}/{scope}/{kind}/{id}", self.config.app));
        let run = record.as_ref().map(|name| after::name(name, self.db.lock().owed(name).map_or(0, |owed| owed.n)));
        // The core says what serves it, or that nothing does, or that the person must sign in.
        let asked = Asked { method: method.to_string(), scope: scope.to_string(), path: path.to_string(), query: query.to_string(), body: body.to_string(), accept: forms.takes.map(str::to_string), content_type: forms.sent.map(str::to_string), follows: forms.told.map(str::to_string) };
        let chosen = match exec.route(&asked, &asking, shows.map(|s| s.shown.presenter()), run.clone().or(named.filter(|_| changes).map(|(id, _)| run_of(id)))) {
            Ok(chosen) => chosen,
            Err(response) => return Ok(if response.status == 401 || asking.untold && asking.alone { response.with("x-appd-offline", "true") } else { response }),
        };
        match (chosen.here, chosen.offline.as_deref()) {
            (_, Some("queue")) if changes && keep => return Ok(wait(&format!("This is kept on this device and will be sent when it is back online. {} decides then.", chosen.entry))),
            (false, _) => return Ok(offline(format!("{} does not run on this node, and the origin cannot be reached", chosen.entry))),
            (true, Some("never")) => return Ok(offline(format!("{} does not answer {method} {path} without the origin", chosen.entry))),
            _ => {}
        }
        if let Some(needs) = exec.needs(&chosen) {
            return Err(needs);
        }
        *served = chosen.address.clone().map(|address| (Counted { by: chosen.entry.clone(), version: chosen.version.clone(), arms: chosen.arms.clone() }, address));
        // What they showed of their own is here for as long as it takes.
        if let Some(shows) = shows {
            self.hold_shown(&exec, shows);
        }
        // Another node did it already, and this one took a copy with that in it. So it is not done there a second time, whoever comes
        // with it now: who hands on what was done there, who never heard the answer, or this node, on a copy that came later.
        let has = named.filter(|_| changes).map(|(id, _)| self.db.lock().having(id)).unwrap_or_default();
        // What a request writes, what it counted and its place among what is sent to the origin
        // are stored together: something taken off a count with no request to say why would be
        // off it for good. (A component may write something for somebody who only looks, too.)
        let known = keep && !has.is_empty();
        let (response, wrote, refused, outside) = {
            let db = self.db.lock();
            let all = match db.whole() {
                Ok(all) => all,
                Err(e) => return Ok(offline(format!("nothing can be stored here: {e}"))),
            };
            // (Nothing is waited for from here on: whoever has the database keeps everybody else from it, the node's own round as well. What
            // is written until `commit` is given up where this returns before.)
            let (mut response, mut wrote, mut made) = exec.serve(&chosen, changes, runs.given.clone(), runs.promised.clone(), &has, runs.asking().filter(|_| has.is_empty())).map_err(|mut needs| {
                if needs.asks() && changes && keep {
                    needs.of = Some(Box::new(queued("run")));
                }
                needs
            })?;
            // (What it did for nobody before it refused them is taken back with it: they are somebody.)
            if let Some(unplaced) = data::unplaced(&asking, response.status) {
                response = unplaced.into();
            }
            // What is to be run after what was changed is noted with it, and that this run is over with what it did.
            if keep && (self.config.enrolled() || self.config.on_its_own()) {
                let (now, followed) = (self.time(), on.map(|on| on.followed.as_slice()).unwrap_or_default());
                if let Some((name, owed)) = record.as_ref().filter(|name| response.status < 400 && !has.contains_key(*name)).and_then(|name| Some((name, db.owed(name)?))) {
                    db.owe(name, Some(&after::ran(&owed, Ran::Done { again: exec.again() }, followed.contains(name), now)));
                }
                for name in wrote.iter().filter(|name| exec.follows(name)) {
                    if let Some(owed) = after::changed(db.owed(name).as_ref(), false, run.as_deref(), followed, name, now) {
                        db.owe(name, Some(&owed));
                    }
                }
            }
            // Before this node was started again it may have asked something outside that it did not ask now.
            if let Some((id, _)) = named.filter(|_| changes && keep) {
                let before = db.asked_for(id).into_iter().filter(|asked| made.outside.iter().all(|had| had.name != asked.name)).collect::<Vec<_>>();
                made.outside.extend(before);
            }
            let outside = made.outside.iter().any(|asked| asked.changes);
            if let Some((id, _)) = named.filter(|_| outside && response.status < 400) {
                db.over(id, None);
            }
            // What it wrote is a guess until the origin has run the same request.
            let kept_as = (changes && keep && response.status < 400 && (known || outside || !wrote.is_empty()) && !self.config.on_its_own()).then(|| queued("run"));
            // Where the copies here lacked it, they have it from here on, and that is stored with what it wrote.
            if let Some(q) = named.filter(|(id, _)| changes && db.lacks_no_more(id)).and_then(|(id, _)| db.request(id)).filter(|q| q.mode != "with") {
                db.touched(&q, exec.touched());
            }
            // Whoever is given a copy of what it wrote hears that it is in there, and whoever does it again here finds it: in a record that was left as it
            // is (`takes`). (On somebody's own device nobody would take it away again from one that is settled by merge, and it is in there once anyway.)
            if let Some(id) = kept_as.as_ref().map(|q| q.id.as_str()).or(named.map(|(id, _)| id)).filter(|_| changes && response.status < 400 && !self.config.on_its_own()) {
                let these = Unsent::from([(made.counted.clone().unwrap_or_else(|| self.key.public()), BTreeMap::from([(id.to_string(), now_ms())]))]);
                wrote.iter().filter(|name| self.config.enrolled() || db.doc(name).is_none()).for_each(|name| db.has_now(name, &these, false));
            }
            if let Some(mut q) = kept_as {
                // (Its component saw what came of it, and perhaps of others after it: it is no answer to who asked for it.)
                if known {
                    response = waits(&q.id, DONE_THERE);
                }
                q.inputs = serde_json::to_string(&made.carried()).unwrap_or_default();
                let mut touched = exec.touched();
                // (Whatever it looked at, it comes after the change it follows.)
                if let Some(name) = &record {
                    touched.entry(name.clone()).or_default();
                }
                q.touched = Some(touched);
                q.counted = exec.counted();
                if unheard || db.was_passed(&q.id) {
                    self.unsure.lock().unwrap().insert(q.id.clone());
                }
                if let Err(e) = db.enqueue(&q) {
                    return Ok(offline(format!("this could not be kept here: {e}")));
                }
                db.say(&q.id, response.status, &String::from_utf8_lossy(&response.body));
                db.passed(&q.id);
                // Whoever asks through this node keeps it as well, and hears which of its numbers
                // were used.
                if let Some(on) = on {
                    response = self.with_docs(response, &on.node, &made);
                    response = response.with("x-appd-inputs", sign::b64(q.inputs.as_bytes())).with("x-appd-touched", json!(q.touched).to_string()).with("x-appd-took", json!(made.sequence).to_string());
                    if let Some(subject) = &q.subject {
                        response = response.with("x-appd-as", subject);
                    }
                }
                response = response.with("x-appd-pending", q.id);
            }
            // It broke off, or the origin may have done it and is the one to say: nothing of it was
            // done here. What a component refused is as it left it, at the origin too (a wrong PIN
            // counts).
            let unsaid = keep && response.status >= 400 && response.status != 401 && named.is_some_and(|(id, _)| db.was_passed(id));
            let refused = known && response.status >= 400 && response.status != 401;
            let kept = if response.status >= 500 || unsaid || refused { all.rollback().map(|()| false) } else { all.commit().map(|()| true) };
            match kept {
                Ok(true) => {}
                Ok(false) => wrote.clear(),
                Err(e) => return Ok(offline(format!("what this changed could not be stored here: {e}"))),
            }
            // (Where the origin may have done it as well, neither knows what the other one did there.)
            let outside = (outside && response.status >= 400).then(|| Inputs { unsettled: exec.unsettled(&made.outside, unsaid), ..made.carried() });
            (response, wrote, refused, outside)
        };
        if let Some(made) = outside.filter(|_| !runs.quiet) {
            self.came_to_nothing(&self.db.lock(), &queued("queue"), &response, made);
            self.tell();
            return Ok(response.with("x-appd-offline", "true"));
        }
        // (It was done, so a no is none, whatever its component says now that it was.)
        if refused {
            return Ok(wait(DONE_THERE));
        }
        if !wrote.is_empty() && keep {
            self.tell();
        }
        Ok(if self.config.on_its_own() { response } else { response.with("x-appd-offline", "true") })
    }

    // ------------------------------------------------------------------ catching up

    /// A waiting request as it is sent to the origin: its path there, and the headers that say
    /// it was made at this node, when, as whom, and with what it was given here. `followed`: the records after whose change
    /// a run was made here that comes later.
    pub(crate) fn outgoing(&self, q: &Queued, followed: &[String]) -> (String, Vec<(String, String)>) {
        let followed = Some(("x-appd-followed".to_string(), sign::b64(json!(followed).to_string().as_bytes()))).filter(|_| !followed.is_empty());
        // Done at another node and handed to this one: as that one would send it.
        if let Some(made) = q.via.as_ref().map(|via| &via["made"]).filter(|made| made.is_object()) {
            let headers = serde_json::from_value::<BTreeMap<String, String>>(made["headers"].clone()).unwrap_or_default();
            return (made["path"].as_str().unwrap_or_default().to_string(), headers.into_iter().filter(|(name, _)| name != "x-appd-followed").chain(followed).collect());
        }
        let has_identity = self.exec.read().unwrap().as_ref().is_some_and(|e| e.identity(&q.scope).is_some());
        let path = format!("/{}/{}{}", self.config.app, q.scope, q.path);
        // As whoever made it: with the newest session the origin has said is theirs.
        let mut session = q.headers.clone();
        let mut vouched = None;
        if let (true, Some(subject)) = (has_identity, &q.subject) {
            let granted = self.db.lock().grant_for(&q.scope, subject).filter(|g| g.expires > self.time());
            if let Some(grant) = granted {
                session = grant.headers.clone();
                vouched = Some(sign::b64(grant.envelope.as_bytes()));
            }
        }
        let mut headers: Vec<(String, String)> = vec![
            ("content-type".into(), Forms::of(&q.headers).sent.unwrap_or("application/json").into()),
            ("x-appd-replay".into(), q.id.clone()),
            ("x-appd-made-at".into(), q.made_at.to_string()),
            ("x-appd-node".into(), self.key.public()),
            ("x-appd-signature".into(), self.key.sign(&sign::replay_message(&q.id, q.made_at, &q.method, &path, &q.body, &q.inputs, &q.presented))),
        ];
        // Asked at another node, which signed it: what depends on a device depends on that one.
        if let Some(asked) = q.via.as_ref().and_then(|via| via["asked"].as_str()) {
            headers.push(("x-appd-asked".into(), asked.to_string()));
        }
        // What the person it was done for showed: the origin checks all of it again.
        if !q.presented.is_empty() {
            headers.push(("x-appd-presented".into(), q.presented.clone()));
        }
        // What the components were given here. The origin uses it only for a node its
        // operator enrolled. Anyone else's is ignored.
        if !q.inputs.is_empty() {
            headers.push(("x-appd-inputs".into(), sign::b64(q.inputs.as_bytes())));
        }
        for name in SESSION_HEADERS {
            if let Some(value) = session[name].as_str() {
                headers.push((name.to_string(), value.to_string()));
            }
        }
        if let Some(subject) = &q.subject {
            headers.push(("x-appd-as".into(), subject.clone()));
        }
        if let Some(grant) = vouched {
            headers.push(("x-appd-grant".into(), grant));
        }
        headers.extend(followed);
        (path, headers)
    }

    /// For each of these that wait here, the records after whose change a run was made here that comes later among them.
    /// (One that asks something outside just now comes as well, once it is over.)
    fn followed(&self, waiting: &[Queued]) -> Vec<Vec<String>> {
        let begun = self.db.lock().begun();
        let mut followed = after::followed(&waiting.iter().map(|q| (q.touched.clone(), self.follows_what(q))).chain(begun.iter().map(|q| (None, self.follows_what(q)))).collect::<Vec<_>>());
        followed.truncate(waiting.len());
        followed
    }
    /// The record after whose change this is run.
    pub(crate) fn follows_what(&self, q: &Queued) -> Option<String> {
        after::asked(&q.path).map(|(kind, id)| format!("{}/{}/{kind}/{id}", self.config.app, q.scope))
    }
    /// What waits here is being sent.
    pub(crate) fn sends_now(&self) -> bool {
        self.sending.is_taken()
    }

    /// What became of a waiting request at the origin, by the origin's own word (`said`) and nothing else: a status
    /// says nothing of it. Says whether it is over. If not, it waits here and is sent again.
    fn settled(&self, q: &Queued, said: Option<&str>, status: u16, text: &str) -> bool {
        let (db, now) = (self.db.lock(), now_ms());
        match said {
            // A node that is asked first has it now, and sends it on when it can.
            Some("waiting") => db.with(&q.id),
            // ("settled": a person at the origin has dealt with it.)
            Some(state @ ("applied" | "refused" | "held" | "settled")) => db.settle(&q.id, state, status, text, now),
            // What does it at the origin broke down over it each time. It is kept there now, until somebody settles it.
            Some("failed") => db.settle(&q.id, "refused", status, text, now),
            _ => return false,
        }
        true
    }
    /// Whether something waits here that is to be sent now: what is new, and what was not settled once its time comes.
    fn owes(&self) -> bool {
        let left_alone = self.left_alone();
        self.db.lock().owes(left_alone)
    }
    /// Up to which of what waits here it was tried a moment ago, and is not yet tried again.
    fn left_alone(&self) -> i64 {
        let again = self.again.lock().unwrap();
        if now_ms() < again.at { again.tried } else { 0 }
    }
    /// Whether the origin is being told of what was done here, and whoever stands here waits for that: of what is new, and of
    /// what is sent again soon. Not of what is put off by longer than anybody waits here (`TELLS`): people go on meanwhile.
    fn tells_now(&self) -> bool {
        let put_off = {
            let again = self.again.lock().unwrap();
            if u128::from(again.after) >= TELLS.as_millis() { again.tried } else { 0 }
        };
        self.db.lock().owes(put_off)
    }
    /// What was not settled is sent again the next time, however soon that is.
    pub fn put_nothing_off(&self) {
        self.again.lock().unwrap().at = 0;
    }

    /// The count of a request that stands is `by`'s: said by whoever decides here, and in the end by
    /// the origin. This node may have carried it out as well, not knowing of the other (it asked, and
    /// no answer came back): then it takes its own back. Or it had, and it is its own that stands.
    pub(crate) fn stands(&self, q: &Queued, by: Option<&str>) {
        let Some(by) = by.filter(|by| counted_by(q).is_some_and(|had| had != *by)) else { return };
        let _one = self.serial.take();
        let (db, me) = (self.db.lock(), self.key.public());
        let Some(q) = db.request(&q.id) else { return };
        let Ok(mut inputs) = serde_json::from_str::<Inputs>(&q.inputs) else { return };
        let had = inputs.counted.replace(by.to_string());
        let Ok(whole) = db.whole() else { return };
        if (had.as_deref() == Some(&me)) != (by == me) {
            for (name, wrote) in &q.counted {
                let (Some(doc), schema) = (db.doc(name), db.holds(name).flatten()) else { continue };
                let wrote = wrote.iter().map(|(key, n)| (key.clone(), if by == me { -n } else { *n })).collect();
                let doc = merge::take_back(&doc, &wrote, &me);
                db.put_doc(name, schema, &doc);
                db.show(name, schema, &doc);
            }
        }
        db.set_inputs(&q.id, &json!(inputs).to_string());
        if whole.commit().is_ok() && !q.counted.is_empty() {
            self.dirty.store(true, Ordering::SeqCst);
        }
    }

    pub(crate) fn waiting(&self) -> Vec<Queued> {
        self.db.lock().waiting()
    }

    /// Somebody's own device is back when the origin knows what was done there, not when it can be
    /// reached: it is told at once, and asked for nothing else before. (An enrolled one goes on
    /// deciding meanwhile: `answer`. But not where a node that is asked first is there, which decides for others as well: that one is
    /// handed at once what was done here, however long catching up is put off.) `waits`: somebody does, and no longer than `TELLS` after
    /// it began.
    pub(crate) fn tell_first(&self, waits: bool) {
        if self.config.enrolled() && self.leans().is_none() {
            return;
        }
        if !self.online() || !self.owes() {
            *self.telling.lock().unwrap() = None;
            return;
        }
        let since = *self.telling.lock().unwrap().get_or_insert_with(Instant::now);
        let turn = if waits { self.sending.take_within(TELLS.saturating_sub(since.elapsed())) } else { Some(self.sending.take()) };
        if turn.is_some() && self.online() && self.owes() {
            let _ = self.send_waiting(waits.then_some(since));
            // What the origin made of it is in its next copy.
            self.dirty.store(true, Ordering::SeqCst);
            self.tell();
        }
    }

    /// Send what was done here while the origin was out of reach, oldest first: several at once,
    /// each after those it has to do with (framework/core/src/replay.rs). What ten people did in a
    /// day is then with the origin in the time that one person's takes. What does not become anything keeps back
    /// only what has to do with it, or may have; and nothing any more once it was sent often enough (`TRIES`).
    pub fn drain(&self) -> Result<(), String> {
        let _one = self.sending.take();
        self.send_waiting(None)
    }
    /// What was heard of one that was sent, if anything was.
    fn heard_of(&self, q: &Queued, i: usize, answer: Result<Became, Lost>, sending: &Mutex<Sending>) {
        // (What never got there is not done there.)
        let there = !answer.as_ref().is_err_and(|lost| !lost.there && !lost.sent);
        let (over, tried, why, lost) = match answer {
            Ok(said) => {
                // (Said before it no longer waits: see `pull`.)
                self.sent.fetch_add(1, Ordering::SeqCst);
                self.stands(q, said.counted.as_deref());
                let over = self.settled(q, said.is.as_deref(), said.status, &said.answer);
                // (One that is still being carried out there, say, says when to ask again.)
                (over, !over && !said.again, (!over).then(|| format!("the origin could not do it yet (HTTP {})", said.status)), None)
            }
            Err(Lost { there: true, why, .. }) => (false, true, Some(why), None),
            Err(lost) => (false, false, None, Some(lost.why)),
        };
        if tried {
            self.db.lock().tried(&q.id);
        }
        {
            let mut unsure = self.unsure.lock().unwrap();
            if over { unsure.remove(&q.id); } else if there { unsure.insert(q.id.clone()); }
        }
        let mut now = sending.lock().unwrap();
        now.over[i] = over || q.attempts + u32::from(tried) >= TRIES;
        now.why = why.or(now.why.take());
        now.lost = now.lost.take().or(lost);
    }
    /// `since`: somebody has been waiting since then, and what is not on its way soon is left for later.
    fn send_waiting(&self, since: Option<Instant>) -> Result<(), String> {
        let waiting = self.to_send();
        let followed = self.followed(&waiting);
        let after = replay::behind(&waiting.iter().map(|q| q.touched.clone()).collect::<Vec<_>>());
        let left_alone = self.left_alone();
        let (todo, over) = ((0..waiting.len()).filter(|i| waiting[*i].seq > left_alone).collect(), waiting.iter().map(|q| q.seq <= left_alone && q.attempts >= TRIES).collect());
        let (sending, changed) = (Mutex::new(Sending { todo, going: 0, over, why: None, lost: None }), Condvar::new());
        let in_time = || self.goes_on().is_ok() && since.is_none_or(|since| since.elapsed() < TELLS);
        let one = |i: usize| {
            let q = &waiting[i];
            let (path, headers) = self.outgoing(q, &followed[i]);
            let answer = self.ask(&q.method, &path, &headers, q.body.as_bytes(), told::waits(self, since)).map(|answer| {
                // With what the other wrote, before anything is taken back here.
                self.take_sent(&answer);
                came(answer.status, answer.header("x-appd-replay").map(str::to_string), &answer.headers.iter().cloned().collect(), String::from_utf8_lossy(&answer.body).into_owned())
            });
            self.heard_of(q, i, answer, &sending);
        };
        // Several in one request, and the next when the answer is in: for as long as the origin knows how, and there are several.
        let mut made = BTreeMap::new();
        while in_time() {
            // (As it is now: the database is asked for what goes into the list, and nothing is held meanwhile.)
            let (todo, over) = {
                let now = sending.lock().unwrap();
                if now.lost.is_some() {
                    break;
                }
                (now.todo.clone(), now.over.clone())
            };
            let Some(lot) = self.next_lot(&waiting, &followed, &after, (&todo, &over), &mut made).filter(|lot| !lot.is_empty()) else { break };
            {
                let mut now = sending.lock().unwrap();
                now.todo.retain(|i| lot.binary_search(i).is_err());
            }
            // (What it was given here goes in its headers when it goes alone, and not everybody on the way takes long ones.)
            if let [i] = lot[..].iter().filter(|_| lot.len() == 1).filter(|i| waiting[**i].inputs.len() <= IN_HEADERS).copied().collect::<Vec<_>>()[..] {
                one(i);
                continue;
            }
            let told = {
                let now = sending.lock().unwrap();
                lot.iter().filter_map(|i| made.remove(i).map(|(told, _)| Told { after: after[*i].iter().filter(|before| !now.over[**before]).filter_map(|before| lot.binary_search(before).ok()).collect(), ..told })).collect()
            };
            match self.tell_these(told, since) {
                Ok(became) => for (&i, became) in lot.iter().zip(became) {
                    match became {
                        Some(became) => self.heard_of(&waiting[i], i, Ok(became), &sending),
                        None => { sending.lock().unwrap().todo.insert(i); }
                    }
                },
                Err(Some(lost)) => sending.lock().unwrap().lost = Some(lost),
                Err(None) => sending.lock().unwrap().todo.extend(lot),
            }
        }
        let send = || {
            let mut now = sending.lock().unwrap();
            while now.lost.is_none() && !now.todo.is_empty() && in_time() {
                let next = now.todo.iter().copied().find(|i| after[*i].iter().all(|earlier| now.over[*earlier]));
                let Some(i) = next else {
                    // What is left has to do with something that is not over, and waits as that does.
                    if now.going == 0 {
                        return;
                    }
                    now = os::wait(&changed, &sending, now);
                    continue;
                };
                now.todo.remove(&i);
                now.going += 1;
                drop(now);
                one(i);
                now = sending.lock().unwrap();
                now.going -= 1;
                changed.notify_all();
            }
        };
        os::together(os::at_once().min(waiting.len()), &send);
        let mut sent = sending.lock().unwrap();
        if let Some(lost) = sent.lost.take() {
            return Err(lost);
        }
        // (There was no time for all of it: the rest is sent next.)
        if in_time() {
            let (mut again, last) = (self.again.lock().unwrap(), waiting.last().map_or(0, |last| last.seq));
            match sent.why.take() {
                Some(why) => {
                    let after = (again.after * 2).clamp(AGAIN_MS.0, AGAIN_MS.1);
                    *again = Again { tried: last, at: now_ms() + after, after, why: Some(why) };
                }
                None if left_alone == 0 => *again = Again::default(),
                // What is new was sent, or goes with what it has to come after.
                None => again.tried = last,
            }
        }
        Ok(())
    }

    /// Ask the origin for numbers to hand out while it cannot be reached: a block of each
    /// sequence of the components embedded here, where under half a block is left.
    pub fn lease(&self) -> Result<(), String> {
        let Some(exec) = self.exec.read().unwrap().clone() else { return Ok(()) };
        let sequences = sequence::sequences(&exec.published, &exec.holder);
        let low = {
            let db = self.db.lock();
            sequence::low(&sequences, &sequences.keys().map(|key| (key.clone(), db.numbers_left(key))).collect())
        };
        if low.is_empty() {
            return Ok(());
        }
        let sessions: BTreeMap<String, Value> = self.db.lock().sessions().into_iter().collect();
        let answer = self.asks(&format!("/{}/_edge/lease", self.config.app), &json!({ "keys": low, "sessions": sessions }).to_string(), WAITS)?;
        let envelope = answer.json();
        if answer.status != 200 {
            return Err(format!("the origin gave this node no numbers: {}", envelope["error"]["message"].as_str().unwrap_or("no reason given")));
        }
        let (payload, origin) = (envelope["payload"].as_str().unwrap_or(""), envelope["key"].as_str().unwrap_or(""));
        let db = self.db.lock();
        if !sign::verify(origin, &sign::lease_message(payload), envelope["signature"].as_str().unwrap_or("")) || !self.trusts_origin(&db, origin) {
            return Err("the numbers are not signed by this node's origin".into());
        }
        let said: Value = serde_json::from_str(payload).map_err(|e| e.to_string())?;
        if said["node"] != json!(self.key.public()) || said["app"] != json!(self.config.app) {
            return Err("the numbers are for another node".into());
        }
        for block in said["blocks"].as_array().cloned().unwrap_or_default() {
            if let (Some(key), Some(from), Some(to)) = (block["key"].as_str(), block["from"].as_u64(), block["to"].as_u64()) {
                db.add_block(key, from, to);
            }
        }
        Ok(())
    }

    /// Take the origin's copy of what this node's reads touch, and drop what was guessed here.
    ///
    /// An enrolled node holds all that was ever done at it, so it asks for what may have changed and
    /// a few of the others in turn (`Db::kept`), many at a time. What it may hold at all is its
    /// team's to say, which a new composition can change: then it asks that of everything.
    pub fn pull(&self) -> Result<(), String> {
        let since = self.since();
        // (`unheard`: what others did of what is in the records settled by merge, should nobody have told the origin. Whoever did it may
        // have broken for good.)
        let (sessions, mut reads, held, docs, all, unheard) = {
            let db = self.db.lock();
            let enrolled = self.config.enrolled();
            let asked = db.meta("held_as").is_some_and(|had| had == self.runs(&db));
            (db.sessions(), db.reads(), db.kept(enrolled.then_some(ANEW)), db.docs(), if enrolled && !asked { db.kept(None) } else { Vec::new() }, if enrolled { db.to_be_heard(now_ms()) } else { BTreeMap::new() })
        };
        // And what the components embedded here said to read ahead, as whoever is using this node.
        let exec = self.exec.read().unwrap().clone();
        if let Some(exec) = exec {
            for (scope, path) in exec.ahead() {
                let nobody = json!({});
                let headers = sessions.iter().find(|(s, _)| s == &scope).map(|(_, h)| h).unwrap_or(&nobody);
                let subject = self.signed_in(&exec, &scope, headers, None, false).ok().and_then(|who| who.subject);
                let path = match (path.contains(":subject"), subject) {
                    (false, _) => path,
                    (true, Some(subject)) => path.replace(":subject", &subject),
                    (true, None) => continue,
                };
                if !reads.contains(&(scope.clone(), path.clone())) {
                    reads.push((scope, path));
                }
            }
        }
        let path = format!("/{}/_edge/replica", self.config.app);
        let sessions: BTreeMap<String, Value> = sessions.into_iter().collect();
        let request = |entities: Vec<String>| json!({ "enrolled": self.config.enrolled(), "sessions": sessions, "entities": entities });
        // This node's copies of the records that are settled by merge go with the first request:
        // the origin merges them into its own, and answers with what that comes to.
        let settled: BTreeSet<&str> = docs.iter().map(|(name, _, _)| name.as_str()).collect();
        let (merged, plain): (Vec<String>, Vec<String>) = held.into_iter().partition(|name| settled.contains(name.as_str()));
        let mut parts = plain.chunks(IN_ONE);
        let mut first = request(merged.into_iter().chain(parts.next().unwrap_or_default().iter().cloned()).collect());
        first["docs"] = docs.into_iter().map(handed).collect();
        first["reads"] = reads.iter().map(|(scope, path)| json!({ "scope": scope, "path": path })).collect();
        first["holds"] = json!(all);
        if !unheard.is_empty() {
            first["unsent"] = json!(unheard);
        }
        let requests: Vec<Value> = std::iter::once(first).chain(parts.map(|part| request(part.to_vec()))).collect();
        let take = |body: &Value| -> Result<Value, String> {
            let body = body.to_string();
            let answer = self.asks(&path, &body, Within::for_much(body.len(), false))?;
            let said = answer.json();
            if answer.status != 200 {
                return Err(format!("the origin refused this node a copy: {}", said["error"]["message"].as_str().unwrap_or("no reason given")));
            }
            Ok(said)
        };
        let answers = several(&requests, take)?;
        // Any change that the origin is asked for by now may be in these already.
        self.none_passes();
        let given = |what: &str| -> Vec<Value> { answers.iter().flat_map(|said| said[what].as_array().cloned().unwrap_or_default()).collect() };
        let (mut entities, refused, said) = (given("entities"), given("refused"), &answers[0]);
        match said["generation"].as_u64() {
            Some(theirs) if theirs != self.generation() => self.bundle()?,
            Some(_) => {}
            // Not the origin's, but another node's.
            None => entities.retain(|e| self.exec.read().unwrap().as_ref().is_some_and(|exec| readable_here(exec, e["name"].as_str().unwrap_or(""), &e["schema"]))),
        }
        if self.takes(&since, entities, refused, Some((said, &unheard)))? {
            self.synced();
        }
        Ok(())
    }

    /// Before somebody is asked for copies: what they are taken by.
    fn since(&self) -> Since {
        Since { left: self.left.load(Ordering::SeqCst), sent: self.sent.load(Ordering::SeqCst), taken: self.taken.lock().unwrap().0 }
    }

    /// Take copies of records, as they are where they were made, and let go of those that are not this node's to hold. `all`: it had asked for all that
    /// it holds, and that is what was said, and which changes it had said may be unknown there. Otherwise these are of some records only, and came
    /// with the answer to a change: nothing is done to any other, and one that something was done to here which still waits is left for the
    /// next time. Says whether they were taken.
    fn takes(&self, since: &Since, mut entities: Vec<Value>, refused: Vec<Value>, all: Option<(&Value, &BTreeMap<String, Vec<String>>)>) -> Result<bool, String> {
        let named = |e: &Value| e["name"].as_str().unwrap_or("").to_string();
        let mut refused: Vec<String> = refused.into_iter().filter_map(|n| n.as_str().map(str::to_string)).collect();
        let _one = self.serial.take();
        // (Held until it is known what still waits: nothing is sent in between.)
        let db = self.db.lock();
        // It was asked for somebody who has left since: it is asked for again, as whoever is here. Or
        // the origin was told of something meanwhile, which may not be in this.
        if since.left != self.left.load(Ordering::SeqCst) || since.sent != self.sent.load(Ordering::SeqCst) {
            self.dirty.store(true, Ordering::SeqCst);
            return Ok(false);
        }
        if all.is_none() {
            // (What the copies here lack is still to be done on them, though the origin may have heard of it by now and have it in these.)
            let done: Vec<Queued> = db.waiting().into_iter().filter(|q| q.mode != "queue").chain(db.lacked()).collect();
            if done.iter().any(|q| q.touched.is_none()) {
                return Ok(false);
            }
            let ours = |name: &str| done.iter().flat_map(|q| &q.touched).any(|touched| touched.contains_key(name));
            entities.retain(|e| !ours(&named(e)));
            refused.retain(|name| !ours(name));
        }
        // Nor does this node know of what the origin may have made as well whether it is in these: done again on top of them, it would be
        // there twice. What it wrote stays as it is here until the origin says what became of it, and that is asked before the next copies.
        let made_there = self.written_there_too(&db);
        entities.retain(|e| !made_there.contains(&named(e)));
        refused.retain(|name| !made_there.contains(name));
        // The operator took the scope of these from this node, and something was done in it before the node had heard of that, which the origin has
        // yet to be told. What that counted is in the record here and nowhere else: it goes once the origin has both.
        let scopes = self.scopes();
        let taken_away = |name: &String| scopes.as_ref().is_some_and(|scopes| !scopes.iter().any(|scope| name.split('/').nth(1) == Some(scope)));
        // (All that waits is read only where there is such a record: this is done with the answer to each change.)
        let waits = if refused.iter().any(taken_away) { db.waiting() } else { Vec::new() };
        let owed_there = |name: &String| taken_away(name) && waits.iter().any(|q| q.mode == "run" && q.state == "pending" && (wrote_in(q, name) || q.counted.contains_key(name)));
        // These stay as they are here, and so do those of which it is not known what is in the origin's copy.
        let owes: Vec<String> = refused.iter().filter(|name| owed_there(name)).cloned().collect();
        let all_go = owes.is_empty();
        refused.retain(|name| !owes.contains(name));
        let stay: BTreeSet<String> = made_there.into_iter().chain(owes).collect();
        // What is here may have come later than this was made (framework/core/src/nodes.rs, `newer`).
        let at = |e: &Value| serde_json::from_value::<Written>(e["at"].clone()).ok();
        let had = entities.len() + refused.len();
        {
            let (_, taken) = &*self.taken.lock().unwrap();
            entities.retain(|e| e["doc"].is_object() || newer(taken.get(&named(e)), at(e).as_ref(), since.taken));
            refused.retain(|name| newer(taken.get(name), None, since.taken));
        }
        if entities.len() + refused.len() < had {
            self.dirty.store(true, Ordering::SeqCst);
        }
        let came: Vec<(String, Option<Written>)> = entities.iter().map(|e| (named(e), at(e))).chain(refused.iter().map(|name| (name.clone(), None))).collect();
        let vouched: Vec<Value> = entities.iter().map(|e| json!({ "name": e["name"], "vouched": e["vouched"] })).collect();
        let (merged, plain): (Vec<Value>, Vec<Value>) = entities.into_iter().partition(|e| e["doc"].is_object());
        // What the origin is to run after a while: should it be out of reach by then, this node does.
        let owed: Vec<(String, Option<Owed>)> = plain.iter().map(|e| (named(e), e["owed"].as_u64().map(|at| Owed::new(at, at)))).collect();
        let in_plain: Vec<(String, Unsent, bool)> = plain.iter().map(|e| (named(e), unsent(e), e["unsent"].is_object())).collect();
        let entities: Vec<(String, Option<u32>, Vec<(String, Value)>)> = plain.into_iter().map(|e| {
            let state = e["state"].as_array().cloned().unwrap_or_default().into_iter().map(|kv| (kv["key"].as_str().unwrap_or("").to_string(), kv["value"].clone())).collect();
            (named(&e), e["schema"].as_u64().map(|s| s as u32), state)
        }).collect();
        if let Some((said, _)) = all {
            self.take_withdrawn(&said["withdrawn"]);
        }
        let went = {
            // All of it or none: what is put back here is not to be found half done.
            let whole = db.whole()?;
            let refused = db.forget(&refused);
            self.take_vouched(&vouched);
            // The origin's copy of a record settled by merge is one more copy: it is
            // merged into this node's, and what this node wrote stays its own.
            for e in &merged {
                let (Some(name), Ok(theirs)) = (e["name"].as_str(), serde_json::from_value::<Doc>(e["doc"].clone())) else { continue };
                let (joined, schema) = (self.joined(&db.doc(name).unwrap_or_default(), &theirs, e), newest(&db, e));
                db.put_doc(name, schema, &joined);
                if all.is_none() {
                    db.show(name, schema, &joined);
                }
                db.has_now(name, &unsent(e), false);
            }
            // The origin's word, and not another node's: it has all of these but for those it says it has not heard of.
            if let Some((said, unheard)) = all.filter(|(said, _)| said["generation"].is_u64()) {
                unheard.iter().filter(|(id, _)| said["unheard"].as_array().is_none_or(|still| !still.contains(&json!(id)))).for_each(|(id, names)| db.heard_of(id, names));
            }
            let emptied = db.take_copy(&entities, now_ms(), all.map(|_| &stay));
            // (Of what was changed here and is still to be sent the origin knows nothing yet.)
            let (waiting, exec) = (db.waiting(), self.exec.read().unwrap().clone());
            for (name, these, said) in &in_plain {
                db.has_now(name, these, true);
                // Whoever does not say which are in it, the origin or a node of an earlier version, has what it was told, or did.
                for q in waiting.iter().filter(|q| !said && q.mode == "with" && wrote_in(q, name)) {
                    db.has_now(name, &Unsent::from([(counted_by(q).unwrap_or_default(), BTreeMap::from([(q.id.clone(), q.made_at)]))]), true);
                }
            }
            let runs: BTreeSet<String> = self.followed(&waiting).into_iter().flatten().collect();
            let mine = |name: &String| runs.contains(name) || waiting.iter().any(|q| wrote_in(q, name));
            for (name, owed) in owed.iter().filter(|(name, _)| !mine(name)) {
                db.owe(name, owed.as_ref().filter(|_| exec.as_ref().is_some_and(|exec| exec.follows(name))));
            }
            if all.is_some() && all_go {
                db.set_meta("held_as", &self.runs(&db));
            }
            if all.is_some() {
                // What still waits was done on top of the old copies, and these lack it. Whatever else those lacked is in these.
                db.lacks_nothing()?;
                waiting.iter().filter(|q| ["run", "with"].contains(&q.mode.as_str())).try_for_each(|q| db.lacks(&q.id))?;
            }
            whole.commit()?;
            refused || emptied
        };
        {
            let (turns, taken) = &mut *self.taken.lock().unwrap();
            *turns += 1;
            // (It is about those that cross, and nothing is under way for that long.)
            if taken.len() > TAKEN {
                taken.retain(|_, one| one.turn + 100 > *turns);
            }
            taken.extend(came.into_iter().map(|(name, at)| (name, Taken { at, turn: *turns })));
        }
        // A record that is gone for good at the origin, or no longer this device's to hold, is gone here too.
        if went {
            db.leave_nothing_beside();
        }
        if all.is_some() {
            drop(db);
            self.lacking.store(false, Ordering::SeqCst);
            self.redo();
        }
        Ok(true)
    }

    /// The records that something was written in here which the origin may have made as well (`unsure`), and so what follows it. One that was
    /// sent often enough is waited for no longer.
    pub(crate) fn written_there_too(&self, db: &Db) -> BTreeSet<String> {
        let mut names = BTreeSet::new();
        if self.unsure.lock().unwrap().is_empty() {
            return names;
        }
        let waiting = db.waiting();
        let unsure = {
            let mut unsure = self.unsure.lock().unwrap();
            unsure.retain(|id| waiting.iter().any(|q| q.id == *id));
            unsure.clone()
        };
        for q in waiting.iter().filter(|q| !["queue", "with"].contains(&q.mode.as_str()) && q.state == "pending" && q.attempts < TRIES) {
            let follows = || after::asked(q.path.split('?').next().unwrap_or("")).is_some_and(|(kind, id)| names.contains(&format!("{}/{}/{kind}/{id}", self.config.app, q.scope)));
            if unsure.contains(&q.id) || follows() {
                names.extend(q.touched.iter().flatten().filter(|(_, wrote)| **wrote).map(|(name, _)| name.clone()));
                // (And where it counted something in a record settled by merge: the origin's count and this node's would both be in there.)
                names.extend(q.counted.keys().cloned());
            }
        }
        names
    }

    /// The origin is about to be asked for a change. Whoever asks keeps this until there is an answer, or until the change was done here in its place.
    pub(crate) fn passes(&self) -> Passes<'_> {
        let mut all = self.passed_on.0.lock().unwrap_or_else(|e| e.into_inner());
        all.0 += 1;
        let number = all.0;
        all.1.insert(number);
        Passes { node: self, number }
    }
    /// Whether the origin is being asked for a change right now.
    fn asks_for_one(&self) -> bool {
        !self.passed_on.0.lock().unwrap_or_else(|e| e.into_inner()).1.is_empty()
    }
    /// Wait until it is known of every change that the origin is being asked for now whether it was done there or here. A copy that came
    /// meanwhile may have it in it: were it taken before, and the change then done here, it would be there twice. What is asked for
    /// from here on is not waited for, so this takes no longer than an answer may.
    fn none_passes(&self) {
        let mut all = self.passed_on.0.lock().unwrap_or_else(|e| e.into_inner());
        let last = all.0;
        while all.1.first().is_some_and(|first| *first <= last) {
            all = os::wait(&self.passed_on.1, &self.passed_on.0, all);
        }
    }

    /// Whoever is to run something here has the turn. What was done already and is in no copy here yet is done here first, at another node
    /// for whoever uses this one, say: they were told so, and it is on their screen whatever becomes of that node.
    pub(crate) fn one(&self) -> impl Drop + '_ {
        let one = self.serial.take();
        if self.lacking.swap(false, Ordering::SeqCst) {
            self.redo();
        }
        one
    }
    /// Do this with the turn, which is given back while it gets what it needs.
    pub(crate) fn in_turn(&self, runs: &mut Runs, does: impl Fn(&Runs) -> Result<Response, Needs>) -> Response {
        loop {
            let done = { let _one = self.one(); does(runs) };
            let needs = match done {
                Ok(said) => return said,
                Err(needs) => needs,
            };
            if let Err(moving) = self.gets(needs, runs) {
                return *moving;
            }
        }
    }
    /// The node that asked for this through here, as far as it is known still.
    pub(crate) fn asked_through(&self, q: &Queued) -> Option<Asker> {
        let via = q.via.as_ref()?;
        Some(Asker { node: serde_json::from_value(via["node"].clone()).ok()?, grant: None, promised: None, via: via.clone(), followed: Vec::new() })
    }
    /// Do again what the copies here lack, one after the other as it was done: what this node did, and what another did for whoever uses it.
    /// A node may end in the middle of this. Each is taken off the list in the same step in which it is in the copies, so that whoever
    /// starts anew goes on with the next, and nothing is in there twice.
    fn redo(&self) {
        // (Shut, or with nothing to run yet, a node could do none of it. It stays on the list.)
        if self.exec.read().unwrap().is_none() || self.shut().is_some() {
            self.lacking.store(true, Ordering::SeqCst);
            return;
        }
        let lacked = self.db.lock().lacked();
        lacked.iter().for_each(|q| self.redo_one(q));
    }
    fn redo_one(&self, q: &Queued) {
        // (Another node may have said by now that its copy had it.)
        let has = |q: &Queued| { let has = self.db.lock().having(&q.id); q.touched.iter().flatten().all(|(name, wrote)| !wrote || has.contains_key(name)) };
        if q.mode != "with" || !has(q) {
            let (path, query) = q.path.split_once('?').unwrap_or((&q.path, ""));
            // With the clock readings and ids it had the first time: what it made then
            // (a session's token, say) is what it makes now.
            let mut runs = Runs { given: serde_json::from_str(&q.inputs).ok(), named: Some((&q.id, None)), quiet: true, ..Runs::default() };
            let (shows, on) = (self.showed_for(q), self.asked_through(q));
            while let Err(needs) = self.here_now(&q.method, &q.scope, path, query, &q.headers, Forms::of(&q.headers), &q.body, &runs, shows.as_ref(), on.as_ref(), false, &mut None) {
                // (Its component cannot be had just now. It stays on the list, for the next copies or the next start.)
                if self.gets(needs, &mut runs).is_err() {
                    return;
                }
            }
        }
        // (It wrote nothing this time, or was there.)
        self.db.lock().lacks_no_more(&q.id);
    }

    /// What this node runs, by name: which composition, and what of it.
    fn runs(&self, db: &Db) -> String {
        format!("{}/{}", self.generation(), db.meta("listed").unwrap_or_default())
    }

    // ------------------------------------------------------------------ other nodes

    /// The other nodes the operator enrolled for a scope this one holds, as the origin's
    /// signed bundle listed them.
    pub(crate) fn enrolled(&self) -> Vec<Enrolled> {
        self.db.lock().meta("nodes").and_then(|text| serde_json::from_str(&text).ok()).unwrap_or_default()
    }

    /// Is an entity one this node and that one both settle by merge: of a scope both are
    /// enrolled for, and of a kind whose team said so?
    fn shared(&self, exec: &Exec, name: &str, with: &Enrolled) -> bool {
        let mut parts = name.splitn(4, '/');
        let (app, scope, kind) = (parts.next().unwrap_or(""), parts.next().unwrap_or(""), parts.next().unwrap_or(""));
        self.config.enrolled() && app == self.config.app && with.scopes.iter().any(|s| s == scope) && exec.holder.scopes.as_ref().is_some_and(|mine| mine.iter().any(|s| s == scope))
            && exec.snapshot().episodes.values().any(|ep| ep.scope == scope && ep.entities.get(kind).is_some_and(|k| k.merge.is_some()))
    }

    /// This node's copy of a record settled by merge, with another's. Where that one did a change which the origin may have done as well
    /// (`unsure`), it is the one to say what of the origin's is in there: this node may have that change from the origin already.
    fn joined(&self, mine: &Doc, theirs: &Doc, copy: &Value) -> Doc {
        let me = self.key.public();
        if copy["unsure"] == json!(true) { merge::join_from(&merge::without(mine, merge::ORIGIN), theirs, &me) } else { merge::join_from(mine, theirs, &me) }
    }

    /// This node's copies of the records it shares with another node.
    pub(crate) fn docs_for(&self, with: Option<&Enrolled>) -> Vec<Value> {
        let exec = self.exec.read().unwrap().clone();
        let (Some(with), Some(exec), None) = (with, exec, self.shut()) else { return Vec::new() };
        let db = self.db.lock();
        let made_there = self.written_there_too(&db);
        db.docs().into_iter().filter(|(name, _, _)| self.shared(&exec, name, with)).map(|one| {
            let (unsent, unsure) = (db.unsent(&one.0), made_there.contains(&one.0));
            let mut one = handed(one);
            one["unsent"] = json!(unsent);
            if unsure {
                one["unsure"] = json!(true);
            }
            one
        }).collect()
    }

    /// Merge another node's copies into this one's. Returns how many were taken, and the
    /// names of those that were not: not shared with that node, not settled by merge, or in a form that nobody here can read.
    pub(crate) fn take_docs(&self, from: Option<&Enrolled>, docs: &[Value]) -> (usize, Vec<String>) {
        let (mut taken, mut refused, mut changed) = (0, Vec::new(), false);
        let exec = self.exec.read().unwrap().clone();
        let exec = exec.filter(|_| self.shut().is_none());
        let _one = self.serial.take();
        for d in docs {
            let name = d["name"].as_str().unwrap_or("");
            let theirs = serde_json::from_value::<Doc>(d["doc"].clone()).ok();
            let (Some(from), Some(exec), Some(theirs)) = (from, &exec, theirs) else {
                refused.push(name.to_string());
                continue;
            };
            if !self.shared(exec, name, from) || !readable_here(exec, name, &d["schema"]) {
                refused.push(name.to_string());
                continue;
            }
            let db = self.db.lock();
            let mine = db.doc(name).unwrap_or_default();
            // What the origin counted may have a change in it that was done here as well, or is about to be. It had this from the origin, and
            // does not know. The origin itself says it once it is known what became of that change.
            let theirs = if self.asks_for_one() || self.written_there_too(&db).contains(name) { merge::without(&theirs, merge::ORIGIN) } else { theirs };
            let joined = self.joined(&mine, &theirs, d);
            db.has_now(name, &unsent(d), false);
            taken += 1;
            if joined != mine {
                let schema = newest(&db, d);
                db.put_doc(name, schema, &joined);
                db.show(name, schema, &joined);
                changed = true;
            }
        }
        if changed {
            // The origin has not heard of this yet, and whoever is looking should look again.
            self.dirty.store(true, Ordering::SeqCst);
            self.tell();
        }
        (taken, refused)
    }

    /// Something this node says to another, signed.
    pub(crate) fn said(&self, payload: Value) -> Value {
        let payload = payload.to_string();
        json!({ "key": self.key.public(), "signature": self.key.sign(&sign::mesh_message(&payload)), "payload": payload })
    }

    /// What another node said, if it is signed by the key it names and was said just now.
    pub(crate) fn heard(envelope: &Value) -> Option<(String, Value)> {
        let (key, payload) = (envelope["key"].as_str()?, envelope["payload"].as_str()?);
        if !sign::verify(key, &sign::mesh_message(payload), envelope["signature"].as_str()?) {
            return None;
        }
        let said: Value = serde_json::from_str(payload).ok()?;
        (now_ms().abs_diff(said["time"].as_u64()?) <= CLOCK_SLACK_MS).then(|| (key.to_string(), said))
    }

    /// The requests waiting here, each sealed for the origin: what a node that carries them
    /// is given. `tag` names a request without saying anything of it. What nobody would carry waits here.
    fn sealed(&self) -> Vec<Value> {
        let Some(origin) = self.db.lock().meta("origin-seal") else { return Vec::new() };
        let waiting = self.waiting();
        let followed = self.followed(&waiting);
        waiting.iter().zip(&followed).filter_map(|(q, followed)| {
            let (path, headers) = self.outgoing(q, followed);
            let text = json!({ "id": q.id, "method": q.method, "path": path, "headers": headers.into_iter().collect::<BTreeMap<_, _>>(), "body": q.body, "under": seal::answer_key(&self.key, &q.id) }).to_string();
            let mut entropy = [0u8; 64];
            os::random(&mut entropy).ok()?;
            let sealed = seal::seal(&origin, text.as_bytes(), entropy).filter(|sealed| sealed.len() <= CARRIED_BYTES)?;
            Some(json!({ "tag": sign::sha256hex(q.id.as_bytes()), "sealed": sealed }))
        }).collect()
    }

    /// What became of requests of this node that another carried: each sealed under the key this
    /// node gave for it, and signed by the origin. Anything else is ignored.
    fn take_outcomes(&self, outcomes: &[Value]) -> usize {
        let (mut settled, waiting) = (0, self.waiting());
        for sealed in outcomes.iter().filter_map(Value::as_str) {
            let Some(envelope) = seal::read_answer(&self.key, waiting.iter().map(|q| q.id.as_str()), sealed).and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok()) else { continue };
            let (Some(payload), Some(origin), Some(signature)) = (envelope["payload"].as_str(), envelope["key"].as_str(), envelope["signature"].as_str()) else { continue };
            let trusted = sign::verify(origin, &sign::outcome_message(payload), signature) && self.trusts_origin(&self.db.lock(), origin);
            let Some(said) = trusted.then(|| serde_json::from_str::<Value>(payload).ok()).flatten() else { continue };
            let waiting = self.waiting().into_iter().find(|q| said["id"] == json!(q.id));
            if let Some(q) = waiting {
                self.stands(&q, said["counted"].as_str());
                settled += usize::from(self.settled(&q, said["state"].as_str(), said["status"].as_u64().unwrap_or(0) as u16, said["answer"].as_str().unwrap_or("")));
            }
        }
        if settled > 0 {
            self.tell();
        }
        settled
    }

    /// Say something to another node, or ask who it is (`null`).
    pub(crate) fn say_to(&self, url: &str, body: &Value, within: Within) -> Result<Answered, Lost> {
        let (method, said) = if body.is_null() { ("GET", Vec::new()) } else { ("POST", body.to_string().into_bytes()) };
        self.wire.request(method, url, &[("content-type".into(), "application/json".into())], &said, within).map_err(|lost| Lost { why: format!("{url} could not be reached: {}", lost.why), ..lost })
    }
    /// The same, where a refusal is no answer.
    fn post(&self, url: &str, body: &Value) -> Result<Value, String> {
        let answer = self.say_to(url, body, Within::for_much(body.to_string().len(), false)).map_err(|lost| lost.why)?;
        let said = answer.json();
        if answer.status >= 400 {
            return Err(format!("{url} refused: {}", said["error"]["message"].as_str().unwrap_or("no reason given")));
        }
        Ok(said)
    }

    /// Turn to the nodes this one can reach directly: exchange copies of the records it shares
    /// with each, hand each the requests waiting here, and take back what became of them.
    pub fn mesh(&self) -> Result<Value, String> {
        if self.apart.load(Ordering::SeqCst) {
            return Err("this node is cut off from every other".into());
        }
        let _one = self.meshing.take();
        self.last_mesh.store(now_ms(), Ordering::SeqCst);
        let peers = self.peers.read().unwrap().clone();
        let known = self.enrolled();
        let mut report = Vec::new();
        for peer in peers {
            let one = (|| -> Result<Value, String> {
                // Who is there? What it is given depends on it.
                let there = self.post(&peer, &Value::Null)?;
                let enrolled = known.iter().find(|node| there["key"] == json!(node.key));
                let sealed = self.sealed();
                let (mut parts, mut first, mut settled) = (at_once(&sealed), None, 0);
                // The copies go with the first of it. There is one even if nothing waits here.
                while first.is_none() || !parts.is_empty() {
                    let part = if parts.is_empty() { &[] } else { parts.remove(0) };
                    let docs = if first.is_none() { self.docs_for(enrolled) } else { Vec::new() };
                    let answer = self.post(&peer, &self.said(json!({ "time": now_ms(), "app": self.config.app, "docs": docs, "sealed": part })))?;
                    let (key, said) = Self::heard(&answer).ok_or("what it answered is not signed by the key it names")?;
                    if there["key"] != json!(key) {
                        return Err("it answered with another key than it said was its own".into());
                    }
                    let (taken, _) = self.take_docs(enrolled, said["docs"].as_array().map(Vec::as_slice).unwrap_or_default());
                    settled += self.take_outcomes(said["outcomes"].as_array().map(Vec::as_slice).unwrap_or_default());
                    first.get_or_insert((taken, said));
                }
                let (taken, said) = first.unwrap_or_default();
                Ok(json!({ "peer": peer, "enrolled": enrolled.map(|node| node.name.clone()), "merged": taken, "theyMerged": said["taken"], "theyRefused": said["refused"], "handedOver": sealed.len(), "settled": settled }))
            })();
            report.push(one.unwrap_or_else(|problem| json!({ "peer": peer, "problem": problem })));
        }
        Ok(json!({ "peers": report }))
    }

    /// What another node says to this one is said for this start of it and for the nodes it knows now. So one that
    /// was refused, because this node did not know the other yet, is refused later on as well, whoever sends it.
    pub(crate) fn said_for(&self) -> String {
        format!("{} {}", self.since, self.lists.load(Ordering::SeqCst))
    }

    /// Who this node is, for a node that is about to say something to it.
    pub fn hello(&self) -> Value {
        json!({ "key": self.key.public(), "word": self.said(json!({ "time": now_ms(), "app": self.config.app, "seal": seal::public(&self.key), "since": self.said_for() })) })
    }

    /// What another node says to this one: its copies of shared records, and requests of its
    /// own to carry. Answered with this node's copies, and what became of what it carried.
    pub fn receive(&self, envelope: &Value) -> Response {
        if self.apart.load(Ordering::SeqCst) {
            return Response::error(503, "OFFLINE", "this node is cut off from every other");
        }
        if let Some(sealed) = envelope["sealed"].as_str() {
            return self.asked(sealed);
        }
        let Some((sender, said)) = Self::heard(envelope) else {
            return Response::error(400, "UNSIGNED", "what a node says to another is signed by its key, and said just now");
        };
        if self.removed.load(Ordering::SeqCst) {
            return Response::error(403, "REMOVED", "this node was removed from the application by its operator");
        }
        if said["app"] != json!(self.config.app) {
            return Response::error(409, "OTHER_APP", format!("this node runs \"{}\"", self.config.app));
        }
        let known = self.enrolled();
        let enrolled = known.iter().find(|node| node.key == sender);
        let (taken, refused) = self.take_docs(enrolled, said["docs"].as_array().map(Vec::as_slice).unwrap_or_default());
        // Carried for anyone, within limits: what is carried is sealed, and nothing is done
        // on the strength of it here.
        let mut kept = false;
        {
            let db = self.db.lock();
            for one in said["sealed"].as_array().map(Vec::as_slice).unwrap_or_default() {
                let (Some(tag), Some(sealed)) = (one["tag"].as_str(), one["sealed"].as_str()) else { continue };
                kept |= db.carry(&sender, tag, sealed);
            }
        }
        if kept && self.online() {
            let _ = self.forward();
        }
        let outcomes = self.db.lock().hand_back(&sender);
        Response::json(200, &self.said(json!({ "time": now_ms(), "docs": self.docs_for(enrolled), "outcomes": outcomes, "taken": taken, "refused": refused })))
    }

    /// Give the origin what this node carries for others, and keep what became of each for
    /// the node that made it. One at a time: sent twice at once, the second is told that the
    /// first is being carried out, and that is not what became of it.
    pub fn forward(&self) -> Result<(), String> {
        let _one = self.forwarding.take();
        let mut last = 0;
        loop {
            self.goes_on()?;
            // Each once: what became of one may not be kept (the disk is full, say), and it waits here still.
            let waiting = self.db.lock().to_forward(last);
            let Some((row, _)) = waiting.last() else { return Ok(()) };
            last = *row;
            let path = format!("/{}/_edge/relay", self.config.app);
            let body = json!({ "sealed": waiting.iter().map(|(_, sealed)| sealed.as_str()).collect::<Vec<_>>() });
            let answer = self.send("POST", &path, &[("content-type".to_string(), "application/json".to_string())], body.to_string().as_bytes())?;
            let outcomes = answer.json()["outcomes"].as_array().cloned().unwrap_or_default();
            if answer.status != 200 || outcomes.len() < waiting.len() {
                return Ok(());
            }
            let db = self.db.lock();
            for ((row, _), outcome) in waiting.iter().zip(outcomes) {
                db.forwarded(*row, outcome.as_str());
            }
        }
    }

    /// What this node carries for others: who for, and how much. Not what: it cannot read it.
    pub fn carried(&self) -> Value {
        let db = self.db.lock();
        let Ok(mut q) = db.0.prepare("SELECT sender, LENGTH(sealed), outcome IS NOT NULL FROM carried ORDER BY seq") else { return json!({ "requests": [] }) };
        let rows: Vec<Value> = q.query_map([], |r| Ok(json!({ "from": r.get::<_, String>(0)?, "bytes": r.get::<_, i64>(1)?, "forwarded": r.get::<_, bool>(2)? }))).map(|rows| rows.flatten().collect()).unwrap_or_default();
        json!({ "requests": rows })
    }

    /// Everything a node does when it can reach the origin: take the bundle if it changed,
    /// renew who people are, send what is waiting, take the origin's copy.
    pub fn sync(&self) -> Result<(), String> {
        if self.config.on_its_own() {
            return self.newer();
        }
        let _one = self.catching_up.take();
        let (began, answers) = (now_ms(), self.answers.load(Ordering::SeqCst));
        // What changes from here on, while this asks, is for the next time.
        self.dirty.store(false, Ordering::SeqCst);
        let out = (|| {
            if self.removed.load(Ordering::SeqCst) {
                // What was done here is handed in, for a person there to look at, and then it is
                // gone from here too. And the operator may have enrolled this node again.
                self.drain()?;
                if self.waiting().is_empty() {
                    self.db.lock().let_go_of_outbox().map_err(|e| e.to_string())?;
                }
            }
            // Whoever decides cannot reach the origin either: it takes what was done here, and gives
            // what it has. The rest is the origin's.
            if self.leans_alone() {
                self.drain()?;
                return self.pull();
            }
            // What waits here is told after these, and not before: they bring the newest word on who each session is (`grants`), and
            // a change that goes with one that ran out meanwhile would be refused for good. An answer to them that does not come
            // is not waited for long (waits.rs).
            self.bundle()?;
            // Which scopes and which numbers these are about the bundle says. None of them needs what another is told.
            let exec = self.exec.read().unwrap().clone();
            let grants = || {
                if let Some(exec) = &exec {
                    self.grants(exec);
                }
                Ok(())
            };
            let asks: [&(dyn Fn() -> Result<(), String> + Sync); 3] = [&|| self.renew_enrolment(), &grants, &|| self.lease()];
            several(&asks, |ask| ask())?;
            let Some(exec) = exec else { return Ok(()) };
            self.drain()?;
            // What other nodes handed this one to carry goes now too.
            self.forward()?;
            self.hand_over()?;
            // Whoever left, and had something waiting: it has been sent now.
            if self.let_go_of_whoever() {
                self.grants(&exec);
            }
            self.pull()
        })();
        // An origin that took long to fail has enough to do: every node asking it again at once
        // is what would keep it from getting through. It is left alone for as long as it took. And one that says no says it again:
        // half a second goes by at first, and twice as long each time, up to a minute; up to five seconds where there is nothing to
        // run yet, since somebody may be about to enrol this node, and waits for it. (Where nobody answered, nobody said no: whoever
        // is asked first may be changing hands, and that is over any moment.)
        let (now, heard) = (now_ms(), self.answers.load(Ordering::SeqCst) != answers);
        let failed = if out.is_ok() || !heard { 0 } else { self.failed.load(Ordering::SeqCst) + 1 };
        self.failed.store(failed, Ordering::SeqCst);
        let most = if self.exec.read().unwrap().is_none() { 5_000 } else { AGAIN_MS.1 };
        let rest = if self.removed.load(Ordering::SeqCst) {
            5_000
        } else {
            let grown = if failed == 0 { 0 } else { about((500 << (failed - 1).min(7)).min(most) * 2 / 3) };
            now.saturating_sub(began).min(WAITS.as_millis() as u64).max(grown).max(self.turned_down())
        };
        self.rests.store(if out.is_err() { now + rest } else { 0 }, Ordering::SeqCst);
        if out.is_err() {
            self.dirty.store(true, Ordering::SeqCst);
        }
        if out.is_ok() {
            self.how.caught_up();
        }
        *self.problem.lock().unwrap() = out.clone().err();
        self.tell();
        out
    }

    /// The origin's word on each session used here, and on what holds with none.
    fn grants(&self, exec: &Exec) {
        // (Taken first: the database is not held while the origin is asked.)
        let sessions = self.db.lock().sessions();
        let relies = exec.relies();
        let (used, nobody) = (sessions.iter().filter(|(scope, _)| exec.identity(scope).is_some() || relies.contains(scope)), json!({}));
        let asks: Vec<(&String, &Value)> = used.map(|(scope, headers)| (scope, headers)).chain(relies.iter().map(|scope| (scope, &nobody))).collect();
        let _ = several(&asks, |(scope, headers)| {
            self.goes_on()?;
            let _ = self.grant(scope, headers, self.by_itself(WAITS));
            Ok(())
        });
    }

    /// What components said here goes from memory: whoever it was said to left, or the device needs the room. It is worked out again
    /// when somebody looks.
    pub fn forget(&self) {
        if let Some(exec) = self.exec.read().unwrap().as_ref() {
            exec.remembered.forget();
        }
    }

    /// The session used here has ended, or is another one now: what this node was given for it is
    /// deleted. At once, or, if something done here still waits to be sent, as soon as it has been.
    /// Only on a node nobody enrolled. One the operator enrolled is for whoever comes to it next.
    pub fn leave(&self) {
        self.forget();
        if self.config.enrolled() {
            return;
        }
        self.left.fetch_add(1, Ordering::SeqCst);
        {
            let db = self.db.lock();
            db.set_meta("left", "true");
            db.forget_sessions();
        }
        self.let_go_of_whoever();
        self.dirty.store(true, Ordering::SeqCst);
        self.tell();
    }
    fn let_go_of_whoever(&self) -> bool {
        let _one = self.serial.take();
        let db = self.db.lock();
        if db.meta("left").is_none() || !db.outbox(Some("pending")).is_empty() {
            return false;
        }
        if let Err(e) = db.let_go_of_whoever() {
            crate::os::say(&format!("what was here for the last session could not be deleted: {e}"));
        }
        true
    }

    /// The server this runs on was told to stop, and another goes on with this node once nothing is under way here: until
    /// then nobody is answered. So the round under way (`tick`) ends with the request that is under way. To tell the origin
    /// of a day's work takes many, and whoever has the node next begins with the first it has not heard of. Another round
    /// is only begun where the server stays after all.
    /// And who waits for the origin's answer to something of theirs is told that this node changes hands (`moving`).
    pub fn stops(&self) {
        self.stopping.store(true, Ordering::SeqCst);
    }
    pub(crate) fn leaves(&self) -> bool {
        self.stopping.load(Ordering::SeqCst)
    }
    fn goes_on(&self) -> Result<(), String> {
        if self.leaves() { Err("the server this runs on was told to stop: the next one goes on with it".into()) } else { Ok(()) }
    }

    /// What the background thread does, a few times a second: nothing while cut off on
    /// purpose; otherwise catch up when there is something to catch up on.
    pub fn tick(&self) {
        self.stopping.store(false, Ordering::SeqCst);
        // Now and then it writes down how late it is.
        if self.clock.lock().unwrap().0.elapsed() > Duration::from_secs(20) {
            self.is_at(self.time());
        }
        self.follow();
        if self.config.on_its_own() {
            if !self.forced_down.load(Ordering::SeqCst) && now_ms() >= self.rests.load(Ordering::SeqCst) && !self.catching_up.is_taken() {
                let _ = self.newer();
            }
            return;
        }
        // Cut off: turn to the nodes that can be reached, every couple of seconds.
        if !self.online() && !self.peers.read().unwrap().is_empty() && now_ms().saturating_sub(self.last_mesh.load(Ordering::SeqCst)) > 2_000 {
            let _ = self.mesh();
        }
        self.wake();
        self.keep_times(false);
        self.look_first();
        if self.forced_down.load(Ordering::SeqCst) && !self.leaning() {
            return;
        }
        // Whether anybody is there at all is cheap to ask, and asked once a second, rest or not:
        // the moment the origin answers again, what people do goes to it, and the page stops
        // saying it is offline. Only catching up, which is not cheap, waits out the rest.
        let now = now_ms();
        if !self.reachable.load(Ordering::SeqCst) && !self.forced_down.load(Ordering::SeqCst) && now.saturating_sub(self.last_probe.load(Ordering::SeqCst)) >= 1_000 {
            self.last_probe.store(now, Ordering::SeqCst);
            self.finds_it();
        }
        self.tell_first(false);
        // (Where it caught up with an origin that was slow it may still wait for that: `tells`. Nothing else does.)
        if self.put_off() || !self.online() || self.catching_up.is_taken() {
            return;
        }
        if self.is_behind() {
            let _ = self.sync();
        }
    }
    /// Whether there is something to catch up on, and whether the origin is left alone for now.
    pub(crate) fn is_behind(&self) -> bool {
        self.owes() || self.dirty.load(Ordering::SeqCst) || self.exec.read().unwrap().is_none() || now_ms().saturating_sub(self.last_sync.load(Ordering::SeqCst)) > os::fresh_ms()
    }
    pub(crate) fn put_off(&self) -> bool {
        now_ms() < self.rests.load(Ordering::SeqCst)
    }
    pub(crate) fn is_cut_off(&self) -> bool {
        self.forced_down.load(Ordering::SeqCst)
    }
    /// How often somebody answered what this node asked by now.
    pub(crate) fn times_answered(&self) -> u64 {
        self.answers.load(Ordering::SeqCst)
    }

    /// Run what the components here asked to have run every so often (`every`), while this node
    /// cannot reach the origin, which does it otherwise. Only an enrolled one: nobody's own
    /// device works for the application with nobody asking. What it changes is kept and sent
    /// like anything else that is done here; most of the time it changes nothing.
    fn wake(&self) {
        if !self.config.enrolled() || self.shut().is_some() {
            return;
        }
        let Some(exec) = self.exec.read().unwrap().clone() else { return };
        for due in data::due(&exec.published).into_iter().filter(|due| due.offline.is_none()) {
            let slot = data::turn(&self.config.app, &due, self.time()).n;
            let last = self.woken.lock().unwrap().insert(format!("{}{}", due.scope, due.path), slot);
            if self.online() || last.is_none_or(|last| last >= slot) {
                continue;
            }
            self.wakes(&due.scope, &due.path, false);
        }
    }
    /// `waits`: also for a system outside. Whoever does not leaves it for somebody who does (`errands`).
    pub(crate) fn wakes(&self, scope: &str, path: &str, waits: bool) {
        let id = sign::uuid();
        let _alone = waits.then(|| self.alone(std::slice::from_ref(&id)));
        let mut runs = Runs { keep: true, named: Some((&id, None)), twice: true, ..Runs::default() };
        let said = loop {
            if self.online() && !runs.did_outside() {
                return;
            }
            let done = { let _one = self.one(); self.here_now("POST", scope, path, "", &json!({}), Forms::default(), "", &runs, None, None, false, &mut None) };
            let needs = match done {
                Ok(said) => break said,
                Err(needs) => needs,
            };
            if needs.asks() && !waits {
                return self.outward.puts(Errand::Every { scope: scope.into(), path: path.into() });
            }
            if self.gets(needs, &mut runs).is_err() {
                return;
            }
        };
        // (One that is not embedded here says it cannot be done without the origin.)
        if said.status >= 500 && said.status != 503 {
            crate::os::say(&format!("[{scope}{path}] {} {}", said.status, said.text()));
        }
    }

    /// Run what follows a change (`after`, framework/core/src/after.rs) for what was changed here, while nobody else can: an enrolled
    /// node that reaches the origin, or one that decides for it, leaves it to that. Somebody's own device always does, and what
    /// was changed there is followed once it has arrived. What such a run changes is kept and sent like anything else.
    pub(crate) fn follow(&self) {
        let began = Instant::now();
        while began.elapsed() < FOLLOWS {
            let Some(name) = self.db.lock().due(self.time(), &self.outward.waits_for()) else { return };
            if !self.follows(&name, false) {
                return;
            }
        }
    }
    /// The same for this record, if it is this node that does it, which it says. `waits`: also for a system outside. Whoever does not leaves it for
    /// somebody who does (`errands`).
    pub(crate) fn follows(&self, name: &str, waits: bool) -> bool {
        let Some(n) = self.db.lock().owed(name).map(|owed| owed.n) else { return true };
        let id = run_after(&self.key.public(), name, n);
        let _alone = waits.then(|| self.alone(std::slice::from_ref(&id)));
        let mut runs = Runs { keep: true, named: Some((&id, None)), ..Runs::default() };
        let said = loop {
            let one = self.one();
            // (What asked something outside comes to its end, whoever is there again by then.)
            let mine = || self.config.on_its_own() || (self.config.enrolled() && self.shut().is_none() && (runs.did_outside() || !self.online()));
            let exec = self.exec.read().unwrap().clone();
            let Some(exec) = exec.filter(|_| mine()) else { return false };
            let owed = self.db.lock().owed(name);
            if !owed.is_some_and(|owed| owed.n == n && owed.at.is_some_and(|at| at <= self.time())) {
                return true;
            }
            let (scope, kind, one_of) = after::parts(name);
            let run = Some(after::run(&exec.published, scope, kind, one_of, 0)).filter(|_| exec.follows(name));
            let Some(Run::Run { path, .. }) = run else {
                // Whoever has it now is not here, or wants none.
                self.db.lock().owe(name, None);
                return true;
            };
            let needs = match self.here_now("POST", scope, &path, "", &json!({}), Forms::default(), "", &runs, None, None, false, &mut None) {
                Ok(said) => {
                    self.failed(Some(name), &said);
                    break said;
                }
                Err(needs) => needs,
            };
            drop(one);
            if needs.asks() && !waits {
                self.outward.puts(Errand::After(name.into()));
                return true;
            }
            if self.gets(needs, &mut runs).is_err() {
                return false;
            }
        };
        if said.status >= 400 && said.status != 503 {
            crate::os::say(&format!("[{name}] what is run after it was changed: {} {}", said.status, said.text()));
        }
        true
    }
    /// It is run again after a while, if it came to nothing.
    pub(crate) fn failed(&self, after: Option<&str>, said: &Response) {
        let (Some(name), db) = (after.filter(|_| said.status >= 400), self.db.lock()) else { return };
        if let Some(owed) = db.owed(name) {
            db.owe(name, Some(&after::ran(&owed, Ran::Failed, false, self.time())));
        }
    }

    /// It is this late, whatever this machine's clock says from here on.
    pub(crate) fn is_at(&self, time: u64) {
        *self.clock.lock().unwrap() = (Instant::now(), time);
        self.db.lock().set_meta("latest", &time.to_string());
    }

    pub fn status(&self) -> Value {
        let shut = self.shut().map(|refused| serde_json::from_slice::<Value>(&refused.body).unwrap_or(Value::Null)["error"]["code"].clone());
        // Why it is not told what was done here, or not all of it: nobody sees that by looking at what waits.
        let instead = *self.instead.lock().unwrap();
        let problem = self.waits_for().or(instead.map(elsewhere)).or(self.problem.lock().unwrap().clone()).or(self.again.lock().unwrap().why.clone())
            .or_else(|| (self.is_a_server() && !self.reaches()).then(|| "the origin cannot be reached".into()));
        // Both, if there is something about the file with the systems outside as well: that is for somebody else to see to.
        let problem = [problem, self.outward.problem()].into_iter().flatten().reduce(|one, more| format!("{one}; {more}"));
        // What a node that is asked first took waits here only in case it is lost there: that one sends it. Without it this one does, once
        // it reaches the origin.
        let sends = self.leans().is_none() && self.reaches();
        let db = self.db.lock();
        let states = db.states(sends);
        let count = |state: &str| states.get(state).copied().unwrap_or(0);
        let exec = self.exec.read().unwrap();
        json!({
            "node": self.name, "key": self.key.public(), "app": self.config.app, "enrolled": self.config.enrolled(), "scopes": exec.as_ref().and_then(|e| e.holder.scopes.clone()).or_else(|| self.config.scopes.clone()), "says": self.config.says, "origin": self.config.origin,
            "link": self.link(),
            // It has not caught up since something changed at the origin through it, or never yet.
            "behind": self.dirty.load(Ordering::SeqCst) || exec.is_none() || self.catching_up.is_taken(),
            "first": self.asks_first(),
            // "REMOVED" or "LOCKED": it answers nothing (by itself), and why.
            "shut": shut,
            "generation": exec.as_ref().map(|e| e.generation),
            "verified": db.meta("verified").is_some_and(|v| v == "true"),
            "components": exec.as_ref().map(|e| e.residents()).unwrap_or_default(),
            "unfit": exec.as_ref().map(|e| e.unfit.lock().unwrap().clone()).unwrap_or_default(),
            "code": exec.as_ref().and_then(|e| e.code()),
            // The systems outside that it was enrolled to ask, and whether it knows where each is.
            "asks": exec.as_ref().map(|e| e.holder.asks.iter().map(|system| (system.clone(), self.outward.own.read().unwrap().contains_key(system))).collect::<BTreeMap<_, _>>()).unwrap_or_default(),
            "remembers": exec.as_ref().filter(|_| self.config.remembers).map(|e| e.remembered.holds()).map(|(bytes, answers)| json!({ "bytes": bytes, "answers": answers })),
            "entities": db.entities(),
            "merged": db.docs().into_iter().map(|(name, _, _)| name).collect::<Vec<_>>(),
            "numbers": exec.as_ref().map(|e| sequence::sequences(&e.published, &e.holder).keys().map(|key| (key.clone(), db.numbers_left(key))).collect::<BTreeMap<_, _>>()).unwrap_or_default(),
            "peers": *self.peers.read().unwrap(),
            "carrying": db.carrying(None),
            "outbox": { "pending": count("pending"), "applied": count("applied"), "refused": count("refused"), "held": count("held"), "settled": count("settled") },
            // Somebody answers in the origin's place, with this status.
            "instead": instead,
            "problem": problem,
        })
    }

    /// Of what was done here while cut off, what whoever is asking did, in this scope, and what became of each: for the app they
    /// use. What somebody else did on this device is not theirs to see, and what they sent they know (`key` is what they sent it
    /// with).
    pub(crate) fn changes(&self, scope: &str, session: &Value) -> Result<Response, Box<Response>> {
        let exec = self.exec.read().unwrap().clone().ok_or_else(|| Box::new(Response::error(503, "OFFLINE", "this node has not been given anything to run yet, so nothing was done here")))?;
        if tools::assistants(&token_of(session)) {
            return Err(Box::new(Response::error(403, "NOT_FOR_ASSISTANTS", "what somebody did on this device is for the app they use, and for no assistant of theirs")));
        }
        let who = self.signed_in(&exec, scope, session, None, false)?;
        if who.untold {
            return Err(Box::new(data::untold(&who).into()));
        }
        let rows: Vec<Value> = self.db.lock().outbox(None).into_iter().filter(|q| q.scope == scope && replay::theirs(q.subject.as_deref(), &who)).map(|q| {
            let answer = became(&q, exec.secret(&q.scope, &q.method, q.path.split('?').next().unwrap_or("")));
            json!({ "id": q.id, "key": q.key, "madeAt": q.made_at, "method": q.method, "path": q.path, "state": q.state, "status": q.status, "reason": answer["error"]["message"], "answer": answer })
        }).collect();
        Ok(Response::json(200, &json!({ "changes": rows })))
    }

    /// All that was done here while cut off, by anybody, and what became of each: for whoever looks after the node.
    pub fn outbox(&self) -> Value {
        let exec = self.exec.read().unwrap().clone();
        let rows: Vec<Value> = self.db.lock().outbox(None).into_iter().map(|q| {
            // What was said to the scope's identity component (a badge and a PIN) is not shown.
            let secret = exec.as_ref().is_some_and(|e| e.secret(&q.scope, &q.method, q.path.split('?').next().unwrap_or("")));
            let answer = became(&q, secret);
            json!({
                "id": q.id, "madeAt": q.made_at, "subject": q.subject, "scope": q.scope, "method": q.method, "path": q.path, "body": if secret { Value::Null } else { serde_json::from_str::<Value>(&q.body).unwrap_or(Value::Null) },
                "ran": q.mode == "run", "state": q.state, "status": q.status, "reason": answer["error"]["message"], "answer": answer,
            })
        }).collect();
        json!({ "requests": rows })
    }
}

/// What the origin answered to one, once it has. `secret`: it is the scope's identity component that did, and whoever reads its
/// answer is signed in with it: of that, only a refusal.
fn became(q: &Queued, secret: bool) -> Value {
    q.answer.as_deref().and_then(|answer| serde_json::from_str::<Value>(answer).ok()).filter(|answer| !secret || answer["error"].is_object()).unwrap_or(Value::Null)
}

/// (A browser says of a redirect no more than that it is one: 0.)
fn elsewhere(status: u16) -> String {
    let how = if status == 0 { "a redirect".into() } else { format!("HTTP {status}") };
    format!("something else answers where the origin should be ({how})")
}

/// A record settled by merge as it is given to another node, and to the origin: with the form it is in.
fn handed((name, schema, doc): (String, Option<u32>, Doc)) -> Value {
    json!({ "name": name, "schema": schema, "doc": doc })
}
/// Did this change write in this record, as far as is known?
fn wrote_in(q: &Queued, name: &str) -> bool {
    q.touched.as_ref().is_some_and(|touched| touched.get(name) == Some(&true))
}
/// Which changes are in a copy that the origin has yet to hear of. (Its own have none, and a node of an earlier version does not say.)
fn unsent(copy: &Value) -> Unsent {
    serde_json::from_value(copy["unsent"].clone()).unwrap_or_default()
}

/// The form of such a record once this copy is merged into what is held of it: the newest that anything in it came in.
fn newest(db: &Db, copy: &Value) -> Option<u32> {
    db.holds(copy["name"].as_str().unwrap_or("")).flatten().max(copy["schema"].as_u64().and_then(|form| u32::try_from(form).ok()))
}

/// Whether what runs here can read a copy that is in this form. Another node may have the next version already, while this one
/// cannot reach the origin to get it: what is stored there is left until it has, and the copy from before stays. (What the origin
/// hands out is in no such form: a node is given a version before its copies.)
fn readable_here(exec: &Exec, name: &str, schema: &Value) -> bool {
    let (Some(form), mut parts) = (schema.as_u64(), name.split('/').skip(1)) else { return true };
    let (scope, kind) = (parts.next().unwrap_or(""), parts.next().unwrap_or(""));
    let mut here = exec.snapshot().episodes.values().filter(|ep| ep.scope == scope).filter_map(|ep| ep.entities.get(kind)).peekable();
    here.peek().is_none() || u32::try_from(form).is_ok_and(|form| here.any(|k| can_read(k.schema, &k.reads, form)))
}

/// About as long as this, half of it more or less: many nodes may have been refused in the same moment.
fn about(wait: u64) -> u64 {
    let mut any = [0];
    let _ = os::random(&mut any);
    wait / 2 + wait * u64::from(any[0]) / 255
}

/// A bundle, and the key that it is signed with: what it says counts only for whoever goes by that one.
fn signed(envelope: &Value) -> Result<(Value, String), String> {
    let (payload, signer, signature) = (envelope["payload"].as_str().unwrap_or(""), envelope["key"].as_str().unwrap_or(""), envelope["signature"].as_str().unwrap_or(""));
    if !sign::verify(signer, &sign::bundle_message(payload), signature) {
        return Err("the bundle is not signed by the key it names".into());
    }
    Ok((serde_json::from_str(payload).map_err(|e| format!("the bundle is not JSON: {e}"))?, signer.into()))
}

/// Do this for each of them, several at the same time, and stop at the first that fails.
fn several<T: Sync, R: Send>(all: &[T], work: impl Fn(&T) -> Result<R, String> + Sync) -> Result<Vec<R>, String> {
    let (next, done) = (AtomicU64::new(0), Mutex::new(Vec::new()));
    os::together(os::at_once().min(all.len()), &|| loop {
        let i = next.fetch_add(1, Ordering::SeqCst) as usize;
        let Some(one) = all.get(i) else { return };
        let out = work(one);
        if out.is_err() {
            next.store(all.len() as u64, Ordering::SeqCst);
        }
        done.lock().unwrap().push((i, out));
    });
    let mut done = std::mem::take(&mut *done.lock().unwrap());
    done.sort_by_key(|(i, _)| *i);
    done.into_iter().map(|(_, out)| out).collect()
}

#[cfg(test)]
pub(crate) use tests::{bundle_of, question};
#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader, Read, Write};

    fn node(origin: &str, scopes: Option<Vec<String>>) -> Arc<Node> {
        Node::open("a", Config { origin: origin.into(), app: "app".into(), scopes, says: None, operator: None, pages: false, peers: Vec::new(), first: Vec::new(), authority: None, plain: true, key: None, alone: false, carried: None, caches: None, remembers: false }, None).unwrap()
    }
    /// Done here while the origin could not be reached, by somebody whose request touched this record. None: it was only
    /// kept here for the origin.
    fn done(node: &Node, id: &str, record: Option<&str>) {
        node.db.lock().enqueue(&Queued { seq: 0, id: id.into(), key: None, made_at: 2, subject: None, scope: "main".into(), method: "POST".into(), path: format!("/{id}"), headers: json!({}), body: "{}".into(), mode: if record.is_some() { "run" } else { "queue" }.into(), state: String::new(), status: None, answer: None, attempts: 0, inputs: String::new(), presented: String::new(), touched: record.map(|record| BTreeMap::from([(record.to_string(), true)])), via: None, counted: Counts::new() }).unwrap();
    }
    /// It is sent once more, however soon that is.
    fn again(node: &Node) {
        node.put_nothing_off();
        node.drain().unwrap();
    }
    fn became(node: &Node, id: &str) -> (String, u32) {
        node.db.lock().request(id).map(|q| (q.state, q.attempts)).unwrap()
    }
    /// What is asked on this line, to its end: its head, and its body. (Whoever hangs up on somebody who is still speaking takes the answer
    /// with them that was given already.)
    pub(crate) fn question(to: &std::net::TcpStream) -> (String, Vec<u8>) {
        let (mut from, mut head) = (BufReader::new(to), String::new());
        while !head.ends_with("\r\n\r\n") && from.read_line(&mut head).unwrap_or(0) > 0 {}
        let length = head.to_ascii_lowercase().lines().find_map(|line| line.strip_prefix("content-length:")?.trim().parse().ok()).unwrap_or(0);
        let mut body = vec![0; length];
        let _ = from.read_exact(&mut body);
        (head, body)
    }
    /// Whoever takes what is meant for the origin, and answers each request (its first line) with a status, headers and
    /// a body.
    fn answers(says: impl Fn(&str) -> (u16, &'static str, &'static str) + Send + 'static) -> String {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let at = format!("http://{}", listener.local_addr().unwrap());
        std::thread::spawn(move || {
            for mut to in listener.incoming().flatten() {
                let head = question(&to).0;
                let (status, headers, body) = says(head.lines().next().unwrap_or_default());
                let _ = write!(to, "HTTP/1.1 {status} So\r\n{headers}content-length: {}\r\nconnection: close\r\n\r\n{body}", body.len());
            }
        });
        at
    }

    /// The origin's own answers say so.
    const ITS: &str = "x-appd: 1\r\n";
    const APPLIED: (u16, &str, &str) = (200, "x-appd: 1\r\nx-appd-replay: applied\r\n", "{}");

    /// A page in the origin's place knows nothing of what was asked, whatever its status: what was done here waits, and
    /// for as long as the page is there.
    #[test]
    fn what_was_done_here_waits_while_something_else_answers_in_the_origins_place() {
        for (status, headers) in [(200, "content-type: text/html\r\n"), (302, "location: https://hotel.example/welcome\r\n"), (403, ""), (404, ""), (413, ""), (429, ""), (503, "")] {
            let node = node(&answers(move |_| (status, headers, "<h1>We will be right back</h1>")), None);
            done(&node, "lent", Some("book"));
            for _ in 0..=TRIES {
                node.force(true, false);
                let _ = node.drain();
            }
            assert_eq!(became(&node, "lent"), ("pending".into(), 0), "HTTP {status}");
            assert!(!node.reaches() && !node.there(), "HTTP {status}");
            assert_eq!((node.status()["instead"].clone(), node.status()["link"].clone()), (json!(status), json!("down")));
        }
    }

    /// Nor does it change what this node has: its copy, that it is enrolled, and that nobody removed it.
    #[test]
    fn what_a_node_has_stays_as_it_is_while_something_else_answers_in_the_origins_place() {
        for status in [200, 403] {
            let enrolled = Some(vec!["main".to_string()]);
            let (page, origin) = (node(&answers(move |_| (status, "", r#"{"error":{"code":"REMOVED"}}"#)), enrolled.clone()), node(&answers(move |_| (status, ITS, "{}")), enrolled));
            for node in [&page, &origin] {
                let db = node.db.lock();
                db.set_meta("enrolment", "the origin's word");
                db.take_copy(&[("app/main/book/one".into(), Some(1), vec![("title".into(), json!("Middlemarch"))])], 1, Some(&Default::default()));
            }
            for _ in 0..3 {
                page.force(true, false);
                assert!(page.pull().unwrap_err().contains("something else answers"));
                page.force(true, false);
                assert!(page.renew_enrolment().is_err());
            }
            let has = |node: &Node| (node.db.lock().meta("enrolment").unwrap_or_default(), node.db.lock().state_get("app/main/book/one", "title").unwrap());
            assert_eq!(has(&page), ("the origin's word".into(), Some(json!("Middlemarch"))));
            // The origin itself is believed when it says that this node is not enrolled.
            let _ = origin.renew_enrolment();
            assert_eq!(has(&origin).0.is_empty(), status == 403);
        }
    }

    /// The origin says in a word what became of a request, and a status is none.
    #[test]
    fn a_request_is_settled_by_the_origins_word_and_by_no_status() {
        for (status, word, became_of_it) in [
            (201, "x-appd: 1\r\nx-appd-replay: applied\r\n", "applied"), (409, "x-appd: 1\r\nx-appd-replay: refused\r\n", "refused"), (401, "x-appd: 1\r\nx-appd-replay: held\r\n", "held"),
            // What does it there broke down over it each time, and it is kept there as a claim.
            (502, "x-appd: 1\r\nx-appd-replay: failed\r\n", "refused"),
        ] {
            let node = node(&answers(move |_| (status, word, "{}")), None);
            done(&node, "lent", Some("book"));
            node.drain().unwrap();
            assert_eq!(became(&node, "lent"), (became_of_it.into(), 0));
        }
        // It says nothing of it: it waits here for as long as that is so, and is sent again, but not at once.
        for status in [200, 500, 502] {
            let node = node(&answers(move |_| (status, ITS, "{}")), None);
            done(&node, "lent", Some("book"));
            for n in 1..=TRIES + 2 {
                node.put_nothing_off();
                for _ in 0..3 {
                    node.drain().unwrap();
                }
                assert_eq!(became(&node, "lent"), ("pending".into(), n), "HTTP {status}");
                assert!(!node.owes() && node.status()["problem"].as_str().unwrap().contains(&format!("HTTP {status}")));
            }
        }
        // It is known in a moment: nothing goes on without it.
        let node = node(&answers(|_| (503, "x-appd: 1\r\nretry-after: 1\r\n", "{}")), None);
        done(&node, "lent", Some("book"));
        for _ in 0..=TRIES {
            again(&node);
        }
        assert_eq!(became(&node, "lent"), ("pending".into(), 0));
    }

    /// Three changes to one record, one after another. The server is told to stop while the first is on its way: that one
    /// becomes what it becomes, and the others wait here as they were, for whoever has the node next.
    #[test]
    fn what_a_node_does_by_itself_ends_with_the_request_under_way_when_its_server_is_told_to_stop() {
        let stopped: Arc<Mutex<Option<Arc<Node>>>> = Arc::default();
        let (heard, is) = (Arc::new(Mutex::new(Vec::new())), stopped.clone());
        let hears = heard.clone();
        let node = node(&answers(move |asked| {
            // (It knows no lists, so that there is more than one request.)
            if asked.contains("/_edge/told") {
                return (404, ITS, r#"{"error":{"code":"NOT_FOUND"}}"#);
            }
            hears.lock().unwrap().push(asked.split(' ').nth(1).unwrap_or_default().to_string());
            if let Some(node) = is.lock().unwrap().as_ref() {
                node.stops();
            }
            APPLIED
        }), None);
        *stopped.lock().unwrap() = Some(node.clone());
        for id in ["lent", "returned", "lent-again"] {
            done(&node, id, Some("book"));
        }
        let _ = node.drain();
        assert_eq!(["lent", "returned", "lent-again"].map(|id| became(&node, id)), [("applied".into(), 0), ("pending".into(), 0), ("pending".into(), 0)]);
        assert!(node.pull().is_err() && node.bundle().is_err());
        assert_eq!(heard.lock().unwrap().len(), 1);
        // It stayed after all: the next round goes on.
        *stopped.lock().unwrap() = None;
        node.tick();
        node.drain().unwrap();
        assert_eq!(became(&node, "lent-again").0, "applied");
    }

    /// Somebody waits for the origin's answer when the server is told to stop, and nobody hears it any more. It may have been
    /// done: whoever has the node next asks for it under the same name. That says nothing of the origin, and nothing is done here.
    #[test]
    fn whoever_waits_for_the_origin_when_its_server_is_told_to_stop_is_told_that_the_node_changes_hands() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let node = node(&format!("http://{}", listener.local_addr().unwrap()), Some(vec!["main".into()]));
        node.reachable.store(true, Ordering::SeqCst);
        let stops = node.clone();
        std::thread::spawn(move || {
            for mut from in listener.incoming().flatten() {
                let _ = from.read(&mut [0; 1024]);
                stops.stops();
            }
        });
        let pressed = Incoming { method: "POST".into(), path: "/app/main/loans".into(), query: String::new(), headers: vec![("idempotency-key".into(), "emma".into())], body: b"{}".to_vec() };
        let said = node.answer(&pressed, None);
        assert_eq!((said.status, serde_json::from_slice::<Value>(&said.body).unwrap()["error"]["code"].clone()), (503, json!("MOVING")));
        assert!(node.reaches() && !node.owes());
    }

    /// A phone takes an app's connection away while another app is in front of it, and gives it back together with the app. What somebody does
    /// in the moment in which they are back is not refused by what was so before.
    #[test]
    fn what_cannot_be_done_here_is_not_refused_before_the_origin_was_asked_once_more() {
        let (lines, there) = (Arc::new(Mutex::new(Vec::new())), Arc::new(AtomicBool::new(true)));
        let (heard, is) = (lines.clone(), there.clone());
        let node = node(&answers(move |line| {
            heard.lock().unwrap().push(line.split(' ').take(2).collect::<Vec<_>>().join(" "));
            match (is.load(Ordering::SeqCst), line.contains("/_health")) {
                (true, true) => (200, ITS, "{}"),
                (true, false) => (201, ITS, r#"{"token":"ada"}"#),
                // Whoever asks meanwhile finds it being asked.
                (false, _) => { std::thread::sleep(Duration::from_millis(300)); (502, "", "") }
            }
        }), None);
        let asks = |method: &str| node.answer(&Incoming { method: method.into(), path: "/app/main/sessions".into(), query: String::new(), headers: vec![("idempotency-key".into(), "emma".into())], body: b"{}".to_vec() }, None).status;
        let asked = || std::mem::take(&mut *lines.lock().unwrap());
        node.is_gone();
        assert_eq!((asks("POST"), asked(), node.reaches()), (201, vec!["GET /app/_health".to_string(), "POST /app/main/sessions".to_string()], true));
        // Whoever only looks has their answer at once: a screen is asked for again as soon as the origin is back.
        node.is_gone();
        assert_eq!((asks("GET"), asked()), (503, vec![]));
        // Cut off on purpose it asks nobody.
        node.force(false, false);
        assert_eq!((asks("POST"), asked()), (503, vec![]));
        node.force(true, false);
        // It is still away. However many want to know, it is asked once.
        there.store(false, Ordering::SeqCst);
        node.is_gone();
        let said: Vec<u16> = std::thread::scope(|all| {
            let all: Vec<_> = (0..6).map(|_| all.spawn(|| node.answer(&Incoming { method: "POST".into(), path: "/app/main/sessions".into(), query: String::new(), headers: Vec::new(), body: b"{}".to_vec() }, None).status)).collect();
            all.into_iter().map(|one| one.join().unwrap()).collect()
        });
        let times = asked().len();
        assert!(said == [503; 6] && (1..=2).contains(&times) && !node.reaches(), "{said:?}, asked {times} times");
    }

    /// A firewall does not like one request. The origin is there all the same, and hears the others: but for
    /// those that came after what it has not heard, and these in the end as well.
    #[test]
    fn what_something_on_the_way_does_not_let_through_keeps_back_only_what_has_to_do_with_it_and_not_for_ever() {
        let node = node(&answers(|asked| if asked.contains("/lent ") { (403, "", "<h1>Blocked</h1>") } else { APPLIED }), None);
        let are = |ids: [&str; 3]| ids.map(|id| became(&node, id).0);
        for (id, record) in [("lent", "book-1"), ("returned", "book-1"), ("reserved", "book-2")] {
            done(&node, id, Some(record));
        }
        node.drain().unwrap();
        assert_eq!(are(["lent", "returned", "reserved"]), ["pending", "pending", "applied"]);
        assert!(node.reaches() && node.status()["problem"].as_str().unwrap().contains("HTTP 403"));
        // What is new is not put off with it, but for what has to come after it: that is not looked at all the time.
        for (id, record) in [("joined", "reader"), ("lent-again", "book-1")] {
            done(&node, id, Some(record));
            assert!(node.owes());
            node.drain().unwrap();
            assert!(!node.owes());
        }
        assert_eq!(are(["lent", "joined", "lent-again"]), ["pending", "applied", "pending"]);
        for _ in 2..TRIES {
            again(&node);
        }
        assert_eq!(are(["lent", "returned", "lent-again"]), ["pending"; 3]);
        again(&node);
        assert_eq!(are(["lent", "returned", "lent-again"]), ["pending", "applied", "applied"]);
        // From now on nothing waits for it, and it goes the first time it is let through.
        done(&node, "renewed", Some("book-1"));
        node.drain().unwrap();
        assert_eq!(are(["lent", "renewed", "joined"]), ["pending", "applied", "applied"]);
    }

    /// One request does not get through, and others are answered by the origin in the same moment. What became of the one its own answer
    /// says: the origin is there, and the node does not take it for gone.
    #[test]
    fn what_something_on_the_way_does_not_let_through_is_known_as_that_however_many_others_are_answered_meanwhile() {
        let node = node(&answers(|asked| if asked.contains("/lent ") { (403, "", "<h1>Blocked</h1>") } else { APPLIED }), None);
        // (However busy this machine is, the node waits until it hears that the origin is there.)
        node.how.took(told::PATIENT.into(), told::PATIENT, false);
        let over = AtomicBool::new(false);
        let alone = std::thread::scope(|all| {
            all.spawn(|| while !over.load(Ordering::SeqCst) {
                assert!(node.its(Ok(Answered { status: 200, headers: vec![("x-appd".into(), "1".into())], body: Vec::new() })).is_ok());
            });
            let asked = (0..20).map(|_| node.ask_origin("POST", "/lent", &[], b"{}", told::waits(&node, None)).err().is_some_and(|lost| lost.there)).collect::<Vec<_>>();
            over.store(true, Ordering::SeqCst);
            asked
        });
        assert_eq!((alone, node.reaches()), (vec![true; 20], true));
    }

    /// A question that the origin hears and does not answer: one record there may be busy, say. Others that are asked at the same time are
    /// answered, so it is there. Where nobody is, it is gone.
    #[test]
    fn a_question_without_an_answer_says_nothing_of_an_origin_that_answers_others_meanwhile() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let (at, (holds, held)) = (format!("http://{}", listener.local_addr().unwrap()), std::sync::mpsc::channel());
        std::thread::spawn(move || for mut to in listener.incoming().flatten() {
            if question(&to).0.contains("/busy ") {
                holds.send(to).unwrap();
            } else {
                let _ = write!(to, "HTTP/1.1 200 So\r\n{ITS}content-length: 2\r\nconnection: close\r\n\r\n{{}}");
            }
        });
        for others in [true, false] {
            let node = node(&at, None);
            let asks = |path: &str| node.ask_origin("POST", path, &[], b"{}", Duration::from_secs(60).into());
            assert!(asks("/lent").is_ok());
            std::thread::scope(|all| {
                let lost = all.spawn(|| asks("/busy").err().is_some_and(|lost| lost.sent));
                let to = held.recv().unwrap();
                assert!(!others || asks("/lent").is_ok());
                drop(to);
                assert!(lost.join().unwrap());
            });
            assert_eq!(node.reaches(), others);
        }
    }

    /// Of what was only kept here nobody knows what it will touch. So what came before it is with the origin first, and what
    /// came after it is not: until it is clear that it does not get there.
    #[test]
    fn what_was_only_kept_here_keeps_its_place_and_does_not_stop_the_device() {
        let node = node(&answers(|asked| if asked.contains("/order ") { (403, "", "<h1>Blocked</h1>") } else { APPLIED }), None);
        for (id, record) in [("put-in", Some("cart")), ("order", None), ("put-in-another", Some("cart"))] {
            done(&node, id, record);
        }
        for _ in 1..TRIES {
            again(&node);
            assert_eq!(["put-in", "order", "put-in-another"].map(|id| became(&node, id).0), ["applied", "pending", "pending"]);
        }
        again(&node);
        assert_eq!(["order", "put-in-another"].map(|id| became(&node, id).0), ["pending", "applied"]);
    }

    /// The origin is there, and what does one change breaks down over it. For a moment what cannot be done on the device waits,
    /// since it may depend on that change. Then people go on.
    #[test]
    fn whoever_stands_at_their_own_device_does_not_wait_until_a_change_that_fails_is_a_claim() {
        let node = node(&answers(|asked| if asked.contains("/lent ") { (502, ITS, "{}") } else { (201, ITS, r#"{"joined":true}"#) }), None);
        done(&node, "lent", Some("book"));
        let joins = || node.handle(&Incoming { method: "POST".into(), path: "/app/main/joined".into(), query: String::new(), headers: Vec::new(), body: b"{}".to_vec() });
        for _ in 0..2 {
            node.put_nothing_off();
            assert!(joins().text().contains("NOT_TOLD"));
            assert_eq!(node.link(), "down");
        }
        node.put_nothing_off();
        assert_eq!((joins().status, node.link()), (201, "up"));
        assert_eq!(became(&node, "lent"), ("pending".into(), 3));
    }

    /// The application came with the program: so does the next version of it, whoever signed that one and whichever
    /// number it has. What was done with the one before stays, and one that is not whole is not taken.
    #[test]
    fn a_node_that_carries_its_application_takes_what_comes_with_the_program_and_asks_nobody() {
        let folder = std::env::temp_dir().join(format!("appd-carries-{}", sign::uuid()));
        std::fs::create_dir_all(&folder).unwrap();
        let (file, data) = (folder.join("app.json").display().to_string(), folder.display().to_string());
        let comes = |signer: &sign::Key, generation: u64| {
            let nothing = json!({ "episodes": {}, "routes": {}, "tables": {}, "splits": {} });
            let payload = json!({ "app": "app", "scopes": null, "generation": generation, "snapshot": nothing, "held": {}, "artifacts": [], "nodes": [], "listed": "" }).to_string();
            let signature = signer.sign(&format!("appd-bundle\n{}", sign::sha256hex(payload.as_bytes())));
            std::fs::write(&file, json!({ "payload": payload, "key": signer.public(), "signature": signature }).to_string()).unwrap();
        };
        let open = || Node::open("a", Config { origin: String::new(), app: "app".into(), scopes: None, says: None, operator: None, pages: false, peers: Vec::new(), first: Vec::new(), authority: None, plain: false, key: None, alone: false, carried: Some(file.clone()), caches: None, remembers: false }, Some(&data));
        comes(&sign::new_key(), 7);
        let node = open().unwrap();
        node.db.lock().begin("app/main/list/one");
        node.db.lock().state_put("app/main/list/one", "books", &json!(3)).unwrap();
        node.tick();
        assert_eq!((node.sync(), node.generation(), node.link(), node.online()), (Ok(()), 7, "up", false));
        drop(node);
        comes(&sign::new_key(), 2);
        let node = open().unwrap();
        assert_eq!((node.generation(), node.db.lock().state_get("app/main/list/one", "books")), (2, Ok(Some(json!(3)))));
        drop(node);
        std::fs::write(&file, std::fs::read_to_string(&file).unwrap().replace("\\\"generation\\\":2", "\\\"generation\\\":3")).unwrap();
        assert!(open().is_err_and(|why| why.contains("not signed")));
        std::fs::remove_dir_all(&folder).unwrap();
    }

    /// What a host answers whoever asks for the application: signed with this key, and with one component in it that has this code.
    fn bundled(signer: &sign::Key, generation: u64, code: Option<&[u8]>) -> Value {
        bundle_of(signer, generation, &code.map(|code| ("keys", code)).into_iter().collect::<Vec<_>>())
    }
    /// The same with several, each of which serves its name.
    pub(crate) fn bundle_of(signer: &sign::Key, generation: u64, all: &[(&str, &[u8])]) -> Value {
        let (mut episodes, mut routes, mut artifacts) = (json!({}), Vec::new(), Vec::new());
        for (name, code) in all {
            let (manifest, entry) = (manifest(name), format!("main/{name}"));
            let artifact = json!({ "name": name, "version": "1.0.0", "digest": sign::digest(&manifest, code) });
            episodes[name] = json!({ "key": name, "entry": entry, "scope": "main", "name": name, "family": entry, "arm": entry, "seq": 1, "state": "active", "artifact": artifact, "config": {}, "view": {}, "provides": {}, "entities": {}, "embed": true });
            routes.push(json!({ "method": "POST", "path": format!("/{name}"), "episode": name, "entrypoint": "Serves", "phase": "service", "open": true }));
            artifacts.push(json!({ "name": name, "version": "1.0.0", "digest": artifact["digest"], "manifest": manifest, "wasm": sign::b64(code) }));
        }
        let payload = json!({ "app": "app", "scopes": null, "generation": generation, "snapshot": { "episodes": episodes, "routes": { "main": routes }, "tables": {}, "splits": {} }, "held": {}, "artifacts": artifacts, "nodes": [], "listed": "" }).to_string();
        json!({ "signature": signer.sign(&sign::bundle_message(&payload)), "payload": payload, "key": signer.public() })
    }
    fn manifest(name: &str) -> String {
        json!({ "name": name, "version": "1.0.0" }).to_string()
    }
    /// A component that answers "here" with 201, and has so much more in its code.
    fn answering(more: usize) -> Vec<u8> {
        saying("here", more)
    }
    fn saying(word: &str, more: usize) -> Vec<u8> {
        let says = json!({ "ok": { "status": 201, "body": word } }).to_string();
        wat::parse_str(format!(
            r#"(module (import "appd" "output" (func $output (param i32 i32))) (memory (export "memory") 1) (data (i32.const 0) "{}") (data (i32.const 1024) "{}") (func (export "appd_handle") (call $output (i32.const 0) (i32.const {}))))"#,
            says.replace('"', "\\22"), "-".repeat(more), says.len(),
        )).unwrap()
    }

    /// Right after a device was given what it runs it may be cut off, and compiling that takes long there. In this test each is
    /// compiled when it says so.
    #[test]
    fn what_a_node_was_given_is_made_ready_at_once_and_only_who_needs_it_right_now_waits_for_it() {
        // (Only so long where it fails.)
        const SOON: Duration = Duration::from_secs(20);
        // Of what nobody asked for the largest comes first, whatever the order of their digests.
        let all: Vec<_> = (0..).map(|more| (answering(more), answering(9_000 + more))).find(|(keys, loans)| sign::digest(&manifest("keys"), keys) < sign::digest(&manifest("loans"), loans)).map(|(keys, loans)| [("keys", keys), ("loans", loans), ("rooms", answering(500))]).unwrap().into();
        let held: BTreeMap<_, _> = all.iter().map(|(name, code)| (*name, machine::held(&sign::digest(&manifest(name), code)))).collect();
        let (at, (out, _)) = hands();
        let node = node(&at, None);
        *out.lock().unwrap() = bundle_of(&sign::new_key(), 1, &all.iter().map(|(name, code)| (*name, code.as_slice())).collect::<Vec<_>>());
        node.bundle().unwrap();
        *out.lock().unwrap() = json!({ "answers": "the origin" });

        // It begins, though nobody was answered here yet. Whoever asks something is answered by the origin meanwhile.
        held["loans"].begins.recv_timeout(SOON).expect("the largest is made ready first, and at once");
        let press = |name: &'static str| {
            let (node, (tells, told)) = (node.clone(), std::sync::mpsc::channel());
            std::thread::spawn(move || tells.send(node.handle(&Incoming { method: "POST".into(), path: format!("/app/main/{name}"), query: String::new(), headers: Vec::new(), body: b"{}".to_vec() }).status));
            told
        };
        assert_eq!(press("keys").recv_timeout(SOON), Ok(200));

        // Cut off, whoever asks waits for what answers them, and for nothing else.
        node.force(false, false);
        let waits = press("keys");
        held["keys"].begins.recv_timeout(SOON).expect("what somebody needs is made ready right away");
        // The connection is back: they are in nobody's way.
        node.force(true, false);
        assert_eq!(press("rooms").recv_timeout(SOON), Ok(200), "somebody who is answered by the origin waits for what is made ready for another");
        // And what nobody asked for is not in theirs, though it has not come to its end yet.
        held["keys"].goes_on.send(()).unwrap();
        assert_eq!(waits.recv_timeout(SOON), Ok(201));
        // Whoever needs just that one waits for the rest of it, and it is in a hurry. Where it cannot be, they do not wait for it.
        node.force(false, false);
        let waits = press("loans");
        if os::Thread::may_hurry() {
            machine::until_there_is_a_hurry();
            held["loans"].goes_on.send(()).unwrap();
            assert_eq!(waits.recv_timeout(SOON), Ok(201));
        } else {
            assert_eq!(waits.recv_timeout(SOON), Ok(201), "whoever needs it waits for what comes last on this machine");
            held["loans"].goes_on.send(()).unwrap();
        }
        held["rooms"].begins.recv_timeout(SOON).expect("the rest comes one after the other");
        held["rooms"].goes_on.send(()).unwrap();
    }

    /// A component that asks the one which offers "news", and then says what it always says.
    fn asking() -> Vec<u8> {
        let (asks, says) = (json!({ "op": "call", "capability": "news", "method": "fetch", "args": [{}] }).to_string(), json!({ "ok": { "status": 201, "body": "a page" } }).to_string());
        let text = |it: &str| it.replace('"', "\\22");
        wat::parse_str(format!(
            r#"(module (import "appd" "call" (func $call (param i32 i32) (result i32))) (import "appd" "output" (func $output (param i32 i32))) (memory (export "memory") 1) (data (i32.const 0) "{}") (data (i32.const 1024) "{}")
                (func (export "appd_handle") (drop (call $call (i32.const 0) (i32.const {}))) (call $output (i32.const 1024) (i32.const {}))))"#,
            text(&asks), text(&says), asks.len(), says.len(),
        )).unwrap()
    }
    /// A node of this origin on which "page" asks "news", and nothing is compiled yet.
    fn pages(origin: &str, news: &[u8]) -> Arc<Node> {
        let (node, mut episodes, mut routes) = (node(origin, None), json!({}), Vec::new());
        for (name, code) in [("page", asking()), ("news", news.to_vec()), ("keys", answering(0))] {
            let (manifest, entry) = (manifest(name), format!("main/{name}"));
            let digest = sign::digest(&manifest, &code);
            node.db.lock().put_artifact(&digest, &manifest, &code);
            let view = if name == "page" { json!({ "news": { "episode": "news", "entrypoint": "Serves" } }) } else { json!({}) };
            episodes[name] = json!({ "key": name, "entry": entry, "scope": "main", "name": name, "family": entry, "arm": entry, "seq": 1, "state": "active", "artifact": { "name": name, "version": "1.0.0", "digest": digest }, "config": {}, "view": view, "provides": {}, "entities": {}, "embed": true });
            routes.extend(["GET", "POST"].map(|method| json!({ "method": method, "path": format!("/{name}"), "episode": name, "entrypoint": "Serves", "phase": "service", "open": true })));
        }
        let snapshot = serde_json::from_value(json!({ "episodes": episodes, "routes": { "main": routes }, "tables": {}, "splits": {} })).unwrap();
        let exec = Exec::new("app", Holder::default(), &node.key.public(), 1, snapshot, node.db.clone(), None, false, Default::default()).unwrap();
        *node.exec.write().unwrap() = Some(Arc::new(exec));
        node
    }
    /// Ask this beside everything else, and hear the status of the answer.
    fn beside(node: &Arc<Node>, method: &str, name: &str) -> std::sync::mpsc::Receiver<u16> {
        let (node, (tells, told)) = (node.clone(), std::sync::mpsc::channel());
        let asked = Incoming { method: method.into(), path: format!("/app/main/{name}"), query: String::new(), headers: Vec::new(), body: b"{}".to_vec() };
        std::thread::spawn(move || tells.send(node.handle(&asked).status));
        told
    }

    /// A device that is slow, and cut off, draws a page itself, and what that page asks has yet to be compiled there. Whoever wants the page
    /// waits for that. Nobody else does: not who looks at something else or changes it, and not the node, which would not find out
    /// meanwhile that the origin is back.
    #[test]
    fn while_a_component_is_compiled_that_another_one_asks_everybody_else_is_answered() {
        const SOON: Duration = Duration::from_secs(20);
        for method in ["GET", "POST"] {
            let news = saying(method, 0);
            let held = machine::held(&sign::digest(&manifest("news"), &news));
            let node = pages("http://127.0.0.1:9", &news);
            node.force(false, false);
            let page = beside(&node, method, "page");
            held.begins.recv_timeout(SOON).expect("what the page asks is compiled when it is asked");
            let (it, (tells, told)) = (node.clone(), std::sync::mpsc::channel());
            std::thread::spawn(move || {
                it.tick();
                tells.send(it.status()["link"].clone())
            });
            assert_eq!(told.recv_timeout(SOON), Ok(json!("down")), "{method}: the node waits for what somebody else has compiled");
            for other in ["GET", "POST"] {
                assert_eq!(beside(&node, other, "keys").recv_timeout(SOON), Ok(201), "{method}: whoever wants something else ({other}) waits for it as well");
            }
            assert!(page.try_recv().is_err());
            held.goes_on.send(()).unwrap();
            assert_eq!(page.recv_timeout(SOON), Ok(201), "{method}");
        }
    }
    /// The origin was taken to be out of reach, and is there: whoever would wait here until something is compiled is answered by it.
    #[test]
    fn nobody_waits_for_a_compiler_where_the_origin_turns_out_to_be_there() {
        const SOON: Duration = Duration::from_secs(20);
        for (method, name) in [("GET", "page"), ("POST", "page"), ("GET", "news")] {
            let news = saying(&format!("{method} {name}"), 0);
            let held = machine::held(&sign::digest(&manifest("news"), &news));
            let (at, (out, _)) = hands();
            *out.lock().unwrap() = json!({ "answers": "the origin" });
            let node = pages(&at, &news);
            node.reachable.store(false, Ordering::SeqCst);
            assert_eq!(beside(&node, method, name).recv_timeout(SOON), Ok(200), "{method} {name}");
            assert!(node.online() && held.begins.try_recv().is_err());
            // Whoever looks at what is ready is answered here at once, and nobody is asked.
            node.force(false, false);
            assert_eq!(beside(&node, "GET", "keys").recv_timeout(SOON), Ok(201));
            node.force(true, false);
            node.reachable.store(false, Ordering::SeqCst);
            assert_eq!(beside(&node, "GET", "keys").recv_timeout(SOON), Ok(201));
        }
    }

    /// An app is closed while the second of its components is still being compiled. The first is there when it is opened again.
    #[test]
    fn an_app_that_is_closed_before_all_is_compiled_finds_what_was() {
        const SOON: Duration = Duration::from_secs(20);
        let folder = std::env::temp_dir().join(format!("appd-closed-{}", sign::uuid()));
        std::fs::create_dir_all(&folder).unwrap();
        let (all, digest) = ([("keys", saying("closed", 0)), ("loans", saying("closed", 9_000))], |at: usize, all: &[(&str, Vec<u8>)]| sign::digest(&manifest(all[at].0), &all[at].1));
        let (at, (out, _)) = hands();
        let open = || Node::open("a", Config { origin: at.clone(), app: "app".into(), scopes: None, says: None, operator: None, pages: false, peers: Vec::new(), first: Vec::new(), authority: None, plain: true, key: Some(sign::b64(&[7; 32])), alone: false, carried: None, caches: Some(folder.join("caches").display().to_string()), remembers: false }, Some(folder.to_str().unwrap())).unwrap();
        // (The largest comes first.)
        let second = machine::held(&digest(0, &all));
        let node = open();
        *out.lock().unwrap() = bundle_of(&sign::new_key(), 1, &all.iter().map(|(name, code)| (*name, code.as_slice())).collect::<Vec<_>>());
        node.bundle().unwrap();
        second.begins.recv_timeout(SOON).expect("the second is compiled after the first");
        drop(node);

        machine::another_start(false, &digest(1, &all));
        let node = open();
        node.force(false, false);
        let asked = Incoming { method: "POST".into(), path: "/app/main/loans".into(), query: String::new(), headers: Vec::new(), body: b"{}".to_vec() };
        assert_eq!(node.handle(&asked).status, 201);
        assert_eq!(node.exec.read().unwrap().as_ref().unwrap().code(), Some(json!({ "ready": 1, "again": 1, "kept": 1 })));
        // (What was begun for either of them still writes there.)
        second.goes_on.send(()).unwrap();
        os::until_nothing_goes_on_beside();
        std::fs::remove_dir_all(&folder).unwrap();
    }

    /// The operator removes a device while a component is still being compiled there. Nothing of the application stays, and nothing comes
    /// after it once that is over. Enrolled anew, it keeps again what it is given.
    #[test]
    fn what_is_still_being_compiled_when_a_device_is_removed_is_not_left_there() {
        let folder = std::env::temp_dir().join(format!("appd-removed-{}", sign::uuid()));
        std::fs::create_dir_all(&folder).unwrap();
        let (ours, all, (at, (out, _))) = (sign::new_key(), [("keys", saying("removed", 0)), ("loans", saying("removed", 9_000))], hands());
        let open = || Node::open("a", Config { origin: at.clone(), app: "app".into(), scopes: None, says: None, operator: None, pages: false, peers: Vec::new(), first: Vec::new(), authority: None, plain: true, key: Some(sign::b64(&[7; 32])), alone: false, carried: None, caches: Some(folder.join("caches").display().to_string()), remembers: false }, Some(folder.to_str().unwrap())).unwrap();
        let (node, kept) = (open(), || std::fs::read_dir(folder.join("caches/a")).map_or(0, |all| all.count()));
        // (The largest comes first, and is kept when the second begins.)
        let second = machine::held(&sign::digest(&manifest("keys"), &all[0].1));
        let given = |generation: u64| *out.lock().unwrap() = bundle_of(&ours, generation, &all.iter().map(|(name, code)| (*name, code.as_slice())).collect::<Vec<_>>());
        given(1);
        node.bundle().unwrap();
        second.begins.recv().unwrap();
        assert_eq!(kept(), 1);
        let word = json!({ "app": "app", "node": node.key(), "at": now_ms() }).to_string();
        node.told_removed(&Answered { status: 403, headers: Vec::new(), body: json!({ "gone": { "payload": word, "key": ours.public(), "signature": ours.sign(&sign::gone_message(&word)) } }).to_string().into_bytes() });
        assert!(node.shut().is_some_and(|refused| refused.status == 403) && kept() == 0);
        second.goes_on.send(()).unwrap();
        os::until_nothing_goes_on_beside();
        assert_eq!(kept(), 0);
        // Nor where its program ended while it let go.
        drop(node);
        std::fs::write(folder.join("caches/a/left"), "code").unwrap();
        let node = open();
        assert!(node.shut().is_some() && kept() == 0);

        given(2);
        node.bundle().unwrap();
        os::until_nothing_goes_on_beside();
        assert_eq!((node.shut().is_none(), kept()), (true, 2));
        std::fs::remove_dir_all(&folder).unwrap();
    }

    /// A release while people work. What is new may take long to compile, and what runs answers them until all of it is ready.
    #[test]
    fn a_newer_version_answers_once_all_of_it_is_ready_and_nobody_waits_for_it() {
        const SOON: Duration = Duration::from_secs(20);
        let (ours, newer) = (sign::new_key(), [("keys", saying("newer", 0)), ("loans", saying("newer", 9_000))]);
        let (at, (out, _)) = hands();
        let node = node(&at, None);
        *out.lock().unwrap() = bundled(&ours, 1, Some(&saying("older", 0)));
        node.bundle().unwrap();
        let held: Vec<_> = newer.iter().map(|(name, code)| machine::held(&sign::digest(&manifest(name), code))).rev().collect();
        *out.lock().unwrap() = bundle_of(&ours, 2, &newer.iter().map(|(name, code)| (*name, code.as_slice())).collect::<Vec<_>>());
        let takes = { let node = node.clone(); std::thread::spawn(move || node.bundle()) };
        let says = || {
            let (node, (tells, told)) = (node.clone(), std::sync::mpsc::channel());
            std::thread::spawn(move || tells.send(node.handle(&Incoming { method: "POST".into(), path: "/app/main/keys".into(), query: String::new(), headers: Vec::new(), body: b"{}".to_vec() }).body));
            String::from_utf8(told.recv_timeout(SOON).expect("whoever asks waits for what is made ready")).unwrap()
        };
        // (The largest comes first.)
        for (n, one) in held.iter().enumerate() {
            one.begins.recv_timeout(SOON).expect("what is new is made ready before it answers");
            if n == 0 {
                node.force(false, false);
            }
            assert_eq!((says().contains("older"), node.generation()), (true, 1));
            one.goes_on.send(()).unwrap();
        }
        takes.join().unwrap().unwrap();
        assert_eq!((says().contains("newer"), node.generation()), (true, 2));
    }

    /// An origin that answers everything with what is in the first of these, and writes down in the second what it was asked, and
    /// with which body.
    type Hands = (Arc<Mutex<Value>>, Arc<Mutex<Vec<(String, Value)>>>);
    fn hands() -> (String, Hands) {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let (at, hands): (String, Hands) = (format!("http://{}", listener.local_addr().unwrap()), Default::default());
        let (out, asked) = hands.clone();
        std::thread::spawn(move || {
            for mut to in listener.incoming().flatten() {
                let (head, body) = question(&to);
                asked.lock().unwrap().push((head.lines().next().unwrap_or_default().to_string(), serde_json::from_slice(&body).unwrap_or(Value::Null)));
                // (A text, and no more of it than half: the line broke off.)
                let said = out.lock().unwrap().clone();
                let (said, half) = said.as_str().map_or_else(|| (said.to_string(), false), |said| (said.to_string(), true));
                let _ = write!(to, "HTTP/1.1 200 So\r\nx-appd: 1\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}", said.len(), &said[..if half { said.len() / 2 } else { said.len() }]);
            }
        });
        (at, hands)
    }

    /// A node that is alone, and has nothing to run until it had a connection once: what somebody hears until then, a line that
    /// breaks off, whose key it goes by from then on, and what it does without a connection afterwards.
    #[test]
    fn a_node_that_is_alone_gets_what_it_runs_the_first_time_somebody_can_be_reached() {
        let data = std::env::temp_dir().join(format!("appd-alone-{}", sign::uuid())).display().to_string();
        let (ours, others) = (sign::new_key(), sign::new_key());
        let (at, (out, asked)) = hands();
        let open = |origin: &str| Node::open("a", Config { origin: origin.into(), app: "app".into(), scopes: None, says: Some("Counts 1.0".into()), operator: None, pages: false, peers: Vec::new(), first: Vec::new(), authority: None, plain: false, key: None, alone: true, carried: None, caches: None, remembers: false }, Some(&data));
        let press = |node: &Node| node.handle(&Incoming { method: "POST".into(), path: "/app/main/keys".into(), query: String::new(), headers: vec![("authorization".into(), "Bearer ada".into())], body: b"{\"key\":\"7\"}".to_vec() });
        let said = |node: &Node| { let answer = press(node); (answer.status, serde_json::from_slice::<Value>(&answer.body).unwrap()["error"]["code"].clone()) };
        assert!(open("").is_err(), "it has nothing, and nobody to ask");

        // The first start, with no connection. What somebody does is not kept for later either.
        let node = open(&at).unwrap();
        let (tells, told) = std::sync::mpsc::channel();
        node.watch(tells);
        node.force(false, false);
        assert!(node.sync().is_err());
        assert_eq!((said(&node), node.waiting().len(), asked.lock().unwrap().len()), ((503, json!("OFFLINE")), 0, 0));
        // There is a connection, which breaks off in the middle, and somebody else's key on what they made of it. It asks again soon, each time.
        node.force(true, false);
        let whole = bundled(&ours, 4, None);
        let mut other = whole.clone();
        other["payload"] = json!(whole["payload"].as_str().unwrap().replace("\"generation\":4", "\"generation\":5"));
        for broken in [json!(whole.to_string()), other] {
            *out.lock().unwrap() = broken;
            assert!(node.sync().is_err());
            assert_eq!((said(&node), node.db.lock().meta("generation"), node.db.lock().meta("origin-key")), ((503, json!("OFFLINE")), None, None));
            assert!((1_000..=5_000).contains(&node.rests.load(Ordering::SeqCst).saturating_sub(now_ms())));
        }
        // All of it is there, and whoever waits for it hears that.
        let _ = told.try_iter().count();
        *out.lock().unwrap() = whole;
        node.rests.store(0, Ordering::SeqCst);
        node.tick();
        assert_eq!((node.generation(), told.try_iter().count(), node.status()["problem"].clone()), (4, 1, Value::Null));
        // From here on it goes by the key that it met first, and what is done here is told nobody.
        *out.lock().unwrap() = bundled(&others, 6, None);
        assert!(node.sync().is_err_and(|said| said.contains("the origin's key is not the one")));
        assert_ne!(said(&node).1, json!("OFFLINE"));
        assert!(asked.lock().unwrap().iter().all(|(line, body)| line == "POST /app/_edge/bundle HTTP/1.1" && body["sessions"] == json!({}) && !body.to_string().contains("ada")));
        drop(node);

        // Started again without a connection it has what it had. The program may say another address, and the key is still that one.
        let node = open("https://elsewhere.example").unwrap();
        assert_eq!((node.generation(), node.link()), (4, "up"));
        drop(node);
        let node = open(&at).unwrap();
        assert!(node.sync().is_err());
        *out.lock().unwrap() = bundled(&ours, 5, None);
        assert_eq!((node.sync(), node.generation(), node.waiting().len()), (Ok(()), 5, 0));
        std::fs::remove_dir_all(&data).unwrap();
    }

    /// The operator enrolled it for these scopes, and then for others. It was started with one, and goes by what the origin said last, also once
    /// it was started again. Nothing runs in any of them, so the composition for it is the same each time: it says which it holds.
    #[test]
    fn which_scopes_a_node_holds_is_what_the_origin_said_last_whatever_it_was_started_with() {
        let data = std::env::temp_dir().join(format!("appd-scopes-{}", sign::uuid())).display().to_string();
        let (ours, (at, (out, asked))) = (sign::new_key(), hands());
        let open = || Node::open("a", node(&at, Some(vec!["main".into()])).config.clone(), Some(&data)).unwrap();
        let for_scopes = |scopes: Value| {
            let mut bundle: Value = serde_json::from_str(bundled(&ours, 4, None)["payload"].as_str().unwrap()).unwrap();
            bundle["scopes"] = scopes;
            let payload = bundle.to_string();
            json!({ "signature": ours.sign(&sign::bundle_message(&payload)), "payload": payload, "key": ours.public() })
        };
        let last = || asked.lock().unwrap().last().unwrap().1["scopes"].clone();
        let (one, two, other) = (json!(["main"]), json!(["annex", "main"]), json!(["annex"]));

        let first = open();
        assert_eq!(first.status()["scopes"], one);
        for (n, scopes) in [&one, &two, &other].into_iter().enumerate() {
            let had = if n == 0 { Value::Null } else { first.status()["scopes"].clone() };
            *out.lock().unwrap() = for_scopes(scopes.clone());
            first.bundle().unwrap();
            assert_eq!((last(), first.status()["scopes"].clone()), (had, scopes.clone()));
        }
        // An answer that cannot be read changes nothing.
        *out.lock().unwrap() = for_scopes(json!("annex"));
        assert!(first.bundle().is_err_and(|why| why.contains("which scopes")));
        *out.lock().unwrap() = json!({ "current": true });
        first.bundle().unwrap();
        assert_eq!((last(), first.status()["scopes"].clone()), (other.clone(), other.clone()));
        drop(first);
        let again = open();
        again.bundle().unwrap();
        assert_eq!((last(), again.status()["scopes"].clone()), (other.clone(), other));
        drop(again);
        std::fs::remove_dir_all(&data).unwrap();
    }

    /// What is refused here, and handed out again each time: how long goes by before it is asked for once more. The same for a node
    /// that is alone, and for one that only goes on where there is no connection.
    #[test]
    fn what_is_refused_is_asked_for_again_later_each_time() {
        for alone in [true, false] {
            let data = std::env::temp_dir().join(format!("appd-refused-{}", sign::uuid())).display().to_string();
            let (ours, others) = (sign::new_key(), sign::new_key());
            let (at, (out, asked)) = hands();
            let open = || Node::open("a", Config { origin: at.clone(), app: "app".into(), scopes: None, says: None, operator: None, pages: false, peers: Vec::new(), first: Vec::new(), authority: None, plain: false, key: Some(ours.secret()), alone, carried: None, caches: None, remembers: false }, Some(&data)).unwrap();
            // For how long it asks for nothing after this, in milliseconds. (What it asks for besides the bundle is refused there, too.)
            let after = |node: &Node| {
                assert!(node.sync().is_err());
                let (rests, before) = (node.rests.load(Ordering::SeqCst).saturating_sub(now_ms()), asked.lock().unwrap().len());
                if rests > 1_000 {
                    node.tick();
                    assert_eq!(asked.lock().unwrap().len(), before, "nothing is asked before its time");
                }
                rests
            };
            *out.lock().unwrap() = bundled(&ours, 4, None);
            let node = open();
            let _ = node.sync();
            assert_eq!(node.generation(), 4);

            // Another key signed it, so nothing of it is kept, and all of its code comes again.
            *out.lock().unwrap() = bundled(&others, 9, Some(b"some code"));
            let _ = after(&node);
            for most in [60_000, 120_000, 240_000, 480_000, 960_000, 1_920_000, 3_600_000, 3_600_000, 3_600_000] {
                let rests = after(&node);
                assert!((most / 3 - 100..=most).contains(&rests), "{alone} {most} {rests}");
            }
            // Something else is there: it begins anew. So it does when it is started again, and what is taken is the end of it.
            *out.lock().unwrap() = bundled(&others, 10, Some(b"some code"));
            assert!(after(&node) <= 90_000);
            let _ = (after(&node), after(&node), after(&node));
            assert!(after(&node) > 120_000);
            drop(node);
            let node = open();
            assert_eq!(node.rests.load(Ordering::SeqCst), 0);
            assert!(after(&node) <= 90_000);
            *out.lock().unwrap() = bundled(&ours, 11, None);
            let _ = node.sync();
            assert_eq!((node.generation(), node.turned_down()), (11, 0));
            // What comes without its code costs next to nothing, and is asked for as ever: a minute or so, and no longer.
            *out.lock().unwrap() = bundled(&others, 12, None);
            for _ in 0..12 {
                assert!(after(&node) <= 90_000);
            }
            drop(node);
            std::fs::remove_dir_all(&data).unwrap();
        }
    }

    /// An origin that says no to everything: a node does not go on asking without a pause. One that has nothing to run asks every few
    /// seconds, since it may be enrolled any moment; and one whose origin was away and is back asks at once.
    #[test]
    fn an_origin_that_always_says_no_is_left_alone_for_longer_each_time() {
        let data = std::env::temp_dir().join(format!("appd-no-{}", sign::uuid())).display().to_string();
        let ours = sign::new_key();
        let (at, (out, _)) = hands();
        let node = Node::open("a", Config { origin: at, app: "app".into(), scopes: None, says: None, operator: None, pages: false, peers: Vec::new(), first: Vec::new(), authority: None, plain: false, key: Some(ours.secret()), alone: false, carried: None, caches: None, remembers: false }, Some(&data)).unwrap();
        let after = || {
            assert!(node.sync().is_err());
            node.rests.load(Ordering::SeqCst).saturating_sub(now_ms())
        };
        *out.lock().unwrap() = json!({ "error": { "code": "NOT_ENROLLED", "message": "no" } });
        assert!(after() <= 500);
        let _ = (0..8).map(|_| after()).count();
        let rests = after();
        assert!((1_500..=5_000).contains(&rests), "{rests}");
        // Once it has something, that is the end of it, and the next time it begins anew: with a minute in the end, since what it has works.
        *out.lock().unwrap() = bundled(&ours, 4, None);
        assert_eq!((node.sync(), node.generation(), node.rests.load(Ordering::SeqCst)), (Ok(()), 4, 0));
        *out.lock().unwrap() = json!({ "error": { "code": "BROKEN", "message": "no" } });
        assert!(after() <= 500);
        let _ = (0..8).map(|_| after()).count();
        let rests = after();
        assert!((19_000..=60_000).contains(&rests), "{rests}");
        // The origin was away meanwhile. It is asked at once when it is back.
        node.reachable.store(false, Ordering::SeqCst);
        node.rests.store(0, Ordering::SeqCst);
        node.tick();
        assert_eq!(node.failed.load(Ordering::SeqCst), 1);
        drop(node);
        std::fs::remove_dir_all(&data).unwrap();
    }

    /// The backup of a device, put onto another: what a node that is alone had goes along, and its key does not. It goes on with no
    /// connection, has what was remembered, and still goes by the origin that it met first.
    #[test]
    fn what_a_node_that_is_alone_had_goes_on_under_another_key() {
        let data = std::env::temp_dir().join(format!("appd-restored-{}", sign::uuid())).display().to_string();
        let (origin, others) = (sign::new_key(), sign::new_key());
        let (at, (out, asked)) = hands();
        let open = |key: &sign::Key| Node::open("a", Config { origin: at.clone(), app: "app".into(), scopes: None, says: None, operator: None, pages: false, peers: Vec::new(), first: Vec::new(), authority: None, plain: false, key: Some(key.secret()), alone: true, carried: None, caches: None, remembers: false }, Some(&data)).unwrap();
        *out.lock().unwrap() = bundled(&origin, 4, None);
        let node = open(&sign::new_key());
        node.sync().unwrap();
        node.db.lock().begin("app/main/list/one");
        node.db.lock().state_put("app/main/list/one", "books", &json!(3)).unwrap();
        drop(node);

        let had = asked.lock().unwrap().len();
        let node = open(&sign::new_key());
        node.force(false, false);
        node.tick();
        assert!(node.exec.read().unwrap().is_some() && node.link() == "up" && asked.lock().unwrap().len() == had);
        assert_eq!(node.db.lock().state_get("app/main/list/one", "books").unwrap(), Some(json!(3)));
        node.force(true, false);
        *out.lock().unwrap() = bundled(&others, 9, None);
        assert!(node.sync().is_err_and(|said| said.contains("the origin's key is not the one")));
        *out.lock().unwrap() = bundled(&origin, 5, None);
        assert_eq!((node.sync(), node.generation()), (Ok(()), 5));
        assert_eq!(node.db.lock().state_get("app/main/list/one", "books").unwrap(), Some(json!(3)));
        drop(node);
        std::fs::remove_dir_all(&data).unwrap();
    }

    /// An application that a program brings along, and what its origin has of it since: what runs, what was remembered, and what
    /// the origin hears of it.
    #[test]
    fn what_a_program_brings_along_is_renewed_by_its_origin_which_hears_of_nothing_else() {
        let folder = std::env::temp_dir().join(format!("appd-renewed-{}", sign::uuid()));
        std::fs::create_dir_all(&folder).unwrap();
        let (file, data) = (folder.join("app.json").display().to_string(), folder.display().to_string());
        let (ours, others) = (sign::new_key(), sign::new_key());
        let brings = |signer: &sign::Key, generation: u64| std::fs::write(&file, bundled(signer, generation, None).to_string()).unwrap();
        let (at, (out, asked)) = hands();
        let open = |origin: &str| Node::open("a", Config { origin: origin.into(), app: "app".into(), scopes: None, says: Some("Counts 1.0".into()), operator: None, pages: false, peers: Vec::new(), first: Vec::new(), authority: None, plain: false, key: None, alone: false, carried: Some(file.clone()), caches: None, remembers: false }, Some(&data)).unwrap();
        let keeps = |node: &Node| node.db.lock().state_get("app/main/list/one", "books").unwrap();

        // One from before, that had no origin; and the next version of the same program, which says where there is one.
        brings(&ours, 7);
        let node = open("");
        node.db.lock().begin("app/main/list/one");
        node.db.lock().state_put("app/main/list/one", "books", &json!(3)).unwrap();
        drop(node);
        let node = open(&at);
        let (tells, told) = std::sync::mpsc::channel();
        node.watch(tells);
        assert_eq!((node.generation(), node.online(), node.link(), told.try_recv().is_err()), (7, false, "up", true));

        // A newer one is there. Whoever shows something hears of it, once, and what was remembered is there.
        *out.lock().unwrap() = bundled(&ours, 9, None);
        node.tick();
        assert_eq!((node.generation(), keeps(&node), told.try_iter().count(), node.online(), node.link()), (9, Some(json!(3)), 1, false, "up"));
        // It is not asked for again before its time. And somebody who uses it is answered here, or not at all.
        node.tick();
        let press = |headers: Vec<(String, String)>| node.handle(&Incoming { method: "POST".into(), path: "/app/main/keys".into(), query: String::new(), headers, body: b"{\"key\":\"7\"}".to_vec() }).status;
        assert_ne!(press(vec![("authorization".into(), "Bearer ada".into()), ("idempotency-key".into(), "one".into())]), 200);
        let heard = std::mem::take(&mut *asked.lock().unwrap());
        assert_eq!(heard.iter().map(|(line, body)| (line.as_str(), body.clone())).collect::<Vec<_>>(), [("POST /app/_edge/bundle HTTP/1.1", json!({ "enrolled": false, "says": "Counts 1.0", "pages": false, "have": 7, "listed": "", "known": [], "sessions": {} }))]);
        *out.lock().unwrap() = json!({ "current": true });
        assert_eq!((node.sync(), node.generation(), told.try_iter().count()), (Ok(()), 9, 0));
        assert_eq!(asked.lock().unwrap().iter().map(|(_, body)| (body["have"].clone(), body["sessions"].clone())).collect::<Vec<_>>(), [(json!(9), json!({}))]);

        // Whatever else is handed out, what runs goes on, and why is said.
        for (one, why) in [
            (bundled(&ours, 8, None), "is older"),
            (bundled(&others, 10, None), "the origin's key is not the one"),
            (bundled(&ours, 10, Some(b"no code")), "the newer version cannot run here"),
            (json!({ "payload": "{}", "key": ours.public(), "signature": "" }), "is not signed by the key it names"),
        ] {
            *out.lock().unwrap() = one;
            assert!(node.sync().is_err_and(|said| said.contains(why)), "{why}");
            assert_eq!((node.generation(), node.db.lock().meta("generation").unwrap(), node.link()), (9, "9".into(), "up"));
            assert!(node.status()["problem"].as_str().is_some_and(|said| said.contains(why)), "{why}");
        }
        // Nobody is there. It is asked again in a while, and what waits for that is nobody's screen.
        node.force(false, false);
        assert!(node.sync().is_err());
        assert_eq!((node.generation(), node.link(), told.try_iter().filter(|said| !said.contains("up")).count()), (9, "up", 0));
        let soon = node.rests.load(Ordering::SeqCst).saturating_sub(now_ms());
        assert!((1_000..=90_000).contains(&soon), "{soon}");
        drop(node);

        // Started again with no connection, it has what came last. So it does where the program brings along what is older than that.
        assert_eq!(open(&at).generation(), 9);
        brings(&ours, 8);
        assert_eq!(open(&at).generation(), 9);
        // What it brings along counts where it is newer. And where another key signed it: from here on, that one counts.
        brings(&ours, 12);
        assert_eq!(open(&at).generation(), 12);
        brings(&others, 2);
        let node = open(&at);
        assert_eq!((node.generation(), keeps(&node)), (2, Some(json!(3))));
        *out.lock().unwrap() = bundled(&ours, 13, None);
        assert!(node.sync().is_err());
        *out.lock().unwrap() = bundled(&others, 3, None);
        assert_eq!((node.sync(), node.generation(), keeps(&node)), (Ok(()), 3, Some(json!(3))));
        drop(node);
        // The program may say another origin, or none any more.
        assert_eq!((open("https://elsewhere.example").generation(), open("").generation()), (3, 3));
        std::fs::remove_dir_all(&folder).unwrap();
    }

    /// An origin that is there and answers, but for one question: the first with this in its address is heard and never
    /// answered. And every address that was asked for, in turn.
    fn answers_all_but(lost: &'static str) -> (String, Arc<Mutex<Vec<String>>>) {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let (at, asked, held) = (format!("http://{}", listener.local_addr().unwrap()), Arc::new(Mutex::new(Vec::new())), Arc::new(Mutex::new(Vec::new())));
        let heard = asked.clone();
        std::thread::spawn(move || {
            for mut to in listener.incoming().flatten() {
                let (heard, held) = (heard.clone(), held.clone());
                std::thread::spawn(move || {
                    let head = question(&to).0;
                    let path = head.split(' ').nth(1).unwrap_or_default().to_string();
                    heard.lock().unwrap().push(path.clone());
                    if path.contains(lost) && held.lock().unwrap().is_empty() {
                        held.lock().unwrap().push(to);
                        return;
                    }
                    let (headers, body) = if path.contains("/_edge/bundle") { ("", json!({ "current": true })) } else if path.contains("/_edge/replica") { ("", json!({ "generation": 1, "entities": [] })) } else { ("x-appd-replay: applied\r\n", json!({})) };
                    let body = body.to_string();
                    let _ = write!(to, "HTTP/1.1 200 So\r\nx-appd: 1\r\n{headers}content-length: {}\r\nconnection: close\r\n\r\n{body}", body.len());
                });
            }
        });
        (at, asked)
    }
    /// A node of this origin that has been given something to run.
    fn runs(origin: &str) -> Arc<Node> {
        runs_in(origin, None)
    }
    fn runs_in(origin: &str, scopes: Option<Vec<String>>) -> Arc<Node> {
        let node = node(origin, scopes);
        let nothing = serde_json::from_value(json!({ "episodes": {}, "routes": {}, "tables": {}, "splits": {} })).unwrap();
        *node.exec.write().unwrap() = Some(Arc::new(Exec::new("app", Holder::default(), &node.key.public(), 1, nothing, node.db.clone(), None, false, Default::default()).unwrap()));
        node
    }
    /// What a node asks the origin when it catches up, and needs no other answer for, it asks at the same time: this origin says nothing to
    /// any of it before it was asked for the last.
    #[test]
    fn what_needs_no_other_answer_is_asked_at_the_same_time() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let (at, came) = (format!("http://{}", listener.local_addr().unwrap()), Arc::new((std::sync::Mutex::new(BTreeSet::new()), std::sync::Condvar::new())));
        let all: BTreeSet<String> = ["enrolment", "grant/loans", "grant/main", "lease"].map(String::from).into();
        let (wants, asked) = (all.clone(), came.clone());
        std::thread::spawn(move || {
            for mut to in listener.incoming().flatten() {
                let (wants, asked) = (wants.clone(), asked.clone());
                std::thread::spawn(move || {
                    let head = question(&to).0;
                    let what = head.split(' ').nth(1).unwrap_or_default().split("/_edge/").nth(1).unwrap_or_default().to_string();
                    let (mut status, mut body) = (200, r#"{"current":true}"#);
                    if wants.contains(&what) {
                        let mut here = asked.0.lock().unwrap();
                        here.insert(what);
                        asked.1.notify_all();
                        // (Only so long where it fails: each is let go then, and is no longer here.)
                        let (mut here, late) = asked.1.wait_timeout_while(here, Duration::from_secs(2), |here| here.len() < wants.len()).unwrap();
                        if late.timed_out() {
                            here.clear();
                        }
                        (status, body) = (404, "{}");
                    }
                    let _ = write!(to, "HTTP/1.1 {status} So\r\nx-appd: 1\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}", body.len());
                });
            }
        });
        let scopes = || Some(vec!["loans".to_string(), "main".to_string()]);
        let node = node(&at, scopes());
        let people = |scope: &str| json!({ "key": format!("{scope}/people#1"), "entry": format!("{scope}/people"), "scope": scope, "name": "people", "family": format!("{scope}/people"), "arm": format!("{scope}/people"), "seq": 1, "state": "active",
            "artifact": { "name": "people", "version": "1.0.0", "digest": "people" }, "config": null, "view": {}, "provides": { "identity": { "entrypoint": "Identity" } }, "entities": {}, "embed": true, "sequences": { "card": 10 } });
        let snapshot = serde_json::from_value(json!({ "episodes": { "main/people#1": people("main"), "loans/people#1": people("loans") }, "routes": {}, "tables": {}, "splits": {} })).unwrap();
        *node.exec.write().unwrap() = Some(Arc::new(Exec::new("app", Holder { scopes: scopes(), ..Holder::default() }, &node.key.public(), 1, snapshot, node.db.clone(), None, false, Default::default()).unwrap()));
        for scope in ["main", "loans"] {
            node.db.lock().note_session(scope, &json!({ "authorization": "Bearer ada" }), 1);
        }
        let said = node.sync();
        assert_eq!(*came.0.lock().unwrap(), all, "{said:?}");
    }
    /// Somebody carries a session of which this node was never told whose it is, and the origin, which it takes to be there, says
    /// nothing when it is asked. They may well be signed in: they are to ask again, whatever they asked for. Once it is known that
    /// nobody can be asked, it takes a connection. That they sign in is never said: here they could not.
    #[test]
    fn whose_session_the_origin_did_not_say_just_now_is_not_taken_for_nobodys() {
        let people = json!({ "key": "main/people#1", "entry": "main/people", "scope": "main", "name": "people", "family": "main/people", "arm": "main/people", "seq": 1, "state": "active",
            "artifact": { "name": "people", "version": "1.0.0", "digest": "people" }, "config": null, "view": {}, "provides": { "identity": { "entrypoint": "Identity" } }, "entities": {} });
        let knows = |origin: &str, closed: bool| {
            let node = node(origin, None);
            let route = |method: &str, open: bool| json!({ "method": method, "path": "/books", "episode": "main/people#1", "entrypoint": "Books", "phase": "service", "open": open });
            let snapshot = serde_json::from_value(json!({ "episodes": { "main/people#1": people }, "routes": { "main": [route("GET", !closed), route("POST", false)] }, "tables": {}, "splits": {} })).unwrap();
            *node.exec.write().unwrap() = Some(Arc::new(Exec::new("app", Holder::default(), &node.key.public(), 1, snapshot, node.db.clone(), None, false, Default::default()).unwrap()));
            node.db.lock().set_meta("closed:main", if closed { "true" } else { "false" });
            node
        };
        let asks = |node: &Node, method: &str, path: &str, token: Option<&str>| {
            // (Quick taps come in one request, with what each of them is.)
            let (path, body) = if path == "both" { ("/app/_together".into(), json!({ "scope": "main", "asks": [{ "method": method, "path": "/books", "key": "one" }, { "method": method, "path": "/books", "key": "two" }] }).to_string()) } else { (format!("/app/main/{path}"), String::new()) };
            let said = node.handle(&Incoming { method: method.into(), path, query: String::new(), headers: token.map(|token| ("authorization".to_string(), format!("Bearer {token}"))).into_iter().collect(), body: body.into_bytes() });
            let after = said.headers.iter().any(|(name, value)| name == "retry-after" && value == "1");
            (said.status, serde_json::from_slice::<Value>(&said.body).unwrap()["error"]["code"].as_str().unwrap_or("").to_string(), after)
        };
        let (again, alone, nobody) = ((503, "ASK_AGAIN".to_string(), true), (503, "OFFLINE".to_string(), false), (401, "SIGN_IN".to_string(), false));
        // Nobody listens there, and the node finds that out by asking.
        for (method, path) in [("GET", "books"), ("POST", "books"), ("POST", "_present")] {
            let node = knows("http://127.0.0.1:9", true);
            assert_eq!(asks(&node, method, path, Some("ada")), again, "{method} {path}");
            assert!(!node.online());
            assert_eq!(asks(&node, method, path, Some("ada")), alone, "{method} {path}, cut off");
            assert_eq!(asks(&node, method, path, None), nobody, "{method} {path}, cut off, with no session");
            assert_eq!(asks(&knows("http://127.0.0.1:9", true), method, path, None), nobody, "{method} {path}, with no session");
        }
        assert_eq!(asks(&knows("http://127.0.0.1:9", true), "POST", "both", Some("ada")), again, "quick taps");
        // Where anybody is let in, they are not drawn a screen as if they were nobody.
        assert_eq!(asks(&knows("http://127.0.0.1:9", false), "GET", "books", Some("ada")), again);
        assert_eq!(asks(&knows("http://127.0.0.1:9", false), "GET", "books", None).1, "OFFLINE");
        // What the origin does say holds, and that it cannot say it right now is no answer.
        assert_eq!(asks(&knows(&answers(|_| (401, "x-appd: 1\r\n", "{}")), true), "POST", "_present", Some("ada")), nobody);
        assert_eq!(asks(&knows(&answers(|_| (503, "x-appd: 1\r\nretry-after: 1\r\n", "{}")), true), "POST", "_present", Some("ada")), again);
    }

    /// What a node does for as long as its program runs, until this is so; and how long that took.
    fn ticks_until(node: &Node, so: impl Fn() -> bool) -> Duration {
        let began = Instant::now();
        while !so() {
            assert!(began.elapsed() < Duration::from_secs(20), "{}", node.status());
            node.tick();
            std::thread::sleep(Duration::from_millis(20));
        }
        began.elapsed()
    }

    /// An answer is lost on a line that works. (In a test, silence is waited for a second: waits.rs.) Whichever question
    /// it was to, the first of a round or the last, what was done here is told once that is over, also what was
    /// done while it was waited for; and whoever looks meanwhile is told what the node waits for.
    #[test]
    fn one_answer_that_never_comes_keeps_nothing_back_for_longer_than_any_other() {
        for (lost, what) in [("/_edge/bundle", "which components run here"), ("/_edge/replica", "the copies kept here")] {
            let (origin, asked) = answers_all_but(lost);
            let node = runs(&origin);
            done(&node, "lent", Some("book"));
            let (rounds, over) = (node.clone(), Arc::new(AtomicBool::new(false)));
            let stop = over.clone();
            let going = std::thread::spawn(move || ticks_until(&rounds, || stop.load(Ordering::SeqCst)));
            let since = Instant::now();
            while !asked.lock().unwrap().iter().any(|path| path.contains(lost)) {
                std::thread::sleep(Duration::from_millis(5));
            }
            // It is waited for: that is no failure yet, and nobody would see why nothing goes on.
            std::thread::sleep(Duration::from_millis(500));
            let status = node.status();
            assert_eq!((status["link"].as_str(), status["problem"].as_str()), (Some("up"), Some(format!("the origin has not answered for 0 s: {what}").as_str())));
            done(&node, "returned", Some("book"));
            while became(&node, "returned").0 != "applied" {
                assert!(since.elapsed() < Duration::from_secs(5), "{lost}: {:?}, {}", asked.lock().unwrap(), node.status());
                std::thread::sleep(Duration::from_millis(5));
            }
            assert!(since.elapsed() >= Duration::from_secs(1) && became(&node, "lent").0 == "applied");
            // An answer came: there is no problem any more, once the round is through.
            while !node.status()["problem"].is_null() {
                assert!(since.elapsed() < Duration::from_secs(5), "{lost}: {}", node.status());
                std::thread::sleep(Duration::from_millis(5));
            }
            over.store(true, Ordering::SeqCst);
            going.join().unwrap();
        }
    }

    /// An answer that comes slowly comes: only one of which nothing comes is given up.
    #[test]
    fn a_slow_line_has_all_the_time_there_is_and_a_silent_one_has_not() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let at = format!("http://{}", listener.local_addr().unwrap());
        std::thread::spawn(move || {
            for (n, mut to) in listener.incoming().flatten().enumerate() {
                question(&to);
                let _ = write!(to, "HTTP/1.1 200 So\r\nx-appd: 1\r\ncontent-length: 5\r\nconnection: close\r\n\r\n");
                // Longer than silence may last in all; the second stops in the middle.
                for part in 0..5 {
                    if n == 1 && part == 2 {
                        std::thread::sleep(Duration::from_secs(3));
                    }
                    std::thread::sleep(Duration::from_millis(400));
                    let _ = to.write_all(b"1").and_then(|()| to.flush());
                }
            }
        });
        let (node, began) = (node(&at, None), Instant::now());
        assert_eq!(node.asks("/app/_edge/bundle", "{}", Within::for_much(2, false)).map(|answer| answer.body), Ok(b"11111".to_vec()));
        assert!(began.elapsed() > Duration::from_millis(1_900));
        assert!(node.asks("/app/_edge/bundle", "{}", Within::for_much(2, false)).is_err_and(|why| why.contains("nothing came for 1 s")));
        // A long question takes long itself, and who has nothing to run has nothing else to do: these are waited for.
        for within in [Within::for_much(100_000, false), Within::for_much(2, true)] {
            assert_eq!((within.silent, within.whole), (Duration::from_secs(60), Duration::from_secs(60)));
        }
    }

    /// An origin that says this of a change, and with it these copies, as that change made them (framework/host/src/edge.ts, `forNode`). What it is told
    /// of each request: whether that asks for copies, and as what.
    fn gives(copies: impl Fn(u32) -> Option<Value> + Send + 'static) -> (String, Arc<Mutex<Vec<(String, Option<String>)>>>) {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let (at, asked) = (format!("http://{}", listener.local_addr().unwrap()), Arc::new(Mutex::new(Vec::new())));
        let heard = asked.clone();
        std::thread::spawn(move || {
            for (n, mut to) in listener.incoming().flatten().enumerate() {
                let (head, _) = question(&to);
                let wants = head.lines().find_map(|line| line.strip_prefix("x-appd-copies: ")).map(str::to_string);
                heard.lock().unwrap().push((head.split(' ').take(2).collect::<Vec<_>>().join(" "), wants));
                let (answer, copies) = ("{\"lent\":\"\u{c9}mile\"}", copies(n as u32).map(|said| said.to_string()));
                let header = copies.as_ref().map(|_| format!("x-appd-copies: {}\r\n", answer.len())).unwrap_or_default();
                let body = format!("{answer}{}", copies.unwrap_or_default());
                let _ = write!(to, "HTTP/1.1 201 So\r\nx-appd: 1\r\n{header}content-length: {}\r\nconnection: close\r\n\r\n{body}", body.len());
            }
        });
        (at, asked)
    }
    const LOAN: &str = "app/main/loans/emma";
    fn copy_of(name: &str, reader: &str, at: Value) -> Value {
        json!({ "name": name, "schema": 1, "state": [{ "key": "reader", "value": reader }], "at": at })
    }
    fn reader(node: &Node, name: &str) -> Value {
        node.db.lock().state_get(name, "reader").unwrap().unwrap_or(Value::Null)
    }
    fn lends(node: &Node, method: &str) -> Response {
        node.answer(&Incoming { method: method.into(), path: "/app/main/loans".into(), query: String::new(), headers: vec![("x-appd-copies".into(), "as an app says".into())], body: b"{}".to_vec() }, None)
    }

    /// A component that gives turns: it adds one to what its record "one" counts, and says "here", with 201. (Its record is asked with "entity" in
    /// the question.)
    fn counts() -> Vec<u8> {
        let (gets, puts, asks) = (r#"{"op":"state.get","key":"n"}"#, r#"{"op":"state.put","key":"n","value":0}"#, r#"{"op":"entity","kind":"list","id":"one","method":"add","args":[]}"#);
        let says = r#"{"ok":{"status":201,"body":"here"}}"#;
        let data = |text: &str| text.replace('"', "\\22");
        wat::parse_str(format!(
            r#"(module
                (import "appd" "input_len" (func $length (result i32))) (import "appd" "input_read" (func $read (param i32)))
                (import "appd" "call" (func $call (param i32 i32) (result i32))) (import "appd" "result_read" (func $result (param i32))) (import "appd" "output" (func $output (param i32 i32)))
                (memory (export "memory") 1) (data (i32.const 0) "{}") (data (i32.const 128) "{}") (data (i32.const 256) "{}") (data (i32.const 512) "{}")
                (func (export "appd_handle") (local $at i32)
                    (local.set $at (i32.add (i32.const 2048) (call $length)))
                    (call $read (i32.const 2048))
                    (call $output (i32.const 512) (i32.const {}))
                    (loop $next
                        (if (i64.eq (i64.load (local.get $at)) (i64.const {})) (then
                            (local.set $at (call $call (i32.const 0) (i32.const {})))
                            (call $result (i32.const 1024))
                            (i32.store8 (i32.const {}) (i32.add (i32.const 1) (i32.load8_u (i32.add (i32.const 1022) (local.get $at)))))
                            (drop (call $call (i32.const 128) (i32.const {}))) return))
                        (local.set $at (i32.sub (local.get $at) (i32.const 1)))
                        (br_if $next (i32.ge_u (local.get $at) (i32.const 2048))))
                    (drop (call $call (i32.const 256) (i32.const {})))))"#,
            data(gets), data(puts), data(asks), data(says), says.len(), i64::from_le_bytes(*b"\"entity\""), gets.len(), 128 + puts.len() - 2, puts.len(), asks.len(),
        )).unwrap()
    }

    /// A node cut off, with the component `counts` and what it keeps in this folder: an operator's, or somebody's own device.
    fn counting(folder: &std::path::Path, enrolled: bool) -> Arc<Node> {
        let signs = sign::Key::from_seed([2; 32]);
        let node = opened(folder, enrolled);
        let mut bundle: Value = serde_json::from_str(bundle_of(&signs, 1, &[("keys", &counts())])["payload"].as_str().unwrap()).unwrap();
        (bundle["scopes"], bundle["snapshot"]["episodes"]["keys"]["entities"]) = (json!(enrolled.then_some(["main"])), json!({ "list": { "schema": 1, "reads": [1], "copy": true, "begin": true } }));
        node.take(&bundle, &signs.public(), false).unwrap();
        let is: Enrolled = serde_json::from_value(json!({ "name": "a", "key": node.key.public(), "scopes": ["main"] })).unwrap();
        let word = appd_core::present::enrolment("app", &is, now_ms(), 60_000);
        node.db.lock().set_meta("enrolment", &json!({ "payload": word.payload, "key": signs.public(), "signature": signs.sign(&word.message) }).to_string());
        node
    }
    fn opened(folder: &std::path::Path, enrolled: bool) -> Arc<Node> {
        let config = Config { origin: "http://127.0.0.1:9".into(), app: "app".into(), scopes: enrolled.then(|| vec!["main".into()]), says: None, operator: None, pages: false, peers: Vec::new(), first: Vec::new(), authority: None, plain: true, key: Some(sign::b64(&[7; 32])), alone: false, carried: None, caches: None, remembers: false };
        let node = Node::open("a", config, Some(folder.to_str().unwrap())).unwrap();
        node.force(false, false);
        node
    }
    fn turn(node: &Node) -> u16 {
        node.handle(&Incoming { method: "POST".into(), path: "/app/main/keys".into(), query: String::new(), headers: Vec::new(), body: b"{}".to_vec() }).status
    }

    /// A machine gave three turns while it was cut off, and has the origin's copy now, in which there are two. It dies before it has given
    /// all of its own again on that, wherever it was, and whoever comes next has the turn after all of them.
    #[test]
    fn a_node_that_dies_while_it_does_again_what_waits_goes_on_where_it_was() {
        const LIST: &str = "app/main/list/one";
        let folder = std::env::temp_dir().join(format!("appd-dies-{}", sign::uuid()));
        let given = |node: &Node| node.db.lock().state_get(LIST, "n").unwrap().unwrap();
        for died_after in 0..=3 {
            let (first, second) = (folder.join(format!("{died_after}")), folder.join(format!("{died_after}-again")));
            [&first, &second].iter().for_each(|at| std::fs::create_dir_all(at).unwrap());
            let node = counting(&first, true);
            let has = |n: u32| json!({ "name": LIST, "schema": 1, "state": [{ "key": "n", "value": n }] });
            let said = json!({ "generation": 1 });
            assert!(node.takes(&node.since(), vec![has(0)], vec![], Some((&said, &BTreeMap::new()))).unwrap());
            assert_eq!((0..3).map(|_| turn(&node)).collect::<Vec<_>>(), [201; 3]);
            assert_eq!(given(&node), json!(3));
            // (It does as much of it as it gets to.)
            let exec = node.exec.write().unwrap().take();
            assert!(node.takes(&node.since(), vec![has(2)], vec![], Some((&said, &BTreeMap::new()))).unwrap());
            *node.exec.write().unwrap() = exec;
            let lacked = node.db.lock().lacked();
            assert_eq!((given(&node), lacked.len()), (json!(2), 3));
            lacked.iter().take(died_after).for_each(|q| node.redo_one(q));
            // What is on its disk is all that whoever starts anew has.
            node.db.lock().leave_nothing_beside();
            for file in std::fs::read_dir(&first).unwrap().flatten() {
                std::fs::copy(file.path(), second.join(file.file_name())).unwrap();
            }
            let anew = opened(&second, true);
            assert_eq!((turn(&anew), given(&anew)), (201, json!(6)), "it died after {died_after}");
            assert!(anew.db.lock().lacked().is_empty());
        }
        std::fs::remove_dir_all(&folder).unwrap();
    }

    /// A machine gave three turns while it was cut off, and then the origin heard of the first. It dies, and whoever starts anew knows of the two others only
    /// that the origin may have them: it leaves its record as it is, and in that is all that it ever did. (`enrolled`: or somebody's own device.)
    #[test]
    fn what_the_origin_heard_of_is_still_in_a_record_that_is_left_as_it_is() {
        const LIST: &str = "app/main/list/one";
        for enrolled in [true, false] {
            let folder = std::env::temp_dir().join(format!("appd-stays-{}", sign::uuid()));
            std::fs::create_dir_all(&folder).unwrap();
            let node = counting(&folder, enrolled);
            let (said, has) = (json!({ "generation": 1 }), |n: u32| vec![json!({ "name": LIST, "schema": 1, "state": [{ "key": "n", "value": n }] })]);
            assert!(node.takes(&node.since(), has(0), vec![], Some((&said, &BTreeMap::new()))).unwrap());
            assert_eq!((0..3).map(|_| turn(&node)).collect::<Vec<_>>(), [201; 3]);
            let waits = node.waiting();
            node.db.lock().settle(&waits[0].id, "applied", 201, "{}", now_ms());
            node.unsure.lock().unwrap().extend(waits[1..].iter().map(|q| q.id.clone()));
            // The origin's copy may have one, two or three of them in it, and nobody here knows.
            for n in 1..=3 {
                assert!(node.takes(&node.since(), has(n), vec![], Some((&said, &BTreeMap::new()))).unwrap());
                assert_eq!(node.db.lock().state_get(LIST, "n").unwrap(), Some(json!(3)), "enrolled: {enrolled}, and the origin had {n}");
            }
            // It has said now what became of them, and its next copy counts.
            waits[1..].iter().for_each(|q| node.db.lock().settle(&q.id, "applied", 201, "{}", now_ms()));
            assert!(node.takes(&node.since(), has(5), vec![], Some((&said, &BTreeMap::new()))).unwrap());
            assert_eq!((turn(&node), node.db.lock().state_get(LIST, "n").unwrap()), (201, Some(json!(6))));
            std::fs::remove_dir_all(&folder).unwrap();
        }
    }

    /// What the copies here lack is on its list until it is done on them. The origin may hear of it first, and has it in what it sends from then
    /// on: with the answer to another change that record is left as it is, and once all is asked for there is nothing left to do again.
    #[test]
    fn what_the_origin_has_heard_of_meanwhile_is_not_done_again_on_a_copy_that_has_it() {
        let node = runs("http://127.0.0.1:9");
        node.db.lock().take_copy(&[(LOAN.into(), Some(1), vec![("reader".into(), json!("before"))])], 1, Some(&Default::default()));
        done(&node, "lent", Some(LOAN));
        {
            let db = node.db.lock();
            db.lacks("lent").unwrap();
            db.settle("lent", "applied", 201, "{}", 3);
        }
        let copies = || vec![copy_of(LOAN, "ada", Value::Null)];
        assert!(node.takes(&node.since(), copies(), vec![], None).unwrap());
        assert_eq!((reader(&node, LOAN), node.db.lock().lacked().len()), (json!("before"), 1));
        assert!(node.takes(&node.since(), copies(), vec![], Some((&json!({ "generation": 1 }), &BTreeMap::new()))).unwrap());
        assert_eq!((reader(&node, LOAN), node.db.lock().lacked().len()), (json!("ada"), 0));
    }

    /// Whoever asked hears the answer and nothing else, and what was changed is here by then.
    #[test]
    fn what_a_change_wrote_is_here_before_its_answer_is_handed_on() {
        for enrolled in [None, Some(vec!["main".to_string()])] {
            let (at, asked) = gives(|_| Some(json!({ "generation": 1, "entities": [copy_of(LOAN, "ada", json!(["a", 4]))], "refused": [] })));
            let node = runs_in(&at, enrolled.clone());
            let said = lends(&node, "POST");
            assert_eq!((said.status, said.text().as_str(), reader(&node, LOAN)), (201, "{\"lent\":\"\u{c9}mile\"}", json!("ada")));
            assert!(!said.headers.iter().any(|(name, _)| name == COPIES));
            // It goes on to catch up with all the rest.
            assert!(node.dirty.load(Ordering::SeqCst));
            // Whoever only looks changed nothing.
            lends(&node, "GET");
            let own = if enrolled.is_some() { "enrolled" } else { "own" };
            assert_eq!(*asked.lock().unwrap(), [("POST /app/main/loans".to_string(), Some(own.to_string())), ("GET /app/main/loans".to_string(), None)]);
        }
    }

    /// An origin of another version, or one whose composition is another by now, or one that says what nobody can read.
    #[test]
    fn an_answer_without_copies_or_with_some_that_are_not_for_what_runs_here_is_an_answer() {
        for came in [None, Some(json!({ "generation": 2, "entities": [copy_of(LOAN, "ada", Value::Null)] })), Some(json!("?")), Some(json!({ "generation": 1 }))] {
            let says = came.clone();
            let node = runs(&gives(move |_| says.clone()).0);
            let said = lends(&node, "POST");
            assert_eq!((said.text().as_str(), reader(&node, LOAN)), ("{\"lent\":\"\u{c9}mile\"}", Value::Null), "{came:?}");
            assert!(node.dirty.load(Ordering::SeqCst));
        }
    }

    /// The copy that came with a change and the one that was asked for in the background cross on the way.
    #[test]
    fn an_older_copy_takes_the_place_of_no_newer_one_whichever_comes_last() {
        let node = runs("http://127.0.0.1:9");
        let takes = |since: &Since, reader: &str, at: Value, all: bool| {
            let said = json!({ "generation": 1 });
            node.dirty.store(false, Ordering::SeqCst);
            node.takes(since, vec![copy_of(LOAN, reader, at)], Vec::new(), all.then_some((&said, &BTreeMap::new()))).unwrap();
            node.dirty.load(Ordering::SeqCst)
        };
        for (n, all) in [false, true].into_iter().enumerate() {
            let life = format!("life {n}");
            // Both were asked for at the same time, and the origin counted.
            let since = node.since();
            assert!(!takes(&since, "ada", json!([life, 5]), !all));
            assert!(takes(&since, "nobody", json!([life, 4]), all) && reader(&node, LOAN) == "ada", "the older one comes last, and it asks again");
            assert!(!takes(&since, "grace", json!([life, 6]), all) && reader(&node, LOAN) == "grace");
            // It did not, or began anew: which is the newer one is not known, and the one that is here stays until it was asked again.
            assert!(takes(&since, "nobody", Value::Null, all) && takes(&since, "nobody", json!(["another", 9]), all) && reader(&node, LOAN) == "grace");
            assert!(!takes(&node.since(), "jane", Value::Null, all) && reader(&node, LOAN) == "jane");
        }
        // Nor does it go because it was not there yet when somebody was asked.
        let since = node.since();
        takes(&since, "emma", json!(["b", 1]), false);
        node.takes(&since, Vec::new(), vec![json!(LOAN)], None).unwrap();
        assert_eq!(reader(&node, LOAN), "emma");
        node.takes(&node.since(), Vec::new(), vec![json!(LOAN)], None).unwrap();
        assert_eq!((reader(&node, LOAN), node.db.lock().holds(LOAN)), (Value::Null, None));
    }

    /// What is done to a record here and still waits is on top of it: a copy that does not have it comes with the next catching up, which does it
    /// again on that. And nothing is taken for somebody who has left, or from before the origin was told of what was done here.
    #[test]
    fn a_copy_that_comes_with_an_answer_undoes_nothing_of_what_waits_here() {
        let (other, copies) = ("app/main/loans/jane", || vec![copy_of(LOAN, "ada", Value::Null), copy_of("app/main/loans/jane", "ada", Value::Null)]);
        let node = runs("http://127.0.0.1:9");
        node.db.lock().take_copy(&[(LOAN.into(), Some(1), vec![("reader".into(), json!("before"))])], 1, Some(&Default::default()));
        done(&node, "lent", Some(LOAN));
        node.db.lock().state_put(LOAN, "reader", &json!("lent here")).unwrap();
        assert!(node.takes(&node.since(), copies(), vec![], None).unwrap());
        assert_eq!((reader(&node, LOAN), reader(&node, other)), (json!("lent here"), json!("ada")));
        for happens in [&(|node: &Node| node.leave()) as &dyn Fn(&Node), &|node| { node.sent.fetch_add(1, Ordering::SeqCst); }] {
            let node = runs("http://127.0.0.1:9");
            let since = node.since();
            happens(&node);
            assert!(!node.takes(&since, copies(), vec![], None).unwrap());
            assert_eq!((reader(&node, LOAN), node.dirty.load(Ordering::SeqCst)), (Value::Null, true));
        }
    }

    /// The origin went by one session. What is not for that one may be for somebody else who is signed in here, in another scope.
    #[test]
    fn what_the_origin_refuses_with_an_answer_goes_only_where_nobody_else_is_signed_in() {
        for (signed_in, stays) in [(None, false), (Some("shop"), true)] {
            let node = runs(&gives(|_| Some(json!({ "generation": 1, "entities": [], "refused": [LOAN] }))).0);
            {
                let db = node.db.lock();
                db.take_copy(&[(LOAN.into(), Some(1), vec![("reader".into(), json!("ada"))])], 1, Some(&Default::default()));
                signed_in.into_iter().for_each(|scope| db.note_session(scope, &json!({ "authorization": "Bearer grace" }), 1));
            }
            lends(&node, "POST");
            assert_eq!(node.db.lock().holds(LOAN).is_some(), stays, "{signed_in:?}");
        }
    }

    /// A scope was taken from this node, and somebody did something there before it heard of that. The origin says that none of its records are this node's
    /// to hold: each goes, but one that what is still to be sent was done to, until that was sent. And as long as one is left it asks about all of them again.
    #[test]
    fn a_record_of_a_scope_that_was_taken_from_a_node_stays_until_what_was_done_to_it_was_sent() {
        let (node, taken, said) = (runs_in("http://127.0.0.1:9", Some(vec!["main".into()])), ["app/annex/loans/emma", "app/annex/loans/ada"], json!({ "generation": 1 }));
        let has = |node: &Node| taken.map(|name| node.db.lock().holds(name).is_some());
        node.db.lock().take_copy(&taken.map(|name| (name.to_string(), Some(1), vec![("reader".to_string(), json!("grace"))])), 1, Some(&Default::default()));
        done(&node, "lent", Some(taken[0]));
        let refused = || node.takes(&node.since(), Vec::new(), taken.iter().map(|name| json!(name)).collect(), Some((&said, &BTreeMap::new()))).unwrap();
        for _ in 0..2 {
            assert!(refused());
            assert_eq!((has(&node), node.db.lock().meta("held_as")), ([true, false], None));
        }
        node.db.lock().settle("lent", "applied", 200, "{}", 3);
        assert!(refused());
        assert_eq!((has(&node), node.db.lock().meta("held_as").is_some()), ([false, false], true));
        // In a scope that it holds a record that is not its to hold goes at once, as ever: its team said so.
        node.db.lock().take_copy(&[(LOAN.into(), Some(1), vec![("reader".into(), json!("grace"))])], 1, Some(&Default::default()));
        done(&node, "returned", Some(LOAN));
        assert!(node.takes(&node.since(), Vec::new(), vec![json!(LOAN)], Some((&said, &BTreeMap::new()))).unwrap());
        assert!(node.db.lock().holds(LOAN).is_none());
    }

    /// Asked through another node, copies are for the one that asked, which signed that it wants them. The one in between keeps those that may be
    /// at it as well, by the origin's rule: if the way out is gone next, it is the one that is asked.
    #[test]
    fn what_comes_for_another_node_is_handed_to_it_as_it_came() {
        let card = "app/main/cards/ada";
        let (at, asked) = gives(move |_| Some(json!({ "generation": 1, "entities": [copy_of(LOAN, "ada", Value::Null), copy_of(card, "ada", Value::Null)], "refused": ["app/main/loans/jane"] })));
        let node = runs_in(&at, Some(vec!["main".into()]));
        let desk = json!({ "key": "main/desk#1", "entry": "main/desk", "scope": "main", "name": "desk", "family": "main/desk", "arm": "main/desk", "seq": 1, "state": "active",
            "artifact": { "name": "desk", "version": "1.0.0", "digest": "desk" }, "config": null, "view": {}, "provides": {}, "entities": { "loans": { "schema": 1, "reads": [1], "copy": true }, "cards": { "schema": 1, "reads": [1], "copy": { "when": ["at-home"] } } } });
        let snapshot = serde_json::from_value(json!({ "episodes": { "main/desk#1": desk }, "routes": {}, "tables": {}, "splits": {} })).unwrap();
        *node.exec.write().unwrap() = Some(Arc::new(Exec::new("app", Holder { scopes: node.config.scopes.clone(), ..Holder::default() }, &node.key.public(), 1, snapshot, node.db.clone(), None, false, Default::default()).unwrap()));
        node.db.lock().take_copy(&[("app/main/loans/jane".into(), Some(1), vec![("reader".into(), json!("grace"))])], 1, Some(&Default::default()));
        let on = Asker { node: Enrolled { name: "b".into(), key: "b".into(), scopes: vec!["main".into()], alone: None, asks: vec![], left: Default::default() }, grant: None, promised: None, via: Value::Null, followed: Vec::new() };
        let said = node.answer(&Incoming { method: "POST".into(), path: "/app/main/loans".into(), query: String::new(), headers: vec![("x-appd-copies".into(), "enrolled".into())], body: b"{}".to_vec() }, Some(&on));
        assert_eq!(asked.lock().unwrap()[0].1.as_deref(), Some("enrolled"));
        assert_eq!(said.headers.iter().find(|(name, _)| name == COPIES).map(|(_, long)| long.as_str()), Some("17"));
        assert!(said.text().contains("\"entities\"") && said.text().contains(card));
        // (And what is not for whoever asked may be for this one.)
        assert_eq!([LOAN, card, "app/main/loans/jane"].map(|name| reader(&node, name)), [json!("ada"), Value::Null, json!("grace")]);
    }

    /// A machine did a change that the origin was asked for and did not answer. Another node has the origin's copy, with that change in it, and
    /// hands it over: it is there once, and what the other did itself is taken. And the other, which has both, goes by the machine.
    #[test]
    fn what_the_origin_may_have_counted_as_well_is_there_once_whoever_brings_its_copy() {
        const BELL: &str = "app/main/bell/one";
        let rung = BTreeMap::from([("rung".to_string(), "counter".to_string())]);
        let counts = |by: &[(&str, u64)]| by.iter().fold((Doc::default(), 0), |(doc, all), (by, n)| (merge::absorb(&doc, &rung, &BTreeMap::from([("rung".to_string(), json!(all + n))]), by, 1), all + n)).0;
        let dir = std::env::temp_dir().join(format!("appd-once-{}", sign::uuid()));
        std::fs::create_dir_all(&dir).unwrap();
        let signs = sign::Key::from_seed([2; 32]);
        let is = |node: &Node| Enrolled { name: node.name.clone(), key: node.key.public(), scopes: vec!["main".into()], alone: None, asks: vec![], left: Default::default() };
        let open = |name: &str| {
            let config = Config { scopes: Some(vec!["main".into()]), ..node("http://127.0.0.1:9", None).config.clone() };
            let node = Node::open(name, config, dir.to_str()).unwrap();
            let bells = json!({ "key": "main/bells#1", "entry": "main/bells", "scope": "main", "name": "bells", "family": "main/bells", "arm": "main/bells", "seq": 1, "state": "active",
                "artifact": { "name": "bells", "version": "1.0.0", "digest": "bells" }, "config": null, "view": {}, "provides": {}, "entities": { "bell": { "schema": 1, "reads": [1], "copy": true, "begin": true, "merge": { "rung": "counter" } } } });
            let snapshot = serde_json::from_value(json!({ "episodes": { "main/bells#1": bells }, "routes": {}, "tables": {}, "splits": {} })).unwrap();
            *node.exec.write().unwrap() = Some(Arc::new(Exec::new("app", Holder { scopes: node.config.scopes.clone(), ..Holder::default() }, &node.key.public(), 1, snapshot, node.db.clone(), None, false, Default::default()).unwrap()));
            let word = appd_core::present::enrolment("app", &is(&node), now_ms(), 60_000);
            node.db.lock().set_meta("origin-key", &signs.public());
            node.db.lock().set_meta("enrolment", &json!({ "payload": word.payload, "key": signs.public(), "signature": signs.sign(&word.message) }).to_string());
            node
        };
        let reads = |node: &Node| node.db.lock().state_get(BELL, "rung").unwrap().unwrap_or(json!(0));
        let holds = |node: &Node, by: &[(&str, u64)]| {
            let (db, doc) = (node.db.lock(), counts(by));
            db.put_doc(BELL, Some(1), &doc);
            db.show(BELL, Some(1), &doc);
        };
        let (box_, b) = (open("box"), open("b"));
        let (at_box, at_b) = (box_.key.public(), b.key.public());
        // Of the origin's three one is the machine's, which nobody knows yet. The other rang once by itself.
        holds(&b, &[("origin", 3), (&at_b, 1)]);
        // The machine has not done it yet: it is still being asked for.
        let passes = box_.passes();
        assert_eq!(box_.take_docs(Some(&is(&b)), &b.docs_for(Some(&is(&box_)))).0, 1);
        assert_eq!(reads(&box_), json!(1));
        // It does it itself, and was told of two of the origin's before.
        holds(&box_, &[("origin", 2), (&at_box, 1), (&at_b, 1)]);
        done(&box_, "rings", None);
        box_.db.lock().write("UPDATE outbox SET mode = 'run', counted = ? WHERE id = 'rings'", rusqlite::params![json!({ BELL: { "rung": 1.0 } }).to_string()]).unwrap();
        box_.unsure.lock().unwrap().insert("rings".into());
        drop(passes);
        // And started again it still does not know.
        for box_ in [box_.clone(), open("box")] {
            assert_eq!(box_.take_docs(Some(&is(&b)), &b.docs_for(Some(&is(&box_)))).0, 1);
            assert_eq!(reads(&box_), json!(4));
        }
        b.take_docs(Some(&is(&box_)), &box_.docs_for(Some(&is(&b))));
        assert_eq!(reads(&b), json!(4));
        // Once it is known what became of it, the origin's copy is taken from whoever has it.
        box_.unsure.lock().unwrap().clear();
        holds(&b, &[("origin", 5), (&at_b, 1)]);
        box_.take_docs(Some(&is(&b)), &b.docs_for(Some(&is(&box_))));
        assert_eq!(reads(&box_), json!(7));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Two nodes did the same request. Who decides says whose count stands, and may say otherwise once
    /// the origin has been asked: whichever way it goes, it is counted once here or not at all.
    #[test]
    fn of_a_request_that_two_did_one_count_stands_and_it_may_turn_out_to_be_this_nodes() {
        let node = node("http://127.0.0.1:9", Some(vec!["main".into()]));
        let (me, bell, rung) = (node.key.public(), "app/main/bell/one", BTreeMap::from([("rung".to_string(), "counter".to_string())]));
        let rings = |n: u64| BTreeMap::from([("rung".to_string(), json!(n))]);
        let (request, reads) = {
            let db = node.db.lock();
            // Four were counted elsewhere; this node counted the fifth.
            let doc = merge::absorb(&merge::absorb(&Doc::default(), &rung, &rings(4), "box", 1), &rung, &rings(5), &me, 2);
            db.put_doc(bell, Some(1), &doc);
            db.show(bell, Some(1), &doc);
            let inputs = json!({ "merged": { (format!("{bell}#ring")): [{ "ok": 5 }] }, "counted": me }).to_string();
            db.enqueue(&Queued { seq: 0, id: "r".into(), key: None, made_at: 2, subject: None, scope: "main".into(), method: "POST".into(), path: "/turns".into(), headers: json!({}), body: "{}".into(), mode: "run".into(), state: String::new(), status: None, answer: None, attempts: 0, inputs, presented: String::new(), touched: None, via: None,
                counted: Counts::from([(bell.to_string(), BTreeMap::from([("rung".to_string(), 1.0)]))]) }).unwrap();
            (|| node.db.lock().outbox(None).remove(0), || node.db.lock().state_get(bell, "rung").unwrap().unwrap())
        };
        // Nobody said anything of it, or that it is this node's: nothing changes.
        node.stands(&request(), None);
        node.stands(&request(), Some(&me));
        assert_eq!(reads(), json!(5));
        // The other's stands, however often that is heard; and that is what is said of it from now on.
        node.stands(&request(), Some("box"));
        node.stands(&request(), Some("box"));
        assert_eq!((reads(), counted_by(&request()).as_deref()), (json!(4), Some("box")));
        // The origin had heard of it from this node first.
        node.stands(&request(), Some(&me));
        assert_eq!((reads(), counted_by(&request())), (json!(5), Some(me)));
    }
}
