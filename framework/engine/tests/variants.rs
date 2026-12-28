//! Variants and audiences: a component running in more than one version at once, or offered to
//! part of the traffic only. One behaviour per test, at the level of the engine alone.
mod common;
use common::*;
use appd_engine::audience::{assign, Assignment};
use appd_engine::calculus as calc;
use appd_engine::*;
use serde_json::json;
use std::collections::BTreeMap;

const EXT: &str = "main/cap:ext";

fn universe() -> Universe {
    serde_json::from_value(json!({
        "host@1.0.0": { "manifest": { "name": "host", "version": "1.0.0", "provides": { "ext": { "version": "1.0.0", "entrypoint": "Ext", "operations": { "add": {}, "offer": { "phase": "offer" } } } } } },
        "notify@1.0.0": { "manifest": { "name": "notify", "version": "1.0.0", "provides": { "notify": { "version": "1.0.0", "entrypoint": "N" } } } },
        "a@1.0.0": { "manifest": { "name": "a", "version": "1.0.0", "requires": { "ext": "^1.0.0" }, "routes": [{ "method": "GET", "path": "/a", "entrypoint": "Http" }] },
            "behavior": { "registrations": [{ "capability": "ext", "op": "add", "id": "one", "data": 1 }] } },
        "a@2.0.0": { "manifest": { "name": "a", "version": "2.0.0", "requires": { "ext": "^1.0.0" }, "routes": [{ "method": "GET", "path": "/a", "entrypoint": "Http" }, { "method": "GET", "path": "/a/new", "entrypoint": "New" }] },
            "behavior": { "registrations": [{ "capability": "ext", "op": "add", "id": "one", "data": 2 }] } },
        "b@1.0.0": { "manifest": { "name": "b", "version": "1.0.0", "requires": { "ext": "^1.0.0" }, "routes": [{ "method": "GET", "path": "/b", "entrypoint": "Http" }] } },
        "shelf@1.0.0": { "manifest": { "name": "shelf", "version": "1.0.0", "entities": { "shelf": { "copy": { "when": ["house-device"] }, "merge": { "onHand": "counter" } } } } },
        "shelf@1.1.0": { "manifest": { "name": "shelf", "version": "1.1.0", "entities": { "shelf": { "copy": { "when": ["house-device"] } } } } },
        "shelf@1.2.0": { "manifest": { "name": "shelf", "version": "1.2.0", "entities": { "shelf": { "copy": { "when": ["house-device"] }, "merge": { "onHand": "counter" } } } } },
        "needy@1.0.0": { "manifest": { "name": "needy", "version": "1.0.0", "requires": { "ext": "^1.0.0", "notify": "^1.0.0" }, "routes": [{ "method": "GET", "path": "/a", "entrypoint": "Http" }] } },
        "broken@1.0.0": { "manifest": { "name": "broken", "version": "1.0.0", "requires": { "ext": "^1.0.0" }, "routes": [{ "method": "GET", "path": "/a", "entrypoint": "Http" }] },
            "behavior": { "registrations": [{ "capability": "ext", "op": "add", "id": "one", "data": 0 }], "fail": true } },
        "rival-ext@1.0.0": { "manifest": { "name": "rival-ext", "version": "1.0.0", "provides": { "other": { "version": "1.0.0", "entrypoint": "X" } } } },
        "pos@1.0.0": { "manifest": { "name": "pos", "version": "1.0.0", "entities": { "register": {} } } },
        "pos@1.1.0": { "manifest": { "name": "pos", "version": "1.1.0", "entities": { "register": { "schema": 1, "reads": [2] } } } },
        "pos@2.0.0": { "manifest": { "name": "pos", "version": "2.0.0", "entities": { "register": { "schema": 2, "reads": [1] } } } },
        "pickup@1.0.0": { "manifest": { "name": "pickup", "version": "1.0.0", "drain": true, "requires": { "ext": "^1.0.0" },
                "routes": [{ "method": "POST", "path": "/pickup/confirm", "entrypoint": "Confirm" }, { "method": "POST", "path": "/pickup/start", "entrypoint": "Start", "phase": "offer" }] },
            "behavior": { "registrations": [{ "capability": "ext", "op": "offer", "id": "pickup" }, { "capability": "ext", "op": "add", "id": "workflow" }] } },
        "pickup@1.1.0": { "manifest": { "name": "pickup", "version": "1.1.0", "drain": true, "requires": { "ext": "^1.0.0" },
                "routes": [{ "method": "POST", "path": "/pickup/confirm", "entrypoint": "Confirm" }, { "method": "POST", "path": "/pickup/start", "entrypoint": "Start", "phase": "offer" }] },
            "behavior": { "registrations": [{ "capability": "ext", "op": "offer", "id": "pickup" }, { "capability": "ext", "op": "add", "id": "workflow" }] } },
        "bundle@1.0.0": { "manifest": { "name": "bundle", "version": "1.0.0" }, "behavior": { "children": [{ "name": "x", "component": "a@1.0.0" }] } },
        "maker@1.0.0": { "manifest": { "name": "maker", "version": "1.0.0" }, "behavior": { "children": [{ "name": "n", "component": "notify@1.0.0" }] } }
    })).unwrap()
}

fn spec(u: &Universe, reference: &str) -> EntrySpec {
    entry(u, reference, Json::Null)
}

fn only(percent: u32, subjects: &[&str]) -> Audience {
    Audience { percent, subjects: subjects.iter().map(|s| s.to_string()).collect() }
}

fn variant(u: &Universe, reference: &str, audience: Audience) -> VariantSpec {
    let e = spec(u, reference);
    VariantSpec { artifact: e.artifact, manifest: e.manifest, config: e.config, audience }
}

fn with(u: &Universe, names: &[&str]) -> Sim {
    let mut s = Sim::new(u);
    for n in names {
        install_entry(&mut s.state, "main", n, spec(u, &format!("{n}@1.0.0"))).unwrap();
    }
    s.settle();
    s
}

fn structure(s: &Sim) -> Structure {
    structure_of(&s.state).unwrap()
}

fn arms(s: &Sim, family: &str) -> Vec<(String, Option<u32>, bool)> {
    snapshot_of(&s.state).unwrap().splits.get(family).map(|arms| arms.iter().map(|a| (a.entry.clone(), a.audience.as_ref().map(|x| x.percent), a.leaving)).collect()).unwrap_or_default()
}

/// What a request with this subject reaches: the routes it can call, and who it sees registered.
fn reach(s: &Sim, subject: Option<&str>) -> (Vec<String>, Vec<String>) {
    let snap = snapshot_of(&s.state).unwrap();
    let got = assign(&snap.splits, subject, &Assignment::new());
    let sees = |episode: &str, phase: Phase| {
        let e = &snap.episodes[episode];
        got.get(&e.family).is_none_or(|a| a.arm == e.arm && (phase == Phase::Service || a.offered))
    };
    let mut routes: Vec<String> = snap.routes.values().flatten().filter(|r| sees(&r.episode, r.phase)).map(|r| format!("{} by {}", r.path, snap.episodes[&r.episode].entry)).collect();
    let mut entries: Vec<String> = snap.tables.values().flatten().filter(|t| sees(&t.episode, t.phase)).map(|t| format!("{}:{}:{}", t.owner, t.op, t.id)).collect();
    routes.sort();
    entries.sort();
    (routes, entries)
}

#[test]
fn a_variant_runs_beside_its_component_and_each_request_reaches_one_of_them() {
    let u = universe();
    let mut s = with(&u, &["host", "a"]);
    set_variant(&mut s.state, "main", "a", "next", variant(&u, "a@2.0.0", only(0, &["ada"]))).unwrap();
    s.settle();
    assert_eq!(s.fiber("main/a").unwrap().state, Lifecycle::Active);
    assert_eq!(s.fiber("main/a~next").unwrap().state, Lifecycle::Active);
    assert_eq!(s.registrations(EXT), ["main/a:add:one", "main/a~next:add:one"], "each owns its own registration");
    let st = structure(&s);
    assert_eq!(st.components["main/a~next"].artifact, "a@2.0.0");
    assert_eq!(json!(st.components["main/a~next"].audience), json!({ "percent": 0, "subjects": ["ada"] }));
    assert_eq!(st.routes.keys().collect::<Vec<_>>(), ["main/route:GET /a", "main/route:GET /a/new~next", "main/route:GET /a~next"], "a shared route is listed once per variant holding it");
    assert_eq!(arms(&s, "main/a"), [("main/a~next".to_string(), Some(0), false), ("main/a".to_string(), None, false)]);

    assert_eq!(reach(&s, Some("ada")), (vec!["/a by main/a~next".to_string(), "/a/new by main/a~next".to_string()], vec!["main/a~next:add:one".to_string()]));
    assert_eq!(reach(&s, Some("bob")), (vec!["/a by main/a".to_string()], vec!["main/a:add:one".to_string()]));
    assert_eq!(reach(&s, None), reach(&s, Some("bob")), "a request with no subject gets the component itself");
    assert!(quiet(&s.state).unwrap());
    assert_eq!(calc::violations(&s.state), Vec::<String>::new());
}

#[test]
fn changing_who_a_variant_is_offered_to_restarts_nothing() {
    let u = universe();
    let mut s = with(&u, &["host", "a"]);
    set_variant(&mut s.state, "main", "a", "next", variant(&u, "a@2.0.0", only(10, &[]))).unwrap();
    s.settle();
    let before = (s.fiber("main/a").unwrap().clone(), s.fiber("main/a~next").unwrap().clone(), s.state.seq);
    set_variant(&mut s.state, "main", "a", "next", variant(&u, "a@2.0.0", only(50, &["ada"]))).unwrap();
    // The component's own audience changes the same way, and its variants stay.
    replace_entry(&mut s.state, "main", "a", EntrySpec { audience: Some(only(80, &[])), ..spec(&u, "a@1.0.0") }, None).unwrap();
    assert_eq!(next_step(&s.state).unwrap(), None, "an audience is not part of what a fiber is");
    assert_eq!((s.fiber("main/a").unwrap().clone(), s.fiber("main/a~next").unwrap().clone(), s.state.seq), before);
    assert_eq!(arms(&s, "main/a"), [("main/a~next".to_string(), Some(50), false), ("main/a".to_string(), Some(80), false)]);
    // A different artifact for the variant is a revision of the variant, and of nothing else.
    set_variant(&mut s.state, "main", "a", "next", variant(&u, "a@1.0.0", only(50, &[]))).unwrap();
    s.settle();
    assert_ne!(s.fiber("main/a~next").unwrap().id, before.1.id);
    assert_eq!(s.fiber("main/a").unwrap().episode, before.0.episode);
}

#[test]
fn what_somebody_decides_on_seeing_one_state_is_not_done_to_another() {
    let u = universe();
    let mut s = with(&u, &["host", "a"]);
    let set = |s: &mut Sim, reference: &str, percent: u32| set_variant(&mut s.state, "main", "a", "next", variant(&u, reference, only(percent, &["ada"]))).unwrap();
    set(&mut s, "a@2.0.0", 10);
    let old = releases(&s.state)["main/a"].clone();
    assert_eq!((old.artifact.as_str(), old.variants["next"].artifact.as_str(), old.variants["next"].percent, old.variants["next"].named), ("a@1.0.0", "a@2.0.0", 10, 1));
    offer_variant(&mut s.state, "main", "a", "next", 25, &old.seen).unwrap();
    assert_eq!(releases(&s.state)["main/a"].variants["next"].percent, 25);
    assert_eq!(s.state.desired.scopes["main"].components["a"].variants["next"].audience.subjects, ["ada"], "whoever is named stays named");
    // An older screen: it would have widened what somebody else is looking at now.
    assert_eq!(offer_variant(&mut s.state, "main", "a", "next", 50, &old.seen).unwrap_err().code, "STALE");
    assert_eq!(promote_seen(&mut s.state, "main", "a", "next", &old.seen).unwrap_err().code, "STALE");
    // Pulling asks only that it is the same thing: the share does not matter.
    assert_eq!(pull_variant(&mut s.state, "main", "a", "next", &old.variants["next"].seen), Ok(true));
    assert_eq!(pull_variant(&mut s.state, "main", "a", "next", &old.variants["next"].seen), Ok(false), "gone already");
    // Another version by the same name is not what was seen to be bad.
    set(&mut s, "a@1.0.0", 10);
    assert_eq!(pull_variant(&mut s.state, "main", "a", "next", &old.variants["next"].seen).unwrap_err().code, "STALE");
    // Nor is it gone when it has become everybody's.
    set(&mut s, "a@2.0.0", 10);
    promote_variant(&mut s.state, "main", "a", "next").unwrap();
    assert!(pull_variant(&mut s.state, "main", "a", "next", &old.variants["next"].seen).unwrap_err().message.contains("everybody"));
}

#[test]
fn what_a_scope_has_from_a_template_is_seen_in_it_and_changed_in_the_template() {
    let u = universe();
    let mut s = Sim::new(&u);
    let template = |own: serde_json::Value| -> Desired { serde_json::from_value(json!({ "scopes": {
        "all": { "abstract": true, "components": { "host": spec(&u, "host@1.0.0"), "a": spec(&u, "a@1.0.0") } },
        "west": { "extends": "all", "components": {} }, "east": { "extends": "all", "components": own } } })).unwrap() };
    set_desired(&mut s.state, template(json!({ "a": spec(&u, "a@2.0.0") }))).unwrap();
    set_variant(&mut s.state, "all", "a", "next", variant(&u, "a@2.0.0", only(10, &[]))).unwrap();
    let seen = releases(&s.state);
    assert_eq!(seen.keys().collect::<Vec<_>>(), ["east/a", "east/host", "west/a", "west/host"]);
    assert_eq!((seen["west/a"].from.as_deref(), seen["west/a"].variants["next"].percent), (Some("all"), 10));
    assert_eq!((seen["east/a"].from.as_deref(), seen["east/a"].artifact.as_str(), seen["east/a"].variants.len()), (None, "a@2.0.0", 0), "it says its own");
    // Here it is refused, and says where; there it is done, on what was seen here.
    let refused = pull_variant(&mut s.state, "west", "a", "next", &seen["west/a"].variants["next"].seen).unwrap_err();
    assert!(refused.code == "NOT_FOUND" && refused.message.contains("from \"all\""), "{}", refused.message);
    offer_variant(&mut s.state, "all", "a", "next", 25, &seen["west/a"].seen).unwrap();
    assert_eq!(pull_variant(&mut s.state, "all", "a", "next", &seen["west/a"].variants["next"].seen), Ok(true));
    assert!(releases(&s.state)["west/a"].variants.is_empty());
}

#[test]
fn promoting_a_variant_makes_it_the_component() {
    let u = universe();
    let mut s = with(&u, &["host", "a", "b"]);
    set_variant(&mut s.state, "main", "a", "next", variant(&u, "a@2.0.0", only(10, &[]))).unwrap();
    s.settle();
    let b = s.fiber("main/b").unwrap().episode;
    promote_variant(&mut s.state, "main", "a", "next").unwrap();
    s.settle();
    let st = structure(&s);
    assert_eq!(st.components.keys().collect::<Vec<_>>(), ["main/a", "main/b", "main/host"]);
    assert_eq!(st.components["main/a"].artifact, "a@2.0.0");
    assert_eq!(st.components["main/a"].audience, None);
    assert_eq!(s.registrations(EXT), ["main/a:add:one"]);
    assert!(arms(&s, "main/a").is_empty(), "one fiber again, reached by everyone");
    assert_eq!(reach(&s, None).0, ["/a by main/a", "/a/new by main/a", "/b by main/b"]);
    assert_eq!(s.fiber("main/b").unwrap().episode, b, "nobody else was touched");
    assert_eq!(promote_variant(&mut s.state, "main", "a", "next").unwrap_err().code, "NOT_FOUND");
}

#[test]
fn removing_a_variant_withdraws_what_it_registered_and_nothing_else() {
    let u = universe();
    let mut s = with(&u, &["host", "a"]);
    set_variant(&mut s.state, "main", "a", "next", variant(&u, "a@2.0.0", only(100, &[]))).unwrap();
    s.settle();
    assert_eq!(reach(&s, Some("bob")).1, ["main/a~next:add:one"]);
    let base = s.fiber("main/a").unwrap().episode;
    remove_variant(&mut s.state, "main", "a", "next").unwrap();
    s.settle();
    assert_eq!(s.registrations(EXT), ["main/a:add:one"]);
    assert_eq!(s.fiber("main/a").unwrap().episode, base);
    assert_eq!(reach(&s, Some("bob")), (vec!["/a by main/a".to_string()], vec!["main/a:add:one".to_string()]));
    assert_eq!(remove_variant(&mut s.state, "main", "a", "next").unwrap_err().code, "NOT_FOUND");
    // Removing the component takes its variants with it.
    set_variant(&mut s.state, "main", "a", "next", variant(&u, "a@2.0.0", only(100, &[]))).unwrap();
    s.settle();
    remove_entry(&mut s.state, "main", "a", false).unwrap();
    s.settle();
    assert!(s.registrations(EXT).is_empty());
    assert_eq!(s.state.fibers.len(), 1);
}

#[test]
fn a_component_offered_to_an_audience_is_offered_to_nobody_else_and_still_serves_them() {
    let u = universe();
    let mut s = with(&u, &["host"]);
    install_entry(&mut s.state, "main", "pickup", EntrySpec { audience: Some(only(0, &["ada"])), ..spec(&u, "pickup@1.0.0") }).unwrap();
    s.settle();
    assert_eq!(arms(&s, "main/pickup"), [("main/pickup".to_string(), Some(0), false)]);
    assert_eq!(reach(&s, Some("ada")), (vec!["/pickup/confirm by main/pickup".to_string(), "/pickup/start by main/pickup".to_string()], vec!["main/pickup:add:workflow".to_string(), "main/pickup:offer:pickup".to_string()]));
    // Outside the audience nothing is offered, but work already started can be finished by anyone.
    assert_eq!(reach(&s, Some("bob")), (vec!["/pickup/confirm by main/pickup".to_string()], vec!["main/pickup:add:workflow".to_string()]));
    assert_eq!(reach(&s, None), reach(&s, Some("bob")));
}

#[test]
fn an_offer_route_goes_when_its_component_starts_leaving() {
    let u = universe();
    let mut s = with(&u, &["host", "pickup"]);
    hold(&mut s.state, "main/pickup", "order-1");
    remove_entry(&mut s.state, "main", "pickup", false).unwrap();
    s.settle();
    assert_eq!(structure(&s).components["main/pickup"].status, "draining");
    assert_eq!(reach(&s, Some("ada")), (vec!["/pickup/confirm by main/pickup".to_string()], vec!["main/pickup:add:workflow".to_string()]));
    assert_eq!(structure(&s).routes.keys().collect::<Vec<_>>(), ["main/route:POST /pickup/confirm"]);
}

#[test]
fn a_component_that_others_plug_into_cannot_be_split() {
    let u = universe();
    let mut s = with(&u, &["host", "a"]);
    let before = s.state.clone();
    let refused = set_variant(&mut s.state, "main", "host", "next", variant(&u, "host@1.0.0", only(10, &[]))).unwrap_err();
    assert_eq!(refused.code, "UNSPLITTABLE");
    assert!(refused.message.contains("provides capability \"ext\""), "{}", refused.message);
    assert_eq!(replace_entry(&mut s.state, "main", "host", EntrySpec { audience: Some(only(10, &[])), ..spec(&u, "host@1.0.0") }, None).unwrap_err().code, "UNSPLITTABLE");
    assert_eq!(set_variant(&mut s.state, "main", "a", "next", variant(&u, "rival-ext@1.0.0", only(10, &[]))).unwrap_err().code, "UNSPLITTABLE", "nor may a variant provide one");
    assert_eq!(set_variant(&mut s.state, "main", "a", "Next!", variant(&u, "a@2.0.0", only(10, &[]))).unwrap_err().code, "BAD_NAME");
    assert_eq!(set_variant(&mut s.state, "main", "a", "next", variant(&u, "a@2.0.0", only(101, &[]))).unwrap_err().code, "BAD_AUDIENCE");
    assert_eq!(set_variant(&mut s.state, "main", "nobody", "next", variant(&u, "a@2.0.0", only(10, &[]))).unwrap_err().code, "NOT_FOUND");
    assert_eq!(s.state, before);
}

#[test]
fn what_a_split_component_installs_cannot_provide_a_capability() {
    let u = universe();
    let mut s = with(&u, &["host", "maker"]);
    assert_eq!(s.fiber("main/maker>n").unwrap().state, Lifecycle::Active);
    assert_eq!(set_variant(&mut s.state, "main", "maker", "next", variant(&u, "maker@1.0.0", only(10, &[]))).unwrap_err().code, "UNSPLITTABLE");
    // The other order: the audience is there first, and the child is refused when it is installed.
    let mut s = with(&u, &["host"]);
    install_entry(&mut s.state, "main", "maker", EntrySpec { audience: Some(only(10, &[])), ..spec(&u, "maker@1.0.0") }).unwrap();
    while !s.fiber("main/maker").is_some_and(|f| f.state == Lifecycle::Reloading) {
        assert!(s.step());
    }
    let (parent, episode) = (s.fiber("main/maker").unwrap().id.clone(), s.fiber("main/maker").unwrap().episode.unwrap());
    let refused = dispatch(&json!({ "state": s.state, "request": { "op": "instantiate", "fiber": parent, "episode": episode, "name": "n", "spec": spec(&u, "notify@1.0.0") } }));
    assert_eq!(refused["error"]["code"], "UNSPLITTABLE");
}

/// What failed is not tried again as long as nothing changed. That it runs for everybody from now on is a change.
#[test]
fn what_failed_only_because_it_was_split_starts_once_it_is_everybodys() {
    let u = universe();
    let mut s = with(&u, &["host"]);
    let whole = spec(&u, "maker@1.0.0");
    install_entry(&mut s.state, "main", "maker", EntrySpec { audience: Some(only(10, &[])), ..whole.clone() }).unwrap();
    s.settle();
    assert!(structure(&s).components["main/maker"].status == "failed" && s.fiber("main/maker>n").is_none());
    let tried = s.state.seq;
    // Another part of the people changes nothing about it.
    replace_entry(&mut s.state, "main", "maker", EntrySpec { audience: Some(only(20, &[])), ..whole.clone() }, None).unwrap();
    s.settle();
    assert_eq!((s.state.seq, structure(&s).components["main/maker"].status), (tried, "failed"));
    replace_entry(&mut s.state, "main", "maker", whole, None).unwrap();
    s.settle();
    assert_eq!((structure(&s).components["main/maker"].status, s.fiber("main/maker>n").unwrap().state), ("active", Lifecycle::Active));
}

#[test]
fn variants_work_on_the_same_entities_so_each_must_read_what_the_other_writes() {
    let u = universe();
    let mut s = with(&u, &["pos"]);
    let refused = set_variant(&mut s.state, "main", "pos", "next", variant(&u, "pos@2.0.0", only(10, &[]))).unwrap_err();
    assert_eq!(refused.code, "UNSPLITTABLE");
    assert!(refused.message.contains("pos@2.0.0 stores entity kind \"register\" at schema 2, which pos@1.0.0 does not declare it can read"), "{}", refused.message);
    replace_entry(&mut s.state, "main", "pos", spec(&u, "pos@1.1.0"), None).unwrap();
    set_variant(&mut s.state, "main", "pos", "next", variant(&u, "pos@2.0.0", only(10, &[]))).unwrap();
    s.settle();
    assert_eq!(structure(&s).entities.keys().collect::<Vec<_>>(), ["main/entity:register", "main/entity:register~next"]);
    // A third variant is checked against both that are there.
    assert_eq!(set_variant(&mut s.state, "main", "pos", "old", variant(&u, "pos@1.0.0", only(10, &[]))).unwrap_err().code, "UNSPLITTABLE");
}

#[test]
fn a_variant_still_conflicts_with_every_other_component() {
    let u = universe();
    let mut s = with(&u, &["host", "a", "b"]);
    let before = s.state.clone();
    let refused = set_variant(&mut s.state, "main", "b", "next", variant(&u, "a@2.0.0", only(10, &[]))).unwrap_err();
    assert_eq!(refused.code, "CONFLICT", "sharing a route is for variants of one component only");
    assert_eq!(s.state, before);
}

#[test]
fn a_variant_that_cannot_run_takes_nobody_away_from_the_component() {
    let u = universe();
    let mut s = with(&u, &["host", "a"]);
    set_variant(&mut s.state, "main", "a", "next", variant(&u, "needy@1.0.0", only(100, &[]))).unwrap();
    s.settle();
    assert_eq!(structure(&s).components["main/a~next"].status, "pending");
    assert!(arms(&s, "main/a").is_empty());
    assert_eq!(reach(&s, Some("ada")), (vec!["/a by main/a".to_string()], vec!["main/a:add:one".to_string()]));
    // The same when it fails to activate: what it had registered is withdrawn with it.
    set_variant(&mut s.state, "main", "a", "next", variant(&u, "broken@1.0.0", only(100, &[]))).unwrap();
    s.settle();
    assert_eq!(structure(&s).components["main/a~next"].status, "failed");
    assert_eq!(reach(&s, Some("ada")), (vec!["/a by main/a".to_string()], vec!["main/a:add:one".to_string()]));
    // Once what it waits for arrives, it takes its audience.
    set_variant(&mut s.state, "main", "a", "next", variant(&u, "needy@1.0.0", only(100, &[]))).unwrap();
    install_entry(&mut s.state, "main", "notify", spec(&u, "notify@1.0.0")).unwrap();
    s.settle();
    assert_eq!(reach(&s, Some("ada")).0, ["/a by main/a~next"]);
}

#[test]
fn obligations_belong_to_the_component_whichever_variant_took_them_on() {
    let u = universe();
    let mut s = with(&u, &["host", "pickup"]);
    set_variant(&mut s.state, "main", "pickup", "next", variant(&u, "pickup@1.1.0", only(50, &[]))).unwrap();
    s.settle();
    hold(&mut s.state, "main/pickup~next", "order-1");
    assert_eq!(json!(s.state.obligations), json!({ "main/pickup": ["order-1"] }));
    // Whoever looks at the component, or at one of its variants, is told of it.
    for entry in ["main/pickup", "main/pickup~next"] {
        let status = status_of(&s.state).unwrap();
        let fiber = status["fibers"].as_array().unwrap().iter().find(|f| f["entry"] == entry).unwrap();
        assert_eq!([&fiber["obligations"], &component_of(&s.state, entry).unwrap().unwrap()["obligations"]], [&json!(["order-1"]); 2], "{entry}");
    }
    // The variant leaves while the component stays: nothing drains, the component carries on.
    remove_variant(&mut s.state, "main", "pickup", "next").unwrap();
    s.settle();
    assert!(s.fiber("main/pickup~next").is_none());
    assert!(quiet(&s.state).unwrap());
    // The component leaves in every variant: now it drains, until the order is collected.
    set_variant(&mut s.state, "main", "pickup", "next", variant(&u, "pickup@1.1.0", only(50, &[]))).unwrap();
    s.settle();
    remove_entry(&mut s.state, "main", "pickup", false).unwrap();
    s.settle();
    let st = structure(&s);
    assert_eq!((st.components["main/pickup"].status, st.components["main/pickup~next"].status), ("draining", "draining"));
    assert_eq!(arms(&s, "main/pickup"), [("main/pickup~next".to_string(), None, true), ("main/pickup".to_string(), None, true)]);
    assert_eq!(reach(&s, Some("ada")), (vec!["/pickup/confirm by main/pickup".to_string()], vec!["main/pickup:add:workflow".to_string()]), "one of them finishes the work, for anyone");
    release(&mut s.state, "main/pickup", "order-1");
    s.settle();
    assert_eq!(s.state.fibers.len(), 1);
    assert!(quiet(&s.state).unwrap());
}

#[test]
fn a_variant_is_changed_as_a_variant_of_its_component() {
    let u = universe();
    let mut s = with(&u, &["host", "a"]);
    set_variant(&mut s.state, "main", "a", "next", variant(&u, "a@2.0.0", only(10, &[]))).unwrap();
    s.settle();
    let before = s.state.clone();
    assert_eq!(remove_entry(&mut s.state, "main", "a~next", false).unwrap_err().code, "OWNED");
    assert_eq!(replace_entry(&mut s.state, "main", "a~next", spec(&u, "a@1.0.0"), None).unwrap_err().code, "OWNED");
    assert_eq!(install_entry(&mut s.state, "main", "a~other", spec(&u, "b@1.0.0")).unwrap_err().code, "BAD_NAME");
    assert_eq!(s.state, before);
}

#[test]
fn the_children_of_a_variant_stand_beside_the_children_of_the_component() {
    let u = universe();
    let mut s = with(&u, &["host", "bundle"]);
    set_variant(&mut s.state, "main", "bundle", "next", variant(&u, "bundle@1.0.0", only(0, &["ada"]))).unwrap();
    s.settle();
    assert_eq!(s.registrations(EXT), ["main/bundle>x:add:one", "main/bundle~next>x:add:one"]);
    let snap = snapshot_of(&s.state).unwrap();
    let child = &snap.episodes[&calc::episode_key(s.fiber("main/bundle~next>x").unwrap())];
    assert_eq!((child.family.as_str(), child.arm.as_str()), ("main/bundle", "main/bundle~next"), "a child is on its parent's side");
    assert_eq!(reach(&s, Some("ada")), (vec!["/a by main/bundle~next>x".to_string()], vec!["main/bundle~next>x:add:one".to_string()]));
    assert_eq!(reach(&s, Some("bob")), (vec!["/a by main/bundle>x".to_string()], vec!["main/bundle>x:add:one".to_string()]));
    assert_eq!(calc::violations(&s.state), Vec::<String>::new());
    // Two children of one parent are still not siblings: the second claim is a conflict.
    assert_eq!(install_entry(&mut s.state, "main", "a", spec(&u, "a@1.0.0")).unwrap_err().code, "CONFLICT");
}

#[test]
fn a_composition_with_variants_is_reached_the_same_way_from_scratch() {
    let u = universe();
    let mut s = with(&u, &["host", "a"]);
    set_variant(&mut s.state, "main", "a", "next", variant(&u, "a@2.0.0", only(10, &["ada"]))).unwrap();
    s.settle();
    let mut fresh = Sim::new(&u);
    let a = EntrySpec { variants: BTreeMap::from([("next".to_string(), variant(&u, "a@2.0.0", only(10, &["ada"])))]), ..spec(&u, "a@1.0.0") };
    let desired: Desired = serde_json::from_value(json!({ "scopes": { "main": { "components": { "host": spec(&u, "host@1.0.0"), "a": a } } } })).unwrap();
    set_desired(&mut fresh.state, desired).unwrap();
    fresh.settle();
    assert_eq!(structure(&s), structure(&fresh));
}

#[test]
fn variants_must_agree_on_how_the_entities_they_share_are_settled() {
    let u = universe();
    let mut s = Sim::new(&u);
    install_entry(&mut s.state, "main", "shelf", entry(&u, "shelf@1.0.0", Json::Null)).unwrap();
    s.settle();
    let before = s.state.clone();
    // One says the shelf is settled by merge, the other that the origin settles it.
    let refused = set_variant(&mut s.state, "main", "shelf", "next", variant(&u, "shelf@1.1.0", only(50, &[]))).unwrap_err();
    assert_eq!(refused.code, "UNSPLITTABLE");
    assert!(refused.message.contains("how entity kind \"shelf\" is settled"), "{}", refused.message);
    assert_eq!(s.state, before);
    set_variant(&mut s.state, "main", "shelf", "next", variant(&u, "shelf@1.2.0", only(50, &[]))).unwrap();
}
