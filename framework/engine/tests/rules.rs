//! Deterministic tests: one behaviour each, at the level of the engine alone (no host, no I/O).
#![recursion_limit = "256"]
mod common;
use common::*;
use appd_engine::api::Held;
use appd_engine::calculus::{self as calc, Registration};
use appd_engine::semver::satisfies;
use appd_engine::*;
use serde_json::json;

const EXT: &str = "main/cap:ext";

fn universe() -> Universe {
    serde_json::from_value(json!({
        "host@1.0.0": { "manifest": { "name": "host", "version": "1.0.0", "provides": { "ext": { "version": "1.0.0", "entrypoint": "Ext", "operations": { "add": {}, "offer": { "phase": "offer" } } } } } },
        "host@2.0.0": { "manifest": { "name": "host", "version": "2.0.0", "provides": { "ext": { "version": "1.1.0", "entrypoint": "Ext", "operations": { "add": {}, "offer": { "phase": "offer" } } } } } },
        "host@3.0.0": { "manifest": { "name": "host", "version": "3.0.0", "provides": { "ext": { "version": "2.0.0", "entrypoint": "Ext", "operations": { "add": {} } } } } },
        "a@1.0.0": { "manifest": { "name": "a", "version": "1.0.0", "requires": { "ext": "^1.0.0" }, "routes": [{ "method": "GET", "path": "/a", "entrypoint": "Http" }] },
            "behavior": { "registrations": [{ "capability": "ext", "op": "add", "id": "one", "data": 1 }] } },
        "b@1.0.0": { "manifest": { "name": "b", "version": "1.0.0", "requires": { "ext": "^1.0.0" }, "routes": [{ "method": "GET", "path": "/b", "entrypoint": "Http" }] },
            "behavior": { "registrations": [{ "capability": "ext", "op": "add", "id": "one", "data": 2 }, { "capability": "ext", "op": "add", "id": "two", "data": 3 }] } },
        "guest@1.0.0": { "manifest": { "name": "guest", "version": "1.0.0", "optional": { "ext": "^1.0.0" }, "routes": [{ "method": "GET", "path": "/guest", "entrypoint": "Http" }] },
            "behavior": { "registrations": [{ "capability": "ext", "op": "add", "id": "guest", "data": 4 }] } },
        "torn@1.0.0": { "manifest": { "name": "torn", "version": "1.0.0", "requires": { "ext": "^1.0.0" }, "optional": { "ext": "^1.0.0" } } },
        "stuck@1.0.0": { "manifest": { "name": "stuck", "version": "1.0.0", "requires": { "nowhere": "^1.0.0" }, "provides": { "ext": { "version": "1.0.0", "entrypoint": "Ext", "operations": { "add": {} } } } } },
        "rival@1.0.0": { "manifest": { "name": "rival", "version": "1.0.0", "routes": [{ "method": "get", "path": "/a", "entrypoint": "Http" }] } },
        "rival-ext@1.0.0": { "manifest": { "name": "rival-ext", "version": "1.0.0", "provides": { "ext": { "version": "1.0.0", "entrypoint": "X" } } } },
        "broken@1.0.0": { "manifest": { "name": "broken", "version": "1.0.0", "requires": { "ext": "^1.0.0" }, "routes": [{ "method": "GET", "path": "/broken", "entrypoint": "Http" }] },
            "behavior": { "registrations": [{ "capability": "ext", "op": "add", "id": "x", "data": 0 }, { "capability": "ext", "op": "add", "id": "y", "data": 0 }], "fail": true } },
        "sneaky@1.0.0": { "manifest": { "name": "sneaky", "version": "1.0.0" }, "behavior": { "registrations": [{ "capability": "ext", "op": "add", "id": "x", "data": 0 }] } },
        "pickup@1.0.0": { "manifest": { "name": "pickup", "version": "1.0.0", "drain": true, "requires": { "ext": "^1.0.0", "notify": "^1.0.0" }, "routes": [{ "method": "POST", "path": "/pickup/confirm", "entrypoint": "Http" }] },
            "behavior": { "registrations": [{ "capability": "ext", "op": "offer", "id": "pickup", "data": "method" }, { "capability": "ext", "op": "add", "id": "workflow", "data": "wf" }] } },
        "notify@1.0.0": { "manifest": { "name": "notify", "version": "1.0.0", "provides": { "notify": { "version": "1.0.0", "entrypoint": "N" } } } },
        "notify@1.1.0": { "manifest": { "name": "notify", "version": "1.1.0", "provides": { "notify": { "version": "1.1.0", "entrypoint": "N" } } } },
        "bundle@1.0.0": { "manifest": { "name": "bundle", "version": "1.0.0" }, "behavior": { "children": [{ "name": "x", "component": "a@1.0.0" }, { "name": "y", "component": "leaf@1.0.0" }] } },
        "whole@1.0.0": { "manifest": { "name": "whole", "version": "1.0.0" }, "behavior": { "children": [{ "name": "part", "component": "bundle@1.0.0" }, { "name": "z", "component": "leaf@1.0.0" }] } },
        "twins@1.0.0": { "manifest": { "name": "twins", "version": "1.0.0" }, "behavior": { "children": [{ "name": "x", "component": "leaf@1.0.0" }, { "name": "x", "component": "leaf@1.0.0" }] } },
        "leaf@1.0.0": { "manifest": { "name": "leaf", "version": "1.0.0", "requires": { "ext": "*" } }, "behavior": { "registrations": [{ "capability": "ext", "op": "add", "id": "leaf" }] } },
        "pos@1.0.0": { "manifest": { "name": "pos", "version": "1.0.0", "requires": { "ext": "^1.0.0" }, "provides": { "pos": { "version": "1.0.0", "entrypoint": "Pos" } }, "entities": { "register": { "reads": [2] } } },
            "behavior": { "registrations": [{ "capability": "ext", "op": "add", "id": "pos", "data": "v1" }] } },
        "bag@1.0.0": { "manifest": { "name": "bag", "version": "1.0.0", "embed": true, "routes": [{ "method": "POST", "path": "/bag", "entrypoint": "Http" }, { "method": "POST", "path": "/bag/order", "entrypoint": "Http", "offline": "queue" }], "entities": { "bag": { "copy": "subject" } } } },
        "bag@2.0.0": { "manifest": { "name": "bag", "version": "2.0.0", "embed": { "when": ["house-device"] }, "routes": [{ "method": "POST", "path": "/bag", "entrypoint": "Http" }], "entities": { "bag": { "schema": 2, "reads": [1] } } } },
        "shelf@1.0.0": { "manifest": { "name": "shelf", "version": "1.0.0", "embed": { "when": ["house-device"] }, "sequences": { "tickets": { "lease": 20 } },
            "entities": { "shelf": { "copy": { "when": ["house-device"] }, "merge": { "onHand": "counter", "holds": "fields" } } } } },
        "shelf@1.1.0": { "manifest": { "name": "shelf", "version": "1.1.0", "embed": { "when": ["house-device"] }, "entities": { "shelf": { "copy": { "when": ["house-device"] } } } } },
        "tickets@1.0.0": { "manifest": { "name": "tickets", "version": "1.0.0", "sequences": { "tickets": {} } } },
        "shelf-misspelt@1.0.0": { "manifest": { "name": "shelf-misspelt", "version": "1.0.0", "entities": { "shelf": { "copy": { "when": ["house-device"] }, "merge": { "onHand": "sum" } } } } },
        "slips@1.0.0": { "manifest": { "name": "slips", "version": "1.0.0", "embed": { "when": ["house-device"] }, "routes": [{ "method": "POST", "path": "/slips/back", "entrypoint": "Http", "presented": "offline" }],
            "entities": { "slip": { "copy": "owner", "owner": "slip.customer.id" } } } },
        "slips-unowned@1.0.0": { "manifest": { "name": "slips-unowned", "version": "1.0.0", "entities": { "slip": { "copy": "owner" } } } },
        "slips-misowned@1.0.0": { "manifest": { "name": "slips-misowned", "version": "1.0.0", "entities": { "slip": { "copy": { "when": ["house-device"] }, "owner": "slip.customer.id" } } } },
        "slips-sometimes@1.0.0": { "manifest": { "name": "slips-sometimes", "version": "1.0.0", "routes": [{ "method": "POST", "path": "/slips/back", "entrypoint": "Http", "presented": "sometimes" }] } },
        "shelf-unheld@1.0.0": { "manifest": { "name": "shelf-unheld", "version": "1.0.0", "entities": { "shelf": { "merge": { "onHand": "counter" } } } } },
        "loans@1.0.0": { "manifest": { "name": "loans", "version": "1.0.0", "entities": { "loan": { "keep": "30d", "after": "Remind" }, "book": {}, "shelf": { "after": { "run": "Sort", "offline": "never" } } } } },
        "loans-sometimes@1.0.0": { "manifest": { "name": "loans-sometimes", "version": "1.0.0", "entities": { "loan": { "after": { "run": "Remind", "offline": "sometimes" } } } } },
        "loans-misspelt@1.0.0": { "manifest": { "name": "loans-misspelt", "version": "1.0.0", "entities": { "loan": { "keep": "a month" } } } },
        "loans-counted@1.0.0": { "manifest": { "name": "loans-counted", "version": "1.0.0", "entities": { "loan": { "after": "Remind", "copy": true, "merge": { "times": "counter" } } } } },
        "loans-merged@1.0.0": { "manifest": { "name": "loans-merged", "version": "1.0.0", "entities": { "loan": { "keep": "30d", "copy": true, "merge": { "times": "counter" } } } } },
        "doorman@1.0.0": { "manifest": { "name": "doorman", "version": "1.0.0", "provides": { "house-device": { "version": "1.0.0", "entrypoint": "House" }, "daylight": { "version": "1.0.0", "entrypoint": "Daylight" } } } },
        "sundial@1.0.0": { "manifest": { "name": "sundial", "version": "1.0.0", "requires": { "almanac": "^1.0.0" }, "provides": { "daylight": { "version": "1.0.0", "entrypoint": "Daylight" } } } },
        "almanac@1.0.0": { "manifest": { "name": "almanac", "version": "1.0.0", "when": ["daylight"], "provides": { "almanac": { "version": "1.0.0", "entrypoint": "Almanac" } } } },
        "garden@1.0.0": { "manifest": { "name": "garden", "version": "1.0.0", "when": ["daylight"], "embed": { "when": ["house-device"] }, "requires": { "ext": "^1.0.0" }, "routes": [{ "method": "GET", "path": "/garden", "entrypoint": "Http" }],
            "entities": { "bed": { "copy": { "when": ["house-device"] }, "begin": { "when": ["house-device"] } } } } },
        "patch@1.0.0": { "manifest": { "name": "patch", "version": "1.0.0", "when": ["daylight"] }, "behavior": { "children": [{ "name": "x", "component": "leaf@1.0.0" }] } },
        "selfsure@1.0.0": { "manifest": { "name": "selfsure", "version": "1.0.0", "when": ["sure"], "provides": { "sure": { "version": "1.0.0", "entrypoint": "Sure" } } } },
        "pos@2.0.0": { "manifest": { "name": "pos", "version": "2.0.0", "requires": { "ext": "^1.0.0" }, "provides": { "pos": { "version": "1.1.0", "entrypoint": "Pos" } }, "entities": { "register": { "schema": 2, "reads": [1] } } },
            "behavior": { "registrations": [{ "capability": "ext", "op": "add", "id": "pos", "data": "v2" }] } }
    })).unwrap()
}

fn spec(u: &Universe, reference: &str) -> EntrySpec {
    entry(u, reference, Json::Null)
}

/// A simulation with `name@1.0.0` installed in "main" under `name`, for each name.
fn with(u: &Universe, names: &[&str]) -> Sim {
    let mut s = Sim::new(u);
    for n in names {
        install_entry(&mut s.state, "main", n, spec(u, &format!("{n}@1.0.0"))).unwrap();
    }
    s
}

fn routes(s: &Sim) -> Vec<String> {
    structure_of(&s.state).unwrap().routes.into_keys().collect()
}

fn component(s: &Sim, entry: &str) -> ComponentView {
    structure_of(&s.state).unwrap().components[entry].clone()
}

fn served(s: &Sim, scope: &str) -> Vec<String> {
    snapshot_of(&s.state).unwrap().routes.get(scope).map(|r| r.iter().map(|x| x.path.clone()).collect()).unwrap_or_default()
}

#[test]
fn semver_ranges() {
    assert!(satisfies("1.4.2", "^1.0.0"));
    assert!(!satisfies("2.0.0", "^1.0.0"));
    assert!(satisfies("0.3.9", "^0.3.1") && !satisfies("0.4.0", "^0.3.1"));
    assert!(satisfies("1.2.9", "~1.2.0") && !satisfies("1.3.0", "~1.2.0"));
    assert!(satisfies("1.5.0", ">=1.2.0 <2.0.0") && !satisfies("2.1.0", ">=1.2.0 <2.0.0"));
    assert!(satisfies("3.0.0", "^1.0.0 || ^3.0.0") && satisfies("9.9.9", "*"));
}

#[test]
fn a_component_installed_before_its_dependency_waits_then_activates_on_its_own() {
    let u = universe();
    let mut s = with(&u, &["a"]);
    s.settle();
    assert_eq!(s.fiber("main/a").unwrap().state, Lifecycle::Inactive);
    assert_eq!(json!(component(&s, "main/a")), json!({ "artifact": "a@1.0.0", "digest": "sha:a@1.0.0", "config": null, "status": "pending", "dependsOn": {}, "waitingFor": ["ext"] }));
    assert!(served(&s, "main").is_empty());
    install_entry(&mut s.state, "main", "host", spec(&u, "host@1.0.0")).unwrap();
    s.settle();
    assert_eq!(s.fiber("main/a").unwrap().state, Lifecycle::Active);
    assert_eq!(s.registrations(EXT), ["main/a:add:one"]);
    assert_eq!(served(&s, "main"), ["/a"]);
    assert!(quiet(&s.state).unwrap());
}

#[test]
fn what_a_component_can_do_without_it_waits_for_only_where_somebody_is_there_to_offer_it() {
    let u = universe();
    let mut s = with(&u, &["guest"]);
    let without = |s: &Sim| snapshot_of(&s.state).unwrap().episodes.values().map(|ep| ep.without.clone()).collect::<Vec<_>>();
    s.settle();
    // Nobody offers it: it runs, and what it would have added there is nowhere.
    assert_eq!((component(&s, "main/guest").status, served(&s, "main")), ("active", vec!["/guest".to_string()]));
    assert_eq!((without(&s), s.registrations(EXT)), (vec![vec!["ext".to_string()]], vec![]));
    // Somebody does from now on: it is begun again with them.
    install_entry(&mut s.state, "main", "host", spec(&u, "host@1.0.0")).unwrap();
    s.settle();
    assert_eq!((component(&s, "main/guest").depends_on, s.registrations(EXT)), ([("ext".to_string(), "main/host".to_string())].into(), vec!["main/guest:add:guest".to_string()]));
    assert!(without(&s).concat().is_empty());
    // A version it was not made for is one that is there: it waits, and says for what.
    replace_entry(&mut s.state, "main", "host", spec(&u, "host@3.0.0"), None).unwrap();
    s.settle();
    assert_eq!((component(&s, "main/guest").status, component(&s, "main/guest").waiting_for), ("pending", vec!["ext (^1.0.0, found 2.0.0)".to_string()]));
    // They have gone: it goes on without.
    remove_entry(&mut s.state, "main", "host", false).unwrap();
    s.settle();
    assert_eq!((component(&s, "main/guest").status, without(&s)), ("active", vec![vec!["ext".to_string()]]));
}

#[test]
fn one_that_is_there_and_does_not_run_is_not_taken_for_nobody() {
    let u = universe();
    let mut s = with(&u, &["guest", "stuck"]);
    s.settle();
    assert_eq!((component(&s, "main/guest").status, component(&s, "main/guest").waiting_for), ("pending", vec!["ext".to_string()]));
    assert!(served(&s, "main").is_empty() && quiet(&s.state).unwrap());
    // One way or the other, a manifest says it once.
    let said = install_entry(&mut s.state, "main", "torn", spec(&u, "torn@1.0.0")).unwrap_err();
    assert_eq!((said.code.as_str(), said.message.as_str()), ("BAD_MANIFEST", "torn@1.0.0 says \"ext\" is optional, and that it requires or provides it"));
}

#[test]
fn removing_one_component_reverses_its_effects_and_leaves_anothers_intact() {
    let u = universe();
    let mut s = with(&u, &["host", "a", "b"]);
    s.settle();
    assert_eq!(s.registrations(EXT), ["main/a:add:one", "main/b:add:one", "main/b:add:two"]);
    remove_entry(&mut s.state, "main", "a", false).unwrap();
    s.settle();
    assert_eq!(s.registrations(EXT), ["main/b:add:one", "main/b:add:two"]);
    assert_eq!(routes(&s), ["main/route:GET /b"]);
    assert!(s.fiber("main/a").is_none());
    assert_eq!(s.fiber("main/b").unwrap().state, Lifecycle::Active);
}

#[test]
fn a_failed_activation_is_reversed_completely_and_does_not_disturb_others() {
    let u = universe();
    let mut s = with(&u, &["host", "a", "broken"]);
    s.settle();
    let f = s.fiber("main/broken").unwrap().clone();
    let failure = f.failure.clone().unwrap();
    assert_eq!(f.state, Lifecycle::Inactive);
    assert_eq!((failure.message.as_str(), failure.reverted), ("activation raised", 2));
    assert_eq!(failure.view.get(EXT), Some(&s.fiber("main/host").unwrap().id));
    assert_eq!(s.registrations(EXT), ["main/a:add:one"]);
    assert_eq!(routes(&s), ["main/route:GET /a"]);
    assert_eq!(component(&s, "main/broken").status, "failed");
    assert!(quiet(&s.state).unwrap(), "a failed fiber does not keep the system busy");
    let (before, first_attempt) = (s.state.seq, failure.episode);
    s.settle();
    assert_eq!(s.state.seq, before, "a failed activation is not retried against an unchanged world");
    retry_entry(&mut s.state, "main/broken").unwrap();
    s.settle();
    let second_attempt = s.fiber("main/broken").unwrap().failure.as_ref().unwrap().episode;
    assert!(second_attempt > first_attempt, "an explicit retry runs it again");
    replace_entry(&mut s.state, "main", "host", spec(&u, "host@2.0.0"), None).unwrap();
    s.settle();
    assert!(s.fiber("main/broken").unwrap().failure.as_ref().unwrap().episode > second_attempt, "a changed provider is a changed environment: it is tried again by itself");
    remove_entry(&mut s.state, "main", "host", false).unwrap();
    s.settle();
    assert_eq!(component(&s, "main/broken").status, "pending", "with its dependency gone the old failure no longer describes it");
}

#[test]
fn a_component_may_only_touch_capabilities_it_declared() {
    let u = universe();
    let mut s = with(&u, &["host", "sneaky"]);
    s.settle();
    assert!(s.fiber("main/sneaky").unwrap().failure.as_ref().unwrap().message.contains("does not declare capability \"ext\""));
    assert!(s.registrations(EXT).is_empty());
}

#[test]
fn a_second_claimant_of_a_route_or_capability_is_rejected_and_changes_nothing() {
    let u = universe();
    let mut s = with(&u, &["host", "a"]);
    s.settle();
    let before = s.state.clone();
    assert_eq!(install_entry(&mut s.state, "main", "rival", spec(&u, "rival@1.0.0")).unwrap_err().code, "CONFLICT");
    assert_eq!(install_entry(&mut s.state, "main", "rival-ext", spec(&u, "rival-ext@1.0.0")).unwrap_err().code, "CONFLICT");
    assert_eq!(s.state, before);
    // The same claim in a different scope is a different key, so it is admitted.
    install_entry(&mut s.state, "other", "rival", spec(&u, "rival@1.0.0")).unwrap();
    s.settle();
    assert_eq!(routes(&s), ["main/route:GET /a", "other/route:GET /a"]);
    remove_entry(&mut s.state, "other", "rival", false).unwrap();
    s.settle();
    assert_eq!(routes(&s), ["main/route:GET /a"], "removing one claimant leaves the other's route");
}

#[test]
fn replacing_a_provider_restarts_its_dependents_against_the_new_one_in_order() {
    let u = universe();
    let mut s = with(&u, &["host", "a", "b"]);
    s.settle();
    let old_host = s.fiber("main/host").unwrap().id.clone();
    let old_a = s.fiber("main/a").unwrap().clone();
    let old_episode = old_a.episode.unwrap();
    s.trace.clear();
    replace_entry(&mut s.state, "main", "host", spec(&u, "host@2.0.0"), None).unwrap();
    s.settle();
    let new_host = s.fiber("main/host").unwrap().id.clone();
    let a = s.fiber("main/a").unwrap();
    assert_ne!(new_host, old_host);
    assert_eq!(a.id, old_a.id, "the dependent is the same fiber, re-activated");
    assert!(a.episode.unwrap() > old_episode);
    assert_eq!(a.view.as_ref().unwrap().get(EXT), Some(&new_host));
    assert_eq!(s.registrations(EXT), ["main/a:add:one", "main/b:add:one", "main/b:add:two"], "no duplicates, no leftovers");
    // Ordering (Theorem 70): every dependent unloads before the provider it committed to.
    let at = |line: String| s.trace.iter().position(|t| *t == line).unwrap();
    let b = s.fiber("main/b").unwrap().id.clone();
    assert!(at(format!("unload {}", old_a.id)) < at(format!("unload {old_host}")) && at(format!("unload {b}")) < at(format!("unload {old_host}")));
    let late = Registration { capability: "ext".into(), op: "add".into(), id: "late".into(), ..Default::default() };
    assert_eq!(calc::register(&mut s.state, &old_a.id, old_episode, late).unwrap_err().code, "STALE_EPISODE", "an old activation cannot register anything");
}

#[test]
fn an_incompatible_contract_version_leaves_the_consumer_waiting_and_says_why() {
    let u = universe();
    let mut s = Sim::new(&u);
    install_entry(&mut s.state, "main", "host", spec(&u, "host@3.0.0")).unwrap();
    install_entry(&mut s.state, "main", "a", spec(&u, "a@1.0.0")).unwrap();
    s.settle();
    assert_eq!(component(&s, "main/a").waiting_for, ["ext (^1.0.0, found 2.0.0)"]);
    replace_entry(&mut s.state, "main", "host", spec(&u, "host@2.0.0"), None).unwrap();
    s.settle();
    assert_eq!(s.fiber("main/a").unwrap().state, Lifecycle::Active);
}

#[test]
fn a_draining_component_stops_offering_at_once_but_keeps_serving_until_its_obligations_end() {
    let u = universe();
    let mut s = with(&u, &["host", "notify", "pickup"]);
    s.settle();
    assert_eq!(s.registrations(EXT), ["main/pickup:add:workflow", "main/pickup:offer:pickup"]);
    hold(&mut s.state, "main/pickup", "order-1");

    // Replacing a dependency is transitional: the entry will run again, so nothing is pinned.
    replace_entry(&mut s.state, "main", "notify", spec(&u, "notify@1.1.0"), None).unwrap();
    s.settle();
    assert_eq!(s.fiber("main/pickup").unwrap().state, Lifecycle::Active);
    assert!(quiet(&s.state).unwrap());

    // Removing a dependency is terminal for pickup: it drains.
    remove_entry(&mut s.state, "main", "notify", false).unwrap();
    s.settle();
    let pickup = s.fiber("main/pickup").unwrap().clone();
    assert_eq!(pickup.state, Lifecycle::Unloading);
    assert_eq!(component(&s, "main/pickup").status, "draining");
    assert_eq!(s.registrations(EXT), ["main/pickup:add:workflow"], "no longer offered; the workflow still registered");
    assert_eq!(served(&s, "main"), ["/pickup/confirm"], "the confirm route still serves");
    let notify = s.state.fibers.values().find(|f| f.name == "notify").unwrap().clone();
    assert_eq!(notify.state, Lifecycle::Unloading, "the dependency it still needs is held back by the guard");
    assert_eq!(snapshot_of(&s.state).unwrap().episodes[&calc::episode_key(&pickup)].view["notify"].episode, calc::episode_key(&notify));
    assert!(!quiet(&s.state).unwrap());

    release(&mut s.state, "main/pickup", "order-1");
    s.settle();
    assert_eq!(s.fiber("main/pickup").unwrap().state, Lifecycle::Inactive);
    assert!(s.registrations(EXT).is_empty());
    assert!(!s.state.fibers.values().any(|f| f.name == "notify"));
    assert!(quiet(&s.state).unwrap());
}

/// `hall` could do without `lamp`, so it starts again when that goes. It installs a `bell`, which the leaving `porter` still needs.
#[test]
fn whoever_starts_again_waits_until_what_it_had_installed_is_gone() {
    let cap = |name: &str| json!({ name: { "version": "1.0.0", "entrypoint": "E" } });
    let u: Universe = serde_json::from_value(json!({
        "lamp@1.0.0": { "manifest": { "name": "lamp", "version": "1.0.0", "provides": cap("lamp") } },
        "bell@1.0.0": { "manifest": { "name": "bell", "version": "1.0.0", "provides": cap("bell") } },
        "hall@1.0.0": { "manifest": { "name": "hall", "version": "1.0.0", "optional": { "lamp": "*" } }, "behavior": { "children": [{ "name": "bell", "component": "bell@1.0.0" }] } },
        "porter@1.0.0": { "manifest": { "name": "porter", "version": "1.0.0", "drain": true, "requires": { "bell": "*" } } }
    })).unwrap();
    let names = ["lamp", "hall", "porter"];
    // In the canonical order, as a host does it, and in any other.
    for mut s in [Sim::new(&u)].into_iter().chain((0..50).map(|seed| Sim::host(&u, seed))).chain((0..200).map(|seed| Sim::random(&u, seed))) {
        for name in names {
            install_entry(&mut s.state, "main", name, spec(&u, &format!("{name}@1.0.0"))).unwrap();
        }
        s.settle();
        hold(&mut s.state, "main/porter", "guest-1");
        remove_entry(&mut s.state, "main", "porter", false).unwrap();
        remove_entry(&mut s.state, "main", "lamp", false).unwrap();
        s.settle();
        let hall = s.fiber("main/hall").unwrap();
        assert_eq!((hall.state, &hall.failure), (Lifecycle::Inactive, &None), "the bell is still there for the porter: {:?}", s.trace);
        release(&mut s.state, "main/porter", "guest-1");
        s.settle();
        assert!(["main/hall", "main/hall>bell"].iter().all(|entry| s.fiber(entry).unwrap().state == Lifecycle::Active), "{:?}", s.trace);
    }
}

#[test]
fn a_forced_removal_abandons_obligations_and_reports_them() {
    let u = universe();
    let mut s = with(&u, &["host", "notify", "pickup"]);
    s.settle();
    hold(&mut s.state, "main/pickup", "order-9");
    assert!(remove_entry(&mut s.state, "main", "pickup", false).unwrap().is_empty());
    s.settle();
    assert_eq!(s.state.fibers.values().find(|f| f.name == "pickup").unwrap().state, Lifecycle::Unloading);
    install_entry(&mut s.state, "main", "pickup", spec(&u, "pickup@1.0.0")).unwrap();
    s.settle();
    assert_eq!(s.fiber("main/pickup").unwrap().state, Lifecycle::Active, "re-adding the entry ends the drain; obligations carried over");
    assert_eq!(json!(remove_entry(&mut s.state, "main", "pickup", true).unwrap()), json!({ "main/pickup": ["order-9"] }));
    s.settle();
    assert!(!s.state.fibers.values().any(|f| f.name == "pickup"));
}

#[test]
fn a_scope_imports_a_name_from_one_place() {
    let u = universe();
    let desired = |store: serde_json::Value| -> Desired { serde_json::from_value(json!({ "scopes": {
        "east": { "components": { "host": spec(&u, "host@1.0.0") } },
        "west": { "components": { "host": spec(&u, "host@1.0.0") } },
        "all": { "abstract": true, "imports": { "east": ["ext"] } },
        "store": store
    } })).unwrap() };
    let mut s = Sim::new(&u);
    let refused = set_desired(&mut s.state, desired(json!({ "imports": { "east": ["ext"], "west": ["ext"] } }))).unwrap_err();
    assert_eq!(refused.code, "BAD_IMPORT");
    assert!(refused.message.contains("\"east\" and from \"west\""), "{}", refused.message);
    // A scope may still say otherwise than the template it extends.
    set_desired(&mut s.state, desired(json!({ "extends": "all", "imports": { "west": ["ext"] } }))).unwrap();
}

#[test]
fn scopes_run_different_versions_and_share_only_what_they_import() {
    let u = universe();
    let mut s = Sim::new(&u);
    let desired: Desired = serde_json::from_value(json!({ "scopes": {
        "main": { "components": { "host": spec(&u, "host@1.0.0") } },
        "store": { "abstract": true, "imports": { "main": ["ext"] }, "components": { "pos": spec(&u, "pos@1.0.0") } },
        "store-1": { "extends": "store", "components": {} },
        "store-2": { "extends": "store", "components": { "pos": spec(&u, "pos@2.0.0") } }
    } })).unwrap();
    set_desired(&mut s.state, desired).unwrap();
    s.settle();
    let st = structure_of(&s.state).unwrap();
    assert_eq!(st.components["store-1/pos"].artifact, "pos@1.0.0");
    assert_eq!(st.components["store-2/pos"].artifact, "pos@2.0.0");
    assert!(!st.components.contains_key("store/pos"), "a template is never instantiated");
    assert_eq!(json!(st.components["store-1/pos"].depends_on), json!({ "ext": "main/host" }));
    assert_eq!(s.registrations(EXT), ["store-1/pos:add:pos", "store-2/pos:add:pos"], "both register with the shared capability");
    assert_eq!(st.capabilities.keys().collect::<Vec<_>>(), ["main/cap:ext", "store-1/cap:pos", "store-2/cap:pos"]);
    let one = s.fiber("store-1/pos").unwrap().episode;
    define_scope(&mut s.state, "store-2", ScopeDef::default()).unwrap();
    replace_entry(&mut s.state, "store-2", "pos", spec(&u, "pos@1.0.0"), None).unwrap();
    s.settle();
    assert_eq!(component(&s, "store-2/pos").artifact, "pos@1.0.0");
    assert_eq!(s.fiber("store-1/pos").unwrap().episode, one, "the other store was not touched");
}

#[test]
fn a_component_can_install_children_and_they_leave_with_it() {
    let u = universe();
    let mut s = with(&u, &["host", "bundle"]);
    s.settle();
    assert_eq!(s.registrations(EXT), ["main/bundle>x:add:one", "main/bundle>y:add:leaf"]);
    assert_eq!(install_entry(&mut s.state, "main", "a", spec(&u, "a@1.0.0")).unwrap_err().code, "CONFLICT", "a child's route is a real claim");
    let before = s.state.clone();
    assert_eq!(remove_entry(&mut s.state, "main", "bundle>x", false).unwrap_err().code, "OWNED", "a child goes only with its parent");
    assert_eq!(replace_entry(&mut s.state, "main", "bundle>x", spec(&u, "leaf@1.0.0"), None).unwrap_err().code, "OWNED");
    assert_eq!(remove_entry(&mut s.state, "main", "bundle>nobody", false).unwrap_err().code, "NOT_FOUND");
    assert_eq!(s.state, before);
    remove_entry(&mut s.state, "main", "bundle", false).unwrap();
    s.settle();
    assert!(s.registrations(EXT).is_empty());
    assert_eq!(s.state.fibers.len(), 1);
    install_entry(&mut s.state, "main", "a", spec(&u, "a@1.0.0")).unwrap();
    s.settle();
    assert_eq!(s.fiber("main/a").unwrap().state, Lifecycle::Active);
}

/// Found by the random histories (`confluence`): a scope stops importing something and imports it again while a component is
/// starting, and one of the two that this installs was connected to somebody else for good.
#[test]
fn what_a_component_installs_is_connected_as_the_component_itself_was() {
    let u = universe();
    let mut s = Sim::new(&u);
    let desired = |imports: Json| -> Desired {
        serde_json::from_value(json!({ "scopes": { "main": {}, "branch": { "imports": imports, "components": { "host": spec(&u, "host@1.0.0"), "bundle": spec(&u, "bundle@1.0.0") } } } })).unwrap()
    };
    let imported = desired(json!({ "main": ["ext"] }));
    set_desired(&mut s.state, imported.clone()).unwrap();
    while s.fiber("branch/bundle").is_none_or(|f| f.state != Lifecycle::Reloading) {
        assert!(s.step());
    }
    // Two edits come before anybody looks what is to be done about the first.
    set_desired(&mut s.state, desired(json!({}))).unwrap();
    let bundle = s.fiber("branch/bundle").unwrap().clone();
    let told = dispatch(&json!({ "state": s.state, "request": { "op": "instantiate", "fiber": bundle.id, "episode": bundle.episode, "name": "z", "spec": spec(&u, "leaf@1.0.0") } }));
    let z = told["ok"]["state"]["fibers"].as_object().unwrap().values().find(|f| f["entry"] == "branch/bundle>z").unwrap().clone();
    assert_eq!(z["requires"][0]["key"], EXT);
    assert!(s.step());
    assert!(s.fiber("branch/bundle>x").is_some() && s.fiber("branch/bundle>y").is_none(), "one is installed before the second edit, and one after it");
    set_desired(&mut s.state, imported.clone()).unwrap();
    s.settle();
    assert_eq!(s.fiber("branch/bundle").unwrap().id, bundle.id, "it is what it was, and stays");
    for child in ["branch/bundle>x", "branch/bundle>y"] {
        assert_eq!(component(&s, child).waiting_for, ["ext"], "{child} waits for the one of the scope it is imported from");
    }
    let mut fresh = Sim::new(&u);
    set_desired(&mut fresh.state, imported).unwrap();
    fresh.settle();
    assert_eq!(structure_of(&s.state).unwrap(), structure_of(&fresh.state).unwrap());
}

#[test]
fn children_have_children_of_their_own_and_all_leave_together() {
    let u = universe();
    let mut s = with(&u, &["host", "whole"]);
    s.settle();
    assert_eq!(s.registrations(EXT), ["main/whole>part>x:add:one", "main/whole>part>y:add:leaf", "main/whole>z:add:leaf"]);
    for (name, parent) in [("whole>part", "whole"), ("whole>part>x", "whole>part")] {
        let refused = remove_entry(&mut s.state, "main", name, false).unwrap_err();
        assert_eq!(refused.code, "OWNED");
        assert!(refused.message.contains(&format!("belongs to it: replace or remove \"{parent}\"")), "{}", refused.message);
    }
    remove_entry(&mut s.state, "main", "whole", false).unwrap();
    s.settle();
    assert!(s.registrations(EXT).is_empty());
    assert_eq!(s.state.fibers.len(), 1, "nothing is left at any depth");
    assert!(quiet(&s.state).unwrap());
}

#[test]
fn a_component_cannot_install_two_children_under_one_name() {
    let u = universe();
    let mut s = with(&u, &["host", "twins"]);
    s.settle();
    let failure = s.fiber("main/twins").unwrap().failure.clone().unwrap();
    assert!(failure.message.contains("main/twins>x is already installed"), "{}", failure.message);
    assert_eq!(component(&s, "main/twins").status, "failed");
    assert!(!s.state.fibers.values().any(|f| f.entry == "main/twins>x"), "the first child went with the failed activation");
    assert!(s.registrations(EXT).is_empty());
    assert!(quiet(&s.state).unwrap());
    // The interface refuses a child name that could not be told apart from an entry of its own.
    let parent = s.fiber("main/host").unwrap().id.clone();
    let refused = dispatch(&json!({ "state": s.state, "request": { "op": "instantiate", "fiber": parent, "episode": 1, "name": "a>b", "spec": spec(&u, "leaf@1.0.0") } }));
    assert_eq!(refused["error"]["code"], "BAD_NAME");
}

#[test]
fn a_crash_in_the_middle_of_an_activation_leaves_no_orphans_and_no_duplicates() {
    let u = universe();
    let mut s = with(&u, &["host", "a", "b"]);
    while !(s.fiber("main/b").is_some_and(|f| f.state == Lifecycle::Reloading) && s.registrations(EXT).contains(&"main/b:add:one".to_string())) {
        assert!(s.step());
    }
    assert!(!s.registrations(EXT).contains(&"main/b:add:two".to_string()), "interrupted between b's two registrations");
    let interrupted = s.fiber("main/b").unwrap().episode.unwrap();
    s.crash();
    assert_eq!(s.fiber("main/b").unwrap().state, Lifecycle::Unloading);
    s.settle();
    assert_eq!(s.registrations(EXT), ["main/a:add:one", "main/b:add:one", "main/b:add:two"]);
    assert!(s.fiber("main/b").unwrap().episode.unwrap() > interrupted);
    assert_eq!(status_of(&s.state).unwrap()["violations"], json!([]));
}

#[test]
fn components_that_wait_for_nothing_of_each_other_activate_side_by_side() {
    let u = universe();
    let mut s = with(&u, &["host", "a", "b"]);
    let state = |s: &Sim, entry: &str| s.fiber(entry).unwrap().state;
    let taken = advanced(&mut s.state).unwrap();
    assert_eq!(state(&s, "main/host"), Lifecycle::Active, "it has nothing to do when it activates");
    assert_eq!((state(&s, "main/a"), state(&s, "main/b")), (Lifecycle::Reloading, Lifecycle::Reloading), "both waited for the host alone");
    assert_eq!(taken.iter().map(|(_, event)| event.kind.as_str()).collect::<Vec<_>>(), ["insert", "insert", "insert", "begin", "finish", "begin", "begin"]);
    assert!(advanced(&mut s.state).unwrap().is_empty(), "the rest waits for them");
}

#[test]
fn an_activation_its_host_could_not_carry_through_is_begun_again() {
    let u = universe();
    let mut s = with(&u, &["host", "a", "b"]);
    advanced(&mut s.state).unwrap();
    let (a, b) = (s.fiber("main/a").unwrap().clone(), s.fiber("main/b").unwrap().episode);
    let out = abandon(&mut s.state, &a.id, a.episode.unwrap()).unwrap();
    assert_eq!((out.kind.as_str(), out.episode), ("recover", a.episode));
    assert_eq!(abandon(&mut s.state, &a.id, a.episode.unwrap()), None, "it is out already");
    advanced(&mut s.state).unwrap();
    let again = s.fiber("main/a").unwrap();
    assert_eq!((again.state, again.failure.is_none()), (Lifecycle::Reloading, true), "nothing is held against it");
    assert!(again.episode > a.episode);
    assert_eq!(s.fiber("main/b").unwrap().episode, b, "what activates beside it goes on");
    assert_eq!(abandon(&mut s.state, &a.id, a.episode.unwrap()), None, "what is said of the first says nothing of the second");
}

#[test]
fn the_json_interface_changes_nothing_when_an_operation_is_refused() {
    let u = universe();
    let mut s = with(&u, &["host", "a"]);
    s.settle();
    let refused = dispatch(&json!({ "state": s.state, "request": { "op": "install", "scope": "main", "name": "rival", "spec": spec(&u, "rival@1.0.0"), "force": false, "stop": [] } }));
    assert_eq!(refused["error"]["code"], "CONFLICT");
    assert!(refused.get("ok").is_none(), "a refusal carries no state");
    let accepted = dispatch(&json!({ "state": s.state, "request": { "op": "remove", "scope": "main", "name": "a", "force": false } }));
    let mut state: State = serde_json::from_value(accepted["ok"]["state"].clone()).unwrap();
    while let Some(taken) = dispatch(&json!({ "state": state, "request": { "op": "advance" } }))["ok"].get("state").cloned() {
        state = serde_json::from_value(taken).unwrap();
    }
    assert_eq!(dispatch(&json!({ "state": state, "request": { "op": "structure" } }))["ok"]["result"]["summary"], json!({ "components": 1, "active": 1, "capabilities": 1, "routes": 0, "entities": 0, "registrations": 0, "waiting": 0 }));
    // A request the engine cannot read is refused the same way: an error, and no state.
    assert_eq!(dispatch(&json!({ "state": state, "request": { "op": "uninstall" } }))["error"]["code"], "BAD_REQUEST");
    assert_eq!(dispatch(&json!({ "state": state, "request": { "op": "hold", "entry": "main/host" } }))["error"]["code"], "BAD_REQUEST");
}

#[test]
fn an_engine_goes_on_from_what_it_wrote_down_and_from_nothing_else() {
    let u = universe();
    let ask = |held: &mut Held, request: Json| serde_json::from_slice::<Json>(&held.ask(&serde_json::to_vec(&request).unwrap())).unwrap();
    let install = |name: &str, reference: &str| json!({ "op": "install", "scope": "main", "name": name, "spec": spec(&u, reference), "force": false, "stop": [] });
    let mut held = Held::open(b"").unwrap();
    assert_eq!(ask(&mut held, json!({ "op": "advance" }))["ok"], json!({ "result": [] }), "nothing is in it");
    for (name, reference) in [("host", "host@1.0.0"), ("a", "a@1.0.0")] {
        assert_eq!(ask(&mut held, install(name, reference))["ok"]["changed"], true);
    }
    ask(&mut held, json!({ "op": "advance" }));
    // What is refused may have gone some way before it was: nothing of that is left.
    let before = held.written().to_vec();
    assert_eq!(ask(&mut held, install("rival", "rival@1.0.0"))["error"]["code"], "CONFLICT");
    assert_eq!(ask(&mut held, json!({ "op": "register", "fiber": "main/host#1", "episode": 99, "registration": { "capability": "ext", "op": "add", "id": "x" } }))["error"]["code"], "STALE_EPISODE");
    assert_eq!(held.written(), before);
    // Looking changes nothing either, and says so.
    assert!(ask(&mut held, json!({ "op": "status" }))["ok"].get("changed").is_none());
    // Two that were opened with the same answer the same from then on.
    let mut again = Held::open(&before).unwrap();
    assert_eq!(again.written(), before);
    for request in [json!({ "op": "wiring" }), install("b", "b@1.0.0"), json!({ "op": "advance" }), json!({ "op": "structure" }), json!({ "op": "snapshot" })] {
        assert_eq!(ask(&mut held, request.clone()), ask(&mut again, request));
        assert_eq!(held.written(), again.written());
    }
    assert!(Held::open(b"{ \"seq\": \"one\" }").is_err());
}

fn held(u: &Universe, reference: &str, embed: Option<Json>, config: Json) -> EntrySpec {
    EntrySpec { embed: embed.map(|said| serde_json::from_value(said).unwrap()), ..entry(u, reference, config) }
}

fn house() -> Json {
    json!({ "when": ["main/cap:house-device"] })
}

/// Whether a component of "main" is embedded, whether its team says it may be, and why the
/// first is less than the second.
fn embedding_of(s: &Sim, name: &str) -> Json {
    let snap = snapshot_of(&s.state).unwrap();
    let ep = snap.episodes.values().find(|e| e.entry == format!("main/{name}") && e.state == Lifecycle::Active).unwrap();
    json!([ep.embed, ep.may, ep.held])
}

#[test]
fn a_component_is_embedded_where_its_team_says_unless_the_composition_holds_it_back() {
    let u = universe();
    let mut s = Sim::new(&u);
    // The team says any device; the composition says nothing.
    install_entry(&mut s.state, "main", "bag", held(&u, "bag@1.0.0", None, Json::Null)).unwrap();
    s.settle();
    assert_eq!(embedding_of(&s, "bag"), json!([true, true, null]));
    let snap = snapshot_of(&s.state).unwrap();
    assert_eq!(snap.episodes.values().next().unwrap().entities["bag"].copy, Some(Copying::Own(Own::Subject)));
    assert_eq!(snap.routes["main"].iter().find(|r| r.path == "/bag/order").unwrap().offline.as_deref(), Some("queue"));
    // The composition adds a condition, and then turns it off.
    replace_entry(&mut s.state, "main", "bag", held(&u, "bag@1.0.0", Some(json!({ "when": ["house-device"] })), Json::Null), None).unwrap();
    s.settle();
    assert_eq!(embedding_of(&s, "bag"), json!([house(), true, "composition"]));
    replace_entry(&mut s.state, "main", "bag", held(&u, "bag@1.0.0", Some(json!(false)), Json::Null), None).unwrap();
    s.settle();
    assert_eq!(embedding_of(&s, "bag"), json!([null, true, "composition"]));
    // A component whose team says nothing runs at the origin only, and says nothing about it.
    install_entry(&mut s.state, "main", "host", spec(&u, "host@1.0.0")).unwrap();
    s.settle();
    assert_eq!(embedding_of(&s, "host"), json!([null, null, null]));
    let snap = snapshot_of(&s.state).unwrap();
    assert!(!serde_json::to_string(snap.episodes.values().find(|e| e.entry == "main/host").unwrap()).unwrap().contains("\"embed\""));
}

#[test]
fn a_composition_only_adds_to_what_a_team_says_must_hold() {
    let u = universe();
    let mut s = Sim::new(&u);
    // The team's condition stays, whatever the composition says.
    install_entry(&mut s.state, "main", "bag", held(&u, "bag@2.0.0", Some(json!(true)), Json::Null)).unwrap();
    s.settle();
    assert_eq!(embedding_of(&s, "bag"), json!([house(), house(), null]));
    replace_entry(&mut s.state, "main", "bag", held(&u, "bag@2.0.0", Some(json!({ "when": ["daylight"] })), Json::Null), None).unwrap();
    s.settle();
    assert_eq!(embedding_of(&s, "bag"), json!([{ "when": ["main/cap:daylight", "main/cap:house-device"] }, house(), "composition"]));
    // host says nothing of being embedded: no composition can say it for its team.
    let before = s.state.clone();
    for said in [json!(true), json!({ "when": ["house-device"] })] {
        assert_eq!(install_entry(&mut s.state, "main", "host", held(&u, "host@1.0.0", Some(said), Json::Null)).unwrap_err().code, "UNEMBEDDABLE");
    }
    assert_eq!(s.state, before);
    // Turning off what is embedded nowhere anyway is no harm.
    install_entry(&mut s.state, "main", "host", held(&u, "host@1.0.0", Some(json!(false)), Json::Null)).unwrap();
}

#[test]
fn what_is_not_understood_is_refused_and_never_taken_for_no_condition() {
    for said in [json!("any"), json!("enrolled"), json!({ "whn": ["house-device"] }), json!({ "when": [] }), json!({ "when": "house-device" }), json!({ "when": [""] }), json!({ "when": ["a"], "or": ["b"] }), json!([]), json!(1)] {
        for manifest in [json!({ "name": "x", "version": "1.0.0", "embed": said }), json!({ "name": "x", "version": "1.0.0", "entities": { "k": { "begin": said } } }), json!({ "name": "x", "version": "1.0.0", "entities": { "k": { "copy": said } } })] {
            let wrong = serde_json::from_value::<Manifest>(manifest.clone()).unwrap_err().to_string();
            assert!(wrong.contains("it is true, or { \"when\""), "{manifest}: {wrong}");
        }
    }
    let own: Manifest = serde_json::from_value(json!({ "name": "x", "version": "1.0.0", "entities": { "k": { "copy": "subject" } } })).unwrap();
    assert_eq!(own.entities["k"].copy, Some(Copying::Own(Own::Subject)));
}

#[test]
fn a_component_whose_configuration_names_a_secret_stays_at_the_origin() {
    let u = universe();
    let mut s = Sim::new(&u);
    let secret = json!({ "provider": { "key": { "$secret": "payments/provider-key" } } });
    // Asked for outright, it is refused.
    assert_eq!(install_entry(&mut s.state, "main", "bag", held(&u, "bag@1.0.0", Some(json!(true)), secret.clone())).unwrap_err().code, "SECRET_OFF_ORIGIN");
    // Left to its team, it is embedded nowhere, and says why.
    install_entry(&mut s.state, "main", "bag", held(&u, "bag@1.0.0", None, secret)).unwrap();
    s.settle();
    assert_eq!(component(&s, "main/bag").status, "active");
    assert_eq!(embedding_of(&s, "bag"), json!([null, true, "secret"]));
}

#[test]
fn a_component_with_keys_for_systems_outside_runs_only_where_each_of_them_is_asked_with_another_key() {
    let u = universe();
    let (key, plain) = (json!({ "url": "https://pay.example", "key": { "$secret": "payments/key" } }), json!({ "url": "https://books.example" }));
    let said = |embed: Option<Json>, config: Json| {
        let mut s = Sim::new(&u);
        install_entry(&mut s.state, "main", "bag", held(&u, "bag@2.0.0", embed, config)).map(|_| s.settle())?;
        let snap = snapshot_of(&s.state).unwrap();
        Ok::<_, EngineError>(json!([embedding_of(&s, "bag"), snap.episodes.values().next().unwrap().keyed]))
    };
    let stays = json!([null, house(), "secret"]);
    // No device is given it. (An appd that does not know "keyed" sees that much.) What the composition asks for outright is that too.
    for embed in [None, Some(json!(true))] {
        assert_eq!(said(embed, json!({ "outside": { "pay": key, "books": plain } })).unwrap(), json!([stays, { "embed": house(), "systems": ["pay"] }]));
    }
    assert_eq!(said(Some(json!({ "when": ["daylight"] })), json!({ "outside": { "pay": key, "print": { "headers": { "x": { "$secret": "a" } } } } })).unwrap()[1], json!({ "embed": { "when": ["main/cap:daylight", "main/cap:house-device"] }, "systems": ["pay", "print"] }));
    // The composition holds it back, only the origin can connect to one of them, or it names another secret.
    for (embed, config) in [(Some(json!(false)), json!({ "outside": { "pay": key } })), (None, json!({ "outside": { "pay": key, "log": { "tcp": "log:1", "password": { "$secret": "log" } } } })), (None, json!({ "outside": { "pay": key }, "of": { "$secret": "a" } }))] {
        assert_eq!(said(embed, config.clone()).unwrap(), json!([stays, null]), "{config}");
    }
    assert_eq!(said(Some(json!(true)), json!({ "outside": { "pay": key }, "of": { "$secret": "a" } })).unwrap_err().code, "SECRET_OFF_ORIGIN");
}

#[test]
fn a_system_is_asked_by_devices_where_its_composition_says_so_and_never_with_a_key() {
    let u = universe();
    let at = |to: Json| {
        let mut s = Sim::new(&u);
        install_entry(&mut s.state, "main", "bag", held(&u, "bag@1.0.0", None, json!({ "outside": { "books": to } }))).unwrap();
        s.settle();
        json!(snapshot_of(&s.state).unwrap().episodes.values().next().unwrap().outside)["books"].clone()
    };
    let url = "https://books.example";
    assert_eq!(at(json!({ "url": url, "embed": true })), json!(true));
    assert_eq!(at(json!({ "url": url, "embed": { "when": ["house-device"] }, "publicKey": "pk_1" })), house());
    assert_eq!(at(json!({ "embed": { "url": "http://books.local", "when": ["house-device"] } })), house());
    assert_eq!(at(json!({ "url": url, "embed": { "url": "http://books.local" } })), json!(true));
    for no in [json!({ "url": url }), json!({ "url": url, "embed": false })] {
        assert_eq!((off_origin(&no), at(no)), (Ok(None), Json::Null));
    }
    // Refused when it is applied, and where it was not, no device is told of it.
    let secret = json!({ "$secret": "books/key" });
    for no in [
        json!({ "url": url, "embed": true, "key": secret }), json!({ "url": url, "embed": true, "key": "made-up" }), json!({ "url": url, "embed": true, "password": "p" }), json!({ "url": url, "embed": true, "headers": { "x-of": secret } }),
        json!({ "url": url, "embed": true, "certificate": secret }), json!({ "url": url, "embed": true, "certificate": "made-up" }), json!({ "url": url, "embed": true, "tls": "own" }),
        json!({ "url": url, "embed": true, "headers": { "x-token": "made-up-made-up-made-up" } }), json!({ "url": url, "embed": true, "publicKey": format!("sk_{}_made_up_1", "live") }), json!({ "tcp": "log:1", "embed": true }),
        json!({ "url": url, "embed": true, "auth": "signed" }), json!({ "embed": true }), json!({ "url": url, "embed": "any" }), json!({ "url": url, "embed": { "url": url, "whn": ["a"] } }), json!({ "url": url, "embed": { "when": [] } }),
    ] {
        assert!(off_origin(&no).is_err(), "{no}");
        assert_eq!(at(no.clone()), Json::Null, "{no}");
    }
}

#[test]
fn a_component_whose_configuration_has_a_key_written_out_is_on_no_device() {
    let u = universe();
    let said = |config: Json| {
        let mut s = Sim::new(&u);
        install_entry(&mut s.state, "main", "bag", held(&u, "bag@1.0.0", None, config)).unwrap();
        s.settle();
        embedding_of(&s, "bag")
    };
    let (stays, goes) = (json!([null, true, "key"]), json!([true, true, null]));
    // By what it is called, wherever it stands, and by what the best known begin with.
    for key in [json!({ "apiKey": "made-up-1" }), json!({ "maps": [{ "access_token": "made-up-made-up-made-up" }] }), json!({ "client-secret": "made-up-2" }), json!({ "of": format!("sk_{}_made_up_1", "live") }), json!({ "certificate": "-----BEGIN PRIVATE KEY-----\nMC4" })] {
        assert_eq!(said(key.clone()), stays, "{key}");
    }
    // The name of a secret is no key, and says by itself where the component runs.
    assert_eq!(said(json!({ "apiKey": { "$secret": "maps/provider-key-1" } })), json!([null, true, "secret"]));
    // What is no key, what anybody may see, and what no device is sent.
    for fine in [json!({ "token": "/token", "keys": "https://sign-in.example/keys" }), json!({ "labels": { "password": "Password" } }), json!({ "publicKey": "made-up-3" }), json!({ "publishable_api_key": "made-up-made-up-made-up" }), json!({ "tokens": 30, "secret": true }), json!({ "passwords": "at-least-12" }), json!({ "outside": { "mail": { "password": "made-up-4" } } })] {
        assert_eq!(said(fine.clone()), goes, "{fine}");
    }
}

#[test]
fn holding_a_component_back_restarts_nothing_at_the_origin() {
    let u = universe();
    let mut s = Sim::new(&u);
    install_entry(&mut s.state, "main", "bag", held(&u, "bag@1.0.0", Some(json!(false)), Json::Null)).unwrap();
    s.settle();
    let before = snapshot_of(&s.state).unwrap().episodes.keys().cloned().collect::<Vec<_>>();
    replace_entry(&mut s.state, "main", "bag", held(&u, "bag@1.0.0", None, Json::Null), None).unwrap();
    s.settle();
    assert_eq!(snapshot_of(&s.state).unwrap().episodes.keys().cloned().collect::<Vec<_>>(), before);
    assert_eq!(embedding_of(&s, "bag"), json!([true, true, null]));
}

#[test]
fn a_component_waits_for_whoever_answers_its_condition() {
    let u = universe();
    let mut s = with(&u, &["host", "garden"]);
    s.settle();
    // Nobody says whether there is daylight: it is not run unasked.
    assert_eq!(component(&s, "main/garden").status, "pending");
    assert_eq!(component(&s, "main/garden").waiting_for, ["daylight"]);
    assert!(served(&s, "main").is_empty());
    install_entry(&mut s.state, "main", "doorman", spec(&u, "doorman@1.0.0")).unwrap();
    s.settle();
    let snap = snapshot_of(&s.state).unwrap();
    let garden = snap.episodes.values().find(|e| e.entry == "main/garden").unwrap();
    assert_eq!(garden.when, ["main/cap:daylight"]);
    assert_eq!(garden.view["daylight"].entrypoint, "Daylight");
    // What must hold for a copy to go to a device is named by its key too, and is no need.
    assert_eq!(json!([garden.embed, garden.entities["bed"].copy, garden.entities["bed"].begin]), json!([house(), house(), house()]));
    assert!(!garden.view.contains_key("house-device"));
}

#[test]
fn a_condition_the_composition_adds_is_asked_of_whoever_answers_it_in_that_scope() {
    let u = universe();
    let mut s = with(&u, &["host", "doorman", "a"]);
    s.settle();
    let before = s.fiber("main/a").unwrap().id.clone();
    replace_entry(&mut s.state, "main", "a", EntrySpec { when: vec!["daylight".into()], ..spec(&u, "a@1.0.0") }, None).unwrap();
    s.settle();
    let a = s.fiber("main/a").unwrap();
    assert_ne!(a.id, before, "what it asks for is what it is");
    assert_eq!((a.state, a.when.as_slice()), (Lifecycle::Active, ["main/cap:daylight".to_string()].as_slice()));
    // In a scope that imports the condition, it is the other scope's word that counts.
    define_scope(&mut s.state, "annex", ScopeDef { imports: Some([("main".to_string(), vec!["daylight".to_string(), "ext".to_string()])].into()), ..Default::default() }).unwrap();
    install_entry(&mut s.state, "annex", "garden", spec(&u, "garden@1.0.0")).unwrap();
    s.settle();
    assert_eq!(s.fiber("annex/garden").unwrap().when, ["main/cap:daylight"]);
}

#[test]
fn what_a_component_installs_is_used_under_its_conditions_too() {
    let u = universe();
    let mut state = with(&u, &["host", "doorman", "patch"]).state;
    // Through the engine's own operations, as a host does it.
    let ask = |state: &mut State, request: Json| -> Json {
        let answer = dispatch(&json!({ "state": state, "request": request }));
        if let Some(next) = answer["ok"].get("state") {
            *state = serde_json::from_value(next.clone()).unwrap();
        }
        answer["ok"]["result"].clone()
    };
    let leaf = spec(&u, "leaf@1.0.0");
    let taken = ask(&mut state, json!({ "op": "advance" }));
    let begun = taken.as_array().unwrap().iter().find(|t| t["event"]["type"] == "begin" && t["event"]["fiber"].as_str().unwrap().starts_with("main/patch")).unwrap()["event"].clone();
    assert!(ask(&mut state, json!({ "op": "instantiate", "fiber": begun["fiber"], "episode": begun["episode"], "name": "x", "spec": leaf })).is_string());
    ask(&mut state, json!({ "op": "finish", "fiber": begun["fiber"], "episode": begun["episode"] }));
    let child = state.fibers.values().find(|f| f.entry == "main/patch>x").unwrap();
    assert_eq!(child.when, ["main/cap:daylight"]);
}

#[test]
fn a_condition_that_depends_on_itself_is_refused() {
    let u = universe();
    let mut s = Sim::new(&u);
    let refused = install_entry(&mut s.state, "main", "selfsure", spec(&u, "selfsure@1.0.0")).unwrap_err();
    assert_eq!(refused.code, "CONDITION_CYCLE", "{}", refused.message);
    // The sundial answers whether there is daylight from an almanac that is only read in daylight.
    install_entry(&mut s.state, "main", "sundial", spec(&u, "sundial@1.0.0")).unwrap();
    let refused = install_entry(&mut s.state, "main", "almanac", spec(&u, "almanac@1.0.0")).unwrap_err();
    assert_eq!(refused.code, "CONDITION_CYCLE");
    assert!(refused.message.contains("\"daylight\" holds is answered by main/sundial, which needs main/almanac"), "{}", refused.message);
    // A component that answers whether a device may hold it is no circle: the origin is asked.
    let mut u = u;
    u.get_mut("doorman@1.0.0").unwrap().manifest.embed = Some(Allow::When { when: vec!["house-device".into()] });
    let mut s = with(&u, &["doorman"]);
    s.settle();
    assert_eq!(embedding_of(&s, "doorman"), json!([house(), house(), null]));
}

#[test]
fn a_composition_is_told_what_a_device_will_go_without() {
    let u = universe();
    let mut s = with(&u, &["host", "garden"]);
    s.settle();
    let said = warnings(&s.state).unwrap();
    assert_eq!(said, [
        "main/garden: nobody answers whether \"house-device\" holds, so what it says goes to a device then goes to none",
        "main/garden may be on a device, and while that is offline it goes without \"ext\" (main/host stays at the origin)",
    ]);
    // Where the one it needs may be on fewer devices than it may, that is said as it is.
    let mut u = u;
    u.get_mut("host@1.0.0").unwrap().manifest.embed = Some(Allow::When { when: vec!["house-device".into(), "daylight".into()] });
    let mut s = with(&u, &["host", "garden", "doorman"]);
    s.settle();
    assert_eq!(warnings(&s.state).unwrap(), ["main/garden may be on a device, and while that is offline it goes without \"ext\" where \"daylight\" does not hold (main/host)"]);
    let outcome = dispatch(&json!({ "state": s.state, "request": { "op": "outcome" } }));
    assert_eq!(outcome["ok"]["result"]["warnings"].as_array().unwrap().len(), 1);
}

#[test]
fn a_composition_is_told_whom_a_component_on_a_device_cannot_ask() {
    // Somebody else's rule: whoever lends asks for it, and the answer is not in the data that was registered.
    let mut u = universe();
    let on_a_device = |u: &mut Universe, one: &str, when: Allow| u.get_mut(one).unwrap().manifest.embed = Some(when);
    on_a_device(&mut u, "host@1.0.0", Allow::Plain(true));
    u.get_mut("a@1.0.0").unwrap().behavior.registrations[0].handler = Some("Rule".into());
    let told = |u: &Universe, names: &[&str]| {
        let mut s = with(u, names);
        s.settle();
        warnings(&s.state).unwrap()
    };
    // (What b registers is only read, and every device has that.)
    assert_eq!(told(&u, &["host", "a", "b"]), ["main/host may be on a device, and while that is offline it cannot ask main/a (add): let that go there as well (\"embed\": true), or keep main/host at the origin (embed: false)"]);
    u.get_mut("b@1.0.0").unwrap().behavior.registrations[1].handler = Some("Rule".into());
    on_a_device(&mut u, "b@1.0.0", Allow::When { when: vec!["daylight".into()] });
    assert_eq!(told(&u, &["host", "a", "b", "doorman"]), ["main/host may be on a device, and while that is offline it cannot ask main/a (add), main/b (add where \"daylight\" does not hold): let these go there as well (\"embed\": true), or keep main/host at the origin (embed: false)"]);
    // Where they go wherever it does, there is nothing to say.
    on_a_device(&mut u, "a@1.0.0", Allow::Plain(true));
    on_a_device(&mut u, "b@1.0.0", Allow::Plain(true));
    assert_eq!(told(&u, &["host", "a", "b"]), [""; 0]);
}

#[test]
fn how_a_kind_is_settled_and_what_a_component_numbers_reach_the_data_path() {
    let u = universe();
    let mut s = with(&u, &["shelf"]);
    s.settle();
    let snap = snapshot_of(&s.state).unwrap();
    let shelf = snap.episodes.values().find(|e| e.entry == "main/shelf").unwrap();
    assert_eq!(shelf.entities["shelf"].merge.as_ref().unwrap()["onHand"], "counter");
    assert_eq!(shelf.sequences["tickets"], 20);
    // A kind that says nothing is settled by its one authority, and says nothing here either.
    let mut s = with(&u, &["host", "pos"]);
    s.settle();
    let snap = snapshot_of(&s.state).unwrap();
    let pos = snap.episodes.values().find(|e| e.entry == "main/pos").unwrap();
    assert!(pos.entities["register"].merge.is_none() && pos.sequences.is_empty());
    assert!(!serde_json::to_string(pos).unwrap().contains("sequences"));
}

#[test]
fn a_merge_that_is_misspelt_or_that_no_node_could_hold_is_refused() {
    let u = universe();
    let mut s = Sim::new(&u);
    let before = s.state.clone();
    let refused = install_entry(&mut s.state, "main", "shelf", spec(&u, "shelf-misspelt@1.0.0")).unwrap_err();
    assert_eq!(refused.code, "BAD_MANIFEST");
    assert!(refused.message.contains("counter, fields, last, most, least, union"), "{}", refused.message);
    assert_eq!(install_entry(&mut s.state, "main", "shelf", spec(&u, "shelf-unheld@1.0.0")).unwrap_err().code, "BAD_MANIFEST");
    assert_eq!(s.state, before);
}

#[test]
fn how_long_a_kind_is_kept_and_what_is_run_after_a_change_reach_the_data_path_and_are_refused_where_they_cannot_hold() {
    let u = universe();
    let mut s = with(&u, &["loans"]);
    s.settle();
    let snap = snapshot_of(&s.state).unwrap();
    let loans = snap.episodes.values().find(|e| e.entry == "main/loans").unwrap();
    assert_eq!((loans.entities["loan"].keep, loans.entities["book"].keep), (Some(30 * 86_400), None));
    let after = |kind: &str| loans.entities[kind].after.as_ref().map(|after| (after.run.as_str(), after.offline.as_deref()));
    assert_eq!((after("loan"), after("book"), after("shelf")), (Some(("Remind", None)), None, Some(("Sort", Some("never")))));
    let before = s.state.clone();
    for (bad, why) in [("loans-misspelt@1.0.0", "\"a month\", which is not how long"), ("loans-merged@1.0.0", "settled by merge"), ("loans-counted@1.0.0", "no change is the last"), ("loans-sometimes@1.0.0", "\"never\", or left out")] {
        let refused = install_entry(&mut s.state, "main", "other", spec(&u, bad)).unwrap_err();
        assert!(refused.code == "BAD_MANIFEST" && refused.message.contains(why), "{bad}: {}", refused.message);
    }
    assert_eq!(s.state, before);
    for (said, seconds) in [("5s", Some(5)), ("10m", Some(600)), ("6h", Some(21_600)), ("365d", Some(31_536_000)), ("0d", None), ("d", None), ("1w", None), ("", None), ("99999999d", None), ("-1d", None)] {
        assert_eq!(appd_engine::seconds(said), seconds, "{said}");
    }
}

#[test]
fn a_record_that_is_its_owners_says_where_and_a_route_done_for_someone_there_says_so() {
    let u = universe();
    let mut s = Sim::new(&u);
    install_entry(&mut s.state, "main", "slips", held(&u, "slips@1.0.0", None, Json::Null)).unwrap();
    s.settle();
    let snap = snapshot_of(&s.state).unwrap();
    let slips = snap.episodes.values().find(|e| e.entry == "main/slips").unwrap();
    assert_eq!(slips.entities["slip"].copy, Some(Copying::Own(Own::Owner)));
    assert_eq!(slips.entities["slip"].owner.as_deref(), Some("slip.customer.id"));
    assert_eq!(snap.routes["main"].iter().find(|r| r.path == "/slips/back").unwrap().presented.as_deref(), Some("offline"));
    let before = s.state.clone();
    for bad in ["slips-unowned@1.0.0", "slips-misowned@1.0.0", "slips-sometimes@1.0.0"] {
        assert_eq!(install_entry(&mut s.state, "main", "other", spec(&u, bad)).unwrap_err().code, "BAD_MANIFEST", "{bad}");
    }
    assert_eq!(s.state, before);
}

#[test]
fn a_scopes_numbers_of_one_name_are_one_components_to_hand_out() {
    let u = universe();
    let mut s = with(&u, &["shelf"]);
    s.settle();
    let refused = install_entry(&mut s.state, "main", "tickets", spec(&u, "tickets@1.0.0")).unwrap_err();
    assert_eq!(refused.code, "CONFLICT", "{}", refused.message);
    assert!(refused.message.contains("the numbers \"tickets\""), "{}", refused.message);
    // In another scope they are another counter.
    install_entry(&mut s.state, "other", "tickets", spec(&u, "tickets@1.0.0")).unwrap();
}
