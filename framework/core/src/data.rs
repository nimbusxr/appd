//! A business request, from where it enters a host to its answer.
//!
//! A host (the origin, a node) hears a request, asks here what to do with it, runs the
//! component it is told to run, and asks here how to say what came back. What is decided here
//! is the same wherever it is asked: which route serves the request, whether the person may
//! use it, which side of a split component they get, and what the answer looks like.
use crate::after;
use crate::carries::{CARRIES, CARRIES_SAID};
use crate::method::{content, means, Means};
use crate::circles::ROUND;
use crate::conditions::hold;
use crate::follows::{self, FOLLOWS};
use crate::present::Presenter;
use crate::refusals::{more, words};
use crate::sign;
use crate::counts::{self, Counted};
use crate::tools::strays;
use appd_engine::audience::{assign, Assignment};
use appd_engine::{ArtifactRef, EpisodeView, Json, Phase, RouteEntry, Snapshot, TableEntry, Wake};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use ts_rs::TS;

/// The composition as the data path sees it. Replaced whole, never edited: a request works
/// against one generation from start to finish.
#[derive(Clone, Debug, Default, Serialize, Deserialize, TS)]
pub struct Published {
    #[serde(flatten)]
    pub snapshot: Snapshot,
    pub generation: u64,
    /// Episodes that have left the composition but may still finish work already under way.
    pub grace: BTreeMap<String, Graced>,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
pub struct Graced {
    #[serde(flatten)]
    pub episode: EpisodeView,
    #[serde(rename = "expiresAt")]
    pub expires_at: u64,
    /// What it had registered with others, by the table it was in. Nobody finds it there any more;
    /// a request that had, before it left, can still call it.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub registered: BTreeMap<String, Vec<TableEntry>>,
}

impl Published {
    /// An episode that may still act: one in the composition, or one inside its grace period.
    pub fn episode(&self, key: &str, now: u64) -> Option<&EpisodeView> {
        self.snapshot.episodes.get(key).or_else(|| self.grace.get(key).filter(|g| g.expires_at > now).map(|g| &g.episode))
    }
    /// Everything registered in a table that may still be called, what is there now first.
    pub fn callable<'a>(&'a self, table: &'a str, now: u64) -> impl Iterator<Item = &'a TableEntry> {
        let left = self.grace.values().filter(move |g| g.expires_at > now).filter_map(move |g| g.registered.get(table));
        self.snapshot.tables.get(table).into_iter().chain(left).flatten()
    }
    pub fn live(&self, key: &str) -> bool {
        self.snapshot.episodes.contains_key(key)
    }
}

/// What a change goes by that began when `old` was published, now that another composition is (ADR 149): the old one, so that each
/// run of it does what the first did. None: a component was replaced by another version since. What is stored may be in that one's
/// form by now, so the change goes by what is published now. Whoever may use a component is today's to say: what it asks for now
/// (`when`) holds too.
pub fn still(old: &Published, now: &Published) -> Option<Published> {
    let mut there: BTreeMap<&str, &EpisodeView> = BTreeMap::new();
    for ep in now.snapshot.episodes.values() {
        there.entry(&ep.entry).and_modify(|had| if had.seq < ep.seq { *had = ep }).or_insert(ep);
    }
    let mut still = old.clone();
    for ep in still.snapshot.episodes.values_mut() {
        let Some(today) = there.get(ep.entry.as_str()) else { continue };
        if today.artifact.digest != ep.artifact.digest {
            return None;
        }
        // (What the one that is there now changed in a record is no reason to keep this one from it: they are the same code.)
        ep.seq = today.seq;
        let more: Vec<String> = today.when.iter().filter(|key| !ep.when.contains(key)).cloned().collect();
        ep.when.extend(more);
    }
    Some(still)
}

/// Who a request is for, and which arm of every split component it has been given. It is made
/// where the request enters and handed on with every call the request causes, so each
/// component along the way sees the same side. Components never see or touch it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
pub struct Who {
    /// The subject the request carries (an account, a session), or none.
    pub subject: Option<String>,
    /// family -> the arm this request gets, for the generation below.
    pub chosen: Assignment,
    /// The generation `chosen` was decided for; -1 for "not yet".
    pub generation: i64,
    /// The watch this request reads for, "<id>/<view>": every entity it reads is noted there.
    #[serde(default)]
    #[ts(optional)]
    pub watch: Option<String>,
    /// The request is one an enrolled node ran while cut off, run again at the origin: the id
    /// under which the origin holds what it was given there.
    #[serde(default)]
    #[ts(optional)]
    pub replay: Option<String>,
    /// The request only looks: its name in the process that runs it, where it is written down
    /// that something it asked for could not be reached.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub look: Option<String>,
    /// For a request an enrolled node ran (`replay`): the scopes that node was enrolled for.
    /// What the request did there to records settled by merge in those scopes is carried by the
    /// node's own copies of them, and is not done again here.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub carried: Vec<String>,
    /// For such a request: the records after whose change that node has made the run already, and
    /// brings it next (after.rs).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub followed: Vec<String>,
    /// This undoes what that request did: it is part of it, and no change of its own. A record
    /// settled by merge files it under that request; and where an enrolled node did the request,
    /// so that its copy carries it, there is nothing to undo here.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub undoes: Option<String>,
    /// The request is made for someone who is there and showed who they are: who, what they
    /// showed, and what for (framework/core/src/present.rs). Checked where the request entered.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub presented: Option<Presenter>,
    /// The entity whose operation this is asked within, if it is: an entity may be somewhere
    /// else than whoever runs the request, and what is handed out within it is counted apart.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub within: Option<String>,
    /// The entities it is in besides: `within` was asked from within the last of these, that one from within
    /// the one before. None of them can do anything else before this is answered (circles.rs).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub around: Vec<String>,
    /// The conditions that hold for this request, by key: asked where it entered, of the
    /// components that answer them (conditions.rs).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub holds: Vec<String>,
}

/// Who a request is from, and whether its scope is closed to people it does not know.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
pub struct Asking {
    pub subject: Option<String>,
    pub closed: bool,
    /// Why this request is believed of nobody, and answered so whatever route it is for: an
    /// assistant's token used where it is no good (ADR 61).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub refused: Option<String>,
    /// The component that says who people are failed when it was asked, so that it cannot be told right now. That is
    /// not nobody: they may well be signed in, and are neither told to sign in nor given what somebody new is.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(optional, as = "Option<bool>")]
    pub untold: bool,
    /// They carry a session at a node that is cut off, and nobody there can say whose it is, or sign them in: only the origin
    /// could. In a scope that is closed it cannot be told who they are then (`untold`). In one that is open to anybody they
    /// look around as nobody, but where a component wants somebody they are not told to sign in ([`unplaced`]).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(optional, as = "Option<bool>")]
    pub alone: bool,
    /// Set where it is an assistant that asks for them, or a tool of theirs that is used: the addresses
    /// of the tools it can be for. It is served what they lead to, and nothing else.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub tools: Option<Vec<String>>,
    /// See [`Who::holds`].
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub holds: Vec<String>,
}

/// A request as a host heard it.
#[derive(Clone, Debug, Default, Serialize, Deserialize, TS)]
pub struct Asked {
    pub method: String,
    pub scope: String,
    /// The path within the scope, without its query.
    pub path: String,
    /// The query as it was written, without "?".
    pub query: String,
    /// The body as text; it is JSON where it parses.
    pub body: String,
    /// The forms of answer the asker takes, as its `accept` header said. One address can then
    /// answer a browser with a page and a program with what the page is made of.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub accept: Option<String>,
    /// What the body is, as its `content-type` header said: two that read the same may mean something else, as the
    /// kinds of patch do.
    #[serde(default, rename = "contentType", skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub content_type: Option<String>,
    /// Whoever asks is still there, for an answer that goes on: up to where they were told, and by whom (follows.rs).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub follows: Option<String>,
}

/// An answer, ready to send.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct Answer {
    pub status: u16,
    #[serde(rename = "type")]
    pub content_type: String,
    pub body: String,
    pub headers: BTreeMap<String, String>,
}

impl Answer {
    pub fn json(status: u16, body: &Value) -> Answer {
        Answer { status, content_type: "application/json".into(), body: line(body), headers: BTreeMap::new() }
    }
    pub fn error(status: u16, code: &str, message: impl Into<String>) -> Answer {
        Answer::json(status, &json!({ "error": { "code": code, "message": message.into() } }))
    }
    pub fn with(mut self, name: &str, value: impl Into<String>) -> Answer {
        self.headers.insert(name.to_string(), value.into());
        self
    }
}

/// JSON as every host sends it: one line (ADR 133).
pub fn line(body: &Value) -> String {
    format!("{body}\n")
}

/// What to do with a request.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "do", rename_all = "camelCase")]
pub enum Routed {
    /// Run this entrypoint of this episode's component with these arguments, as `who`. Then
    /// say what came back with [`answer`] or [`refusal`], and `served`.
    Invoke {
        episode: String,
        entrypoint: String,
        args: Vec<Json>,
        who: Who,
        /// Headers that say what served the request.
        served: BTreeMap<String, String>,
        /// The component that serves it, and what this request was given of what is split.
        counted: Counted,
        /// The address it is served at, as its manifest writes it ("GET /notes/:id"): what an
        /// answer's time is kept by. None for what is run with nobody waiting.
        #[ts(optional)]
        address: Option<String>,
        /// What the route's component said about answering without the origin.
        #[ts(optional)]
        offline: Option<String>,
    },
    /// Nothing is run: this is the answer.
    Respond { answer: Answer },
    /// Nothing is run: a browser is given the page of these files (ADR 84), whoever asks. There is
    /// nothing in it about anybody: what it shows, it asks for itself.
    Page {
        web: ArtifactRef,
        /// Where its files are, from the address it was asked at.
        base: String,
        served: BTreeMap<String, String>,
    },
    /// One of the files that page asks for, by the digest of what it is part of: the ones a page
    /// was made with are there for it, whatever has been released since.
    File { digest: String, name: String },
}

/// Under which path of a scope the files of web apps are.
pub const WEB: &str = "/_web/";
/// Where the files of a page are, from the address it was asked at.
fn beside(path: &str, digest: &str) -> String {
    format!("{}{}{digest}/", "../".repeat(path.matches('/').count().saturating_sub(1)), &WEB[1..])
}

/// Did a browser ask, to show a person a page? Anything else says so of nothing but data.
fn wants_page(asked: &Asked) -> bool {
    !means(&asked.method).carries
        && asked.accept.as_deref().unwrap_or("").split(',').any(|form| form.split(';').next().is_some_and(|kind| kind.trim().eq_ignore_ascii_case("text/html")))
}

/// The request's assignment as of this composition. What the request was given earlier is
/// kept for as long as that arm is still there.
pub fn assigned(p: &Published, who: Option<&Who>) -> Who {
    if let Some(who) = who.filter(|w| w.generation == p.generation as i64) {
        return who.clone();
    }
    let subject = who.and_then(|w| w.subject.clone());
    let chosen = if p.snapshot.splits.is_empty() { Assignment::new() } else { assign(&p.snapshot.splits, subject.as_deref(), &who.map(|w| w.chosen.clone()).unwrap_or_default()) };
    Who { subject, chosen, generation: p.generation as i64, watch: who.and_then(|w| w.watch.clone()), replay: who.and_then(|w| w.replay.clone()), look: who.and_then(|w| w.look.clone()), carried: who.map(|w| w.carried.clone()).unwrap_or_default(), followed: who.map(|w| w.followed.clone()).unwrap_or_default(), presented: who.and_then(|w| w.presented.clone()), within: who.and_then(|w| w.within.clone()), around: who.map(|w| w.around.clone()).unwrap_or_default(), undoes: who.and_then(|w| w.undoes.clone()), holds: who.map(|w| w.holds.clone()).unwrap_or_default() }
}

/// Does this request reach something of this episode's? A component that is not split is
/// reached by everyone. Of one that is, a request reaches only its own arm: everything of it
/// when the request is in that arm's audience, and otherwise only what is there to finish work
/// already started (the service phase), not what offers something new.
pub fn reaches(who: &Who, ep: &EpisodeView, phase: Phase) -> bool {
    match who.chosen.get(&ep.family) {
        None => true,
        Some(mine) => mine.arm == ep.arm && (phase == Phase::Service || mine.offered),
    }
}

/// May this request use this component: do the conditions its team, or the composition, named
/// hold for it (`when`)? A component does not check that itself: it is not run otherwise.
pub fn allows(who: &Who, ep: &EpisodeView) -> bool {
    hold(&ep.when, &who.holds)
}

/// The component a scope's requests are identified by: the one that provides `identity` there,
/// or the one its components were given when they asked for it (an import).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct Identity {
    pub episode: String,
    pub entrypoint: String,
}

pub fn identity(p: &Published, scope: &str, now: u64) -> Option<Identity> {
    let here: Vec<&EpisodeView> = p.snapshot.episodes.values().filter(|ep| ep.scope == scope).collect();
    if let Some(own) = here.iter().find(|ep| ep.provides.contains_key("identity")) {
        return Some(Identity { episode: own.key.clone(), entrypoint: own.provides["identity"].entrypoint.clone() });
    }
    here.iter().find_map(|ep| {
        let target = ep.view.get("identity")?;
        p.episode(&target.episode, now).map(|provider| Identity { episode: provider.key.clone(), entrypoint: target.entrypoint.clone() })
    })
}

/// Are the people of `scope` people this component has to do with? Who someone is, is the word
/// of the identity component they signed in with, and an id means something only beside it:
/// another scope's accounts may hold the same id for someone else, or for anyone who asks. So a
/// component is shown the people of its own scope and of the scopes it was given something from
/// (what a branch does for people of the headquarters: the branch's own, and those), and nobody
/// else's.
pub fn knows(p: &Published, ep: &EpisodeView, scope: &str, now: u64) -> bool {
    let Some(theirs) = identity(p, scope, now) else { return false };
    let given = ep.view.values().filter_map(|target| p.episode(&target.episode, now)).map(|provider| provider.scope.as_str());
    given.chain([ep.scope.as_str()]).any(|scope| identity(p, scope, now).is_some_and(|here| here.episode == theirs.episode))
}

/// What an identity component said about a session, as the host believes it: a subject only
/// if it named one, closed only if it said so.
pub fn asking_of(said: &Value) -> Asking {
    Asking { subject: said["subject"].as_str().filter(|s| !s.is_empty()).map(str::to_string), closed: said["closed"] == json!(true), ..Asking::default() }
}

/// The same, where it came back with an error. If it refused whoever asks ("[404] ..."), it knows nobody by that
/// session. Any other says nothing of who that is: it failed.
pub fn asking_failed(error: &str) -> Asking {
    Asking { closed: true, untold: !status_of(error).is_some_and(|(status, _)| (400..500).contains(&status)), ..Asking::default() }
}

/// What somebody is told while who they are cannot be: nothing was done, and it is to be asked again. (That they
/// may, and that this is no answer to what they asked, is said in the headers: a host keeps none of it.)
pub fn ask_again() -> Answer {
    Answer::error(503, "ASK_AGAIN", "who is asking cannot be told right now: ask again in a moment").with("retry-after", "1").with(UNTOLD, "1")
}
pub const UNTOLD: &str = "x-appd-untold";

/// The same, wherever they ask: at a node that is cut off it takes a connection to tell, and nothing is said of signing in.
pub fn untold(asking: &Asking) -> Answer {
    if asking.alone { Answer::error(503, "OFFLINE", "this needs a connection: this device was not told yet who is signed in") } else { ask_again() }
}

/// What goes out in the place of what a component answered, where it refused somebody because it was handed nobody (401), and
/// nobody was all that this node could make of them. Nothing else that a component says is exchanged for anything.
pub fn unplaced(asking: &Asking, status: u16) -> Option<Answer> {
    (asking.alone && status == 401).then(|| untold(asking))
}

/// Who a request is from in a scope with no identity component: whoever it says, in
/// `x-subject`. That is for applications without a login, and for tests.
pub fn stated(subject: Option<&str>) -> Asking {
    Asking { subject: subject.filter(|s| !s.is_empty()).map(str::to_string), ..Asking::default() }
}

/// The session a request carries: a bearer token. A cookie is none: a browser sends that by itself, whichever
/// page made it ask, and this only the application's own page can have it say (ADR 94).
pub fn token_of(authorization: Option<&str>) -> String {
    let said = authorization.and_then(|a| a.split_once(char::is_whitespace)).filter(|(scheme, _)| scheme.eq_ignore_ascii_case("bearer")).map_or("", |(_, rest)| rest.trim_start());
    if said.contains(char::is_whitespace) { String::new() } else { said.to_string() }
}

/// One part of an address, read: what somebody wrote as "%20" is a space. None: it cannot be read.
pub fn part(text: &str) -> Option<String> {
    let (bytes, mut out, mut at) = (text.as_bytes(), Vec::with_capacity(text.len()), 0);
    while at < bytes.len() {
        if bytes[at] == b'%' {
            let digit = |at: usize| bytes.get(at).and_then(|b| (*b as char).to_digit(16));
            out.push((digit(at + 1)? * 16 + digit(at + 2)?) as u8);
            at += 3;
        } else {
            out.push(bytes[at]);
            at += 1;
        }
    }
    String::from_utf8(out).ok()
}

/// What an address within a scope says, part by part: taken apart first, and then read, once. A "/" that
/// was written as "%2F" is within a part. Every rule that goes by an address reads it here (which route
/// it is, whether an assistant may go there, whether a PIN is sent to it), so none of them takes for one
/// part what another takes for two. Hosts hand an address on as it was sent. None: it cannot be read.
pub fn parts(path: &str) -> Option<Vec<String>> {
    path.split('/').filter(|one| !one.is_empty()).map(part).collect()
}
/// The same in one piece, as a component is told it.
pub fn plain(path: &str) -> String {
    format!("/{}", parts(path).unwrap_or_default().join("/"))
}

/// Is this a host as a request may say it in `Host`: a name or an address, and at most a port (RFC 9112, section 3.2)? Wherever somebody
/// outside is let in this is asked before anything reads the address (`misdirected` in framework/host/src/answers.ts, and
/// framework/edge/src/listen.rs). Whoever adds a door asks it there too.
pub fn is_host(said: &str) -> bool {
    let (host, port) = match said.strip_prefix('[').map(|six| six.split_once(']')) {
        Some(Some((six, rest))) if six.parse::<std::net::Ipv6Addr>().is_ok() => ("", rest),
        Some(_) => return false,
        None => said.split_at(said.find(':').unwrap_or(said.len())),
    };
    let named = said.starts_with('[') || (!host.is_empty() && host.len() <= 253 && host.chars().all(|c| c.is_ascii_alphanumeric() || "-._".contains(c)));
    named && (port.is_empty() || port.strip_prefix(':').is_some_and(|port| port.bytes().all(|b| b.is_ascii_digit()) && port.parse::<u16>().is_ok()))
}

/// Undo percent-encoding, and `+` for a space, as in a query.
pub fn decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let hex = if bytes[i] == b'%' && i + 3 <= bytes.len() { std::str::from_utf8(&bytes[i + 1..i + 3]).ok().and_then(|h| u8::from_str_radix(h, 16).ok()) } else { None };
        match (bytes[i], hex) {
            (_, Some(byte)) => {
                out.push(byte);
                i += 2;
            }
            (b'+', _) => out.push(b' '),
            (other, _) => out.push(other),
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

pub fn query_of(raw: &str) -> BTreeMap<String, String> {
    raw.split('&').filter(|pair| !pair.is_empty()).map(|pair| pair.split_once('=').unwrap_or((pair, ""))).map(|(k, v)| (decode(k), decode(v))).collect()
}

/// The values a route's path gives its parameters, if the route is for this method and address (`parts`).
pub fn params(route: &RouteEntry, method: &str, have: &[String]) -> Option<BTreeMap<String, String>> {
    if route.method != method {
        return None;
    }
    let mut want: Vec<&str> = route.path.split('/').filter(|s| !s.is_empty()).collect();
    let mut out = BTreeMap::new();
    // A path that ends in "*" is that address and everything under it: what is under it is
    // the parameter "*", with nothing in it for the address itself.
    if want.last() == Some(&"*") {
        want.pop();
        if have.len() < want.len() {
            return None;
        }
        out.insert("*".to_string(), have[want.len()..].join("/"));
    } else if want.len() != have.len() {
        return None;
    }
    for (w, h) in want.iter().zip(have) {
        if let Some(name) = w.strip_prefix(':') {
            out.insert(name.to_string(), h.to_string());
        } else if w != h {
            return None;
        }
    }
    Some(out)
}

/// What a component is told of a request to one of its routes. Of one that ends in "*" it is told what is under it
/// part by part (`under`) too: in one piece, a "/" within a name looks like one between two.
pub fn told(route: &RouteEntry, found: &BTreeMap<String, String>, method: &str, path: &str, query: &str, body: Value, accept: Option<&str>) -> Value {
    let mut all = json!({ "method": method, "path": plain(path), "params": found, "query": query_of(query), "body": body, "accept": accept });
    if let Some(before) = route.path.strip_suffix('*') {
        all["under"] = json!(parts(path).unwrap_or_default().split_off(before.split('/').filter(|part| !part.is_empty()).count()));
    }
    all
}

/// The route that serves a request for this person, with its episode and parameters.
pub fn find<'a>(p: &'a Published, who: &Who, method: &str, scope: &str, path: &str, now: u64) -> Option<(&'a RouteEntry, &'a EpisodeView, BTreeMap<String, String>)> {
    let said = parts(path)?;
    p.snapshot.routes.get(scope).map(Vec::as_slice).unwrap_or_default().iter().find_map(|route| {
        let found = params(route, method, &said)?;
        let ep = p.episode(&route.episode, now)?;
        reaches(who, ep, route.phase).then_some((route, ep, found))
    })
}

pub fn sign_in(generation: u64) -> Answer {
    Answer::error(401, "SIGN_IN", "sign in first").with("x-generation", generation.to_string())
}

/// What someone is told who may not use what they asked for. It names neither the component
/// nor the condition: those are nobody's business who may not use it.
pub fn not_allowed(generation: u64) -> Answer {
    Answer::error(403, "NOT_ALLOWED", NOT_ALLOWED).with("x-generation", generation.to_string())
}
pub const NOT_ALLOWED: &str = "this is not for whoever is asking, as things are";

pub fn no_route(p: &Published, app: &str, asked: &Asked) -> Answer {
    Answer::error(404, "NO_ROUTE", format!("nothing in scope \"{}\" of \"{app}\" serves {} {}", asked.scope, asked.method, asked.path)).with("x-generation", p.generation.to_string())
}

/// Decide what serves a request. The request is assigned its side of every split component
/// here, once, and keeps it.
pub fn route(p: &Published, app: &str, asked: &Asked, asking: &Asking, from: Entered, now: u64) -> Routed {
    // (A node gives neither a name: that a request only looks is said here, for both hosts.)
    let Means { looks: looking, carries } = means(&asked.method);
    if parts(&asked.path).is_none() {
        return Routed::Respond { answer: Answer::error(400, "BAD_REQUEST", "this address cannot be read") };
    }
    if let Some((digest, name)) = asked.path.strip_prefix(WEB).filter(|_| !carries).and_then(|rest| rest.split_once('/')) {
        return Routed::File { digest: digest.to_string(), name: plain(name)[1..].to_string() };
    }
    let look = from.look.or_else(|| looking.then(String::new));
    // Whoever only looks wakes nothing, however they came to look (to read something after a change, say).
    let woken = woken(&asked.path).filter(|_| !looking);
    let who = assigned(p, Some(&Who { subject: asking.subject.clone(), chosen: Assignment::new(), generation: -1, watch: from.watch, replay: from.replay, look, carried: from.carried, followed: from.followed, presented: from.presented, within: None, around: Vec::new(), undoes: None, holds: asking.holds.clone() }));
    if let Some((component, entrypoint)) = woken {
        return wake(p, app, asked, who, &component, &entrypoint);
    }
    if let Some((kind, id)) = after::asked(&asked.path).filter(|_| !looking) {
        return after::route(p, app, asked, who, &kind, &id);
    }
    let found = find(p, &who, &asked.method, &asked.scope, &asked.path, now);
    // A web app's page is the same for everybody. Nothing else is: which component serves an address, and what even
    // an open route says, may be for whoever is asking.
    if let Some(web) = found.as_ref().and_then(|(_, ep, _)| ep.web.as_ref()).filter(|_| wants_page(asked)) {
        return Routed::Page { web: web.clone(), base: beside(&asked.path, &web.digest), served: BTreeMap::from([("x-served-by".to_string(), format!("{}@{}", web.name, web.version)), ("x-generation".to_string(), p.generation.to_string())]) };
    }
    if asking.untold {
        return Routed::Respond { answer: untold(asking).with("x-generation", p.generation.to_string()) };
    }
    let Some((route, ep, found)) = found else {
        return Routed::Respond { answer: no_route(p, app, asked) };
    };
    // What someone's device agreed to is one request, to the letter, and is no use for another
    // (looking at what was agreed to is not doing it). And a route
    // its team says is done only for someone who is there is not run without the origin
    // unless that someone showed who they are and agreed to it.
    let payload = match content(&asked.method, asked.content_type.as_deref(), &asked.body) {
        Ok(payload) => payload,
        Err(why) => return Routed::Respond { answer: Answer::error(400, "BAD_REQUEST", why).with("x-generation", p.generation.to_string()) },
    };
    let unshown = |message: &str| Routed::Respond { answer: Answer::error(403, "NOT_PRESENTED", message).with("x-generation", p.generation.to_string()) };
    match &who.presented {
        Some(shown) if !looking && !knows(p, ep, &shown.scope, now) => return unshown(&format!("the account that was shown is one of \"{}\", and those mean nothing here", shown.scope)),
        Some(shown) if !looking && !shown.purpose.covers(&asked.scope, &asked.method, &asked.path, &payload) => return unshown("this is not what was agreed to when it was shown"),
        None if from.away && route.presented.as_deref() == Some("offline") => return unshown("while this device is offline, this is done only for someone who is there, whose own device shows who they are and that they agree to it"),
        _ => {}
    }
    // Where the scope's identity component lets only people it knows in, a request from
    // anyone else reaches only the routes their components marked open: signing in.
    if let Some(why) = &asking.refused {
        return Routed::Respond { answer: Answer::error(401, "NOT_FOR_ASSISTANTS", why.clone()).with("x-generation", p.generation.to_string()) };
    }
    if asking.tools.as_ref().is_some_and(|ways| strays(ways, &route.path, &asked.path)) {
        return Routed::Respond { answer: Answer::error(403, "NOT_FOR_ASSISTANTS", "no tool leads to this").with("x-generation", p.generation.to_string()) };
    }
    if asking.closed && asking.subject.is_none() && !route.open {
        return Routed::Respond { answer: sign_in(p.generation) };
    }
    if !allows(&who, ep) {
        return Routed::Respond { answer: not_allowed(p.generation) };
    }
    let so_far = asked.follows.as_deref().map(|told| follows::here(&from.at, told));
    if so_far == Some(None) {
        return Routed::Respond { answer: Answer::error(410, "ELSEWHERE", "somebody else said up to where this was told: ask again without that").with("x-generation", p.generation.to_string()) };
    }
    let mut served = BTreeMap::from([("x-served-by".to_string(), format!("{}@{}", ep.artifact.name, ep.artifact.version)), ("x-generation".to_string(), p.generation.to_string())]);
    if ep.arm != ep.family {
        served.insert("x-variant".into(), ep.arm[ep.family.len() + 1..].to_string());
    }
    let mut args = told(route, &found, &asked.method, &asked.path, &asked.query, payload, asked.accept.as_deref());
    (args["type"], args["follows"]) = (json!(asked.content_type), json!(so_far));
    let args = vec![args];
    let counted = Counted { by: ep.entry.clone(), version: ep.artifact.version.clone(), arms: counts::arms(p, &who) };
    Routed::Invoke { episode: ep.key.clone(), entrypoint: route.entrypoint.clone(), args, who, served, counted, address: Some(format!("{} {}", route.method, route.path)), offline: route.offline.clone() }
}

/// Where a host asks for what a component says is to be run every so often (`every` in its
/// manifest). Nobody else may: a host answers it to nobody from outside.
pub const EVERY: &str = "/_every/";

/// The address of one such run within its scope: "/_every/<component>/<entrypoint>".
pub fn every(ep: &EpisodeView, entrypoint: &str) -> String {
    let component = ep.family.split_once('/').map_or(ep.family.as_str(), |(_, name)| name);
    format!("{EVERY}{}/{}", component.replace('%', "%25").replace('/', "%2F"), entrypoint)
}

fn woken(path: &str) -> Option<(String, String)> {
    let (component, entrypoint) = path.strip_prefix(EVERY)?.split_once('/')?;
    Some((part(component)?, part(entrypoint)?))
}

/// What is to be run in every scope with nobody asking: where, and how often. A component that
/// is split is run once, as itself: nobody asks, so there is nobody to be on either side.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct Due {
    pub scope: String,
    pub path: String,
    pub seconds: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub offline: Option<String>,
}

pub fn due(p: &Published) -> Vec<Due> {
    let installed = p.snapshot.episodes.values().filter(|ep| ep.state == appd_engine::Lifecycle::Active && ep.arm == ep.family);
    installed.flat_map(|ep| ep.every.iter().map(|(run, wake)| Due { scope: ep.scope.clone(), path: every(ep, run), seconds: wake.seconds, offline: wake.offline.clone() })).collect()
}

/// Which time it is of something that is run every so often.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct Turn {
    /// Counted from 1970. It is part of the name that this time is run by.
    pub n: u64,
    /// When the next one begins, in milliseconds.
    pub next: u64,
}

/// Every process, both regions and every node say the same, for it follows from the application's name and the time alone. A turn begins as
/// long before the full interval as the name says, and not with it: what all applications have run every minute would otherwise begin in
/// one and the same second. What one application has run begins together, and with one alarm: what is due every hour begins with one of the
/// minutes. (Before, and not after: that is how a turn follows on one that began with the full interval, which is what they all did once.
/// So none is left out where such a version is replaced, none is run twice, and none comes later than an interval after the last.)
pub fn turn(app: &str, due: &Due, now: u64) -> Turn {
    let every = u64::from(due.seconds) * 1000;
    let [a, b, c, d, e, f, g, h, ..] = sign::sha256(app.as_bytes());
    let ahead = u64::from_be_bytes([a, b, c, d, e, f, g, h]) % every;
    let n = (now + ahead) / every;
    Turn { n, next: (n + 1) * every - ahead }
}

fn wakes<'a>(p: &'a Published, scope: &str, component: &str, entrypoint: &str) -> Option<(&'a EpisodeView, &'a Wake)> {
    let family = format!("{scope}/{component}");
    p.snapshot.episodes.values().find(|ep| ep.family == family && ep.arm == ep.family && ep.state == appd_engine::Lifecycle::Active).and_then(|ep| ep.every.get(entrypoint).map(|wake| (ep, wake)))
}

/// What was asked, where nothing but which component serves it is to be known.
#[derive(Clone, Debug, Deserialize, TS)]
pub struct Addressed {
    pub subject: Option<String>,
    pub scope: String,
    pub method: String,
    /// Within its scope, with its query.
    pub path: String,
}

/// The component that serves something now.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct Serving {
    /// Its place in the composition: "<scope>/<name>".
    pub component: String,
    /// Of what runs there for whoever asked.
    pub digest: String,
}

/// Which component serves that now, if one does.
pub fn serving(p: &Published, asked: &Addressed, now: u64) -> Option<Serving> {
    let path = asked.path.split('?').next().unwrap_or("");
    let ep = match woken(path) {
        Some((component, entrypoint)) => wakes(p, &asked.scope, &component, &entrypoint)?.0,
        None => find(p, &assigned(p, Some(&Who { subject: asked.subject.clone(), generation: -1, ..Who::default() })), &asked.method, &asked.scope, path, now)?.1,
    };
    Some(Serving { component: ep.family.clone(), digest: ep.artifact.digest.clone() })
}

fn wake(p: &Published, app: &str, asked: &Asked, who: Who, component: &str, entrypoint: &str) -> Routed {
    let Some((ep, wake)) = wakes(p, &asked.scope, component, entrypoint) else { return Routed::Respond { answer: no_route(p, app, asked) } };
    // Asked as nobody: one that is only there for somebody is not there.
    if !allows(&who, ep) {
        return Routed::Respond { answer: not_allowed(p.generation) };
    }
    let served = BTreeMap::from([("x-served-by".to_string(), format!("{}@{}", ep.artifact.name, ep.artifact.version)), ("x-generation".to_string(), p.generation.to_string())]);
    let counted = Counted { by: ep.entry.clone(), version: ep.artifact.version.clone(), arms: counts::arms(p, &who) };
    Routed::Invoke { episode: ep.key.clone(), entrypoint: entrypoint.to_string(), args: vec![json!({ "every": wake.seconds })], who, served, counted, address: None, offline: wake.offline.clone() }
}

/// How a request entered, beside who made it.
#[derive(Clone, Debug, Default, Serialize, Deserialize, TS)]
pub struct Entered {
    /// See [`Who::watch`].
    pub watch: Option<String>,
    /// See [`Who::replay`].
    pub replay: Option<String>,
    /// See [`Who::look`].
    #[serde(default)]
    #[ts(optional)]
    pub look: Option<String>,
    /// See [`Who::carried`].
    pub carried: Vec<String>,
    /// See [`Who::followed`].
    pub followed: Vec<String>,
    /// See [`Who::presented`].
    #[serde(default)]
    #[ts(optional)]
    pub presented: Option<Presenter>,
    /// The request is run, or was first run, at a node that could not reach the origin.
    pub away: bool,
    /// The key of that node, if it is run there. (A node says so itself: the origin is given no such thing.)
    #[serde(skip)]
    pub at: String,
}

/// "[409] out of stock" -> (409, "out of stock").
pub fn status_of(message: &str) -> Option<(u16, &str)> {
    let b = message.as_bytes();
    if b.len() >= 6 && b[0] == b'[' && b[4] == b']' && b[5] == b' ' && message.is_char_boundary(6) {
        return message[1..4].parse().ok().map(|status| (status, &message[6..]));
    }
    None
}

/// What a component's route handler returned, as an answer. A component may say how long its
/// answer may be kept (`cache`), and nothing else about headers. What it answers to a change is kept
/// too, for whoever sends it again: one that is more than that has failed, like any that does. `at`: the key
/// of the node this is, nothing at the origin.
pub fn answer(out: &Value, served: &BTreeMap<String, String>, changes: bool, at: &str) -> Answer {
    if out["follows"].as_str().is_some_and(|up_to| up_to.len() > follows::LONGEST) {
        return refusal(&format!("`follows` has {} KB at most: it says up to where somebody was told, and not what", follows::LONGEST >> 10), served);
    }
    let said = said(out, served, at);
    if changes && said.body.len() > CARRIES {
        return refusal(&format!("it answered a change with more than {CARRIES_SAID}"), served);
    }
    said
}
fn said(out: &Value, served: &BTreeMap<String, String>, at: &str) -> Answer {
    let status = out["status"].as_u64().unwrap_or(200) as u16;
    let mut headers = served.clone();
    if let Some(keep) = out["cache"].as_str() {
        headers.insert("cache-control".into(), keep.into());
    }
    if let Some(up_to) = out["follows"].as_str() {
        headers.insert(FOLLOWS.into(), follows::told(at, up_to));
    }
    if let Some(html) = out["html"].as_str() {
        return Answer { status, content_type: "text/html; charset=utf-8".into(), body: html.into(), headers };
    }
    if let Some(text) = out["text"].as_str() {
        return Answer { status, content_type: out["type"].as_str().unwrap_or("text/plain; charset=utf-8").into(), body: text.into(), headers };
    }
    Answer { status, content_type: "application/json".into(), body: line(&out["body"]), headers }
}

/// A component that raised, as an answer: its refusal with the status it named, and with what more it says
/// (refusals.rs); something a node does not hold; a request that came back to a record it is in; or its failure.
pub fn refusal(message: &str, served: &BTreeMap<String, String>) -> Answer {
    let said = words(message);
    let mut answer = match status_of(said) {
        Some((503, rest)) if rest.starts_with("offline: ") => Answer::error(503, "OFFLINE", rest.trim_start_matches("offline: ")),
        Some(_) if said.starts_with(ROUND) => Answer::error(508, "CIRCLE", said.trim_start_matches(ROUND)),
        Some((status, rest)) => {
            let mut error = more(message);
            error.insert("code".into(), "REFUSED".into());
            error.insert("message".into(), rest.into());
            Answer::json(status, &json!({ "error": error }))
        }
        None => Answer::error(502, "COMPONENT_ERROR", said),
    };
    answer.headers = served.clone();
    answer
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_host_is_a_name_or_an_address_with_at_most_a_port() {
        for said in ["library.example", "LIBRARY.example:443", "localhost:8787", "10.0.0.7", "127.0.0.1:0", "[::1]", "[2001:db8::1]:65535", "appd-east_a:8787", "a", "a.example."] {
            assert!(is_host(said), "{said}");
        }
        for said in ["", " ", ":80", "a:", "a:80a", "a:+80", "a:65536", "a:1:2", "::1", "[::1", "[::1]x", "[::1]:", "[a]", "[]", "a/", "a\\b", "a?", "a#", "x@a", "a b", "a\tb", "a, a", "a,b", "a%2F", "é.example", &"a".repeat(254)] {
            assert!(!is_host(said), "{said}");
        }
    }

    #[test]
    fn a_change_is_answered_with_no_more_than_is_kept_of_it() {
        let (by, mut out) = (BTreeMap::from([("x-served-by".to_string(), "greedy@1.0.0".to_string())]), json!({ "status": 201, "text": "x".repeat(CARRIES) }));
        assert_eq!(answer(&out, &by, true, "").status, 201);
        out["text"] = json!("x".repeat(CARRIES + 1));
        // What only looks is not kept, and may be as large as it is.
        assert_eq!(answer(&out, &by, false, "").status, 201);
        let failed = answer(&out, &by, true, "");
        assert_eq!((failed.status, failed.headers["x-served-by"].as_str()), (502, "greedy@1.0.0"));
        assert!(failed.body.contains("it answered a change with more than 4 MB"), "{}", failed.body);
        // It is what is sent that counts: two bytes for such a letter.
        assert_eq!(answer(&json!({ "text": "é".repeat(CARRIES / 2 + 1) }), &by, true, "").status, 502);
    }

    #[test]
    fn a_request_that_went_round_is_told_so_and_nothing_else_is_taken_for_that() {
        let by = BTreeMap::from([("x-served-by".to_string(), "loans@1.0.0".to_string())]);
        let said = |message: &str| { let it = refusal(message, &by); (it.status, serde_json::from_str::<Value>(&it.body).unwrap()["error"].clone(), it.headers["x-served-by"].clone()) };
        assert_eq!(said("[508] round: loan/emma asks reader/ada, which asks loan/emma"), (508, json!({ "code": "CIRCLE", "message": "loan/emma asks reader/ada, which asks loan/emma" }), "loans@1.0.0".into()));
        assert_eq!(said("[508] the shelves are full").1["code"], "REFUSED");
        assert_eq!(said("Loans: round: it").1["code"], "COMPONENT_ERROR");
    }

    #[test]
    fn a_component_is_told_what_it_was_sent_and_up_to_where_it_told_and_says_that_its_answer_goes_on() {
        let p = realms();
        let routed = |method: &str, content_type: Option<&str>, follows: Option<&str>, at: &str| {
            let asked = Asked { method: method.into(), scope: "store".into(), path: "/returns".into(), content_type: content_type.map(str::to_string), follows: follows.map(str::to_string), ..Asked::default() };
            match route(&p, "app", &asked, &Asking { subject: Some("staff_1".into()), ..Asking::default() }, Entered { at: at.into(), ..Entered::default() }, 0) {
                Routed::Invoke { args, .. } => Ok((args[0]["type"].clone(), args[0]["follows"].clone())),
                Routed::Respond { answer } => Err(answer.status),
                _ => panic!("it was not run"),
            }
        };
        assert_eq!(routed("POST", Some("application/merge-patch+json"), None, ""), Ok((json!("application/merge-patch+json"), Value::Null)));
        for at in ["", "a-node"] {
            // (Nothing new is an answer too.)
            let more = answer(&json!({ "text": "", "type": "application/json", "follows": "8" }), &BTreeMap::new(), false, at);
            assert_eq!((more.status, more.body.as_str()), (200, ""));
            assert_eq!(routed("GET", None, Some(&more.headers[FOLLOWS]), at), Ok((Value::Null, json!("8"))));
            // Whoever else is asked for the rest does not run it.
            assert_eq!(routed("GET", None, Some(&more.headers[FOLLOWS]), "another"), Err(410));
        }
        assert!(!answer(&json!({ "body": [] }), &BTreeMap::new(), false, "").headers.contains_key(FOLLOWS));
        assert_eq!(answer(&json!({ "text": "", "follows": "x".repeat(4097) }), &BTreeMap::new(), false, "").status, 502);
    }

    /// What a change goes by that began before a release (ADR 149).
    #[test]
    fn a_change_goes_by_what_it_began_in_unless_a_version_was_replaced() {
        let ep = |entry: &str, seq: u64, digest: &str, config: Value, when: Value| {
            let (scope, name) = entry.split_once('/').unwrap();
            json!({ "key": format!("{entry}#{seq}"), "entry": entry, "scope": scope, "name": name, "family": entry, "arm": entry, "seq": seq, "state": "active",
                "artifact": { "name": name, "version": "1.0.0", "digest": digest }, "config": config, "view": {}, "provides": {}, "entities": {}, "when": when })
        };
        let published = |generation: u64, all: &[Value]| -> Published {
            let episodes: serde_json::Map<String, Value> = all.iter().map(|ep| (ep["key"].as_str().unwrap().to_string(), ep.clone())).collect();
            serde_json::from_value(json!({ "episodes": episodes, "routes": {}, "tables": {}, "splits": {}, "generation": generation, "grace": {} })).unwrap()
        };
        let old = published(4, &[ep("main/loans", 1, "a", json!({ "days": 14 }), json!(["main/cap:member"])), ep("main/fines", 2, "b", json!(null), json!([]))]);

        // Another configuration and another condition, one component gone, and one more.
        let now = published(5, &[ep("main/loans", 3, "a", json!({ "days": 7 }), json!(["main/cap:member", "main/cap:open"])), ep("main/holds", 4, "c", json!(null), json!([]))]);
        let still = still(&old, &now).unwrap();
        assert_eq!((still.generation, still.snapshot.episodes.keys().map(String::as_str).collect::<Vec<_>>()), (4, vec!["main/fines#2", "main/loans#1"]));
        let loans = &still.snapshot.episodes["main/loans#1"];
        assert_eq!(serde_json::to_value(&loans.config).unwrap(), json!({ "days": 14 }));
        // Who may use it is said now, and what the one of now stored is no reason to keep this one out.
        assert_eq!((loans.when.clone(), loans.seq), (vec!["main/cap:member".to_string(), "main/cap:open".to_string()], 3));

        // Another version of a component, whatever else is as it was.
        let replaced = published(5, &[ep("main/loans", 3, "a2", json!({ "days": 14 }), json!([])), ep("main/fines", 2, "b", json!(null), json!([]))]);
        assert!(super::still(&old, &replaced).is_none());
    }

    #[test]
    fn a_session_is_a_bearer_token() {
        for (said, is) in [("Bearer abc", "abc"), ("bearer   abc", "abc"), ("Basic abc", ""), ("Bearer a b", ""), ("Bearer abc ", ""), ("Bearer ", ""), ("Bearer", ""), ("abc", "")] {
            assert_eq!(token_of(Some(said)), is, "{said:?}");
        }
        assert_eq!(token_of(None), "");
    }

    /// A shop, a store that is given the shop's orders, and a promotion that has nothing to do
    /// with either; each with its own accounts.
    fn realms() -> Published {
        let ep = |scope: &str, name: &str, view: Value, provides: Value| json!({
            "key": format!("{scope}/{name}#1"), "entry": format!("{scope}/{name}"), "scope": scope, "name": name, "family": format!("{scope}/{name}"), "arm": format!("{scope}/{name}"),
            "seq": 1, "state": "active", "artifact": { "name": name, "version": "1.0.0", "digest": "d" }, "config": null, "view": view, "provides": provides, "entities": {},
        });
        let people = json!({ "identity": { "entrypoint": "Identity" } });
        let all = [
            ep("shop", "accounts", json!({}), people.clone()), ep("shop", "orders", json!({}), json!({})), ep("store", "accounts", json!({}), people.clone()), ep("promo", "accounts", json!({}), people),
            ep("store", "returns", json!({ "orders": { "episode": "shop/orders#1", "entrypoint": "Orders" } }), json!({})), ep("kiosk", "lobby", json!({ "identity": { "episode": "shop/accounts#1", "entrypoint": "Identity" } }), json!({})),
        ];
        let episodes: serde_json::Map<String, Value> = all.into_iter().map(|ep| (ep["key"].as_str().unwrap().to_string(), ep)).collect();
        let route = json!({ "method": "POST", "path": "/returns", "episode": "store/returns#1", "entrypoint": "Return", "phase": "service", "open": false, "presented": "offline" });
        let quote = json!({ "method": "GET", "path": "/returns", "episode": "store/returns#1", "entrypoint": "Quote", "phase": "service", "open": false });
        serde_json::from_value(json!({ "episodes": episodes, "routes": { "store": [route, quote] }, "tables": {}, "splits": {}, "generation": 1, "grace": {} })).unwrap()
    }

    #[test]
    fn a_component_knows_the_people_of_its_scope_and_of_those_it_is_given_things_from() {
        let p = realms();
        let returns = p.episode("store/returns#1", 0).unwrap();
        assert!(knows(&p, returns, "store", 0));
        assert!(knows(&p, returns, "shop", 0));
        // A scope that takes its people from the shop has the shop's people.
        assert!(knows(&p, returns, "kiosk", 0));
        assert!(!knows(&p, returns, "promo", 0));
        assert!(!knows(&p, returns, "nowhere", 0));
    }

    #[test]
    fn it_is_known_which_component_serves_something_whoever_may_ask_for_it() {
        let mut p = realms();
        let returns = p.snapshot.episodes.get_mut("store/returns#1").unwrap();
        (returns.when, returns.every) = (vec!["store/cap:on-shift".into()], BTreeMap::from([("Audit".into(), Wake { seconds: 60, offline: None })]));
        let by = |scope: &str, method: &str, path: &str| serving(&p, &Addressed { subject: None, scope: scope.into(), method: method.into(), path: path.into() }, 0).map(|it| it.component);
        for (method, path) in [("POST", "/returns"), ("GET", "/returns?of=1"), ("POST", "/_every/returns/Audit")] {
            assert_eq!(by("store", method, path).as_deref(), Some("store/returns"), "{method} {path}");
        }
        for (scope, method, path) in [("store", "PUT", "/returns"), ("shop", "POST", "/returns"), ("store", "POST", "/_every/returns/Count"), ("store", "POST", "/%zz"), ("store", "UNDO", "store/returns Return.undo")] {
            assert_eq!(by(scope, method, path), None, "{scope} {method} {path}");
        }
    }

    #[test]
    fn the_same_id_from_a_scope_that_has_nothing_to_do_with_it_is_nobody() {
        let p = realms();
        let body = json!({ "orderId": "HW-1" });
        let routed = |scope: &str, method: &str| {
            let purpose = crate::present::Purpose { scope: "store".into(), method: "POST".into(), path: "/returns".into(), body: body.clone() };
            let shown = Presenter { id: "c1".into(), subject: "acct_1".into(), scope: scope.into(), records: vec![], purpose };
            let asked = Asked { method: method.into(), scope: "store".into(), path: "/returns".into(), query: String::new(), body: body.to_string(), ..Asked::default() };
            route(&p, "app", &asked, &Asking { subject: Some("staff_1".into()), closed: true, ..Asking::default() }, Entered { presented: Some(shown), away: true, ..Entered::default() }, 0)
        };
        assert!(matches!(routed("shop", "POST"), Routed::Invoke { who, .. } if who.presented.as_ref().is_some_and(|shown| shown.subject == "acct_1")));
        assert!(matches!(routed("promo", "POST"), Routed::Respond { answer } if answer.status == 403 && answer.body.contains("NOT_PRESENTED")));
        // Looking is not refused, but a component that asks who is there is told: nobody. The
        // one whose business it is, is told; the rest of the page is not.
        for (scope, component, told) in [("shop", "store/returns#1", true), ("promo", "store/returns#1", false), ("shop", "store/accounts#1", false)] {
            let Routed::Invoke { who, .. } = routed(scope, "GET") else { panic!("looking was refused") };
            let step = crate::context::step(&p, "app", component, Some(&who), &json!({ "op": "presented" }), 0).unwrap();
            assert!(matches!(step, crate::context::Step::Value { value } if value.is_null() != told), "{scope} to {component}");
        }
    }

    #[test]
    fn a_component_is_used_only_where_its_conditions_hold() {
        let mut p = realms();
        p.snapshot.episodes.get_mut("store/returns#1").unwrap().when = vec!["store/cap:on-shift".into(), "store/cap:daytime".into()];
        let asked = Asked { method: "GET".into(), scope: "store".into(), path: "/returns".into(), ..Asked::default() };
        let routed = |holds: &[&str]| route(&p, "app", &asked, &Asking { subject: Some("staff_1".into()), closed: true, holds: holds.iter().map(|h| h.to_string()).collect(), ..Asking::default() }, Entered::default(), 0);
        // Every one of them, and what is said to whoever it is not for names neither.
        for holds in [&[][..], &["store/cap:on-shift"], &["shop/cap:on-shift", "store/cap:daytime"]] {
            let Routed::Respond { answer } = routed(holds) else { panic!("it was run") };
            assert_eq!(answer.status, 403);
            assert!(!answer.body.contains("returns") && !answer.body.contains("on-shift"), "{}", answer.body);
        }
        let Routed::Invoke { who, .. } = routed(&["store/cap:daytime", "store/cap:on-shift"]) else { panic!("it was refused") };
        // It goes on with every call, so what is called next is held to its own.
        assert_eq!(who.holds.len(), 2);
        // Whoever has to sign in first is told that, as before.
        let nobody = route(&p, "app", &asked, &Asking { closed: true, ..Asking::default() }, Entered::default(), 0);
        assert!(matches!(nobody, Routed::Respond { answer } if answer.status == 401));
    }

    #[test]
    fn a_route_that_is_everything_under_an_address_is_given_what_is_under_it() {
        let route = |path: &str| RouteEntry { method: "GET".into(), path: path.into(), episode: "e".into(), entrypoint: "E".into(), phase: Phase::Service, open: true, offline: None, presented: None };
        let under = |path: &str, asked: &str| params(&route(path), "GET", &parts(asked)?).map(|found| found.into_iter().map(|(k, v)| format!("{k}={v}")).collect::<Vec<_>>().join(" "));
        assert_eq!(under("/site/*", "/site"), Some("*=".into()));
        assert_eq!(under("/site/*", "/site/"), Some("*=".into()));
        assert_eq!(under("/site/*", "/site/job/7/visit/2"), Some("*=job/7/visit/2".into()));
        assert_eq!(under("/:app/site/*", "/acme/site/a"), Some("*=a app=acme".into()));
        assert_eq!(under("/site/*", "/sites/a"), None);
        assert_eq!(under("/site/*", "/"), None);
        assert_eq!(under("/*", "/"), Some("*=".into()));
        assert_eq!(params(&route("/site/*"), "POST", &parts("/site/a").unwrap()), None);
        // Part by part, a "/" within a name is no end of one. A route of one address says nothing of that.
        let told = |path: &str, asked: &str| told(&route(path), &BTreeMap::new(), "GET", asked, "", Value::Null, None)["under"].clone();
        assert_eq!(told("/:app/site/*", "/acme/site/a%2Fb/50%25"), json!(["a/b", "50%"]));
        assert_eq!(told("/*", "/a/b"), json!(["a", "b"]));
        assert_eq!((told("/site/*", "/site"), told("/site/:page", "/site/a%2Fb")), (json!([]), Value::Null));
        // Without the "*", an address is as long as its path, as before.
        assert_eq!(under("/site/:page", "/site/a/b"), None);
    }

    #[test]
    fn what_the_clock_runs_is_not_run_for_somebody_who_looks() {
        let mut p = realms();
        p.snapshot.episodes.get_mut("store/returns#1").unwrap().every = serde_json::from_value(json!({ "Audit": { "seconds": 60 } })).unwrap();
        let routed = |method: &str, path: &str| route(&p, "app", &Asked { method: method.into(), scope: "store".into(), path: path.into(), ..Asked::default() }, &Asking::default(), Entered::default(), 0);
        assert!(matches!(routed("POST", "/_every/returns/Audit"), Routed::Invoke { entrypoint, .. } if entrypoint == "Audit"));
        // Nor is it found under another way to write its address: a host looks at how it is written.
        for (method, path) in [("GET", "/_every/returns/Audit"), ("HEAD", "/_every/returns/Audit"), ("POST", "/%5Fevery/returns/Audit"), ("POST", "/_every%2Freturns%2FAudit")] {
            assert!(matches!(routed(method, path), Routed::Respond { answer } if answer.status == 404), "{method} {path}");
        }
        assert!(matches!(routed("GET", "/returns/%FF"), Routed::Respond { answer } if answer.status == 400));
    }

    #[test]
    fn what_is_run_every_so_often_begins_at_the_applications_own_time_and_follows_on_one_that_began_with_the_full_interval() {
        let due = |scope: &str, path: &str, seconds: u32| Due { scope: scope.into(), path: path.into(), seconds, offline: None };
        let day = 1_798_329_600_000;
        for seconds in [1, 5, 60, 3_600, 86_400] {
            let every = u64::from(seconds) * 1000;
            let mut tenths = [0; 10];
            for i in 0..200 {
                let one = due("main", &format!("/_every/c{}/Look", i % 4), seconds);
                let app = format!("app-{}", i / 4);
                let at = |now: u64| turn(&app, &one, now);
                let mut now = day + i * 977;
                let first = at(now);
                assert!(now < first.next && first.next <= now + every, "the first one comes within an interval");
                assert_eq!((at(first.next - 1).n, at(first.next).n, at(first.next).next), (first.n, first.n + 1, first.next + every));
                tenths[((first.next % every) * 10 / every) as usize] += 1;
                // The version before counted from the full interval. The last turn that it ran has the name of none that is still to come here, the
                // next has the name after it, and it begins an interval after that one at most.
                let last = now / every;
                now = last * every;
                let mut mine = at(now);
                while mine.n <= last { now = mine.next; mine = at(now); }
                assert_eq!(mine.n, last + 1);
                assert!(now <= (last + 1) * every, "{seconds} s, {i}: it came {} ms late", now - (last + 1) * every);
            }
            // (None of the ten parts of the interval has more than three times its share.)
            assert!(tenths.iter().all(|n| *n <= 60), "{seconds} s: {tenths:?}");
        }
        // Whatever else one application has run begins with it, and what it has run every hour with one of its minutes.
        let next = |app: &str, scope: &str, path: &str, seconds: u32| turn(app, &due(scope, path, seconds), day).next;
        assert_eq!(next("library", "main", "/_every/c/Look", 60), next("library", "branch", "/_every/d/Say", 60));
        assert_eq!(next("library", "main", "/_every/c/Look", 60) % 60_000, next("library", "main", "/_every/c/Look", 3_600) % 60_000);
        assert_ne!(next("library", "main", "/_every/c/Look", 60), next("archive", "main", "/_every/c/Look", 60));
    }

    #[test]
    fn a_pin_is_a_pin_however_the_address_is_written_that_it_is_sent_to() {
        let mut p = realms();
        let sign_in = json!({ "method": "POST", "path": "/session", "episode": "store/accounts#1", "entrypoint": "SignIn", "phase": "service", "open": true });
        p.snapshot.routes.get_mut("store").unwrap().push(serde_json::from_value(sign_in).unwrap());
        for path in ["/session", "/%73ession", "/session/?from=pos"] {
            assert!(crate::replay::secret(&p, "store", "POST", path, 0), "{path}");
        }
        assert!(!crate::replay::secret(&p, "store", "POST", "/returns", 0));
        // Another version of the component that knows people is tried, and has an address of its own for it.
        let mut next = p.snapshot.episodes["store/accounts#1"].clone();
        next.key = "store/accounts~next#2".into();
        p.snapshot.episodes.insert(next.key.clone(), next);
        let code = json!({ "method": "POST", "path": "/session/code", "episode": "store/accounts~next#2", "entrypoint": "Code", "phase": "service", "open": true });
        p.snapshot.routes.get_mut("store").unwrap().push(serde_json::from_value(code).unwrap());
        assert!(crate::replay::secret(&p, "store", "POST", "/session/code", 0));
    }

    #[test]
    fn an_assistant_goes_where_its_tools_lead_and_nowhere_else() {
        let mut p = realms();
        let served = |path: &str, entrypoint: &str| serde_json::from_value(json!({ "method": "GET", "path": path, "episode": "store/returns#1", "entrypoint": entrypoint, "phase": "service", "open": false })).unwrap();
        // As they are kept: who says more of an address comes first.
        let routes = p.snapshot.routes.get_mut("store").unwrap();
        routes.insert(0, served("/returns/:id", "One"));
        routes.insert(0, served("/returns/all", "All"));
        let ways = Some(vec!["/returns/{id}".to_string()]);
        let routed = |path: &str, tools: &Option<Vec<String>>| route(&p, "app", &Asked { method: "GET".into(), scope: "store".into(), path: path.into(), ..Asked::default() }, &Asking { subject: Some("staff_1".into()), tools: tools.clone(), ..Asking::default() }, Entered::default(), 0);
        assert!(matches!(routed("/returns/7", &ways), Routed::Invoke { entrypoint, .. } if entrypoint == "One"));
        for path in ["/returns/all", "/returns/%61ll", "/returns"] {
            assert!(matches!(routed(path, &ways), Routed::Respond { answer } if answer.status == 403 && answer.body.contains("no tool leads to this")), "{path}");
            assert!(matches!(routed(path, &None), Routed::Invoke { .. }), "{path}");
        }
        assert!(matches!(routed("/returns/7", &Some(vec![])), Routed::Respond { .. }));
    }

    #[test]
    fn an_address_is_taken_apart_first_and_then_read_once() {
        let said = |path: &str| parts(path).map(|all| all.join(" | "));
        assert_eq!(said("/a%20b/caf%C3%A9"), Some("a b | caf\u{e9}".into()));
        // A "/" that was written as "%2F" ends no part, and what comes out is not read again.
        assert_eq!(said("/orders/7%2Freceipt"), Some("orders | 7/receipt".into()));
        assert_eq!(said("/a%2520b"), Some("a%20b".into()));
        // In an address, a "+" is a "+". In a query it is a space.
        assert_eq!(said("/a+b"), Some("a+b".into()));
        assert_eq!(decode("a+b%2Bc"), "a b+c");
        for unreadable in ["/%", "/%2", "/%zz", "/%+f", "/x/%FF"] {
            assert_eq!(said(unreadable), None, "{unreadable}");
        }
    }

    /// As a browser goes from the address that somebody opened.
    #[test]
    fn a_page_finds_its_files_at_every_address() {
        for path in ["/desk", "/desk/", "/desk/book/persuasion", "/desk/book/persuasion/"] {
            let mut at: Vec<&str> = path.split('/').collect();
            at.pop();
            let base = beside(path, "d");
            for step in base.split('/') {
                if step == ".." { assert!(at.pop().is_some_and(|left| !left.is_empty()), "{path}: {base}") } else { at.push(step) }
            }
            assert_eq!(at.join("/"), "/_web/d/", "{path}");
        }
    }

    #[test]
    fn a_component_that_fails_has_not_said_who_somebody_is() {
        assert_eq!(asking_failed("[404] nobody has this session"), Asking { closed: true, ..Asking::default() });
        for failed in ["component trapped: unreachable", "[500] out of order", "The execution context responding to this call was canceled.", ""] {
            assert!(asking_failed(failed).untold, "{failed}");
        }
        // Nobody is let in on it, and nobody is taken for somebody new: not on an open route either, and not where
        // nothing is served as far as anybody knows. What is the same for everybody is not asked about.
        let mut p = realms();
        p.snapshot.routes.get_mut("store").unwrap()[1].open = true;
        let asked = |method: &str, path: &str| {
            let asked = Asked { method: method.into(), scope: "store".into(), path: path.into(), ..Asked::default() };
            route(&p, "app", &asked, &asking_failed("component trapped: unreachable"), Entered::default(), 0)
        };
        for (method, path) in [("GET", "/returns"), ("POST", "/returns"), ("GET", "/nowhere")] {
            let Routed::Respond { answer } = asked(method, path) else { panic!("{method} {path} was run") };
            assert_eq!((answer.status, answer.headers["retry-after"].as_str()), (503, "1"), "{method} {path}");
            assert!(answer.body.contains("ASK_AGAIN") && answer.headers.contains_key(UNTOLD), "{method} {path}");
        }
        assert!(matches!(asked("GET", "/_web/abc/app.js"), Routed::File { name, .. } if name == "app.js"));
    }

    /// Somebody a component was not told of is not sent to sign in where they cannot. Whoever sent no session is, and what a
    /// component says otherwise is its own.
    #[test]
    fn only_a_401_to_somebody_who_cannot_be_placed_is_exchanged() {
        let alone = Asking { alone: true, ..Asking::default() };
        let said = unplaced(&alone, 401).unwrap();
        assert_eq!((said.status, said.body.contains("OFFLINE")), (503, true));
        for status in [200, 201, 202, 204, 304, 400, 402, 403, 404, 409, 422, 500, 502, 503] {
            assert_eq!(unplaced(&alone, status), None, "{status}");
        }
        for known in [Asking::default(), Asking { closed: true, ..Asking::default() }, Asking { subject: Some("ada".into()), ..Asking::default() }] {
            assert_eq!(unplaced(&known, 401), None, "{known:?}");
        }
        // In a scope open to anybody they are let look around meanwhile.
        let p = realms();
        let asked = Asked { method: "GET".into(), scope: "store".into(), path: "/returns".into(), ..Asked::default() };
        let answered = |asking: &Asking| route(&p, "app", &asked, asking, Entered::default(), 0);
        assert!(matches!(answered(&alone), Routed::Invoke { who, .. } if who.subject.is_none()));
        assert!(matches!(answered(&Asking { closed: true, untold: true, ..alone.clone() }), Routed::Respond { answer } if answer.status == 503 && answer.body.contains("OFFLINE")));
    }

    #[test]
    fn a_refusal_names_its_status() {
        assert_eq!(status_of("[409] out of stock"), Some((409, "out of stock")));
        assert_eq!(status_of("out of stock"), None);
        let served = BTreeMap::new();
        assert_eq!(refusal("[409] out of stock", &served).status, 409);
        let more = refusal(&crate::refusals::refused(&json!({ "message": "out of stock", "status": 409, "fields": { "sku": "None left" }, "why": "none" })), &served);
        assert_eq!((more.status, serde_json::from_str::<Value>(&more.body).unwrap()), (409, json!({ "error": { "code": "REFUSED", "message": "out of stock", "fields": { "sku": "None left" }, "why": "none" } })));
        assert!(refusal("[503] offline: cart/ada is not held on this node", &served).body.contains("OFFLINE"));
        assert_eq!(refusal("boom", &served).status, 502);
    }

    #[test]
    fn a_query_is_decoded() {
        assert_eq!(query_of("a=1&b=x+y%21&c"), BTreeMap::from([("a".into(), "1".into()), ("b".into(), "x y!".into()), ("c".into(), "".into())]));
    }
}
