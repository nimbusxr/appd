//! The calculus of dynamic composition (paper, Section 4), as functions over a JSON state.
//!
//! Orchestration rules (what an operator may ask for):   insert, retire, remove
//! Lifecycle rules (what the system does unprompted):    begin, register/instantiate (L-Iter),
//!                                                       finish, divert, leave, unload
//!
//! Differences from the paper, each deliberate:
//!  - An effect is a data row, not a closure. Its inverse is "delete the row", applied by the
//!    runtime. This is the paper's commutative case (a table where each registration takes an
//!    entry of its own, Section 3.4.2) and it means reversal never depends on a component's
//!    code still being loaded.
//!  - Provisions (capabilities, routes, entity kinds) are declared in the manifest and held by
//!    the fiber exactly while it is active or unloading, so every component is total on its
//!    provision (Definition 76) by construction.
//!  - A leaving fiber can be pinned by business obligations (drain policy). See desired::pinned.
//!  - Whatever is not a capability (a route, an entity kind, a sequence, a claim) may be held by
//!    several fibers at once when they are variants of one component (see `siblings`). Which of them
//!    a request reaches is decided per request, outside the calculus (see `audience`). A capability
//!    still has exactly one provider.
use crate::semver::satisfies;
use crate::types::*;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};

pub fn cap_key(scope: &str, name: &str) -> String {
    format!("{scope}/cap:{name}")
}
pub fn entity_key(scope: &str, kind: &str) -> String {
    format!("{scope}/entity:{kind}")
}
pub fn sequence_key(scope: &str, name: &str) -> String {
    format!("{scope}/sequence:{name}")
}
/// The key of one entry of a capability's table that has one owner: "main/cap:desk#screen:note".
pub fn claim_key(cap_key: &str, op: &str, id: &str) -> String {
    format!("{cap_key}#{op}:{id}")
}
/// A route's path may end in "*": it is then every address under what comes before it, and
/// that address itself. Anywhere else a "*" is a mistake.
pub fn wild(path: &str) -> bool {
    path.split('/').next_back() == Some("*")
}
pub fn route_key(scope: &str, method: &str, path: &str) -> String {
    let shape: Vec<&str> = path.split('/').map(|s| if s.starts_with(':') { ":" } else { s }).collect();
    format!("{scope}/route:{} {}", method.to_uppercase(), shape.join("/"))
}
pub fn episode_key(f: &Fiber) -> String {
    format!("{}@{}", f.id, f.episode.unwrap_or(0))
}

/// A variant is a sibling of the component it varies: "main/notes~next" beside
/// "main/notes". This takes an entry apart into what all siblings share and the variant:
/// "main/notes~next>kid" gives ("main/notes>kid", Some("next")).
pub fn arm_of(entry: &str) -> (String, Option<&str>) {
    let Some(at) = entry.find('~') else { return (entry.to_string(), None) };
    let rest = &entry[at + 1..];
    let end = rest.find('>').unwrap_or(rest.len());
    (format!("{}{}", &entry[..at], &rest[end..]), Some(&rest[..end]))
}

/// The component an entry is a variant of; itself when it is not a variant.
pub fn family_of(entry: &str) -> String {
    arm_of(entry).0
}

/// The entry a fiber descends from: its own, or that of its outermost parent.
pub fn root_of(entry: &str) -> &str {
    entry.split('>').next().unwrap_or(entry)
}

/// Variants of one component, or children of its variants that stand in the same place.
pub fn siblings(a: &str, b: &str) -> bool {
    a != b && family_of(a) == family_of(b)
}

/// May a second fiber hold a key the first already holds? Only between siblings, and never a
/// capability: that is what others commit to, so it has one provider.
pub fn shared(kind: Kind, a: &str, b: &str) -> bool {
    kind != Kind::Cap && siblings(a, b)
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FiberSpec {
    pub entry: String,
    pub scope: String,
    pub name: String,
    pub parent: Option<String>,
    pub artifact: ArtifactRef,
    pub config: Json,
    pub manifest: Manifest,
    pub requires: Vec<Requirement>,
    pub provides: Vec<Provision>,
    pub when: Vec<String>,
    pub spec: String,
}

/// What a manifest comes to where it is installed.
pub struct Described {
    pub requires: Vec<Requirement>,
    pub provides: Vec<Provision>,
    /// The keys of the conditions that must hold each time the component is used.
    pub when: Vec<String>,
}

/// The name of a capability, from its key.
pub fn name_in(key: &str) -> &str {
    key.split_once("/cap:").map_or(key, |(_, name)| name)
}

/// In a manifest, "$name" stands for the name the component is installed under. One artifact
/// installed as "desk" and as "kiosk" then provides two capabilities and serves two sets of
/// addresses, where it would otherwise claim the same ones twice.
pub fn named(text: &str, name: &str) -> String {
    text.replace("$name", name)
}

/// What the component of an entry is installed under: "<scope>/<name>", a variant of it
/// ("<scope>/<name>~<variant>"), or one of the components it is made of ("<scope>/<name>><child>").
/// The SDK's `installed_as` says the same inside the component.
pub fn installed_under(entry: &str) -> &str {
    let name = entry.split_once('/').map_or(entry, |(_, name)| name);
    let own = name.rsplit_once('>').map_or(name, |(_, own)| own);
    own.split_once('~').map_or(own, |(own, _)| own)
}

fn named_in(value: &Json, name: &str) -> Json {
    match value {
        Json::String(text) => Json::String(named(text, name)),
        Json::Array(items) => Json::Array(items.iter().map(|v| named_in(v, name)).collect()),
        Json::Object(map) => Json::Object(map.iter().map(|(k, v)| (k.clone(), named_in(v, name))).collect()),
        other => other.clone(),
    }
}

/// The key of a condition a manifest (or a composition, of that component) names: the
/// capability of that name, where the component's own scope finds it.
pub fn condition_key(scope: &str, name: &str, manifest: &Manifest, condition: &str, realm_of: &dyn Fn(&str) -> Res<String>) -> Res<String> {
    let own = manifest.provides.contains_key(condition);
    let capability = named(condition, name);
    Ok(cap_key(&if own { scope.to_string() } else { realm_of(&capability)? }, &capability))
}

/// Turn a manifest's declarations into realm-qualified keys. `name` is what the component is
/// installed under in `scope`: what "$name" in the manifest stands for. `realm_of` says which
/// scope a required capability is resolved in (its own, unless the scope imports it). `also`:
/// conditions the composition adds to the ones the manifest says must hold.
///
/// What must hold each time the component is used is required of the composition like anything
/// else it needs: a component whose condition nobody answers waits, and is never run unasked.
/// What must hold for a copy of it to go to a device is not: with nobody to answer, the copy
/// does not go, and the component runs at the origin all the same.
pub fn describe(scope: &str, name: &str, manifest: &Manifest, also: &[String], realm_of: &dyn Fn(&str) -> Res<String>) -> Res<Described> {
    let mut requires = Vec::new();
    for (all, optional) in [(&manifest.requires, false), (&manifest.optional, true)] {
        for (name, range) in all {
            requires.push(Requirement { name: name.clone(), range: range.clone(), key: cap_key(&realm_of(name)?, name), optional });
        }
    }
    let condition = |condition: &String| condition_key(scope, name, manifest, condition, realm_of);
    let keyed = |allow: &Allow| -> Res<Allow> {
        Ok(match allow {
            Allow::When { when } => Allow::of(when.iter().map(condition).collect::<Res<_>>()?),
            plain => plain.clone(),
        })
    };
    let mut when = manifest.when.iter().chain(also).map(condition).collect::<Res<Vec<_>>>()?;
    when.sort();
    when.dedup();
    for key in &when {
        match requires.iter_mut().find(|r: &&mut Requirement| r.key == *key) {
            Some(had) => had.optional = false,
            None => requires.push(Requirement { name: name_in(key).to_string(), range: "*".into(), key: key.clone(), optional: false }),
        }
    }
    let mut provides = Vec::new();
    for (capability, p) in &manifest.provides {
        let capability = named(capability, name);
        provides.push(Provision {
            kind: Kind::Cap, key: cap_key(scope, &capability), name: capability, version: Some(p.version.clone()),
            entrypoint: Some(p.entrypoint.clone()), operations: Some(p.operations.clone()),
            implements: Some(p.implements.iter().map(|(contract, said)| (contract.clone(), named_in(said, name))).collect::<BTreeMap<_, _>>()).filter(|i| !i.is_empty()), ..Default::default()
        });
    }
    for r in &manifest.routes {
        let (method, path) = (r.method.to_uppercase(), named(&r.path, name));
        provides.push(Provision {
            kind: Kind::Route, name: format!("{method} {path}"), key: route_key(scope, &method, &path), method: Some(method),
            path: Some(path), entrypoint: Some(r.entrypoint.clone()), phase: r.phase, open: r.open, offline: r.offline.clone(), presented: r.presented.clone(), ..Default::default()
        });
    }
    for (kind, e) in &manifest.entities {
        let keep = match e.keep.as_deref().map(|said| crate::types::seconds(said).ok_or(said)) {
            Some(Err(said)) => return fail("BAD_MANIFEST", format!("\"{kind}\" is kept for \"{said}\", which is not how long: \"10m\", \"6h\", \"30d\"")),
            read => read.and_then(Result::ok),
        };
        let after = match e.after.as_ref().map(After::read) {
            Some(Err(why)) => return fail("BAD_MANIFEST", format!("what is run after \"{kind}\" was changed: {why}")),
            read => read.and_then(Result::ok),
        };
        let kind = named(kind, name);
        provides.push(Provision {
            kind: Kind::Entity, key: entity_key(scope, &kind), name: kind, schema: Some(e.schema),
            reads: Some(e.reads.clone()), owner: e.owner.clone(), merge: e.merge.clone(),
            copy: match &e.copy { Some(Copying::Allow(allow)) => Some(Copying::Allow(keyed(allow)?)), other => other.clone() },
            begin: e.begin.as_ref().map(&keyed).transpose()?, keep, after, ..Default::default()
        });
    }
    // A scope's numbers of one name are one component's to hand out, as a route or a kind is.
    for (sequence, s) in &manifest.sequences {
        let sequence = named(sequence, name);
        provides.push(Provision { kind: Kind::Sequence, key: sequence_key(scope, &sequence), name: sequence, lease: Some(s.lease), ..Default::default() });
    }
    if let Some(name) = manifest.counts.keys().find(|name| !crate::desired::valid_name(name)) {
        return fail("BAD_MANIFEST", format!("\"{name}\" is not a name for something counted: lower case letters, digits and dashes"));
    }
    for (run, every) in &manifest.every {
        if let Err(why) = every.read() {
            return fail("BAD_MANIFEST", format!("\"{run}\" of \"every\": {why}"));
        }
    }
    // An entry with one owner is held as a route is: in the realm its capability is resolved
    // in, which is this scope for a capability the component provides itself.
    for (capability, operations) in &manifest.claims {
        let own = manifest.provides.contains_key(capability);
        let capability = named(capability, name);
        let realm = if own { scope.to_string() } else { realm_of(&capability)? };
        for (op, ids) in operations {
            for id in ids.iter().map(|id| named(id, name)) {
                provides.push(Provision { kind: Kind::Claim, name: format!("{op} \"{id}\" of \"{capability}\""), key: claim_key(&cap_key(&realm, &capability), op, &id), ..Default::default() });
            }
        }
    }
    provides.sort_by(|a, b| a.key.cmp(&b.key));
    provides.dedup_by(|a, b| a.kind == Kind::Claim && a.key == b.key);
    Ok(Described { requires, provides, when })
}

// ---------------------------------------------------------------- queries

pub fn installed(f: &Fiber) -> bool {
    f.state != Lifecycle::Inactive
}

/// provider_k(γ): the one active fiber providing `key`, if any. Unloading fibers no longer provide.
pub fn provider_of<'a>(state: &'a State, key: &str) -> Option<&'a Fiber> {
    state.fibers.values().find(|f| f.state == Lifecycle::Active && f.provides.iter().any(|p| p.key == key))
}

/// Does nobody offer this, of all that is installed? One that is, and does not run (it failed, or waits itself), is waited
/// for by whoever could do without: that there is nobody to ask is not to be mistaken for that.
fn offered_by_none(state: &State, key: &str) -> bool {
    !state.fibers.values().any(|f| !f.retired && f.provides.iter().any(|p| p.key == key))
}

fn contract(provider: &Fiber, key: &str) -> String {
    provider.provides.iter().find(|p| p.key == key).and_then(|p| p.version.clone()).unwrap_or_else(|| "0.0.0".to_string())
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Unmet {
    pub name: String,
    pub key: String,
    pub reason: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub found: Option<String>,
    pub range: String,
}

/// Why a fiber's requirements are not satisfied right now. Empty means satisfied.
pub fn unmet(state: &State, f: &Fiber) -> Vec<Unmet> {
    let mut out = Vec::new();
    for r in &f.requires {
        match provider_of(state, &r.key) {
            None if r.optional && offered_by_none(state, &r.key) => {}
            None => out.push(Unmet { name: r.name.clone(), key: r.key.clone(), reason: "missing", found: None, range: r.range.clone() }),
            Some(provider) => {
                let version = contract(provider, &r.key);
                if !satisfies(&version, &r.range) {
                    out.push(Unmet { name: r.name.clone(), key: r.key.clone(), reason: "incompatible", found: Some(version), range: r.range.clone() });
                }
            }
        }
    }
    out
}

/// target_n(γ) (Definition 53): requirement key -> provider fiber, or none when the fiber
/// ought not to be running at all (retired, or a requirement unsatisfied).
pub fn target(state: &State, f: &Fiber) -> Option<View> {
    if f.retired {
        return None;
    }
    let mut view = View::new();
    for r in &f.requires {
        let Some(provider) = provider_of(state, &r.key) else {
            if r.optional && offered_by_none(state, &r.key) {
                continue;
            }
            return None;
        };
        if !satisfies(&contract(provider, &r.key), &r.range) {
            return None;
        }
        view.insert(r.key.clone(), provider.id.clone());
    }
    Some(view)
}

/// Has this fiber already failed against exactly the environment it would activate in now?
/// (Section 4.4, Failure: "not retried against an unchanged environment".) A failure recorded
/// against providers that have since changed or gone is stale and no longer counts.
pub fn failed(state: &State, f: &Fiber) -> bool {
    match &f.failure {
        Some(failure) => f.state == Lifecycle::Inactive && target(state, f).as_ref() == Some(&failure.view),
        None => false,
    }
}

/// relied_n(γ) (Definition 54): some other installed fiber committed to this one as a provider.
pub fn relied(state: &State, f: &Fiber) -> bool {
    state.fibers.values().any(|m| m.id != f.id && m.view.as_ref().is_some_and(|v| v.values().any(|p| *p == f.id)))
}

pub fn children_of<'a>(state: &'a State, id: &str) -> Vec<&'a Fiber> {
    state.fibers.values().filter(|f| f.parent.as_deref() == Some(id)).collect()
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Conflict {
    pub key: String,
    pub fiber: String,
    pub entry: String,
}

/// Fibers already holding any of these exclusive keys, other than siblings of `entry` that may
/// (`shared`). O-Insert admits a fiber only when empty.
pub fn conflicts(state: &State, entry: &str, provides: &[Provision]) -> Vec<Conflict> {
    let wanted: BTreeSet<&str> = provides.iter().map(|p| p.key.as_str()).collect();
    let mut out = Vec::new();
    for f in state.fibers.values() {
        for p in &f.provides {
            if wanted.contains(p.key.as_str()) && !shared(p.kind, &f.entry, entry) {
                out.push(Conflict { key: p.key.clone(), fiber: f.id.clone(), entry: f.entry.clone() });
            }
        }
    }
    out
}

fn need<'a>(state: &'a State, id: &str) -> Res<&'a Fiber> {
    state.fibers.get(id).ok_or_else(|| EngineError::new("NO_FIBER", format!("no fiber {id}")))
}

// ---------------------------------------------------------------- orchestration rules

/// O-Insert. The fiber starts inactive; the lifecycle rules decide when it runs. Returns its id.
pub fn insert(state: &mut State, spec: FiberSpec) -> Res<String> {
    // An entry is an identity: at most one fiber that has not been retired answers to it.
    if state.fibers.values().any(|f| f.entry == spec.entry && !f.retired) {
        return fail("DUPLICATE", format!("{} is already installed", spec.entry));
    }
    let clash = conflicts(state, &spec.entry, &spec.provides);
    if let Some(first) = clash.first() {
        return Err(EngineError::with("CONFLICT", format!("{} cannot claim {}: already claimed by {}", spec.entry, first.key, first.entry), json!({ "conflicts": clash })));
    }
    state.seq += 1;
    let id = format!("{}#{}", spec.entry, state.seq);
    let fiber = Fiber {
        id: id.clone(), entry: spec.entry, scope: spec.scope, name: spec.name, parent: spec.parent, artifact: spec.artifact, config: spec.config,
        spec: spec.spec, requires: spec.requires, provides: spec.provides, when: spec.when, counts: spec.manifest.counts.clone(), every: spec.manifest.every.iter().filter_map(|(run, every)| Some((run.clone(), every.read().ok()?))).collect(), activate: spec.manifest.activate.clone(), drain: spec.manifest.drain,
        retired: false, state: Lifecycle::Inactive, view: None, episode: None, failure: None,
    };
    state.fibers.insert(id.clone(), fiber);
    Ok(id)
}

/// O-Retire. A request, not an act: the lifecycle rules carry it out.
pub fn retire(state: &mut State, id: &str) -> Res<()> {
    need(state, id)?;
    state.fibers.get_mut(id).unwrap().retired = true;
    Ok(())
}

/// O-Remove. Only an entry that holds nothing may be dropped, children before parents.
pub fn remove(state: &mut State, id: &str) -> Res<()> {
    let f = need(state, id)?;
    if !f.retired || f.state != Lifecycle::Inactive {
        return fail("NOT_REMOVABLE", format!("{id} is not retired and inactive"));
    }
    if !children_of(state, id).is_empty() {
        return fail("NOT_REMOVABLE", format!("{id} still has child fibers"));
    }
    if state.effects.iter().any(|e| e.fiber == id) {
        return fail("INVARIANT", format!("{id} still owns effects"));
    }
    state.fibers.remove(id);
    Ok(())
}

// ---------------------------------------------------------------- lifecycle rules

/// L-Begin. Commits to the current resolution of every requirement and opens an episode. What the fiber installed the last time has to be
/// gone first, or it would be in the way of what it installs now: whoever still needs that may take its time to leave.
pub fn begin(state: &mut State, id: &str) -> Res<u64> {
    let f = need(state, id)?;
    let view = target(state, f);
    if f.state != Lifecycle::Inactive || view.is_none() || failed(state, f) || !children_of(state, id).is_empty() {
        return fail("NOT_ENABLED", format!("begin is not enabled at {id}"));
    }
    state.seq += 1;
    let episode = state.seq;
    let f = state.fibers.get_mut(id).unwrap();
    f.failure = None;
    f.state = Lifecycle::Reloading;
    f.view = view;
    f.episode = Some(episode);
    Ok(episode)
}

fn stale<T>(id: &str, episode: u64) -> Res<T> {
    fail("STALE_EPISODE", format!("episode {episode} of {id} is no longer activating"))
}

fn reloading<'a>(state: &'a State, id: &str, episode: u64) -> Res<&'a Fiber> {
    // Fencing: an activation from an earlier episode (or of a removed fiber) can change nothing.
    let Some(f) = state.fibers.get(id).filter(|f| f.state == Lifecycle::Reloading && f.episode == Some(episode)) else {
        return stale(id, episode);
    };
    // Inertial host: the iteration in flight landed, but the target has turned; take L-Divert next.
    if target(state, f) != f.view {
        return fail("DIVERTED", format!("{id} must deactivate: its dependencies changed"));
    }
    Ok(f)
}

/// One entry a component asks to add to a capability's table while it activates.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, ts_rs::TS)]
pub struct Registration {
    pub capability: String,
    pub op: String,
    pub id: String,
    #[serde(default)]
    pub data: Json,
    pub handler: Option<String>,
}

/// What a registration resolves to, so a host can run the provider's hook before committing it.
pub struct Resolved {
    pub key: String,
    /// The providing fiber's id.
    pub provider: String,
    pub provision: Provision,
    pub operation: Operation,
}

pub fn resolve_operation(state: &State, id: &str, episode: u64, capability: &str, op: &str) -> Res<Resolved> {
    let f = reloading(state, id, episode)?;
    let own = f.provides.iter().find(|p| p.kind == Kind::Cap && p.name == capability);
    let req = f.requires.iter().find(|r| r.name == capability);
    // Confinement (Definition 55): a component touches only keys it declared.
    let (key, provider) = match (req, own) {
        (Some(req), _) => {
            let Some(provider) = f.view.as_ref().and_then(|v| v.get(&req.key)) else {
                return if req.optional { fail("WITHOUT", format!("nobody offers \"{capability}\", and {} goes without", f.entry)) } else { fail("INVARIANT", format!("{id} has no committed provider for {}", req.key)) };
            };
            (req.key.clone(), need(state, provider)?)
        }
        (None, Some(own)) => (own.key.clone(), f),
        (None, None) => return fail("UNDECLARED", format!("{} does not declare capability \"{capability}\"", f.entry)),
    };
    let provision = provider.provides.iter().find(|p| p.key == key).cloned().ok_or_else(|| EngineError::new("INVARIANT", format!("{} does not provide {key}", provider.id)))?;
    let Some(operation) = provision.operations.as_ref().and_then(|ops| ops.get(op)).cloned() else {
        return fail("UNKNOWN_OPERATION", format!("capability \"{capability}\" defines no operation \"{op}\""));
    };
    Ok(Resolved { key, provider: provider.id.clone(), provision, operation })
}

/// L-Iter, operation stage: add one entry of its own to the table at a declared capability.
pub fn register(state: &mut State, id: &str, episode: u64, r: Registration) -> Res<()> {
    let resolved = resolve_operation(state, id, episode, &r.capability, &r.op)?;
    if state.effects.iter().any(|e| e.fiber == id && e.key == resolved.key && e.op == r.op && e.id == r.id) {
        return fail("DUPLICATE", format!("{id} already registered {} \"{}\" with {}", r.op, r.id, r.capability));
    }
    // An entry with one owner is its claimant's: the claim was checked against every other
    // before this fiber was let in, so nothing is decided here by who came first.
    if resolved.operation.exclusive {
        let claim = claim_key(&resolved.key, &r.op, &r.id);
        let f = need(state, id)?;
        if !f.provides.iter().any(|p| p.kind == Kind::Claim && p.key == claim) {
            return fail("UNCLAIMED", format!("{} registers {} \"{}\" with \"{}\", where each has one owner: its manifest has to claim it (\"claims\": {{ \"{}\": {{ \"{}\": [\"{}\"] }} }})", f.entry, r.op, r.id, r.capability, r.capability, r.op, r.id));
        }
    }
    state.effects.push(Effect {
        fiber: id.to_string(), episode, key: resolved.key, op: r.op, id: r.id, data: r.data, handler: r.handler,
        phase: resolved.operation.phase.unwrap_or(Phase::Service),
    });
    Ok(())
}

/// L-Iter, instantiation (Definition 52): O-Insert a child; its inverse is the child's O-Retire.
pub fn instantiate(state: &mut State, id: &str, episode: u64, child: FiberSpec) -> Res<String> {
    reloading(state, id, episode)?;
    insert(state, child)
}

/// L-Finish. From here the fiber's provisions are visible to others, and it may store something: while it activated it could not.
pub fn finish(state: &mut State, id: &str, episode: u64) -> Res<()> {
    reloading(state, id, episode)?;
    let f = state.fibers.get_mut(id).unwrap();
    f.state = Lifecycle::Active;
    let stored = state.stored.get_or_insert_default();
    for (key, form, by) in stores(f) {
        stored.entry(key.clone()).or_default().insert(form, by);
    }
    Ok(())
}

/// The form a fiber stores each of its kinds of records in, and the version it is.
fn stores(f: &Fiber) -> impl Iterator<Item = (&String, u32, String)> {
    f.provides.iter().filter(|p| p.kind == Kind::Entity).map(|p| (&p.key, p.schema.unwrap_or(1), format!("{}@{}", f.artifact.name, f.artifact.version)))
}

/// What may be stored, where nobody kept it: a state from before the engine did. That is taken to be what the versions that are
/// there store, and all they say they can read. What only others could read, which ran before them, is not known any more.
pub fn stored_so_far(state: &State) -> Stored {
    let mut stored = Stored::new();
    for f in state.fibers.values() {
        for p in f.provides.iter().filter(|p| p.kind == Kind::Entity) {
            for form in p.reads.iter().flatten() {
                stored.entry(p.key.clone()).or_default().entry(*form).or_insert_with(|| format!("a version that ran before {}@{}", f.artifact.name, f.artifact.version));
            }
        }
    }
    for (key, form, by) in state.fibers.values().flat_map(stores) {
        stored.entry(key.clone()).or_default().insert(form, by);
    }
    stored
}

/// A raised iteration (Section 4.4, Failure): leave by the unloading route with what was built,
/// and record the outcome so the same activation is not retried against an unchanged world.
/// Returns how many effects and children will be reverted.
pub fn fail_activation(state: &mut State, id: &str, episode: u64, message: &str) -> Res<usize> {
    if !state.fibers.get(id).is_some_and(|f| f.state == Lifecycle::Reloading && f.episode == Some(episode)) {
        return stale(id, episode);
    }
    let reverted = state.effects.iter().filter(|e| e.fiber == id).count() + children_of(state, id).iter().filter(|c| !c.retired).count();
    let f = state.fibers.get_mut(id).unwrap();
    f.failure = Some(Failure { message: message.to_string(), episode, reverted, view: f.view.clone().unwrap_or_default() });
    start_leaving(state, id);
    Ok(reverted)
}

fn start_leaving(state: &mut State, id: &str) {
    if let Some(f) = state.fibers.get_mut(id) {
        f.state = Lifecycle::Unloading;
    }
    // Stop offering at once; keep serving what is already in progress until unload.
    state.effects.retain(|e| !(e.fiber == id && e.phase == Phase::Offer));
}

/// L-Leave: the decision to deactivate. The fiber stops providing; nothing is withdrawn yet.
pub fn leave(state: &mut State, id: &str) -> Res<()> {
    let f = need(state, id)?;
    if f.state != Lifecycle::Active || target(state, f) == f.view {
        return fail("NOT_ENABLED", format!("leave is not enabled at {id}"));
    }
    start_leaving(state, id);
    Ok(())
}

/// L-Divert: take a fiber out of an activation in progress. `force` is for crash recovery,
/// where the activation that was running is known to be gone.
pub fn divert(state: &mut State, id: &str, force: bool) -> Res<()> {
    let f = need(state, id)?;
    if f.state != Lifecycle::Reloading || (!force && target(state, f) == f.view) {
        return fail("NOT_ENABLED", format!("divert is not enabled at {id}"));
    }
    start_leaving(state, id);
    Ok(())
}

/// L-Unload: the only rule that applies an accumulator. Guarded so that a provider's withdrawal
/// waits for every consumer that committed to it (Theorem 70).
pub fn unload(state: &mut State, id: &str, is_pinned: bool) -> Res<()> {
    let f = need(state, id)?;
    if f.state != Lifecycle::Unloading || relied(state, f) || is_pinned {
        return fail("NOT_ENABLED", format!("unload is not enabled at {id}"));
    }
    state.effects.retain(|e| e.fiber != id);
    for child in state.fibers.values_mut().filter(|c| c.parent.as_deref() == Some(id)) {
        child.retired = true;
    }
    let f = state.fibers.get_mut(id).unwrap();
    f.state = Lifecycle::Inactive;
    f.view = None;
    f.episode = None;
    Ok(())
}

// ---------------------------------------------------------------- invariants (well-formedness)

/// Checks the registry is well formed (cf. Definition 63). Returns violations; empty is healthy.
pub fn violations(state: &State) -> Vec<String> {
    let mut out = Vec::new();
    let mut holders: BTreeMap<&str, &Fiber> = BTreeMap::new();
    let mut live: BTreeMap<&str, &str> = BTreeMap::new();
    for f in state.fibers.values() {
        if !f.retired {
            if let Some(other) = live.insert(&f.entry, &f.id) {
                out.push(format!("entry {} has two live fibers, {} and {}", f.entry, other, f.id));
            }
        }
        for p in &f.provides {
            if let Some(other) = holders.insert(&p.key, f) {
                if !shared(p.kind, &other.entry, &f.entry) {
                    out.push(format!("key {} claimed by both {} and {}", p.key, other.id, f.id));
                }
            }
        }
        if f.view.is_some() != installed(f) {
            out.push(format!("{}: committed view present iff installed violated", f.id));
        }
        if f.episode.is_some() != installed(f) {
            out.push(format!("{}: episode present iff installed violated", f.id));
        }
        if let Some(parent) = &f.parent {
            if !state.fibers.contains_key(parent) {
                out.push(format!("{}: parent {} missing", f.id, parent));
            }
        }
        for (key, provider) in f.view.iter().flatten() {
            // Ordering: a consumer never outlives the provider it committed to.
            match state.fibers.get(provider).filter(|p| installed(p)) {
                None => out.push(format!("{}: committed to {} for {}, which is not installed", f.id, provider, key)),
                Some(p) if !p.provides.iter().any(|x| x.key == *key) => out.push(format!("{}: {} does not provide {}", f.id, provider, key)),
                Some(_) => {}
            }
        }
    }
    let mut seen = BTreeSet::new();
    for e in &state.effects {
        if !state.fibers.get(&e.fiber).is_some_and(|owner| installed(owner) && owner.episode == Some(e.episode)) {
            out.push(format!("orphaned effect {} {} \"{}\" of {}@{}", e.key, e.op, e.id, e.fiber, e.episode));
        }
        let k = format!("{}|{}|{}|{}", e.key, e.fiber, e.op, e.id);
        if !seen.insert(k.clone()) {
            out.push(format!("duplicate effect {k}"));
        }
    }
    out
}
