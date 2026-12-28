//! Property-based tests of the architectural claims, over random component universes, random
//! histories of composition edits, and random schedules.
//!
//! PROPTEST_CASES sets the number of cases per property (default 256).
mod common;
use common::*;
use appd_engine::calculus::{self as calc, Registration};
use appd_engine::*;
use proptest::collection::vec;
use proptest::prelude::*;
use proptest::sample::{select, subsequence};
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};

const CAPS: [&str; 5] = ["c0", "c1", "c2", "c3", "c4"];

#[derive(Clone, Debug)]
struct Need {
    cap: usize,
    range: &'static str,
    optional: bool,
    ids: Vec<&'static str>,
}

fn need(ranges: &'static [&'static str], ids: &'static [&'static str], most: usize) -> impl Strategy<Value = Need> {
    (0..CAPS.len(), select(ranges), (0..3u8).prop_map(|n| n == 0), vec(select(ids), 0..=most)).prop_map(|(cap, range, optional, ids)| Need { cap, range, optional, ids })
}

fn route(path: &str) -> Vec<Route> {
    vec![Route { method: "GET".into(), path: path.into(), entrypoint: "H".into(), phase: None, open: None, offline: None, presented: None }]
}

fn build(u: &mut Universe, name: String, needs: &[Need], limit: usize, mut manifest: Manifest, fail: bool, children: &[&str]) {
    let mut behavior = Behavior { fail, ..Default::default() };
    for n in needs {
        if n.cap >= limit || manifest.requires.contains_key(CAPS[n.cap]) || manifest.optional.contains_key(CAPS[n.cap]) {
            continue;
        }
        if n.optional { &mut manifest.optional } else { &mut manifest.requires }.insert(CAPS[n.cap].into(), n.range.into());
        let mut seen = BTreeSet::new();
        for id in n.ids.iter().filter(|id| seen.insert(**id)) {
            // "y" is an offer that refers to whatever "x" is registered with the same capability,
            // and waits while none is. "w" has one owner, so whoever registers it claims it.
            let (op, data) = match *id {
                "y" => ("offer", json!({ "by": format!("{name}/{id}"), "to": "x" })),
                "w" => ("own", json!(format!("{name}/{id}"))),
                _ => ("add", json!(format!("{name}/{id}"))),
            };
            if *id == "w" {
                manifest.claims.entry(CAPS[n.cap].into()).or_default().insert("own".into(), vec!["w".into()]);
            }
            behavior.registrations.push(Registration { capability: CAPS[n.cap].into(), op: op.into(), id: id.to_string(), data, handler: (*id == "z").then(|| "Handler".to_string()) });
        }
    }
    behavior.children = children.iter().map(|name| Child { name: name.to_string(), component: "kid@1.0.0".into(), config: Json::Null }).collect();
    manifest.name = name.clone();
    manifest.version = "1.0.0".into();
    u.insert(format!("{name}@1.0.0"), Def { manifest, behavior });
}

/// Components that provide capabilities, require others (and can do without some of them), register
/// entries, instantiate children and sometimes always fail. A consumer is sometimes offered to an audience only, and sometimes
/// runs in a second variant. Requirements only point at lower-numbered capabilities, so the
/// precedence relation is acyclic (the paper's hypothesis for progress and confluence). Children
/// claim nothing exclusive, so whether an activation fails never depends on the schedule. A
/// parent has up to two children, sometimes under one name, which always fails it. A consumer
/// sometimes registers an entry that has one owner, which it claims, and an offer that refers
/// to another entry and waits while that one is not there.
fn universe() -> impl Strategy<Value = Universe> {
    let provider = (
        0..CAPS.len(),
        select(&["1.0.0", "1.2.0", "2.0.0"][..]),
        vec(need(&["*", "^1.0.0", "^1.1.0", "^2.0.0"], &["x", "y"], 2), 0..=2),
        proptest::option::of(select(&["/p", "/q", "/r"][..])),
        (0..12u8).prop_map(|n| n == 0),
        vec(select(&["kid", "twin"][..]), 0..=2),
    );
    let consumer = (
        vec(need(&["*", "^1.0.0", "^2.0.0"], &["x", "y", "z", "w"], 3), 1..=3),
        proptest::option::of(select(&["/p", "/s", "/t/:id"][..])),
        (0..10u8).prop_map(|n| n == 0),
    );
    (vec(provider, 3..=7), vec(consumer, 2..=6)).prop_map(|(providers, consumers)| {
        let mut u = Universe::new();
        let kid = Manifest { name: "kid".into(), version: "1.0.0".into(), requires: [("c0".to_string(), "*".to_string())].into(), ..Default::default() };
        let kid_registers = Registration { capability: "c0".into(), op: "add".into(), id: "kid".into(), ..Default::default() };
        u.insert("kid@1.0.0".into(), Def { manifest: kid, behavior: Behavior { registrations: vec![kid_registers], ..Default::default() } });
        for (i, (cap, contract, needs, path, fail, children)) in providers.into_iter().enumerate() {
            let operations = [
                ("add".to_string(), Operation::default()),
                ("offer".to_string(), Operation { phase: Some(Phase::Offer), refers: [("to".to_string(), "add".to_string())].into(), ..Default::default() }),
                ("own".to_string(), Operation { exclusive: true, ..Default::default() }),
            ].into();
            let manifest = Manifest {
                provides: [(CAPS[cap].to_string(), Provided { version: contract.into(), entrypoint: "E".into(), operations, implements: BTreeMap::new() })].into(),
                routes: path.map(route).unwrap_or_default(), ..Default::default()
            };
            build(&mut u, format!("p{i}"), &needs, cap, manifest, fail, &children);
        }
        for (i, (needs, path, fail)) in consumers.into_iter().enumerate() {
            build(&mut u, format!("k{i}"), &needs, CAPS.len(), Manifest { routes: path.map(route).unwrap_or_default(), ..Default::default() }, fail, &[]);
        }
        u
    })
}

fn audience() -> impl Strategy<Value = Audience> {
    (select(&[0u32, 30, 100][..]), proptest::bool::ANY).prop_map(|(percent, listed)| Audience { percent, subjects: if listed { vec!["ada".to_string()] } else { Vec::new() } })
}

/// A component, and sometimes an audience for it and a variant beside it. Only consumers are
/// split: a component that provides a capability cannot be. The variant is any consumer, so it
/// may share its component's route, claim another, or want something its component does not.
fn components(u: &Universe) -> BoxedStrategy<BTreeMap<String, EntrySpec>> {
    let names: Vec<String> = u.keys().filter(|r| !r.starts_with("kid@")).cloned().collect();
    let consumers: Vec<String> = u.keys().filter(|r| r.starts_with('k') && !r.starts_with("kid@")).cloned().collect();
    let u = u.clone();
    let split = (proptest::option::weighted(0.3, audience()), proptest::option::weighted(0.4, (select(consumers), select(vec![Json::Null, json!(1)]), audience())));
    vec((select(names), select(vec![Json::Null, json!(1), json!(2)]), split), 0..=6)
        .prop_map(move |list| list.into_iter().map(|(r, config, (audience, variant))| {
            let name = r.split('@').next().unwrap().to_string();
            let mut spec = entry(&u, &r, config);
            if name.starts_with('k') {
                spec.audience = audience;
                if let Some((other, config, audience)) = variant {
                    let v = entry(&u, &other, config);
                    spec.variants.insert("next".to_string(), VariantSpec { artifact: v.artifact, manifest: v.manifest, config: v.config, audience });
                }
            }
            (name, spec)
        }).collect())
        .boxed()
}

fn imports() -> impl Strategy<Value = BTreeMap<String, Vec<String>>> {
    subsequence(CAPS.to_vec(), 0..=CAPS.len()).prop_map(|caps| {
        if caps.is_empty() { BTreeMap::new() } else { [("main".to_string(), caps.iter().map(|c| c.to_string()).collect())].into() }
    })
}

/// A random composition over a fixed scope skeleton: a main scope, a template, and two scopes
/// that extend the template and import some capabilities from main.
fn composition(u: &Universe) -> impl Strategy<Value = Desired> {
    (components(u), components(u), components(u), imports(), components(u), imports()).prop_map(|(main, tpl, s1, i1, s2, i2)| {
        let store = |components, imports| ScopeSpec { extends: Some("tpl".into()), imports, components, ..Default::default() };
        Desired { scopes: [
            ("main".to_string(), ScopeSpec { components: main, ..Default::default() }),
            ("tpl".to_string(), ScopeSpec { is_abstract: true, components: tpl, ..Default::default() }),
            ("s1".to_string(), store(s1, i1)),
            ("s2".to_string(), store(s2, i2)),
        ].into(), ..Default::default() }
    })
}

type History = Vec<(Desired, usize, bool)>;

fn scenario() -> impl Strategy<Value = (Universe, History, u32)> {
    universe().prop_flat_map(|u| {
        let history = vec((composition(&u), 0usize..=40, (0..6u8).prop_map(|n| n == 0)), 1..=6);
        (Just(u), history, any::<u32>())
    })
}

/// Apply a history of edits under a random schedule, without waiting for the system to settle
/// between edits. Returns the simulation and the last composition that was accepted.
fn replay(u: &Universe, history: &History, seed: u32, crashes: bool) -> (Sim, Desired) {
    replayed(Sim::random(u, seed), history, crashes)
}

fn replayed(mut sim: Sim, history: &History, crashes: bool) -> (Sim, Desired) {
    let mut accepted = Desired::default();
    for (desired, steps_after, crash) in history {
        match set_desired(&mut sim.state, desired.clone()) {
            Ok(()) => accepted = desired.clone(),
            Err(e) => assert_eq!(e.code, "CONFLICT", "{}", e.message),
        }
        sim.steps(*steps_after);
        if crashes && *crash {
            sim.crash();
        }
    }
    sim.settle();
    (sim, accepted)
}

fn from_scratch(u: &Universe, desired: &Desired) -> Structure {
    let mut sim = Sim::new(u);
    set_desired(&mut sim.state, desired.clone()).unwrap();
    sim.settle();
    structure_of(&sim.state).unwrap()
}

fn owned(sim: &Sim) -> Vec<(String, String)> {
    sim.state.effects.iter().map(|e| (sim.state.fibers[&e.fiber].entry.clone(), format!("{}|{}|{}", e.key, e.op, e.id))).collect()
}

proptest! {
    // The temporal property discards most generated cases (no active entry to remove, or the
    // removal would be a replacement), so the cap on discards has to be far above the default.
    // A failing case is saved next to this file and replayed first on the next run.
    #![proptest_config(ProptestConfig {
        max_global_rejects: 1_000_000,
        failure_persistence: Some(Box::new(proptest::test_runner::FileFailurePersistence::Direct("tests/properties.regressions"))),
        ..ProptestConfig::default()
    })]

    /// Progress: every history settles, and settles quiet.
    #[test]
    fn progress((u, history, seed) in scenario()) {
        let (sim, _) = replay(&u, &history, seed, false);
        prop_assert!(quiet(&sim.state).unwrap());
    }

    /// Confluence: any history and schedule reaching a composition is observationally equivalent
    /// to loading it from scratch.
    #[test]
    fn confluence((u, history, seed) in scenario()) {
        let (sim, accepted) = replay(&u, &history, seed, false);
        prop_assert_eq!(structure_of(&sim.state).unwrap(), from_scratch(&u, &accepted));
    }

    /// Recovery: crashes at arbitrary points change nothing about where the system settles.
    #[test]
    fn recovery((u, history, seed) in scenario()) {
        let (sim, accepted) = replay(&u, &history, seed, true);
        prop_assert_eq!(structure_of(&sim.state).unwrap(), from_scratch(&u, &accepted));
        prop_assert_eq!(calc::violations(&sim.state), Vec::<String>::new());
    }

    /// Taking everything there is to take at once, as a host does, and activating side by side what
    /// that begins, ends where taking one step at a time does, crashes or not.
    #[test]
    fn together((u, history, seed) in scenario(), crashes in any::<bool>()) {
        let (sim, accepted) = replayed(Sim::host(&u, seed), &history, crashes);
        prop_assert!(quiet(&sim.state).unwrap());
        prop_assert_eq!(structure_of(&sim.state).unwrap(), from_scratch(&u, &accepted));
        prop_assert_eq!(calc::violations(&sim.state), Vec::<String>::new());
    }

    /// Temporal composability: removing an entry withdraws its registrations and no one else's
    /// that could survive.
    #[test]
    fn temporal_composability((u, history, seed) in scenario(), which in any::<usize>()) {
        let (mut sim, accepted) = replay(&u, &history, seed, false);
        let entries: Vec<EffectiveEntry> = effective_entries(&accepted).unwrap().into_values().filter(|e| sim.fiber(&e.entry).is_some_and(|f| f.state == Lifecycle::Active)).collect();
        prop_assume!(!entries.is_empty());
        let victim = &entries[which % entries.len()];
        // Only remove an entry a scope owns directly, so exactly one fiber is asked to go.
        prop_assume!(accepted.scopes[&victim.scope].components.contains_key(&victim.name));
        let before = owned(&sim);
        let mut next = accepted.clone();
        next.scopes.get_mut(&victim.scope).unwrap().components.remove(&victim.name);
        // Deleting an override can reveal an inherited entry of the same name; that is a replacement, not a removal.
        prop_assume!(!effective_entries(&next).unwrap().contains_key(&victim.entry));
        match set_desired(&mut sim.state, next) {
            Ok(()) => {}
            Err(e) if e.code == "CONFLICT" => return Err(TestCaseError::reject("the smaller composition conflicts with a child's claim")),
            Err(e) => panic!("{}", e.message),
        }
        sim.settle();
        let after = owned(&sim);
        // What goes with it: its variants, and whatever it or they installed.
        prop_assert!(!after.iter().any(|(owner, _)| calc::family_of(calc::root_of(owner)) == victim.entry), "the removed entry left a registration behind");
        // Everyone still active afterwards keeps exactly the registrations it had (or regains them), but for those
        // with what was removed: whoever goes on without it has nobody to register them with.
        let still_active: BTreeSet<&String> = sim.state.fibers.values().filter(|f| f.state == Lifecycle::Active).map(|f| &f.entry).collect();
        let with_it = |what: &str| victim.provides.iter().any(|p| what.starts_with(&format!("{}|", p.key)));
        let mut expected: Vec<&(String, String)> = before.iter().filter(|(owner, what)| still_active.contains(owner) && !with_it(what)).collect();
        let mut kept: Vec<&(String, String)> = after.iter().filter(|e| before.contains(e)).collect();
        expected.sort();
        kept.sort();
        prop_assert_eq!(kept, expected);
    }
}
