//! The engine as a host sees it: one request in, one answer out, both JSON.
//!
//! [`Held`] is the engine at work on one application: it holds the state, and writes it down when it is
//! asked to, for the host to persist before anybody is told what follows from it. Opened with that
//! again, the engine is where it was. An operation that is refused answers with an error and has
//! changed nothing.
//!
//!   request   { "op": "...", ...arguments }
//!   answer    { "ok": { "changed": true?, "result": ... } }  or  { "error": { code, message, detail } }
//!
//! `Request` is every operation there is, and `Results` says what each one answers with. The
//! host's TypeScript types are generated from these two (see `bindings`), so a host that sends
//! the wrong arguments or misreads a result does not compile.
use crate::calculus::{self as calc, Registration};
use crate::desired::*;
use crate::types::*;
use crate::views::*;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::BTreeMap;
use ts_rs::TS;

/// Everything a host can ask of the engine.
#[derive(Clone, Debug, Deserialize, TS)]
#[serde(tag = "op", rename_all = "camelCase")]
pub enum Request {
    // ---- edits to the desired composition. `force`: though a version of it cannot read all that may be stored.
    // `stop`: the components that may stop by it, "<scope>/<name>" or "<name>" in any scope
    SetDesired { desired: Desired, force: bool, stop: Vec<String> },
    DefineScope { scope: String, def: ScopeDef, force: bool, stop: Vec<String> },
    Install { scope: String, name: String, spec: EntrySpec, force: bool, stop: Vec<String> },
    /// `given`: what of `spec` was said; the rest stays as it is. None: all of it was.
    Replace { scope: String, name: String, spec: EntrySpec, given: Option<Vec<String>>, force: bool, stop: Vec<String> },
    /// `force`: and though the component has obligations left. What requires it stops, and nobody has to say so.
    Remove { scope: String, name: String, force: bool },
    /// Run a variant beside a component, or change the variant of that name.
    SetVariant { scope: String, name: String, variant: String, spec: VariantSpec, force: bool, stop: Vec<String> },
    RemoveVariant { scope: String, name: String, variant: String },
    /// Make a variant the component.
    Promote { scope: String, name: String, variant: String, stop: Vec<String> },
    // The same, as somebody decides them who saw the component in one state: refused if that is
    // not the state it is in (`STALE`).
    OfferVariant { scope: String, name: String, variant: String, percent: u32, seen: String },
    PullVariant { scope: String, name: String, variant: String, seen: String },
    PromoteSeen { scope: String, name: String, variant: String, seen: String },
    Retry { entry: String },
    Hold { entry: String, id: String },
    Release { entry: String, id: String },

    // ---- reconciliation
    /// The step that would be taken next, without taking it.
    Next,
    /// Take every step there is to take, until what is left waits for a component that is activating.
    Advance,
    /// Route out every activation that was running when the host last stopped.
    Recover,
    /// Route out one the host could not carry through, for no fault of the component's: it may begin again.
    Abandon { fiber: String, episode: u64 },

    // ---- one activation (L-Iter, L-Finish, or a raise)
    Resolve { fiber: String, episode: u64, capability: String, operation: String },
    Register { fiber: String, episode: u64, registration: Registration },
    Instantiate { fiber: String, episode: u64, name: String, spec: EntrySpec },
    Finish { fiber: String, episode: u64 },
    Fail { fiber: String, episode: u64, message: String },

    // ---- views
    Snapshot,
    Status,
    Component { entry: String },
    /// What the composition says of a component of a scope. None: nothing.
    Said { scope: String, name: String },
    /// Which version of each component runs, and whom it is offered to.
    Releases,
    Outcome,
    Structure,
    /// What an application is to be made of, as somebody writes it. `of`: not this one, but what it would be.
    Composition { of: Option<Desired> },
    /// How the components are connected, and what waits.
    Wiring,
    /// Where this state's structure differs from another one.
    Compare { other: Json },
}

/// What each operation answers with, by operation name. It is never built: it is the table
/// that ties an operation to the type of its result, here (see `answer`) and in the host.
#[derive(TS)]
#[ts(rename_all = "camelCase")]
#[allow(dead_code)]
pub struct Results {
    set_desired: (),
    define_scope: (),
    install: (),
    replace: (),
    remove: Removed,
    set_variant: (),
    remove_variant: (),
    promote: (),
    offer_variant: (),
    pull_variant: bool,
    promote_seen: (),
    retry: (),
    hold: (),
    release: (),
    next: Option<Step>,
    advance: Vec<Advanced>,
    recover: Vec<Event>,
    abandon: Option<Event>,
    resolve: Resolution,
    register: (),
    /// The new child fiber's id.
    instantiate: String,
    finish: (),
    fail: Failed,
    snapshot: Snapshot,
    status: Json,
    component: Option<Json>,
    said: Option<EntrySpec>,
    releases: BTreeMap<String, Releases>,
    outcome: Outcome,
    structure: Report,
    composition: Composed,
    wiring: Wiring,
    compare: Comparison,
}

#[derive(Serialize, TS)]
pub struct Removed {
    /// Obligations given up by a forced removal: entry -> obligation ids.
    pub abandoned: BTreeMap<String, Vec<String>>,
}

/// A step that was taken.
#[derive(Serialize, TS)]
pub struct Advanced {
    pub event: Event,
    /// Present when the step began an activation: what the host must now run.
    pub activation: Option<Activation>,
}

#[derive(Serialize, TS)]
pub struct Activation {
    pub episode: EpisodeView,
    /// The entrypoint to activate.
    pub entrypoint: String,
    pub entry: String,
}

/// Where a registration goes: the episode providing the capability, and whether that provider
/// wants to validate the registration first.
#[derive(Serialize, TS)]
pub struct Resolution {
    pub provider: EpisodeView,
    pub entrypoint: String,
    pub hook: bool,
}

#[derive(Serialize, TS)]
pub struct Failed {
    /// How many effects of the failed activation were withdrawn.
    pub reverted: usize,
}

#[derive(Serialize, TS)]
pub struct Outcome {
    pub settled: bool,
    pub quiet: bool,
    /// entry -> status.
    pub components: BTreeMap<String, String>,
    /// What will not work the way the composition reads, though nothing of it is refused: a
    /// component that may go to a device where something it needs may not, or a version that cannot
    /// read all that may be stored and was released by force.
    pub warnings: Vec<String>,
}

#[derive(Serialize, TS)]
pub struct Report {
    pub settled: bool,
    pub quiet: bool,
    pub summary: Summary,
    pub structure: Structure,
    /// The structure as canonical JSON, for fingerprinting.
    pub canonical: String,
}

#[derive(Serialize, TS)]
pub struct Composed {
    pub composition: Json,
    /// The same as canonical JSON, for fingerprinting.
    pub canonical: String,
}

#[derive(Serialize, TS)]
pub struct Comparison {
    /// "section: key" for everything that differs. Empty means observationally equivalent.
    pub differences: Vec<String>,
}

/// The result of one operation. Naming the operation's row of `Results` makes the compiler
/// check that the value has the type the host is told to expect.
fn answer<T: Serialize>(_row: fn(&Results) -> &T, value: T) -> Json {
    json!(value)
}

/// Whether the state is another one now, and the result.
type Done = Res<(bool, Json)>;

/// The answer to a read.
fn read(result: Json) -> Done {
    Ok((false, result))
}

/// Whether an operation edits the desired composition.
fn edits(request: &Request) -> bool {
    use Request::*;
    matches!(request, SetDesired { .. } | DefineScope { .. } | Install { .. } | Replace { .. } | Remove { .. } | SetVariant { .. } | RemoveVariant { .. } | Promote { .. } | OfferVariant { .. } | PullVariant { .. } | PromoteSeen { .. } | Retry { .. })
}

/// Whether an edit is to be made though a version cannot read all that may be stored.
fn forced(request: &Request) -> bool {
    use Request::*;
    matches!(request, SetDesired { force: true, .. } | DefineScope { force: true, .. } | Install { force: true, .. } | Replace { force: true, .. } | Remove { force: true, .. } | SetVariant { force: true, .. })
}

/// Which components may stop by an edit: those that whoever asks for it names. None: any, since something is only taken out, or
/// offered to others.
fn may_stop(request: &Request) -> Option<Vec<String>> {
    use Request::*;
    match request {
        SetDesired { stop, .. } | DefineScope { stop, .. } | Install { stop, .. } | Replace { stop, .. } | SetVariant { stop, .. } | Promote { stop, .. } => Some(stop.clone()),
        PromoteSeen { .. } => Some(Vec::new()),
        _ => None,
    }
}

/// One operation. One that is refused has changed nothing.
fn run(state: &mut State, entries: &mut Option<Entries>, request: Request) -> Done {
    let result = match request {
        Request::SetDesired { desired, .. } => answer(|r| &r.set_desired, set_desired(state, desired)?),
        Request::DefineScope { scope, def, .. } => answer(|r| &r.define_scope, define_scope(state, &scope, def)?),
        Request::Install { scope, name, spec, .. } => answer(|r| &r.install, install_entry(state, &scope, &name, spec)?),
        Request::Replace { scope, name, spec, given, .. } => answer(|r| &r.replace, replace_entry(state, &scope, &name, spec, given.as_deref())?),
        Request::Remove { scope, name, force } => answer(|r| &r.remove, Removed { abandoned: remove_entry(state, &scope, &name, force)? }),
        Request::SetVariant { scope, name, variant, spec, .. } => answer(|r| &r.set_variant, set_variant(state, &scope, &name, &variant, spec)?),
        Request::RemoveVariant { scope, name, variant } => answer(|r| &r.remove_variant, remove_variant(state, &scope, &name, &variant)?),
        Request::Promote { scope, name, variant, .. } => answer(|r| &r.promote, promote_variant(state, &scope, &name, &variant)?),
        Request::OfferVariant { scope, name, variant, percent, seen } => answer(|r| &r.offer_variant, offer_variant(state, &scope, &name, &variant, percent, &seen)?),
        Request::PullVariant { scope, name, variant, seen } => answer(|r| &r.pull_variant, pull_variant(state, &scope, &name, &variant, &seen)?),
        Request::PromoteSeen { scope, name, variant, seen } => answer(|r| &r.promote_seen, promote_seen(state, &scope, &name, &variant, &seen)?),
        Request::Retry { entry } => answer(|r| &r.retry, retry_entry(state, &entry)?),
        Request::Hold { entry, id } => {
            hold(state, &entry, &id);
            answer(|r| &r.hold, ())
        }
        Request::Release { entry, id } => {
            release(state, &entry, &id);
            answer(|r| &r.release, ())
        }

        Request::Next => return read(answer(|r| &r.next, next_step(state)?)),
        Request::Advance => {
            if entries.is_none() {
                *entries = Some(effective_entries(&state.desired)?);
            }
            let taken: Vec<Advanced> = advance(state, entries.as_ref().unwrap())?.into_iter().map(|(step, event)| {
                let begun = match &step {
                    Step::Begin { fiber } => state.fibers.get(fiber).filter(|f| f.state == Lifecycle::Reloading),
                    _ => None,
                };
                let activation = begun.and_then(|f| Some(Activation { episode: episode_view_of(state, f), entrypoint: f.activate.clone()?, entry: f.entry.clone() }));
                Advanced { event, activation }
            }).collect();
            let result = answer(|r| &r.advance, taken);
            if result.as_array().is_some_and(Vec::is_empty) {
                return read(result);
            }
            result
        }
        Request::Recover => answer(|r| &r.recover, recover(state)),
        Request::Abandon { fiber, episode } => answer(|r| &r.abandon, abandon(state, &fiber, episode)),

        Request::Resolve { fiber, episode, capability, operation } => {
            let found = calc::resolve_operation(state, &fiber, episode, &capability, &operation)?;
            let entrypoint = found.provision.entrypoint.ok_or_else(|| EngineError::new("INVARIANT", format!("{} has no entrypoint", found.key)))?;
            return read(answer(|r| &r.resolve, Resolution { provider: episode_view_of(state, &state.fibers[&found.provider]), entrypoint, hook: found.operation.hook }));
        }
        Request::Register { fiber, episode, registration } => answer(|r| &r.register, calc::register(state, &fiber, episode, registration)?),
        Request::Instantiate { fiber, episode, name, spec } => answer(|r| &r.instantiate, install_child(state, &fiber, episode, &name, spec)?),
        Request::Finish { fiber, episode } => answer(|r| &r.finish, calc::finish(state, &fiber, episode)?),
        Request::Fail { fiber, episode, message } => answer(|r| &r.fail, Failed { reverted: calc::fail_activation(state, &fiber, episode, &message)? }),

        Request::Snapshot => return read(answer(|r| &r.snapshot, snapshot_of(state)?)),
        Request::Status => return read(answer(|r| &r.status, status_of(state)?)),
        Request::Component { entry } => return read(answer(|r| &r.component, component_of(state, &entry)?)),
        Request::Said { scope, name } => return read(answer(|r| &r.said, said_of(&state.desired, &scope, &name)?)),
        Request::Releases => return read(answer(|r| &r.releases, releases(state))),
        Request::Outcome => {
            let components = structure_of(state)?.components.into_iter().map(|(entry, c)| (entry, c.status.to_string())).collect();
            return read(answer(|r| &r.outcome, Outcome { settled: settled(state)?, quiet: quiet(state)?, components, warnings: [unreadable(state), warnings(state)?].concat() }));
        }
        Request::Composition { of } => {
            let composition = written(of.as_ref().unwrap_or(&state.desired));
            return read(answer(|r| &r.composition, Composed { canonical: stable(&composition), composition }));
        }
        Request::Structure => {
            let structure = structure_of(state)?;
            let report = Report { settled: settled(state)?, quiet: quiet(state)?, summary: summary_of(&structure), canonical: stable(&json!(structure)), structure };
            return read(answer(|r| &r.structure, report));
        }
        Request::Wiring => return read(answer(|r| &r.wiring, wiring_of(state)?)),
        Request::Compare { other } => return read(answer(|r| &r.compare, Comparison { differences: differences(&json!(structure_of(state)?), &other) })),
    };
    Ok((true, result))
}

#[derive(Serialize)]
#[serde(rename_all = "lowercase")]
enum Answer {
    Ok {
        #[serde(skip_serializing_if = "std::ops::Not::not")]
        changed: bool,
        result: Json,
    },
    Error(EngineError),
}

/// The engine at work on one application.
pub struct Held {
    state: State,
    /// The state as it was when it was last written down. None: something has changed since.
    written: Option<Vec<u8>>,
    /// What the desired composition comes to. None: it was edited since that was worked out.
    entries: Option<Entries>,
}

impl Held {
    /// With a state as it was written down, or with none: nothing is in it yet.
    pub fn open(written: &[u8]) -> Result<Held, serde_json::Error> {
        let mut state = if written.is_empty() { State::default() } else { serde_json::from_slice(written)? };
        if state.stored.is_none() {
            state.stored = Some(calc::stored_so_far(&state));
        }
        Ok(Held { state, written: None, entries: None })
    }

    /// One request, and its answer.
    pub fn ask(&mut self, request: &[u8]) -> Vec<u8> {
        let done = serde_json::from_slice(request).or_else(|e| fail("BAD_REQUEST", format!("unreadable request: {e}")));
        let answer = match done.and_then(|request| self.run(request)) {
            Ok((changed, result)) => Answer::Ok { changed, result },
            Err(e) => Answer::Error(e),
        };
        serde_json::to_vec(&answer).unwrap_or_else(|_| br#"{"error":{"code":"INTERNAL","message":"unserializable answer","detail":null}}"#.to_vec())
    }

    fn run(&mut self, request: Request) -> Done {
        if edits(&request) {
            self.entries = None;
        }
        // By force: as though nothing were stored that a version has to read.
        let stored = if forced(&request) { self.state.stored.take() } else { None };
        self.state.may_stop = may_stop(&request);
        let done = run(&mut self.state, &mut self.entries, request);
        self.state.may_stop = None;
        if stored.is_some() {
            self.state.stored = stored;
        }
        if matches!(done, Ok((true, _))) {
            self.written = None;
        }
        done
    }

    /// The state, written down.
    pub fn written(&mut self) -> &[u8] {
        let state = &self.state;
        self.written.get_or_insert_with(|| serde_json::to_vec(state).expect("a state is data"))
    }
}
