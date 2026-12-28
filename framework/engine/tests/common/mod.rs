//! A simulated host for the engine: components are described by data, and a scheduler takes one
//! micro-step at a time, either in the canonical order or at random. After every micro-step the
//! registry is checked for well-formedness.
#![allow(dead_code)]
use appd_engine::api::Held;
use appd_engine::calculus::{self as calc, Registration};
use appd_engine::*;
use serde::Deserialize;
use serde_json::json;
use std::collections::{BTreeMap, HashMap};

#[derive(Clone, Debug, Default, Deserialize)]
pub struct Child {
    pub name: String,
    pub component: String,
    #[serde(default)]
    pub config: Json,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct Behavior {
    #[serde(default)]
    pub registrations: Vec<Registration>,
    #[serde(default)]
    pub children: Vec<Child>,
    /// Raise after performing the registrations and instantiations above.
    #[serde(default)]
    pub fail: bool,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Def {
    pub manifest: Manifest,
    #[serde(default)]
    pub behavior: Behavior,
}

pub type Universe = BTreeMap<String, Def>;

/// The manifest of a component. One that does something when it activates says so.
fn manifest(def: &Def) -> Manifest {
    let does = def.behavior.fail || !def.behavior.registrations.is_empty() || !def.behavior.children.is_empty();
    Manifest { activate: does.then(|| "Main".to_string()), ..def.manifest.clone() }
}

pub fn entry(universe: &Universe, reference: &str, config: Json) -> EntrySpec {
    let def = universe.get(reference).unwrap_or_else(|| panic!("unknown component {reference}"));
    EntrySpec {
        artifact: ArtifactRef { name: def.manifest.name.clone(), version: def.manifest.version.clone(), digest: format!("sha:{reference}") },
        manifest: manifest(def), config, audience: None, variants: BTreeMap::new(), when: Vec::new(), embed: None, limits: None, web: None,
    }
}

/// A deterministic pseudo-random source, so a failing case replays exactly.
pub struct Rng(pub u32);

impl Rng {
    pub fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x6d2b79f5);
        let mut t = self.0;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        ((t ^ (t >> 14)) as f64) / 4294967296.0
    }
}

#[derive(Clone)]
enum Action {
    Register(Registration),
    Child(Child),
    Fail,
    Finish,
}

pub struct Sim {
    pub state: State,
    universe: Universe,
    random: Option<Rng>,
    /// Steps are taken as a host takes them: all there are at once (`advance`).
    together: bool,
    progress: HashMap<String, usize>,
    pub trace: Vec<String>,
}

impl Sim {
    pub fn new(universe: &Universe) -> Self {
        Sim { state: State::default(), universe: universe.clone(), random: None, together: false, progress: HashMap::new(), trace: Vec::new() }
    }

    pub fn random(universe: &Universe, seed: u32) -> Self {
        Sim { random: Some(Rng(seed)), ..Sim::new(universe) }
    }

    /// As a host does it: whatever may be done is done at once, and what that began activates side
    /// by side, one iteration of any of them at a time.
    pub fn host(universe: &Universe, seed: u32) -> Self {
        Sim { together: true, ..Sim::random(universe, seed) }
    }

    fn actions(&self, f: &Fiber) -> Vec<Action> {
        let behavior = self.universe.get(&format!("{}@{}", f.artifact.name, f.artifact.version)).map(|d| d.behavior.clone()).unwrap_or_default();
        let mut actions: Vec<Action> = behavior.registrations.into_iter().map(Action::Register).collect();
        actions.extend(behavior.children.into_iter().map(Action::Child));
        actions.push(if behavior.fail { Action::Fail } else { Action::Finish });
        actions
    }

    /// One iteration of a running activation (L-Iter / L-Finish, or a raise).
    fn advance(&mut self, fiber_id: &str) {
        let f = self.state.fibers[fiber_id].clone();
        let episode = f.episode.unwrap();
        let key = format!("{fiber_id}@{episode}");
        let index = *self.progress.get(&key).unwrap_or(&0);
        let action = self.actions(&f)[index].clone();
        self.progress.insert(key, index + 1);
        let result: Res<&str> = match action {
            Action::Register(r) => calc::register(&mut self.state, fiber_id, episode, r).map(|_| "register"),
            Action::Child(c) => {
                let spec = entry(&self.universe, &c.component, c.config);
                install_child(&mut self.state, fiber_id, episode, &c.name, spec).map(|_| "child")
            }
            Action::Fail => calc::fail_activation(&mut self.state, fiber_id, episode, "activation raised").map(|_| "fail"),
            Action::Finish => calc::finish(&mut self.state, fiber_id, episode).map(|_| "finish"),
        };
        match result {
            Ok(kind) => self.trace.push(format!("{kind} {fiber_id}")),
            Err(e) if e.code == "WITHOUT" => {} // as a host has it: there is nobody to add it to
            Err(e) if e.code == "DIVERTED" || e.code == "STALE_EPISODE" => {} // the scheduler will divert it
            Err(e) => {
                calc::fail_activation(&mut self.state, fiber_id, episode, &e.message).unwrap();
                self.trace.push(format!("fail {fiber_id}: {}", e.code));
            }
        }
    }

    fn runnable(&self) -> Vec<String> {
        self.state.fibers.values().filter(|f| f.state == Lifecycle::Reloading && calc::target(&self.state, f) == f.view).map(|f| f.id.clone()).collect()
    }

    fn take(&mut self, step: &Step) {
        apply_step(&mut self.state, step).unwrap();
        self.trace.push(format!("{} {}", step.name(), step.subject()));
    }

    /// Take one micro-step. Returns false when nothing is enabled.
    pub fn step(&mut self) -> bool {
        if self.together {
            let taken = advanced(&mut self.state).unwrap();
            self.trace.extend(taken.iter().map(|(step, event)| format!("{} {}", event.kind, step.subject())));
            if !taken.is_empty() {
                self.sound();
                return true;
            }
        }
        let steps = enabled_steps(&self.state).unwrap();
        assert!(!self.together || steps.is_empty(), "left undone: {steps:?}");
        let running = self.runnable();
        match &mut self.random {
            // Canonical host: an activation, once begun, runs to its end before anything else.
            None => {
                if let Some(first) = running.first() {
                    self.advance(first);
                } else if let Some(first) = steps.first() {
                    self.take(first);
                } else {
                    return false;
                }
            }
            Some(random) => {
                let total = steps.len() + running.len();
                if total == 0 {
                    return false;
                }
                let pick = (random.next() * total as f64).floor() as usize;
                if pick < steps.len() {
                    self.take(&steps[pick]);
                } else {
                    self.advance(&running[pick - steps.len()]);
                }
            }
        }
        self.sound();
        true
    }

    /// Well formed after every step; and in what a host would publish now, whoever is there is connected only to those who
    /// are there: what a host remembers of a composition goes by that (`step` in framework/core/src/context.rs).
    fn sound(&self) {
        let bad = calc::violations(&self.state);
        assert!(bad.is_empty(), "registry not well formed after {:?}: {:?}", self.trace.last(), bad);
        let there = snapshot_of(&self.state).unwrap().episodes;
        for ep in there.values() {
            for (name, target) in &ep.view {
                assert!(there.contains_key(&target.episode), "after {:?} {} has {name} from {}, which has left", self.trace.last(), ep.key, target.episode);
            }
        }
    }

    pub fn steps(&mut self, n: usize) {
        for _ in 0..n {
            if !self.step() {
                break;
            }
        }
    }

    pub fn settle(&mut self) -> &mut Self {
        let mut n = 0;
        while self.step() {
            n += 1;
            assert!(n < 20000, "did not settle");
        }
        self
    }

    /// Simulate the supervisor crashing and restarting: keep only what was persisted.
    pub fn crash(&mut self) {
        self.state = serde_json::from_str(&serde_json::to_string(&self.state).unwrap()).unwrap();
        self.progress.clear();
        recover(&mut self.state);
        self.trace.push("crash".to_string());
    }

    pub fn fiber(&self, entry: &str) -> Option<&Fiber> {
        self.state.fibers.values().find(|f| f.entry == entry && !f.retired)
    }

    pub fn registrations(&self, capability_key: &str) -> Vec<String> {
        let mut out: Vec<String> = self.state.effects.iter().filter(|e| e.key == capability_key).map(|e| format!("{}:{}:{}", self.state.fibers[&e.fiber].entry, e.op, e.id)).collect();
        out.sort();
        out
    }
}

/// Every step there is to take, taken.
pub fn advanced(state: &mut State) -> Res<Vec<(Step, Event)>> {
    let entries = effective_entries(&state.desired)?;
    advance(state, &entries)
}

/// One call to the engine as a host makes it: `{ state, request }`. With what it answers is the state it
/// holds then, if that is another one.
pub fn dispatch(call: &Json) -> Json {
    let written = call.get("state").map_or(Vec::new(), |state| serde_json::to_vec(state).unwrap());
    let mut held = Held::open(&written).unwrap();
    let mut answer: Json = serde_json::from_slice(&held.ask(&serde_json::to_vec(&call["request"]).unwrap())).unwrap();
    if answer["ok"]["changed"] == json!(true) {
        answer["ok"]["state"] = serde_json::from_slice(held.written()).unwrap();
    }
    answer
}
