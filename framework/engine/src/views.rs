//! Read-only projections of the engine state.
//!
//!  snapshot_of   what the data path needs: who serves which route, who provides what to whom.
//!  structure_of  the observable structure, with every history-dependent detail (fiber numbers,
//!                episodes, sequence numbers) left out. Two compositions are observationally
//!                equivalent when their structures are equal.
//!  status_of     everything, for operators and debugging.
use crate::audience::{Arm, Splits};
use crate::calculus as calc;
use crate::desired::{effective_entries, pinned, quiet, settled, stable, supported};
use crate::types::*;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};
use ts_rs::TS;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct Target {
    pub episode: String,
    pub entrypoint: String,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct Provides {
    pub entrypoint: String,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct EntityKind {
    pub schema: u32,
    pub reads: Vec<u32>,
    /// See [`EntityDecl::copy`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub copy: Option<Copying>,
    /// See [`EntityDecl::owner`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub owner: Option<String>,
    /// See [`EntityDecl::begin`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub begin: Option<Allow>,
    /// See [`EntityDecl::merge`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub merge: Option<BTreeMap<String, String>>,
    /// See [`EntityDecl::keep`]. In seconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub keep: Option<u32>,
    /// See [`EntityDecl::after`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub after: Option<Afterwards>,
}

/// A component whose configuration names keys, and only for systems outside. A machine that the operator enrolled to ask all of these
/// has keys of its own for them, so it may run it. (An appd that does not know this leaves the component at the origin.)
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct Keyed {
    /// What must hold for that machine besides.
    pub embed: Allow,
    pub systems: Vec<String>,
}

/// One installed fiber's current episode, as the data path sees it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct EpisodeView {
    pub key: String,
    pub entry: String,
    pub scope: String,
    pub name: String,
    /// The component this fiber is, is a variant of, or was installed under: "scope/name".
    pub family: String,
    /// Which variant of that component: the entry of the fiber itself, or of its outermost parent.
    pub arm: String,
    /// Episode sequence number; a fencing token for the entity kinds this episode owns.
    pub seq: u64,
    /// Active, or unloading: on its way out but still serving.
    pub state: Lifecycle,
    pub artifact: ArtifactRef,
    pub config: Json,
    /// capability name -> the episode providing it to this one, and the entrypoint to call.
    pub view: BTreeMap<String, Target>,
    /// What it could use and goes without, since nobody offers it: see [`crate::Manifest::optional`].
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub without: Vec<String>,
    pub provides: BTreeMap<String, Provides>,
    pub entities: BTreeMap<String, EntityKind>,
    /// The keys of the conditions that must hold each time it is used: see [`Manifest::when`].
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub when: Vec<String>,
    /// Whether it is embedded: `true`, on any device; with conditions (by key), on one they
    /// hold for. Left out: on none. See [`crate::desired::Embedding`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub embed: Option<Allow>,
    /// What it may take of the machine for one request.
    #[serde(default)]
    pub limits: Share,
    /// What its team says of that: see [`Manifest::embed`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub may: Option<Allow>,
    /// Why it is embedded on less than its team says: "composition" (the composition holds it
    /// back), "secret" (its configuration names one, and a secret never leaves the origin), or "key" (something in it looks like one, written out).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub held: Option<String>,
    /// Where it is embedded all the same, if it is held back for a secret.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub keyed: Option<Keyed>,
    /// The systems outside that devices may ask by themselves: name -> on which ([`crate::off_origin`]).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub outside: BTreeMap<String, Allow>,
    /// The files a browser is given at its addresses: see [`crate::EntrySpec::web`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub web: Option<ArtifactRef>,
    /// The numbers this component hands out in order: name -> how many an enrolled node is
    /// given at a time. See [`Manifest::sequences`].
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub sequences: BTreeMap<String, u32>,
    /// What it counts: name -> what that is. See [`Manifest::counts`].
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub counts: BTreeMap<String, String>,
    /// What is run of it with nobody asking. See [`Manifest::every`].
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub every: BTreeMap<String, Wake>,
    /// A secret that its own configuration names was changed since it was installed: the number of that change. Whoever keeps the
    /// configuration with its secrets in makes it anew when this is higher. The host puts it here, the engine knows of none (ADR 160).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub renewed: Option<u64>,
}

/// One entry naming another of the same table: see [`Operation::refers`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct Reference {
    /// The field of the entry's data that names it.
    pub field: String,
    pub op: String,
    pub id: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct TableEntry {
    pub owner: String,
    pub op: String,
    pub id: String,
    pub data: Json,
    pub handler: Option<String>,
    pub episode: String,
    pub phase: Phase,
    /// The entries this one refers to. It waits while any of them is not there for whoever asks.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub refers: Vec<Reference>,
}

/// The entries an entry's data names, as its operation says which fields do.
pub fn references(operation: Option<&Operation>, data: &Json) -> Vec<Reference> {
    operation.into_iter().flat_map(|o| &o.refers)
        .filter_map(|(field, op)| data.get(field).and_then(Json::as_str).filter(|id| !id.is_empty()).map(|id| Reference { field: field.clone(), op: op.clone(), id: id.to_string() }))
        .collect()
}

/// What each entry of one table still waits for, given the others: each is an operation, an
/// id and what it refers to. An entry is there when everything it refers to is there, so one
/// that refers to a waiting entry waits too, and entries that only refer to each other all do.
/// Nothing here depends on the order the entries are in.
pub fn unanswered(entries: &[(&str, &str, &[Reference])]) -> Vec<Vec<Reference>> {
    let mut there = vec![false; entries.len()];
    let answered = |there: &[bool], r: &Reference| entries.iter().zip(there).any(|((op, id, _), there)| *there && *op == r.op && *id == r.id);
    loop {
        let arrived: Vec<usize> = (0..entries.len()).filter(|i| !there[*i] && entries[*i].2.iter().all(|r| answered(&there, r))).collect();
        if arrived.is_empty() {
            break;
        }
        for i in arrived {
            there[i] = true;
        }
    }
    entries.iter().zip(&there).map(|((_, _, refers), here)| if *here { Vec::new() } else { refers.iter().filter(|r| !answered(&there, r)).cloned().collect() }).collect()
}

/// The operations of the capability at a key, as whoever provides it now declares them.
fn operations_at<'a>(state: &'a State, key: &str) -> Option<&'a BTreeMap<String, Operation>> {
    let mut providers: Vec<&Fiber> = state.fibers.values().filter(|f| serving(f) && f.provides.iter().any(|p| p.kind == Kind::Cap && p.key == key)).collect();
    providers.sort_by_key(|f| f.state != Lifecycle::Active);
    providers.first().and_then(|f| f.provides.iter().find(|p| p.key == key)).and_then(|p| p.operations.as_ref())
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct RouteEntry {
    pub method: String,
    pub path: String,
    pub episode: String,
    pub entrypoint: String,
    pub phase: Phase,
    /// See [`Route::open`].
    pub open: bool,
    /// See [`Route::offline`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub offline: Option<String>,
    /// See [`Route::presented`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub presented: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
pub struct Snapshot {
    pub episodes: BTreeMap<String, EpisodeView>,
    /// scope -> routes, most specific first.
    pub routes: BTreeMap<String, Vec<RouteEntry>>,
    /// capability key -> entries registered with it.
    pub tables: BTreeMap<String, Vec<TableEntry>>,
    /// The components that do not run the same way for every request, and their arms. A
    /// component that is not here is one fiber, reached by everyone.
    pub splits: Splits,
    /// How many answers that go on may be open.
    #[serde(default)]
    pub follows: Room,
}

pub fn episode_view_of(state: &State, f: &Fiber) -> EpisodeView {
    let (mut view, mut without) = (BTreeMap::new(), Vec::new());
    for r in &f.requires {
        let provider = f.view.as_ref().and_then(|v| v.get(&r.key)).and_then(|id| state.fibers.get(id));
        if let Some(provider) = provider {
            let entrypoint = provider.provides.iter().find(|p| p.key == r.key).and_then(|p| p.entrypoint.clone()).unwrap_or_default();
            view.insert(r.name.clone(), Target { episode: calc::episode_key(provider), entrypoint });
        } else if r.optional {
            without.push(r.name.clone());
        }
    }
    let mut provides = BTreeMap::new();
    let mut entities = BTreeMap::new();
    let mut sequences = BTreeMap::new();
    for p in &f.provides {
        match p.kind {
            Kind::Cap => {
                provides.insert(p.name.clone(), Provides { entrypoint: p.entrypoint.clone().unwrap_or_default() });
            }
            Kind::Entity => {
                entities.insert(p.name.clone(), EntityKind { schema: p.schema.unwrap_or(1), reads: p.reads.clone().unwrap_or_default(), copy: p.copy.clone(), owner: p.owner.clone(), begin: p.begin.clone(), merge: p.merge.clone(), keep: p.keep, after: p.after.clone() });
            }
            Kind::Sequence => {
                sequences.insert(p.name.clone(), p.lease.unwrap_or(0));
            }
            Kind::Route | Kind::Claim => {}
        }
    }
    EpisodeView {
        key: calc::episode_key(f), entry: f.entry.clone(), scope: f.scope.clone(), name: f.name.clone(),
        family: calc::family_of(calc::root_of(&f.entry)), arm: calc::root_of(&f.entry).to_string(), seq: f.episode.unwrap_or(0),
        state: if f.state == Lifecycle::Active { Lifecycle::Active } else { Lifecycle::Unloading }, artifact: f.artifact.clone(), config: f.config.clone(), view, without, provides, entities, when: f.when.clone(), embed: None, may: None, held: None, keyed: None, outside: BTreeMap::new(), limits: Share::default(), web: None, sequences, counts: f.counts.clone(), every: f.every.clone(), renewed: None,
    }
}

fn serving(f: &Fiber) -> bool {
    matches!(f.state, Lifecycle::Active | Lifecycle::Unloading)
}

/// How much of an address a route's path fixes: the parts that are not parameters, and then
/// whether it is one address or everything under one. A request goes to the route that fixes
/// most of it.
fn specificity(path: &str) -> (usize, bool) {
    (path.split('/').filter(|s| !s.is_empty() && !s.starts_with(':') && *s != "*").count(), !calc::wild(path))
}

/// An offer is withdrawn the moment its component starts leaving; a route can be one.
fn withdrawn(f: &Fiber, p: &Provision) -> bool {
    f.state != Lifecycle::Active && p.phase == Some(Phase::Offer)
}

/// The components that run in more than one arm, or for an audience only, with the arms that
/// are serving now. An arm's audience is read from the desired composition, not from the fiber.
fn splits_of(state: &State) -> Res<Splits> {
    let entries = effective_entries(&state.desired)?;
    let mut splits = Splits::new();
    for f in state.fibers.values().filter(|f| serving(f) && f.parent.is_none()) {
        let leaving = f.retired || f.state != Lifecycle::Active;
        let audience = if leaving { None } else { entries.get(&f.entry).and_then(|e| e.spec.audience.clone()) };
        splits.entry(calc::family_of(&f.entry)).or_default().push(Arm { entry: f.entry.clone(), audience, leaving });
    }
    for (family, arms) in splits.iter_mut() {
        // The order they are tried in: variants by name, then the component itself; what is
        // leaving comes last and is tried for nobody.
        arms.sort_by(|a, b| (a.leaving, a.entry == *family, &a.entry).cmp(&(b.leaving, b.entry == *family, &b.entry)));
    }
    splits.retain(|_, arms| arms.len() > 1 || arms.iter().any(|a| a.audience.is_some()));
    Ok(splits)
}

pub fn snapshot_of(state: &State) -> Res<Snapshot> {
    let mut snap = Snapshot { splits: splits_of(state)?, follows: state.desired.follows.into(), ..Default::default() };
    let placed = effective_entries(&state.desired)?;
    for f in state.fibers.values().filter(|f| serving(f)) {
        for p in f.provides.iter().filter(|p| p.kind == Kind::Route && !withdrawn(f, p)) {
            snap.routes.entry(f.scope.clone()).or_default().push(RouteEntry {
                method: p.method.clone().unwrap_or_default(), path: p.path.clone().unwrap_or_default(), episode: calc::episode_key(f), entrypoint: p.entrypoint.clone().unwrap_or_default(),
                phase: p.phase.unwrap_or(Phase::Service),
                open: p.open.unwrap_or(false),
                offline: p.offline.clone(),
                presented: p.presented.clone(),
            });
        }
        // Where a component is embedded is read from the desired composition, as an audience is.
        // What a component installed itself runs at the origin only.
        let mut view = episode_view_of(state, f);
        if let Some(e) = placed.get(&f.entry).filter(|_| !f.retired) {
            let embed = e.embed.clone();
            (view.embed, view.may, view.held, view.keyed) = (embed.does, embed.may, embed.held.map(str::to_string), embed.keyed);
            view.outside = e.outside.clone();
            view.web = e.spec.web.clone();
        }
        // What a component installed itself may take as much as it may.
        view.limits = placed.get(calc::root_of(&f.entry)).and_then(|e| e.spec.limits).into();
        snap.episodes.insert(calc::episode_key(f), view);
    }
    for routes in snap.routes.values_mut() {
        routes.sort_by(|a, b| specificity(&b.path).cmp(&specificity(&a.path)).then_with(|| a.path.cmp(&b.path)).then_with(|| a.method.cmp(&b.method)));
    }
    for e in &state.effects {
        let Some(owner) = state.fibers.get(&e.fiber).filter(|f| serving(f)) else { continue };
        snap.tables.entry(e.key.clone()).or_default().push(TableEntry {
            owner: owner.entry.clone(), op: e.op.clone(), id: e.id.clone(), data: e.data.clone(), handler: e.handler.clone(), episode: calc::episode_key(owner), phase: e.phase,
            refers: references(operations_at(state, &e.key).and_then(|ops| ops.get(&e.op)), &e.data),
        });
    }
    // A table is a set of entries, each its owner's. The order it is read in is by owner and id,
    // never by when the entries arrived: arrival order is history, and must not be observable.
    for table in snap.tables.values_mut() {
        table.sort_by(|a, b| a.owner.cmp(&b.owner).then_with(|| a.op.cmp(&b.op)).then_with(|| a.id.cmp(&b.id)));
    }
    Ok(snap)
}

fn status_of_fiber(state: &State, f: &Fiber, support: &BTreeSet<String>) -> &'static str {
    match f.state {
        Lifecycle::Active => "active",
        Lifecycle::Unloading if pinned(state, f, support) => "draining",
        Lifecycle::Unloading | Lifecycle::Reloading => "changing",
        Lifecycle::Inactive if calc::failed(state, f) => "failed",
        Lifecycle::Inactive => "pending",
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ComponentView {
    pub artifact: String,
    pub digest: String,
    pub config: Json,
    /// Who it is offered to, when that is not everyone.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub audience: Option<Audience>,
    /// The files a browser is given at its addresses, "name@1.0.0".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub web: Option<String>,
    pub status: &'static str,
    pub depends_on: BTreeMap<String, String>,
    pub waiting_for: Vec<String>,
}
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
pub struct CapabilityView {
    pub version: String,
    pub provider: String,
    /// See [`Provided::implements`].
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub implements: BTreeMap<String, Json>,
}
/// An entry with one owner: who holds it.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
pub struct ClaimView {
    pub provider: String,
}
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
pub struct RouteView {
    pub provider: String,
    pub entrypoint: String,
}
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
pub struct EntityView {
    pub provider: String,
}
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct RegistrationView {
    pub owner: String,
    pub op: String,
    pub id: String,
    pub data: Json,
    pub handler: Option<String>,
    pub phase: Phase,
    /// The entries this one refers to that are not there: it waits for them, and until they
    /// come it is not listed to the provider. See [`Operation::refers`].
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub waiting_for: Vec<Reference>,
}

/// The observable structure of a composition. Contains no fiber ids, episodes or sequence
/// numbers, so it compares equal across different histories that reach the same composition.
#[derive(Clone, Debug, Default, PartialEq, Serialize, TS)]
pub struct Structure {
    pub components: BTreeMap<String, ComponentView>,
    pub capabilities: BTreeMap<String, CapabilityView>,
    pub routes: BTreeMap<String, RouteView>,
    pub entities: BTreeMap<String, EntityView>,
    pub registrations: BTreeMap<String, Vec<RegistrationView>>,
    /// The entries that have one owner, by key, and who holds each.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub claims: BTreeMap<String, ClaimView>,
}

/// One fiber per entry: the one the composition asks for, or failing that one that has been
/// retired but is still installed (it is draining, and still part of what the application is).
fn representatives(state: &State) -> BTreeMap<&str, &Fiber> {
    let mut by_entry: BTreeMap<&str, &Fiber> = BTreeMap::new();
    for f in state.fibers.values() {
        if f.retired && f.state == Lifecycle::Inactive {
            continue;
        }
        if by_entry.get(f.entry.as_str()).is_none_or(|seen| seen.retired && !f.retired) {
            by_entry.insert(&f.entry, f);
        }
    }
    by_entry
}

pub fn structure_of(state: &State) -> Res<Structure> {
    let support = supported(state)?;
    let entries = effective_entries(&state.desired)?;
    let mut s = Structure::default();
    for f in representatives(state).into_values() {
        let mut depends_on = BTreeMap::new();
        for r in &f.requires {
            if let Some(provider) = f.view.as_ref().and_then(|v| v.get(&r.key)).and_then(|id| state.fibers.get(id)) {
                depends_on.insert(r.name.clone(), provider.entry.clone());
            }
        }
        let status = status_of_fiber(state, f, &support);
        let waiting_for = if status == "pending" {
            calc::unmet(state, f).into_iter().map(|u| match u.found {
                Some(found) => format!("{} ({}, found {})", u.name, u.range, found),
                None => u.name,
            }).collect()
        } else {
            Vec::new()
        };
        let entry = entries.get(&f.entry).filter(|_| !f.retired);
        let (audience, web) = (entry.and_then(|e| e.spec.audience.clone()), entry.and_then(|e| e.spec.web.as_ref()).map(|web| format!("{}@{}", web.name, web.version)));
        s.components.insert(f.entry.clone(), ComponentView {
            artifact: format!("{}@{}", f.artifact.name, f.artifact.version), digest: f.artifact.digest.clone(), config: f.config.clone(), audience, web, status, depends_on, waiting_for,
        });
        if !serving(f) {
            continue;
        }
        // A route or entity kind that variants share is listed once per variant holding it.
        let held = |key: &str| match calc::arm_of(&f.entry).1 {
            Some(variant) => format!("{key}~{variant}"),
            None => key.to_string(),
        };
        for p in &f.provides {
            match p.kind {
                Kind::Cap if f.state == Lifecycle::Active => {
                    s.capabilities.insert(p.key.clone(), CapabilityView { version: p.version.clone().unwrap_or_default(), provider: f.entry.clone(), implements: p.implements.clone().unwrap_or_default() });
                }
                Kind::Cap => {}
                Kind::Route if withdrawn(f, p) => {}
                Kind::Route => {
                    s.routes.insert(held(&p.key), RouteView { provider: f.entry.clone(), entrypoint: p.entrypoint.clone().unwrap_or_default() });
                }
                Kind::Entity => {
                    s.entities.insert(held(&p.key), EntityView { provider: f.entry.clone() });
                }
                // Who hands out a scope's numbers is not part of its observable structure:
                // the numbers themselves are, and they are stored state.
                Kind::Sequence => {}
                Kind::Claim => {
                    s.claims.insert(held(&p.key), ClaimView { provider: f.entry.clone() });
                }
            }
        }
    }
    for e in &state.effects {
        let Some(owner) = state.fibers.get(&e.fiber).filter(|f| !(f.retired && f.state == Lifecycle::Inactive)) else { continue };
        s.registrations.entry(e.key.clone()).or_default().push(RegistrationView {
            owner: owner.entry.clone(), op: e.op.clone(), id: e.id.clone(), data: e.data.clone(), handler: e.handler.clone(), phase: e.phase, waiting_for: Vec::new(),
        });
    }
    for (key, list) in s.registrations.iter_mut() {
        list.sort_by_cached_key(|r| stable(&json!(r)));
        // What each waits for, among all that are registered: whoever they are offered to.
        let operations = operations_at(state, key);
        let refers: Vec<Vec<Reference>> = list.iter().map(|r| references(operations.and_then(|ops| ops.get(&r.op)), &r.data)).collect();
        let waits = unanswered(&list.iter().zip(&refers).map(|(r, refers)| (r.op.as_str(), r.id.as_str(), refers.as_slice())).collect::<Vec<_>>());
        for (r, waiting_for) in list.iter_mut().zip(waits) {
            r.waiting_for = waiting_for;
        }
    }
    Ok(s)
}

/// How much there is of each thing.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
pub struct Summary {
    pub components: usize,
    pub active: usize,
    pub capabilities: usize,
    pub routes: usize,
    pub entities: usize,
    pub registrations: usize,
    /// Registrations that wait for an entry that is not there.
    pub waiting: usize,
}

pub fn summary_of(s: &Structure) -> Summary {
    Summary {
        components: s.components.len(),
        active: s.components.values().filter(|c| c.status == "active").count(),
        capabilities: s.capabilities.len(),
        routes: s.routes.len(),
        entities: s.entities.len(),
        registrations: s.registrations.values().map(Vec::len).sum(),
        waiting: s.registrations.values().flatten().filter(|r| !r.waiting_for.is_empty()).count(),
    }
}

/// Where two structures differ, as "section: key" lines. Empty means observationally equivalent.
pub fn differences(left: &Json, right: &Json) -> Vec<String> {
    let mut out = Vec::new();
    let empty = serde_json::Map::new();
    let sections: BTreeSet<&String> = left.as_object().into_iter().chain(right.as_object()).flat_map(|o| o.keys()).collect();
    for section in sections {
        let (a, b) = (left[section].as_object().unwrap_or(&empty), right[section].as_object().unwrap_or(&empty));
        let keys: BTreeSet<&String> = a.keys().chain(b.keys()).collect();
        for key in keys {
            if a.get(key) != b.get(key) {
                out.push(format!("{section}: {key}"));
            }
        }
    }
    out
}

fn failure_of(state: &State, f: &Fiber) -> Json {
    match &f.failure {
        Some(failure) if calc::failed(state, f) => json!({ "message": failure.message, "episode": failure.episode, "reverted": failure.reverted }),
        _ => Json::Null,
    }
}

/// What keeps a component here while it drains. Each of its variants is asked for all of it: any of them can finish it.
fn owed(state: &State, entry: &str) -> Vec<String> {
    state.obligations.get(&calc::family_of(entry)).cloned().unwrap_or_default()
}

/// One component as an operator sees it: is it running, on what, and what does it own.
pub fn component_of(state: &State, entry: &str) -> Res<Option<Json>> {
    let structure = structure_of(state)?;
    let Some(view) = structure.components.get(entry) else { return Ok(None) };
    let fiber = representatives(state).get(entry).copied();
    let registrations: Vec<Json> = structure.registrations.iter()
        .flat_map(|(capability, list)| list.iter().filter(|r| r.owner == entry).map(move |r| json!({ "capability": capability, "operation": r.op, "id": r.id, "phase": r.phase, "waitingFor": r.waiting_for })))
        .collect();
    let mut out = json!(view);
    out["entry"] = json!(entry);
    out["failure"] = fiber.map_or(Json::Null, |f| failure_of(state, f));
    out["obligations"] = json!(owed(state, entry));
    out["capabilities"] = json!(structure.capabilities.iter().filter(|(_, c)| c.provider == entry).map(|(k, _)| k).collect::<Vec<_>>());
    out["routes"] = json!(structure.routes.iter().filter(|(_, r)| r.provider == entry).map(|(k, _)| k).collect::<Vec<_>>());
    out["entities"] = json!(structure.entities.iter().filter(|(_, e)| e.provider == entry).map(|(k, _)| k).collect::<Vec<_>>());
    out["claims"] = json!(structure.claims.iter().filter(|(_, c)| c.provider == entry).map(|(k, _)| k).collect::<Vec<_>>());
    out["registrationCount"] = json!(registrations.len());
    out["registrations"] = json!(registrations);
    Ok(Some(out))
}

/// Everything an operator needs to see, including why something is not running.
pub fn status_of(state: &State) -> Res<Json> {
    let support = supported(state)?;
    let entries = effective_entries(&state.desired)?;
    let fibers: Vec<Json> = state.fibers.values().map(|f| {
        let gone = f.retired && f.state == Lifecycle::Inactive;
        let depends_on: BTreeMap<&String, &String> = f.requires.iter().filter_map(|r| f.view.as_ref().and_then(|v| v.get(&r.key)).map(|p| (&r.name, p))).collect();
        json!({
            "id": f.id, "entry": f.entry, "scope": f.scope, "name": f.name, "parent": f.parent,
            "artifact": format!("{}@{}", f.artifact.name, f.artifact.version),
            "lifecycle": f.state, "status": if gone { "retired" } else { status_of_fiber(state, f, &support) },
            "retired": f.retired, "episode": f.episode,
            "waitingFor": if f.state == Lifecycle::Inactive && !f.retired { calc::unmet(state, f) } else { Vec::new() },
            "failure": failure_of(state, f),
            "dependsOn": depends_on,
            "reliedOn": calc::relied(state, f),
            "effects": state.effects.iter().filter(|e| e.fiber == f.id).count(),
            "obligations": owed(state, &f.entry),
        })
    }).collect();
    let blocked: Vec<Json> = entries.values()
        .filter(|e| !state.fibers.values().any(|f| f.entry == e.entry))
        .map(|e| json!({ "entry": e.entry, "conflicts": calc::conflicts(state, &e.entry, &e.provides) }))
        .collect();
    let scopes: BTreeMap<&String, Json> = state.desired.scopes.iter().map(|(name, s)| (name, json!({
        "extends": s.extends, "abstract": s.is_abstract, "imports": s.imports,
        "components": s.components.iter().flat_map(|(n, c)| {
            let variants = c.variants.iter().map(move |(v, spec)| (format!("{n}~{v}"), format!("{}@{}", spec.artifact.name, spec.artifact.version)));
            std::iter::once((n.clone(), format!("{}@{}", c.artifact.name, c.artifact.version))).chain(variants)
        }).collect::<BTreeMap<_, _>>(),
    }))).collect();
    Ok(json!({
        "settled": settled(state)?, "quiet": quiet(state)?, "seq": state.seq, "scopes": scopes, "fibers": fibers, "blocked": blocked, "splits": splits_of(state)?,
        "effects": state.effects, "obligations": state.obligations, "violations": calc::violations(state),
    }))
}

// ---------------------------------------------------------------- wiring

/// A capability a component requires, and who it has it from.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
pub struct Uses {
    pub capability: String,
    pub range: String,
    /// The component it is committed to, or none while it has none.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub from: Option<String>,
    /// Why it has none: nothing provides it, or what does is another version.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub waits: Option<String>,
}

/// One operation of a provided capability: what its entries are, and how many it holds.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
pub struct Offered {
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub exclusive: bool,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub refers: BTreeMap<String, String>,
    /// Entries registered with it now, and how many of them wait.
    pub entries: usize,
    pub waiting: usize,
    /// How many components those are from.
    pub from: usize,
}

/// A capability a component provides.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
pub struct Providing {
    pub capability: String,
    pub version: String,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub implements: BTreeMap<String, Json>,
    pub operations: BTreeMap<String, Offered>,
}

/// An entry a component registered with a capability.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Extends {
    pub capability: String,
    /// The component that provides it.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub of: Option<String>,
    pub operation: String,
    pub id: String,
    pub data: Json,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub waiting_for: Vec<Reference>,
}

/// An entry that is this component's alone.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
pub struct Owns {
    pub capability: String,
    pub operation: String,
    pub id: String,
    /// Whether it has registered the entry it claims.
    pub registered: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, TS)]
pub struct Serves {
    pub method: String,
    pub path: String,
    pub entrypoint: String,
    pub open: bool,
}

/// How one component is connected to the others.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
pub struct Wired {
    pub entry: String,
    pub artifact: String,
    pub status: &'static str,
    pub uses: Vec<Uses>,
    pub provides: Vec<Providing>,
    pub extends: Vec<Extends>,
    pub owns: Vec<Owns>,
    pub serves: Vec<Serves>,
}

/// Something that is not there yet, and what it is waiting for.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
pub struct Waits {
    pub scope: String,
    pub component: String,
    /// What waits: the component itself, or one of its entries.
    pub what: String,
    pub why: String,
}

/// Every connection between the components of an application: who uses whom, who put what in
/// whose table, who owns which entry and which address, and everything that waits, with the
/// reason. Like the structure it holds nothing of how the application came to be as it is.
#[derive(Clone, Debug, Default, PartialEq, Serialize, TS)]
pub struct Wiring {
    /// scope -> component -> how it is wired.
    pub scopes: BTreeMap<String, BTreeMap<String, Wired>>,
    pub waiting: Vec<Waits>,
}

/// "main/cap:desk#screen:note" as (capability key, operation, id).
fn claim_parts(key: &str) -> Option<(&str, &str, &str)> {
    let (capability, rest) = key.split_once('#')?;
    let (op, id) = rest.split_once(':')?;
    Some((capability, op, id))
}


pub fn wiring_of(state: &State) -> Res<Wiring> {
    let structure = structure_of(state)?;
    let entries = effective_entries(&state.desired)?;
    let mut wiring = Wiring::default();
    let within = |entry: &str, scope: &str| entry.strip_prefix(&format!("{scope}/")).unwrap_or(entry).to_string();
    for f in representatives(state).into_values() {
        let Some(view) = structure.components.get(&f.entry) else { continue };
        let name = within(&f.entry, &f.scope);
        let unmet = calc::unmet(state, f);
        let uses = f.requires.iter().map(|r| {
            let from = f.view.as_ref().and_then(|v| v.get(&r.key)).and_then(|id| state.fibers.get(id)).map(|p| p.entry.clone());
            let waits = from.is_none().then(|| unmet.iter().find(|u| u.key == r.key)).flatten().map(|u| match &u.found {
                Some(found) => format!("what provides \"{}\" is version {found}, and it needs {}", r.name, r.range),
                None => format!("nothing provides \"{}\"", r.name),
            });
            Uses { capability: r.name.clone(), range: r.range.clone(), from, waits }
        }).collect::<Vec<_>>();
        let mut provides = Vec::new();
        let mut owns = Vec::new();
        let mut serves = Vec::new();
        for p in &f.provides {
            match p.kind {
                Kind::Cap => {
                    let registered = structure.registrations.get(&p.key).map(Vec::as_slice).unwrap_or_default();
                    let operations = p.operations.iter().flatten().map(|(op, o)| {
                        let of: Vec<&RegistrationView> = registered.iter().filter(|r| r.op == *op).collect();
                        let from: BTreeSet<&str> = of.iter().map(|r| r.owner.as_str()).collect();
                        (op.clone(), Offered { exclusive: o.exclusive, refers: o.refers.clone(), entries: of.len(), waiting: of.iter().filter(|r| !r.waiting_for.is_empty()).count(), from: from.len() })
                    }).collect();
                    provides.push(Providing { capability: p.name.clone(), version: p.version.clone().unwrap_or_default(), implements: p.implements.clone().unwrap_or_default(), operations });
                }
                Kind::Claim => {
                    let Some((capability, op, id)) = claim_parts(&p.key) else { continue };
                    let registered = structure.registrations.get(capability).is_some_and(|list| list.iter().any(|r| r.owner == f.entry && r.op == op && r.id == id));
                    owns.push(Owns { capability: calc::name_in(capability).to_string(), operation: op.to_string(), id: id.to_string(), registered });
                }
                Kind::Route => serves.push(Serves { method: p.method.clone().unwrap_or_default(), path: p.path.clone().unwrap_or_default(), entrypoint: p.entrypoint.clone().unwrap_or_default(), open: p.open.unwrap_or(false) }),
                Kind::Entity | Kind::Sequence => {}
            }
        }
        let mut extends = Vec::new();
        for (key, list) in &structure.registrations {
            for r in list.iter().filter(|r| r.owner == f.entry) {
                extends.push(Extends {
                    capability: calc::name_in(key).to_string(), of: structure.capabilities.get(key).map(|c| c.provider.clone()), operation: r.op.clone(), id: r.id.clone(), data: r.data.clone(), waiting_for: r.waiting_for.clone(),
                });
                for w in &r.waiting_for {
                    wiring.waiting.push(Waits { scope: f.scope.clone(), component: name.clone(), what: format!("{} \"{}\" of {}", r.op, r.id, calc::name_in(key)), why: format!("there is no {} \"{}\"", w.op, w.id) });
                }
            }
        }
        extends.sort_by(|a, b| (&a.capability, &a.operation, &a.id).cmp(&(&b.capability, &b.operation, &b.id)));
        match view.status {
            "pending" => {
                for u in uses.iter().filter_map(|u| u.waits.as_ref()) {
                    wiring.waiting.push(Waits { scope: f.scope.clone(), component: name.clone(), what: "the component".into(), why: u.clone() });
                }
            }
            "failed" => {
                // A refusal crosses components as text that begins with its status: "[422] ...".
                let why = f.failure.as_ref().map_or_else(String::new, |failure| {
                    let said = failure.message.as_str();
                    let coded = said.len() > 6 && said.starts_with('[') && said[1..4].bytes().all(|b| b.is_ascii_digit()) && &said[4..6] == "] ";
                    if coded { said[6..].to_string() } else { said.to_string() }
                });
                wiring.waiting.push(Waits { scope: f.scope.clone(), component: name.clone(), what: "the component".into(), why: format!("it did not start: {why}") });
            }
            _ => {}
        }
        wiring.scopes.entry(f.scope.clone()).or_default().insert(name, Wired { entry: f.entry.clone(), artifact: view.artifact.clone(), status: view.status, uses, provides, extends, owns, serves });
    }
    // What the composition asks for and could not be let in: something it claims is another's.
    for e in entries.values().filter(|e| !state.fibers.values().any(|f| f.entry == e.entry)) {
        for c in calc::conflicts(state, &e.entry, &e.provides) {
            wiring.waiting.push(Waits { scope: e.scope.clone(), component: within(&e.entry, &e.scope), what: "the component".into(), why: format!("{} is {}'s", c.key, c.entry) });
        }
    }
    wiring.waiting.sort_by(|a, b| (&a.scope, &a.component, &a.what, &a.why).cmp(&(&b.scope, &b.component, &b.what, &b.why)));
    wiring.waiting.dedup();
    Ok(wiring)
}
