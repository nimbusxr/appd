//! What the origin decides for nodes: wherever an application runs besides the origin.
//!
//! A node runs some of an application's components itself, so that it can go on answering when
//! it cannot reach the origin. Which components is each component's team's to say (`embed`),
//! and the composition's to hold back. A node never activates anything: activation is
//! structural only, so what it produced is data, and the published snapshot already holds every
//! registration, route and view. A node takes that, and needs code only for what is embedded
//! on it.
//!
//! The core knows who a node is, and never where it is, what it is called or what sort of thing
//! it is. It knows two things of one, by what it can prove. The operator enrolled its key, and
//! said which scopes it holds: it may hold those scopes' components and everyone's records in
//! them. Or nobody enrolled it: it is somebody's own (a phone with the application's app on
//! it), and holds what may be anywhere and what is that person's. Throughout, `scopes` says
//! which: `Some`, the scopes it was enrolled for; `None`, nobody enrolled it.
//!
//! Anything else that decides what a node may hold is a condition a component of the
//! application answers (conditions.rs). `held` says which of them hold for this node, in each
//! scope. What somebody's own node may not use it is not told of either: see [`bundle`].
use crate::conditions::{hold_in, named, of_nodes, Held};
use crate::data::{Answer, Asking, Published};
use crate::method::looks;
use crate::outside;
use crate::sign;
use appd_engine::{unanswered, Allow, Copying, EpisodeView, Own, Snapshot};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use ts_rs::TS;

const CLOCK_SLACK_MS: u64 = 5 * 60_000;

/// For how long a change waits for a node that decides for others and is between two of its machines, or says nothing at all and
/// owes the origin something. The lease of a process that died is some 20 seconds (docs/deploying.md).
pub const CHANGES_HANDS_MS: u64 = 40_000;

/// What a node that others ask first said the last time it answered.
#[derive(Clone, Copy, Debug)]
pub struct LastSaid {
    /// It had decided things by itself that the origin had yet to hear.
    pub owes: bool,
    /// How long ago that was, in milliseconds. `None`: it never answered.
    pub ago: Option<u64>,
}

/// None of these nodes answers any more, and the origin does. Is a change to wait for them all the same, and what they did not to
/// be told to the origin in their place? If one of them owes, it may only stand still for a moment: whoever asked the origin
/// meanwhile would be given what somebody in the building has already, and what is told in another order than it was decided in comes to
/// something else than people were told. Where it does not come back, it is as if it had gone at once: whoever asked it tells what it did.
pub fn waited_for(said: &[LastSaid]) -> bool {
    said.iter().any(|one| one.owes && one.ago.is_some_and(|ago| ago < CHANGES_HANDS_MS))
}

/// A node the operator enrolled: the name they gave it, its key, and the scopes whose
/// components and data it may hold. Somebody's own node is not enrolled: anyone may have one.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct Enrolled {
    pub name: String,
    pub key: String,
    pub scopes: Vec<String>,
    /// How long it goes on by itself after it last reached the origin, in milliseconds. Then it
    /// answers nothing until it has reached it again. Left out: as long as the origin says for
    /// every node.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub alone: Option<u64>,
    /// The systems outside that it asks by itself, by the names compositions have for them: a printer beside it, a provider for
    /// which it was given a key of its own. What it says that one of these answered is believed, and of no other.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub asks: Vec<String>,
    /// The scopes it was enrolled for before and no longer is, and until when it may have worked in each, not having heard of that: the
    /// origin's last word that named the scope was good for as long. It is given nothing of them any more. What it did there until then
    /// counts as what it does in its own (`worked_in`).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub left: BTreeMap<String, u64>,
}

impl Enrolled {
    /// The scopes that it was enrolled for, as far as it knew, when it did something `at` this time.
    pub fn worked_in(&self, at: u64) -> Vec<String> {
        self.scopes.iter().chain(self.left.iter().filter(|(_, until)| at < **until).map(|(scope, _)| scope)).cloned().collect()
    }
    /// This node, that was enrolled as `had`, is enrolled anew as this. `life_ms`: for how long the origin's word that a node is enrolled is good,
    /// where nothing else was said for that one.
    pub fn after(mut self, had: Option<&Enrolled>, now: u64, life_ms: u64) -> Enrolled {
        let Some(had) = had else { return self };
        let until = now + had.alone.unwrap_or(life_ms);
        self.left = had.left.iter().map(|(scope, until)| (scope.clone(), *until)).chain(had.scopes.iter().map(|scope| (scope.clone(), until))).filter(|(scope, _)| !self.scopes.contains(scope)).collect();
        self
    }
}

/// A node as its operator says it is to be from now on: `{ "key", "scopes", "alone"?, "asks"? }`. What is not said it has not, though it had it before.
pub fn enrolling(name: &str, said: &Value) -> Result<Enrolled, String> {
    let scopes = said["scopes"].as_array().and_then(|all| all.iter().map(|one| one.as_str().map(String::from)).collect::<Option<Vec<_>>>());
    let alone = said["alone"].as_u64().filter(|ms| *ms > 0);
    let (Some(key), Some(scopes), true) = (said["key"].as_str(), scopes, alone.is_some() || said["alone"].is_null()) else {
        return Err("a node is { \"key\": \"<its public key>\", \"scopes\": [\"...\"], \"alone\": <how long it goes on without this host, in milliseconds, or left out>, \"asks\": [<the systems outside that it asks by itself, or left out>] }".into());
    };
    Ok(Enrolled { name: name.into(), key: key.into(), scopes, alone, asks: outside::asks(&said["asks"])?, left: BTreeMap::new() })
}

/// A request as a node signed it.
#[derive(Clone, Debug, Default, Serialize, Deserialize, TS)]
pub struct NodeAsked {
    pub key: String,
    pub time: u64,
    pub method: String,
    pub path: String,
    pub body: String,
    pub signature: String,
}

/// Did the node with this key sign this request, just now?
pub fn signed(asked: &NodeAsked, now: u64) -> bool {
    !asked.key.is_empty() && now.abs_diff(asked.time) <= CLOCK_SLACK_MS && sign::verify(&asked.key, &sign::node_message(asked.time, &asked.method, &asked.path, asked.body.as_bytes()), &asked.signature)
}

/// Which scopes a node may see the components and data of: the scopes the operator enrolled
/// it for, or `None`, which is every scope and nothing private, for a node nobody enrolled. And what it asks outside.
/// A node that says it was enrolled is one only if it was: it is refused otherwise, and
/// would else run as somebody's own and say nothing of it.
pub fn place(expects: bool, enrolled: Option<&Enrolled>) -> Result<Holder, Answer> {
    match (expects, enrolled) {
        (false, _) => Ok(Holder::default()),
        (true, Some(node)) => Ok(Holder { scopes: Some(node.scopes.clone()), held: Held::new(), asks: node.asks.clone() }),
        (true, None) => Err(Answer::error(403, "NOT_ENROLLED", "a node is enrolled by the operator, and signs what it asks")),
    }
}

/// Whose a bundle is, and what holds for them.
#[derive(Clone, Debug, Default, Serialize, Deserialize, TS)]
pub struct Holder {
    pub scopes: Option<Vec<String>>,
    pub held: Held,
    /// See [`Enrolled::asks`]. Somebody's own node has none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub asks: Vec<String>,
}
impl Holder {
    fn scopes(&self) -> Option<&[String]> {
        self.scopes.as_deref()
    }
    /// Does this node ask that system by itself, and is it believed?
    pub fn asks(&self, system: &str) -> bool {
        self.scopes.is_some() && self.asks.iter().any(|one| one == system)
    }
}

/// What must hold for a node to be given this component. One with keys for systems outside is given to a node that asks each
/// of them by itself, since that one needs none of these keys, and to no other.
fn allowed<'a>(ep: &'a EpisodeView, holder: &Holder) -> Option<&'a Allow> {
    ep.keyed.as_ref().filter(|keyed| keyed.systems.iter().all(|system| holder.asks(system))).map(|keyed| &keyed.embed).or(ep.embed.as_ref())
}

/// Is this component embedded on this node? Where its team says it may be, less what the
/// composition holds back: on any node, or on one its conditions hold for. A node the operator
/// enrolled holds components of its own scopes only.
pub fn embedded(ep: &EpisodeView, holder: &Holder) -> bool {
    let Some(when) = allowed(ep, holder).and_then(Allow::conditions) else { return false };
    holder.scopes().is_none_or(|scopes| scopes.contains(&ep.scope)) && hold_in(when, &holder.held, &ep.scope)
}

/// Is a node told that this component exists? Somebody's own node, only where whoever uses it
/// may use the component. An enrolled one is told of everything in its scopes: who will be
/// using it while it is cut off is not known yet, and it asks the conditions itself then.
fn told(ep: &EpisodeView, holder: &Holder) -> bool {
    holder.scopes().is_some_and(|scopes| scopes.contains(&ep.scope)) || hold_in(&ep.when, &holder.held, &ep.scope)
}

/// Is a node given this component to run?
fn given(ep: &EpisodeView, holder: &Holder) -> bool {
    embedded(ep, holder) && told(ep, holder)
}

/// Of the conditions that hold, the ones the node itself goes by: what decides what it holds.
/// Whether somebody may use a component it asks anew, each time.
fn kept(p: &Published, held: &Held) -> Held {
    held.iter().map(|(scope, keys)| (scope.clone(), of_nodes(p, scope).into_iter().filter(|key| keys.contains(key)).collect::<Vec<_>>())).filter(|(_, keys)| !keys.is_empty()).collect()
}

/// The other nodes a node deals with directly: for an enrolled node, the enrolled nodes that
/// hold a scope it holds. It takes their copies of records settled by merge, and nobody
/// else's. Somebody's own node takes nobody's.
pub fn peers(scopes: Option<&[String]>, key: &str, all: &[Enrolled]) -> Vec<Enrolled> {
    let Some(mine) = scopes else { return Vec::new() };
    let mut out: Vec<Enrolled> = all.iter().filter(|node| node.key != key && node.scopes.iter().any(|s| mine.contains(s))).cloned().collect();
    // (Where another one worked before is between that one and the origin.)
    out.iter_mut().for_each(|node| node.left.clear());
    out.sort_by(|a, b| a.key.cmp(&b.key));
    out
}

/// The artifacts a node needs: the digests of the components it is given, and, if it hands out
/// `pages`, of the files a browser is given at their addresses.
pub fn wanted(p: &Published, holder: &Holder, pages: bool) -> Vec<String> {
    p.snapshot.episodes.values().filter(|ep| given(ep, holder)).flat_map(|ep| std::iter::once(&ep.artifact).chain(ep.web.iter().filter(|_| pages))).map(|of| of.digest.clone()).collect::<BTreeSet<_>>().into_iter().collect()
}

/// The published structure as a node is told it: every component it may know of, and the
/// configuration of those it is given and of no other. Of a system outside it is told the name, and where it is only if
/// devices ask it by themselves ([`outside::told`]). With which key the origin asks one, it is never told, nor what that key is called.
///
/// What it may not know of is left out whole: the component, its addresses, what it registered
/// with others and what was registered with it, and whatever waits for any of that. Where a
/// component the node runs uses one of those, it is left that there was something, and nothing
/// of what.
fn structure(p: &Published, holder: &Holder) -> Snapshot {
    let known: BTreeSet<&String> = p.snapshot.episodes.iter().filter(|(_, ep)| told(ep, holder)).map(|(key, _)| key).collect();
    let mut out = p.snapshot.clone();
    out.episodes.retain(|key, _| known.contains(key));
    for ep in out.episodes.values_mut() {
        let runs = given(ep, holder);
        ep.config = if runs { outside::told(ep, holder) } else { Value::Null };
        // (Why it is embedded here is the origin's to know. That it is, is all that a node goes by.)
        ep.embed = allowed(ep, holder).cloned();
        (ep.keyed, ep.renewed) = (None, None);
        ep.outside.clear();
        ep.view.retain(|_, target| {
            if !known.contains(&target.episode) && p.snapshot.episodes.contains_key(&target.episode) {
                target.episode.clear();
                target.entrypoint.clear();
            }
            runs || !target.episode.is_empty()
        });
    }
    for routes in out.routes.values_mut() {
        routes.retain(|route| known.contains(&route.episode));
    }
    let provided = |key: &str, among: &BTreeMap<String, EpisodeView>| key.split_once("/cap:").is_some_and(|(scope, name)| among.values().any(|ep| ep.scope == scope && ep.provides.contains_key(name)));
    out.tables.retain(|key, _| provided(key, &out.episodes) || !provided(key, &p.snapshot.episodes));
    for table in out.tables.values_mut() {
        let hidden = table.len();
        table.retain(|entry| known.contains(&entry.episode));
        // (Only where something was left out: what waits for something else is not a secret.)
        if table.len() < hidden {
            let waits: Vec<bool> = unanswered(&table.iter().map(|e| (e.op.as_str(), e.id.as_str(), e.refers.as_slice())).collect::<Vec<_>>()).iter().map(|refers| !refers.is_empty()).collect();
            let mut waits = waits.into_iter();
            table.retain(|_| !waits.next().unwrap_or(false));
        }
    }
    out.routes.retain(|_, routes| !routes.is_empty());
    let families: BTreeSet<&String> = out.episodes.values().map(|ep| &ep.family).collect();
    out.splits.retain(|family, _| families.contains(family));
    out
}

/// A short name for everything a node is told beside the generation: the nodes it deals with,
/// what holds for it, and what it knows of. The same generation is another structure once
/// somebody has signed in.
pub fn listed(p: &Published, holder: &Holder, nodes: &[Enrolled]) -> String {
    let known: Vec<&String> = p.snapshot.episodes.iter().filter(|(_, ep)| told(ep, holder)).map(|(key, _)| key).collect();
    // (A node that holds what an earlier appd told it of the systems outside lets go of that: it is told anew.)
    let outside: BTreeMap<&String, Value> = p.snapshot.episodes.iter().filter(|(_, ep)| given(ep, holder) && ep.config["outside"].is_object()).map(|(key, ep)| (key, outside::told(ep, holder)["outside"].take())).collect();
    let mut all = vec![json!(nodes), json!(kept(p, &holder.held)), json!(known)];
    if !outside.is_empty() {
        all.push(json!({ "names": outside.keys().collect::<Vec<_>>() }));
    }
    // (Only where there is more to tell than names, or every node would ask anew when the origin is given an appd that knows this.)
    if outside.values().filter_map(Value::as_object).flatten().any(|(_, told)| told != &json!({})) {
        all.push(json!({ "outside": outside }));
    }
    sign::sha256hex(sign::canonical(&json!(all)).as_bytes())[..16].to_string()
}

/// What a node needs to run its part: the published structure as it may know it, the artifacts
/// of the components it is given, and who the origin takes it for (`scopes`, `held`).
pub fn bundle(p: &Published, app: &str, holder: &Holder, trust: &Value, artifacts: &[Value], nodes: &[Enrolled], seal: &str) -> ToSign {
    let payload = json!({
        "app": app, "scopes": holder.scopes, "held": kept(p, &holder.held), "asks": holder.asks, "generation": p.generation, "trust": trust,
        "snapshot": structure(p, holder),
        "artifacts": artifacts,
        "nodes": nodes,
        "listed": listed(p, holder, nodes),
        // What the node seals for the origin with, when another has to carry it there.
        "seal": seal,
    }).to_string();
    ToSign { message: sign::bundle_message(&payload), payload }
}

/// The origin's word to a node the operator has removed: it is to let go of everything.
pub fn gone(app: &str, node: &str, now: u64) -> ToSign {
    let payload = json!({ "app": app, "node": node, "at": now }).to_string();
    ToSign { message: sign::gone_message(&payload), payload }
}

/// Who a session is, for a node that will have to know without asking, and which conditions held
/// for it: the origin's word, for that node and no other, until it expires. The conditions are
/// for a node on which whoever answers one is not embedded.
pub fn grant(app: &str, scope: &str, asking: &Asking, node: &str, now: u64, life_ms: u64, token: &str) -> ToSign {
    let payload = json!({ "app": app, "scope": scope, "subject": asking.subject, "closed": asking.closed, "holds": asking.holds, "node": node, "expires": now + life_ms, "token": sign::sha256hex(token.as_bytes()) }).to_string();
    ToSign { message: sign::grant_message(&payload), payload }
}

/// What such a grant says, and the key it is signed with, where it is for this node, this application and this scope. Whether that is
/// the origin's key, whose session it is for and whether it has run out is for whoever asks to see.
pub fn granted<'a>(envelope: &'a Value, app: &str, scope: &str, node: &str) -> Option<(&'a str, Value)> {
    let (payload, origin) = (envelope["payload"].as_str()?, envelope["key"].as_str()?);
    if !sign::verify(origin, &sign::grant_message(payload), envelope["signature"].as_str()?) {
        return None;
    }
    let said: Value = serde_json::from_str(payload).ok()?;
    (said["app"] == json!(app) && said["scope"] == json!(scope) && said["node"] == json!(node)).then_some((origin, said))
}

/// Something the origin is about to send a node, and what it signs to vouch for it. The
/// origin's key stays where it is kept: only the message goes there.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
pub struct ToSign {
    pub payload: String,
    pub message: String,
}

/// One stored thing a node may hold a copy of.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct Copy {
    pub name: String,
    pub scope: String,
    pub kind: String,
    pub id: String,
    /// The episode whose component implements its kind.
    pub episode: String,
    /// The kind is settled by merge, and the node is one that takes part: how each key merges.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub merge: Option<BTreeMap<String, String>>,
    /// For somebody's own node: the copy is its person's own, and that person is this one. The
    /// origin signs such a copy, so the node can show it to someone who cannot ask the origin.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub of: Option<String>,
    /// For somebody's own node: the copy may be held only if the entity's own state says, here,
    /// that it belongs to one of the people using the node (`present::owner_of`). Whoever
    /// holds the state checks that.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub owner: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
pub struct Copies {
    pub allowed: Vec<Copy>,
    pub refused: Vec<String>,
}

/// How much had been written in a record when a copy of it was made: in which life of what keeps it at the origin, and how often in that one.
pub type Written = (String, u64);
/// The copy of a record that a node took last: `at`, if whoever gave it said so, and as the how manyeth of all that it took.
#[derive(Clone, Debug, PartialEq)]
pub struct Taken {
    pub at: Option<Written>,
    pub turn: u64,
}

/// A node is given copies when it catches up, and with the answers to changes, and these cross on the way: is this one to be taken, or may what
/// is there be newer? The origin's own count says so. Where it does not (what keeps the record there began anew in between, the record is
/// gone, or it is an older origin's), one that was asked for before the last one came may be the older of the two, and the node asks again.
/// `asked`: how many the node had taken when it asked for this one.
pub fn newer(had: Option<&Taken>, at: Option<&Written>, asked: u64) -> bool {
    let Some(had) = had else { return true };
    match (&had.at, at) {
        (Some((life, had)), Some((same, now))) if life == same => now >= had,
        _ => had.turn <= asked,
    }
}

/// A stored thing by its name: the component that implements its kind, if one does, and the
/// scope, kind and id in the name.
fn owned<'a, 'b>(p: &'a Published, app: &str, name: &'b str) -> (Option<&'a EpisodeView>, &'b str, &'b str, &'b str) {
    let mut parts = name.splitn(4, '/');
    let (first, scope, kind, id) = (parts.next().unwrap_or(""), parts.next().unwrap_or(""), parts.next().unwrap_or(""), parts.next().unwrap_or(""));
    let owner = (first == app && !id.is_empty()).then(|| p.snapshot.episodes.values().filter(|ep| ep.scope == scope && ep.entities.contains_key(kind)).min_by_key(|ep| ep.entry.len())).flatten();
    (owner, scope, kind, id)
}

/// Of the records a request touched at an enrolled node, those whose copies there carry what it
/// did: of a kind settled by merge, in a scope the node was enrolled for. Whatever holds for
/// the node by now, it did hold them then.
pub fn carrying(p: &Published, app: &str, scopes: &[String], names: &[String]) -> Vec<Copy> {
    names.iter().filter_map(|name| {
        let (owner, scope, kind, id) = owned(p, app, name);
        let ep = owner.filter(|_| scopes.iter().any(|s| s == scope))?;
        let merge = ep.entities[kind].merge.clone()?;
        Some(Copy { name: name.clone(), scope: scope.into(), kind: kind.into(), id: id.into(), episode: ep.key.clone(), merge: Some(merge), of: None, owner: None })
    }).collect()
}

/// Of the stored things a node's reads touched, the ones whose kind may be copied to it.
/// Nothing is listed, guessed or swept: a node gets what its own requests would have read at
/// the origin, and only where the team that owns the data said a copy may be held. An enrolled
/// node holds what is in its scopes; somebody's own holds what may be anywhere and what is its
/// person's own (`subject`: the entity's id is the subject; `owner`: the entity's state names
/// them, which the caller checks against the state). Neither holds a record of a component it
/// is not told of, nor one whose conditions do not hold for it.
pub fn copies(p: &Published, app: &str, holder: &Holder, subjects: &[String], names: &[String]) -> Copies {
    let mut out = Copies::default();
    let (scopes, held) = (holder.scopes.as_deref(), &holder.held);
    let own = scopes.is_none();
    for name in names.iter().collect::<BTreeSet<_>>() {
        let (owner, scope, kind, id) = owned(p, app, name);
        let copy = owner.and_then(|ep| ep.entities[kind].copy.as_ref());
        let theirs = match copy {
            Some(Copying::Own(Own::Subject)) => subjects.iter().any(|s| s == id),
            Some(Copying::Own(Own::Owner)) => !subjects.is_empty(),
            _ => true,
        };
        let allowed = owner.is_some_and(|ep| told(ep, holder)) && copied(copy, scopes, held, scope) && (!own || theirs);
        match owner.filter(|_| allowed) {
            Some(ep) => out.allowed.push(Copy {
                name: name.clone(), scope: scope.into(), kind: kind.into(), id: id.into(), episode: ep.key.clone(), merge: ep.entities[kind].merge.clone().filter(|_| !own),
                of: (own && copy == Some(&Copying::Own(Own::Subject))).then(|| id.to_string()),
                owner: ep.entities[kind].owner.clone().filter(|_| own && copy == Some(&Copying::Own(Own::Owner))),
            }),
            None => out.refused.push(name.clone()),
        }
    }
    out
}

/// May a node ever hold a copy of a record of a kind of this scope, given what the team that
/// owns the kind said of it? An enrolled node, in the scopes it holds, and somebody's own: what
/// may be anywhere, what the conditions named hold for, and what is a person's own (somebody's
/// own node: its person's). A kind its team said nothing of stays at the origin.
pub fn copied(copy: Option<&Copying>, scopes: Option<&[String]>, held: &Held, scope: &str) -> bool {
    scopes.is_none_or(|scopes| scopes.iter().any(|s| s == scope)) && match copy {
        None => false,
        Some(Copying::Own(_)) => true,
        Some(Copying::Allow(allow)) => allow.conditions().is_some_and(|when| hold_in(when, held, scope)),
    }
}

/// May a record of this kind that a node has no copy of begin there, empty?
pub fn begins(begin: Option<&Allow>, held: &Held, scope: &str) -> bool {
    begin.and_then(Allow::conditions).is_some_and(|when| hold_in(when, held, scope))
}

// ---------------------------------------------------------------- what a node holds

/// How one component of an application stands on a node.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct Part {
    /// "name@version".
    pub artifact: String,
    /// What must hold each time it is used, by the names of the conditions.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub when: Vec<String>,
    /// What its team says of embedding it: `true`, or the names of the conditions. Left out:
    /// it may not be.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub may: Option<Allow>,
    /// The same as it is in this composition, which may hold it back or name more conditions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub embed: Option<Allow>,
    /// It runs on this node.
    pub here: bool,
    /// Why it does not run here, where it does not.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub why: Option<String>,
}

/// Something a node goes without while it cannot reach the origin.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct Lack {
    pub scope: String,
    pub component: String,
    pub what: String,
    pub why: String,
}

/// What a node does with the application's addresses while it cannot reach the origin.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
pub struct Addresses {
    /// Answered by the node itself: a route of a component that runs on it.
    pub alone: u32,
    /// Kept without being run, and sent when the origin is back (`offline: queue`).
    pub kept: u32,
    /// Refused: its component does not run on the node, or never answers without the origin.
    pub refused: u32,
}

/// What a node holds of an application, and what it cannot do while it cannot reach the
/// origin. Said from the published composition, by the rules a node is served by.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Holding {
    /// The scopes the node was enrolled for. `None`: nobody enrolled it, and it is somebody's own.
    pub scopes: Option<Vec<String>>,
    /// The systems outside that it was enrolled to ask by itself.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub asks: Vec<String>,
    /// The names of the conditions that decide what a node holds, and hold for this one.
    pub holds: Vec<String>,
    /// scope -> component -> how it stands here.
    pub parts: BTreeMap<String, BTreeMap<String, Part>>,
    pub addresses: Addresses,
    /// What a component that runs here goes without: a call to it, or a read of it, is refused
    /// as offline, and what asked decides what that means.
    pub without: Vec<Lack>,
    /// What a component that does not run here put on one that does, and has to answer for
    /// itself (a panel it draws, a tool it runs): the one that asks it is told it is offline,
    /// and leaves it out. What it put there that is only said (a screen's address, a way in)
    /// is in the composition every node has, and stays.
    pub left_out: Vec<Lack>,
}

/// Why a component does not run on a node.
fn absent(ep: &EpisodeView, holder: &Holder) -> String {
    let (scopes, held) = (holder.scopes(), &holder.held);
    let Some(embed) = allowed(ep, holder).and_then(Allow::conditions) else {
        if let Some(keyed) = &ep.keyed {
            let lacks: Vec<String> = keyed.systems.iter().filter(|system| !holder.asks(system)).cloned().collect();
            return format!("it asks {} with a key, and a key never leaves the origin: it runs only where a server was enrolled to ask that by itself", named(&lacks));
        }
        return match ep.held.as_deref() {
            _ if ep.may.as_ref().and_then(Allow::conditions).is_none() => "its team does not say it may be embedded",
            Some("secret") => "its configuration names a secret, and a secret never leaves the origin",
            Some("key") => "its configuration has something in it that looks like a key, and that never leaves the origin",
            _ => "the composition holds it back",
        }.into();
    };
    if scopes.is_some_and(|scopes| !scopes.contains(&ep.scope)) {
        return format!("this node does not hold \"{}\"", ep.scope);
    }
    let lacking = |when: &[String]| when.iter().filter(|key| !hold_in(std::slice::from_ref(*key), held, &ep.scope)).cloned().collect::<Vec<_>>();
    match lacking(embed).as_slice() {
        [] => format!("it is used only where {} holds", named(&lacking(&ep.when))),
        some => format!("it is embedded only where {} holds", named(some)),
    }
}

fn by_name(allow: &Allow) -> Allow {
    match allow {
        Allow::Plain(plain) => Allow::Plain(*plain),
        Allow::When { when } => Allow::When { when: names(when) },
    }
}
fn names(keys: &[String]) -> Vec<String> {
    keys.iter().map(|key| appd_engine::calculus::name_in(key).to_string()).collect::<BTreeSet<_>>().into_iter().collect()
}

/// See [`Holding`].
pub fn holding(p: &Published, holder: &Holder) -> Holding {
    let (scopes, held) = (holder.scopes.as_deref(), &holder.held);
    let holds = names(&kept(p, held).into_values().flatten().collect::<Vec<_>>());
    let mut out = Holding { scopes: holder.scopes.clone(), asks: holder.asks.clone(), holds, ..Default::default() };
    let here = |ep: &EpisodeView| given(ep, holder);
    let within = |ep: &EpisodeView| ep.family.strip_prefix(&format!("{}/", ep.scope)).unwrap_or(&ep.family).to_string();
    // One of each component: the component itself, not a variant of it, and not what it
    // installed itself, which runs at the origin only.
    let mut components: BTreeMap<&str, &EpisodeView> = BTreeMap::new();
    for ep in p.snapshot.episodes.values().filter(|ep| ep.entry == ep.arm) {
        let had = components.get(ep.family.as_str()).copied();
        if had.is_none_or(|had| had.arm != had.family && (ep.arm == ep.family || ep.arm < had.arm)) {
            components.insert(&ep.family, ep);
        }
    }
    for ep in components.values() {
        let stands = here(ep);
        out.parts.entry(ep.scope.clone()).or_default().insert(within(ep), Part {
            artifact: format!("{}@{}", ep.artifact.name, ep.artifact.version), when: names(&ep.when), may: ep.may.as_ref().map(by_name), embed: allowed(ep, holder).map(by_name), here: stands,
            why: (!stands).then(|| absent(ep, holder)),
        });
        if !stands {
            continue;
        }
        for (capability, target) in &ep.view {
            if let Some(provider) = p.snapshot.episodes.get(&target.episode).filter(|provider| !here(provider)) {
                out.without.push(Lack { scope: ep.scope.clone(), component: within(ep), what: format!("\"{capability}\""), why: format!("{} does not run here: {}", provider.family, absent(provider, holder)) });
            }
        }
        for (kind, e) in ep.entities.iter().filter(|(_, e)| !copied(e.copy.as_ref(), scopes, held, &ep.scope)) {
            let why = match &e.copy {
                Some(Copying::Allow(Allow::When { when })) => format!("its team gives a copy of it only where {} holds", named(when)),
                _ => "its team gives no node a copy of it".into(),
            };
            out.without.push(Lack { scope: ep.scope.clone(), component: within(ep), what: format!("its \"{kind}\""), why });
        }
    }
    // What was put on a component that runs here by one that does not, and is its to answer.
    for (key, table) in &p.snapshot.tables {
        let Some((scope, capability)) = key.split_once("/cap:") else { continue };
        if !components.values().any(|ep| ep.scope == scope && ep.provides.contains_key(capability) && here(ep)) {
            continue;
        }
        let mut gone: BTreeMap<&str, Vec<String>> = BTreeMap::new();
        for entry in table.iter().filter(|entry| entry.handler.is_some()) {
            if p.snapshot.episodes.get(&entry.episode).is_some_and(|owner| !here(owner)) {
                gone.entry(entry.episode.as_str()).or_default().push(format!("{} \"{}\"", entry.op, entry.id));
            }
        }
        for (episode, entries) in gone {
            let owner = &p.snapshot.episodes[episode];
            out.left_out.push(Lack { scope: owner.scope.clone(), component: within(owner), what: format!("on \"{capability}\": {}", entries.join(", ")), why: absent(owner, holder) });
        }
    }
    // What a node does with a request while it cannot reach the origin (framework/edge/src/node.rs).
    for route in p.snapshot.routes.values().flatten() {
        let changes = !looks(&route.method);
        let runs = p.snapshot.episodes.get(&route.episode).is_some_and(|ep| here(ep));
        match route.offline.as_deref() {
            Some("queue") if changes => out.addresses.kept += 1,
            Some("never") => out.addresses.refused += 1,
            _ if runs => out.addresses.alone += 1,
            _ => out.addresses.refused += 1,
        }
    }
    out.without.sort_by(|a, b| (&a.scope, &a.component, &a.what).cmp(&(&b.scope, &b.component, &b.what)));
    out.left_out.sort_by(|a, b| (&a.scope, &a.component, &a.what).cmp(&(&b.scope, &b.component, &b.what)));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_change_waits_for_a_node_that_says_nothing_only_while_it_owes_and_not_for_long() {
        let said = |owes: bool, ago: Option<u64>| LastSaid { owes, ago };
        // The clock goes on, and it says nothing more.
        for ago in [0, 1_500, 25_000, CHANGES_HANDS_MS - 1] {
            assert!(waited_for(&[said(true, Some(ago))]), "{ago}");
            assert!(!waited_for(&[said(false, Some(ago))]), "it had told the origin everything, {ago} ms ago");
        }
        for ago in [Some(CHANGES_HANDS_MS), Some(3_600_000), None] {
            assert!(!waited_for(&[said(true, ago)]), "{ago:?}");
        }
        // One of several is enough, and there may be none.
        assert!(waited_for(&[said(false, Some(0)), said(true, None), said(true, Some(39_000))]));
        assert!(!waited_for(&[said(false, Some(0)), said(true, Some(41_000))]) && !waited_for(&[]));
    }

    #[test]
    fn a_node_is_what_its_operator_said_last_and_nothing_it_was_before() {
        let said = |said: Value| enrolling("desk", &said);
        let desk = |alone: Option<u64>, asks: &[&str]| Enrolled { name: "desk".into(), key: "k".into(), scopes: vec!["main".into()], alone, asks: asks.iter().map(|one| one.to_string()).collect(), left: Default::default() };
        assert_eq!(said(json!({ "key": "k", "scopes": ["main"], "alone": 60_000, "asks": ["printer", "payments", "printer"] })), Ok(desk(Some(60_000), &["payments", "printer"])));
        for less in [json!({ "key": "k", "scopes": ["main"] }), json!({ "key": "k", "scopes": ["main"], "alone": null, "asks": null }), json!({ "key": "k", "scopes": ["main"], "asks": [] })] {
            assert_eq!(said(less.clone()), Ok(desk(None, &[])), "{less}");
        }
        for odd in [json!({}), json!({ "key": "k" }), json!({ "key": 7, "scopes": ["main"] }), json!({ "key": "k", "scopes": "main" }), json!({ "key": "k", "scopes": [7] }), json!({ "key": "k", "scopes": ["main"], "alone": 0 }), json!({ "key": "k", "scopes": ["main"], "alone": "1d" }), json!({ "key": "k", "scopes": ["main"], "asks": "printer" }), json!({ "key": "k", "scopes": ["main"], "asks": ["a,b"] })] {
            assert!(said(odd.clone()).is_err(), "{odd}");
        }
        // One that asks nothing is kept, and told to others, as an earlier appd has it; and one that such an appd kept asks nothing.
        assert_eq!(json!(desk(None, &[])), json!({ "name": "desk", "key": "k", "scopes": ["main"] }));
        assert_eq!(serde_json::from_value::<Enrolled>(json!({ "name": "desk", "key": "k", "scopes": ["main"] })).unwrap(), desk(None, &[]));
    }

    #[test]
    fn what_a_node_did_in_a_scope_before_it_heard_that_it_was_taken_from_it_counts() {
        let day = 86_400_000;
        let node = |scopes: &[&str], alone: Option<u64>| Enrolled { name: "desk".into(), key: "k".into(), scopes: scopes.iter().map(|s| s.to_string()).collect(), alone, asks: vec![], left: BTreeMap::new() };
        assert_eq!(node(&["main"], None).after(None, 5, day), node(&["main"], None));
        // It goes on for as long as the last word is good that it may have been given: that is a day, or as long as was said for this one.
        let moved = node(&["annex"], None).after(Some(&node(&["main", "annex"], None)), 100, day);
        assert_eq!((moved.scopes.as_slice(), &moved.left), (["annex".to_string()].as_slice(), &BTreeMap::from([("main".to_string(), 100 + day)])));
        assert_eq!(node(&["annex"], None).after(Some(&node(&["main"], Some(8_000))), 100, day).left["main"], 8_100);
        assert_eq!((moved.worked_in(99 + day), moved.worked_in(100 + day)), (vec!["annex".to_string(), "main".into()], vec!["annex".to_string()]));
        // Enrolled again as it is, it has as long as it had; and one that it is given back it has not left.
        assert_eq!(node(&["annex"], None).after(Some(&moved), 700, day).left, moved.left);
        let back = node(&["main"], None).after(Some(&moved), 700, day);
        assert_eq!(back.left, BTreeMap::from([("annex".to_string(), 700 + day)]));
        // An earlier appd writes nothing of this, and reads one that has it.
        assert_eq!(json!(node(&["main"], None)), json!({ "name": "desk", "key": "k", "scopes": ["main"] }));
        // It is given nothing of a scope that it left.
        assert_eq!(place(true, Some(&moved)).unwrap().scopes, Some(vec!["annex".to_string()]));
    }

    #[test]
    fn of_two_copies_that_cross_on_the_way_the_newer_one_stays() {
        let at = |life: &str, n: u64| (life.to_string(), n);
        let had = |at: Option<Written>, turn: u64| Some(Taken { at, turn });
        // It never had one.
        assert!(newer(None, None, 0) && newer(None, Some(&at("a", 1)), 0));
        // The origin counted, and it does not matter which was asked for first.
        for asked in [0, 9] {
            assert!(newer(had(Some(at("a", 2)), 5).as_ref(), Some(&at("a", 3)), asked) && newer(had(Some(at("a", 2)), 5).as_ref(), Some(&at("a", 2)), asked));
            assert!(!newer(had(Some(at("a", 3)), 5).as_ref(), Some(&at("a", 2)), asked));
        }
        // It cannot say: one that was asked for since then is newer, and of any other nobody knows.
        for (before, now) in [(Some(at("a", 7)), Some(at("b", 1))), (Some(at("a", 7)), None), (None, Some(at("b", 1))), (None, None)] {
            assert!(newer(had(before.clone(), 5).as_ref(), now.as_ref(), 5), "{before:?} {now:?}");
            assert!(!newer(had(before.clone(), 5).as_ref(), now.as_ref(), 4), "{before:?} {now:?}");
        }
    }

    #[test]
    fn a_node_is_enrolled_only_if_the_operator_enrolled_it() {
        // Nobody enrolled it, and it does not say anybody did: it is somebody's own.
        let placed = |expects: bool, node: Option<&Enrolled>| place(expects, node).map(|holder| (holder.scopes, holder.asks));
        assert_eq!(placed(false, None).unwrap(), (None, vec![]));
        // It says it was enrolled, and was not.
        assert_eq!(placed(true, None).unwrap_err().status, 403);
        let node = Enrolled { name: "box".into(), key: "k".into(), scopes: vec!["store-001".into()], alone: None, asks: vec!["printer".into()], left: Default::default() };
        assert_eq!(placed(true, Some(&node)).unwrap(), (Some(vec!["store-001".to_string()]), vec!["printer".to_string()]));
        // What it does not ask for it is not given.
        assert_eq!(placed(false, Some(&node)).unwrap(), (None, vec![]));
    }

    #[test]
    fn an_enrolled_node_deals_with_the_enrolled_nodes_that_share_a_scope_with_it() {
        let node = |name: &str, scopes: &[&str]| Enrolled { name: name.into(), key: format!("key-{name}"), scopes: scopes.iter().map(|s| s.to_string()).collect(), alone: None, asks: vec![], left: Default::default() };
        let all = vec![node("a", &["store-001"]), node("b", &["store-001", "ecommerce"]), node("c", &["store-002"])];
        let mine = vec!["store-001".to_string()];
        assert_eq!(peers(Some(&mine), "key-a", &all).iter().map(|n| n.name.as_str()).collect::<Vec<_>>(), vec!["b"]);
        assert!(peers(None, "key-x", &all).is_empty());
        let p = Published::default();
        assert_ne!(listed(&p, &Holder::default(), &all), listed(&p, &Holder::default(), &all[..2]));
    }

    const HOUSE: &str = "floor/cap:house-device";

    /// Two scopes. "web": a board and pins that may be anywhere, a vault that stays at the
    /// origin, a teller that needs the vault, and a ledger that is for members only. "floor": a
    /// desk for the house's own devices that pins to the board, and something the composition
    /// holds back.
    fn published() -> Published {
        let house = || json!({ "when": [HOUSE] });
        let ep = |scope: &str, name: &str, may: Value, embed: Value, view: Value, provides: Value, entities: Value| {
            let mut ep = json!({
                "key": format!("{scope}/{name}#1"), "entry": format!("{scope}/{name}"), "scope": scope, "name": name, "family": format!("{scope}/{name}"), "arm": format!("{scope}/{name}"),
                "seq": 1, "state": "active", "artifact": { "name": name, "version": "1.0.0", "digest": format!("d-{name}") }, "config": { "of": name }, "view": view, "provides": provides, "entities": entities,
            });
            if may != embed { ep["held"] = json!("composition"); }
            if !may.is_null() { ep["may"] = may; }
            if !embed.is_null() { ep["embed"] = embed; }
            ep
        };
        let kind = |copy: Value| { let mut k = json!({ "schema": 1, "reads": [] }); if !copy.is_null() { k["copy"] = copy; } k };
        let board = json!({ "board": { "episode": "web/board#1", "entrypoint": "Board" } });
        let mut ledger = ep("web", "ledger", json!(true), json!(true), board.clone(), json!({ "books": { "entrypoint": "Books" } }), json!({ "entry": kind(json!(true)) }));
        ledger["when"] = json!(["web/cap:member"]);
        let all = [
            ep("web", "board", json!(true), json!(true), json!({ "books": { "episode": "web/ledger#1", "entrypoint": "Books" } }), json!({ "board": { "entrypoint": "Board" } }), json!({})),
            ep("web", "pins", json!(true), json!(true), board.clone(), json!({}), json!({ "pin": kind(json!("subject")), "theme": kind(json!(true)), "stock": kind(json!({ "when": ["web/cap:house-device"] })) })),
            ep("web", "vault", json!(null), json!(null), json!({}), json!({ "vault": { "entrypoint": "Vault" } }), json!({ "secret": kind(json!(null)) })),
            ep("web", "teller", json!(true), json!(true), json!({ "vault": { "episode": "web/vault#1", "entrypoint": "Vault" } }), json!({}), json!({ "slip": kind(json!({ "when": ["web/cap:house-device"] })) })),
            ledger,
            ep("floor", "desk", house(), house(), board.clone(), json!({}), json!({ "tally": kind(json!(null)) })),
            ep("floor", "idle", house(), json!(null), board, json!({}), json!({})),
        ];
        let episodes: serde_json::Map<String, Value> = all.into_iter().map(|ep| (ep["key"].as_str().unwrap().to_string(), ep)).collect();
        let route = |method: &str, path: &str, episode: &str, offline: Option<&str>| { let mut r = json!({ "method": method, "path": path, "episode": episode, "entrypoint": "E", "phase": "service", "open": false }); if let Some(o) = offline { r["offline"] = json!(o); } r };
        let note = |owner: &str, id: &str| json!({ "owner": owner, "op": "note", "id": id, "data": {}, "handler": "Note", "episode": format!("{owner}#1"), "phase": "offer" });
        // Only said, never asked for: a page's address.
        let page = |owner: &str, id: &str| json!({ "owner": owner, "op": "page", "id": id, "data": {}, "handler": null, "episode": format!("{owner}#1"), "phase": "offer" });
        let mut on_books = note("web/pins", "on-books");
        on_books["refers"] = json!([{ "field": "page", "op": "page", "id": "books" }]);
        serde_json::from_value(json!({
            "episodes": episodes,
            "routes": {
                "web": [route("GET", "/board", "web/board#1", None), route("POST", "/pins", "web/pins#1", Some("queue")), route("GET", "/vault", "web/vault#1", None), route("POST", "/teller", "web/teller#1", Some("never")), route("GET", "/ledger", "web/ledger#1", None)],
                "floor": [route("GET", "/desk", "floor/desk#1", None)],
            },
            "tables": { "web/cap:board": [note("floor/desk", "b"), page("floor/desk", "desk"), note("floor/idle", "c"), note("web/pins", "a"), page("web/ledger", "books"), on_books], "web/cap:books": [note("web/pins", "in-the-books")] },
            "splits": { "web/ledger": [] }, "generation": 7, "grace": {},
        })).unwrap()
    }

    fn holder(scopes: Option<&[&str]>, held: &[&str]) -> Holder {
        let mut out = Holder { scopes: scopes.map(|s| s.iter().map(|s| s.to_string()).collect()), held: Held::new(), asks: vec![] };
        for key in held {
            out.held.entry(key.split_once('/').unwrap().0.to_string()).or_default().push(key.to_string());
        }
        out
    }

    fn lacks(list: &[Lack]) -> Vec<String> {
        list.iter().map(|l| format!("{}/{} {}: {}", l.scope, l.component, l.what, l.why)).collect()
    }

    #[test]
    fn somebodys_own_node_holds_what_may_be_anywhere_in_every_scope() {
        let held = holding(&published(), &holder(None, &[]));
        let here = |scope: &str, name: &str| held.parts[scope][name].here;
        assert!(here("web", "board") && here("web", "pins") && here("web", "teller"));
        assert!(!here("web", "vault") && !here("floor", "desk") && !here("floor", "idle") && !here("web", "ledger"));
        assert_eq!(held.parts["web"]["vault"].why.as_deref(), Some("its team does not say it may be embedded"));
        assert_eq!(held.parts["floor"]["desk"].why.as_deref(), Some("it is embedded only where \"house-device\" holds"));
        assert_eq!(held.parts["floor"]["idle"].why.as_deref(), Some("the composition holds it back"));
        assert_eq!(held.parts["web"]["ledger"].why.as_deref(), Some("it is used only where \"member\" holds"));
        assert_eq!(held.parts["web"]["board"], Part { artifact: "board@1.0.0".into(), when: vec![], may: Some(Allow::Plain(true)), embed: Some(Allow::Plain(true)), here: true, why: None });
        assert_eq!(held.parts["floor"]["desk"].embed, Some(Allow::When { when: vec!["house-device".into()] }));
        // What runs there and needs something that does not, or keeps what such a node is not given.
        assert_eq!(lacks(&held.without), vec![
            "web/board \"books\": web/ledger does not run here: it is used only where \"member\" holds",
            "web/pins its \"stock\": its team gives a copy of it only where \"house-device\" holds",
            "web/teller \"vault\": web/vault does not run here: its team does not say it may be embedded",
            "web/teller its \"slip\": its team gives a copy of it only where \"house-device\" holds",
        ]);
        // What components that are not there pinned to the board that is. A page is only said,
        // and stays.
        assert_eq!(lacks(&held.left_out), vec![
            "floor/desk on \"board\": note \"b\": it is embedded only where \"house-device\" holds",
            "floor/idle on \"board\": note \"c\": the composition holds it back",
        ]);
        // The board answers; the pin is kept; the vault, the desk, the ledger, and what never
        // answers alone, are refused.
        assert_eq!(held.addresses, Addresses { alone: 1, kept: 1, refused: 4 });
    }

    #[test]
    fn an_enrolled_node_holds_what_is_embedded_in_the_scopes_it_was_enrolled_for() {
        let held = holding(&published(), &holder(Some(&["floor"]), &[HOUSE]));
        assert_eq!(held.holds, ["house-device"]);
        assert!(held.parts["floor"]["desk"].here);
        // The board may be anywhere: this node does not hold its scope.
        assert_eq!(held.parts["web"]["board"].why.as_deref(), Some("this node does not hold \"web\""));
        assert_eq!(held.parts["floor"]["idle"].why.as_deref(), Some("the composition holds it back"));
        assert_eq!(lacks(&held.without), vec![
            "floor/desk \"board\": web/board does not run here: this node does not hold \"web\"",
            "floor/desk its \"tally\": its team gives no node a copy of it",
        ]);
        assert!(held.left_out.is_empty());
        assert_eq!(held.addresses, Addresses { alone: 1, kept: 1, refused: 4 });

        // Enrolled for both, it has everything that may be anywhere too, its copy of a slip, and
        // the ledger: who will ask for that while it is cut off is asked then.
        let held = holding(&published(), &holder(Some(&["floor", "web"]), &[HOUSE, "web/cap:house-device"]));
        assert!(["board", "teller", "pins", "ledger"].iter().all(|name| held.parts["web"][*name].here));
        assert_eq!(lacks(&held.without), vec![
            "floor/desk its \"tally\": its team gives no node a copy of it",
            "web/teller \"vault\": web/vault does not run here: its team does not say it may be embedded",
        ]);
        assert_eq!(lacks(&held.left_out), vec!["floor/idle on \"board\": note \"c\": the composition holds it back"]);
        assert_eq!(held.addresses, Addresses { alone: 3, kept: 1, refused: 2 });

        // Enrolled, and the application says it is not one of the house's: that is not the same.
        let held = holding(&published(), &holder(Some(&["floor"]), &[]));
        assert_eq!(held.parts["floor"]["desk"].why.as_deref(), Some("it is embedded only where \"house-device\" holds"));
    }

    fn sent(p: &Published, holder: &Holder) -> Value {
        serde_json::from_str(&bundle(p, "app", holder, &Value::Null, &[], &[], "seal").payload).unwrap()
    }

    #[test]
    fn somebodys_own_node_is_never_told_of_what_they_may_not_use() {
        let p = published();
        let stranger = holder(None, &[]);
        assert_eq!(wanted(&p, &stranger, true), ["d-board", "d-pins", "d-teller"]);
        let said = sent(&p, &stranger);
        // Not by name, address, registration, or by what others use of it or wait for from it.
        for trace in ["ledger", "web/cap:books", "Books", "member", "on-books", "in-the-books"] {
            assert!(!said.to_string().contains(trace), "it says {trace}");
        }
        // The board uses it: that there was something is left, so that it is refused and not lost.
        assert_eq!(said["snapshot"]["episodes"]["web/board#1"]["view"]["books"], json!({ "episode": "", "entrypoint": "" }));
        // What it may know of and is not given, it is told of without its configuration.
        assert_eq!(said["snapshot"]["episodes"]["web/vault#1"]["config"], Value::Null);
        assert_eq!(said["snapshot"]["episodes"]["web/board#1"]["config"], json!({ "of": "board" }));

        // Once a member is signed in on it, it is given the ledger, and knows it is another list.
        let member = holder(None, &["web/cap:member"]);
        assert_eq!(wanted(&p, &member, true), ["d-board", "d-ledger", "d-pins", "d-teller"]);
        let said = sent(&p, &member);
        assert_eq!(said["snapshot"]["episodes"]["web/board#1"]["view"]["books"]["episode"], json!("web/ledger#1"));
        assert_eq!(said["snapshot"]["tables"]["web/cap:board"].as_array().unwrap().len(), 6);
        assert_ne!(listed(&p, &member, &[]), listed(&p, &stranger, &[]));
        assert_eq!(said["listed"], json!(listed(&p, &member, &[])));
    }

    #[test]
    fn a_node_is_told_the_name_of_a_system_outside_and_never_its_key() {
        let (mut p, enrolled) = (published(), holder(Some(&["web"]), &[HOUSE, "web/cap:house-device"]));
        let (before, stranger) = (listed(&p, &enrolled, &[]), holder(None, &[]));
        // As one was applied before a key that is written out was refused.
        let to = json!({ "url": "https://pay.example", "key": "sk_written_out", "headers": { "x-api-key": "k_written_out" } });
        p.snapshot.episodes.get_mut("web/board#1").unwrap().config = json!({ "of": "board", "outside": { "provider": to } });
        for whose in [&enrolled, &stranger] {
            let said = sent(&p, whose);
            assert_eq!(said["snapshot"]["episodes"]["web/board#1"]["config"], json!({ "of": "board", "outside": { "provider": {} } }));
            assert!(!said.to_string().contains("written_out") && !said.to_string().contains("pay.example"));
        }
        // And one that was told more by an earlier appd asks for it anew, though the composition is the same.
        assert_ne!(listed(&p, &enrolled, &[]), before);
    }

    #[test]
    fn a_node_is_told_where_a_system_is_only_if_it_may_ask_it() {
        let mut p = published();
        let to = json!({ "url": "https://weather.example", "publicKey": "pk_1", "auth": "x-key", "headers": { "x-of": "library" }, "note": "not for anybody", "embed": { "when": ["house-device"] } });
        let printer = json!({ "idempotent": true });
        let board = p.snapshot.episodes.get_mut("web/board#1").unwrap();
        board.config = json!({ "of": "board", "outside": { "weather": to, "printer": printer, "pay": { "url": "https://pay.example", "idempotent": true }, "near": { "url": "https://far.example", "embed": { "url": "http://near.local" } } } });
        board.outside = serde_json::from_value(json!({ "weather": { "when": ["web/cap:house-device"] }, "near": true })).unwrap();
        let told = |whose: &Holder| sent(&p, whose)["snapshot"]["episodes"]["web/board#1"]["config"]["outside"].clone();
        let near = json!({ "url": "http://near.local" });
        assert_eq!(told(&holder(None, &[])), json!({ "weather": {}, "printer": {}, "pay": {}, "near": near }));
        let house = Holder { asks: vec!["printer".into(), "pay".into()], ..holder(Some(&["web"]), &["web/cap:house-device"]) };
        assert_eq!(told(&house), json!({
            "weather": { "url": "https://weather.example", "publicKey": "pk_1", "auth": "x-key", "headers": { "x-of": "library" } },
            // It has addresses of its own for these two. The origin has one of the second as well.
            "printer": { "asks": true, "idempotent": true }, "pay": { "asks": true, "idempotent": true, "origin": true }, "near": near,
        }));
        // Somebody's own device is enrolled for nothing, whatever it says.
        assert_eq!(told(&Holder { scopes: None, ..house.clone() })["printer"], json!({}));
        // It is told anew when it is to ask another, and which conditions hold is asked for this too.
        assert_ne!(listed(&p, &house, &[]), listed(&p, &Holder { asks: vec!["printer".into()], ..house.clone() }, &[]));
        assert_ne!(listed(&p, &holder(Some(&["web"]), &["web/cap:house-device"]), &[]), listed(&p, &holder(Some(&["web"]), &[]), &[]));
        assert!(of_nodes(&p, "web").contains("web/cap:house-device"));
    }

    #[test]
    fn a_component_with_keys_is_given_only_to_a_machine_that_asks_each_of_these_systems_by_itself() {
        let mut p = published();
        let vault = p.snapshot.episodes.get_mut("web/vault#1").unwrap();
        vault.config = json!({ "outside": { "pay": { "url": "https://pay.example", "key": { "$secret": "pay/key" } }, "books": { "url": "https://books.example" } } });
        (vault.may, vault.held) = (Some(Allow::Plain(true)), Some("secret".into()));
        vault.keyed = serde_json::from_value(json!({ "embed": { "when": ["web/cap:house-device"] }, "systems": ["pay"] })).unwrap();
        let of = |scopes: Option<&[&str]>, held: &[&str], asks: &[&str]| Holder { asks: asks.iter().map(|one| one.to_string()).collect(), ..holder(scopes, held) };
        let house = "web/cap:house-device";
        let has = |whose: &Holder| wanted(&p, whose, true).contains(&"d-vault".to_string());
        let server = of(Some(&["web"]), &[house], &["pay"]);
        assert!(has(&server));
        // Not one that asks something else, not one for which its conditions do not hold, and never somebody's own device.
        for other in [of(Some(&["web"]), &[house], &["books"]), of(Some(&["web"]), &[], &["pay"]), of(Some(&["floor"]), &[house], &["pay"]), of(None, &[house], &["pay"])] {
            assert!(!has(&other), "{other:?}");
            let said = sent(&p, &other);
            assert!(!said.to_string().contains("pay.example") && !said.to_string().contains("$secret"), "{said}");
        }
        // What the server is told has no address and no key in it either, and not what the key is called. It knows by itself that the component runs there.
        let said = sent(&p, &server)["snapshot"]["episodes"]["web/vault#1"].clone();
        assert_eq!(said["config"], json!({ "outside": { "pay": { "asks": true, "origin": true }, "books": {} } }));
        assert_eq!((&said["embed"], &said["keyed"]), (&json!({ "when": [house] }), &Value::Null));
        assert!(embedded(&serde_json::from_value(said).unwrap(), &holder(Some(&["web"]), &[house])));
        let why = |whose: &Holder| holding(&p, whose).parts["web"]["vault"].why.clone().unwrap_or_default();
        assert_eq!(why(&server), "");
        assert_eq!(why(&of(None, &[house], &[])), "it asks \"pay\" with a key, and a key never leaves the origin: it runs only where a server was enrolled to ask that by itself");
        assert_eq!(why(&of(Some(&["web"]), &[], &["pay"])), "it is embedded only where \"house-device\" holds");
    }

    #[test]
    fn the_files_of_a_web_app_go_only_to_a_node_that_hands_out_pages() {
        let mut p = published();
        p.snapshot.episodes.get_mut("web/board#1").unwrap().web = serde_json::from_value(json!({ "name": "site", "version": "1.0.0", "digest": "d-site" })).unwrap();
        let anyone = holder(None, &[]);
        assert_eq!(wanted(&p, &anyone, true), ["d-board", "d-pins", "d-site", "d-teller"]);
        assert_eq!(wanted(&p, &anyone, false), ["d-board", "d-pins", "d-teller"]);
    }

    #[test]
    fn an_enrolled_node_is_given_what_somebody_may_need_before_they_sign_in() {
        let p = published();
        let web = holder(Some(&["web"]), &["web/cap:house-device"]);
        assert_eq!(wanted(&p, &web, true), ["d-board", "d-ledger", "d-pins", "d-teller"]);
        assert_eq!(sent(&p, &web)["held"], json!({ "web": ["web/cap:house-device"] }));
        // Who is signed in on it changes nothing of what it is sent.
        let member = holder(Some(&["web"]), &["web/cap:house-device", "web/cap:member"]);
        assert_eq!(sent(&p, &member), sent(&p, &web));
        // It knows of nothing in other scopes that whoever is on it may not use.
        let floor = holder(Some(&["floor"]), &[HOUSE]);
        assert!(!sent(&p, &floor).to_string().contains("ledger"));
    }

    #[test]
    fn a_copy_is_held_where_the_team_that_owns_the_kind_said_and_nowhere_it_said_nothing() {
        let p = published();
        let names: Vec<String> = ["web/pin/ada", "web/pin/bo", "web/theme/dark", "web/stock/7", "web/secret/x", "web/entry/1", "floor/tally/1", "web/ghost/1"].iter().map(|n| format!("app/{n}")).collect();
        let allowed = |holder: &Holder| copies(&p, "app", holder, &["ada".to_string()], &names).allowed.into_iter().map(|c| c.name[4..].to_string()).collect::<Vec<_>>();
        // Somebody's own: what is theirs and what may be anywhere. Not a ledger they know nothing
        // of, though its team lets its entries be anywhere: they asked for it by name.
        assert_eq!(allowed(&holder(None, &[])), ["web/pin/ada", "web/theme/dark"]);
        assert_eq!(allowed(&holder(None, &["web/cap:member"])), ["web/entry/1", "web/pin/ada", "web/theme/dark"]);
        // An enrolled one: everybody's, in its scopes, and what its conditions hold for.
        assert_eq!(allowed(&holder(Some(&["web"]), &["web/cap:house-device"])), ["web/entry/1", "web/pin/ada", "web/pin/bo", "web/stock/7", "web/theme/dark"]);
        assert_eq!(allowed(&holder(Some(&["web"]), &[])), ["web/entry/1", "web/pin/ada", "web/pin/bo", "web/theme/dark"]);
        assert!(allowed(&holder(Some(&["floor"]), &[HOUSE])).is_empty());
        // The same for one that begins there.
        assert!(!begins(None, &Held::new(), "web"));
        assert!(begins(Some(&Allow::Plain(true)), &Held::new(), "web"));
        let here = Allow::When { when: vec!["web/cap:house-device".into()] };
        assert!(!begins(Some(&here), &Held::new(), "web"));
        assert!(begins(Some(&here), &holder(None, &["web/cap:house-device"]).held, "web"));
    }

    #[test]
    fn a_node_signs_all_of_what_it_asks_and_not_long_ago() {
        let key = sign::Key::from_seed([3; 32]);
        let signature = key.sign(&sign::node_message(1_000_000, "POST", "/app/_edge/bundle?have=1", b"{}"));
        let asked = NodeAsked { key: key.public(), time: 1_000_000, method: "POST".into(), path: "/app/_edge/bundle?have=1".into(), body: "{}".into(), signature };
        assert!(signed(&asked, 1_000_500));
        assert!(!signed(&asked, 1_000_000 + 6 * 60_000));
        assert!(!signed(&NodeAsked { path: "/app/_edge/bundle?have=2".into(), ..asked.clone() }, 1_000_500));
        assert!(!signed(&NodeAsked { body: "{\"sessions\":{}}".into(), ..asked.clone() }, 1_000_500));
        assert!(!signed(&NodeAsked { method: "GET".into(), ..asked.clone() }, 1_000_500));
        assert!(!signed(&NodeAsked { key: String::new(), ..asked }, 1_000_500));
    }
}
