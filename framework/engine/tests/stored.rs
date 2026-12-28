//! What may be stored, and which versions can read it. A record stays in the form it was stored in until somebody changes it, so a
//! version is held to every form there ever was, not only to that of the version before it. One behaviour per test, at the
//! level of the engine alone.
mod common;
use common::*;
use appd_engine::api::Held;
use appd_engine::*;
use serde_json::json;

fn universe() -> Universe {
    let a = |version: &str, thing: Json| (format!("a@{version}"), json!({ "manifest": { "name": "a", "version": version, "entities": { "thing": thing } } }));
    let mut all: serde_json::Map<String, Json> = [
        a("1.0.0", json!({ "schema": 1 })),
        a("1.1.0", json!({ "schema": 1, "reads": [2] })),
        a("2.0.0", json!({ "schema": 2, "reads": [1] })),
        a("2.0.1", json!({ "schema": 2 })),
        a("3.0.0", json!({ "schema": 3, "reads": [2] })),
        a("3.1.0", json!({ "schema": 3, "reads": [1, 2] })),
    ].into_iter().collect();
    let more = json!({
        "a@4.0.0": { "manifest": { "name": "a", "version": "4.0.0", "requires": { "nowhere": "*" }, "entities": { "thing": { "schema": 4, "reads": [1, 2, 3] } } } },
        "a@5.0.0": { "manifest": { "name": "a", "version": "5.0.0", "entities": { "thing": { "schema": 5, "reads": [1, 2, 3] } } }, "behavior": { "fail": true } },
        "a@5.1.0": { "manifest": { "name": "a", "version": "5.1.0", "entities": { "thing": { "schema": 5 } } } },
        "bundle@1.0.0": { "manifest": { "name": "bundle", "version": "1.0.0" }, "behavior": { "children": [{ "name": "a", "component": "a@1.0.0" }] } },
        "bundle@2.0.0": { "manifest": { "name": "bundle", "version": "2.0.0" }, "behavior": { "children": [{ "name": "a", "component": "a@2.0.1" }] } },
    });
    all.extend(more.as_object().unwrap().clone());
    serde_json::from_value(json!(all)).unwrap()
}

fn spec(reference: &str) -> EntrySpec {
    entry(&universe(), reference, json!({}))
}

/// One request, as a host hands it on. An edit is carried through; one that is refused has changed nothing.
fn asks(s: &mut Sim, request: Json) -> Result<Json, String> {
    let mut held = Held::open(&serde_json::to_vec(&s.state).unwrap()).unwrap();
    let before = held.written().to_vec();
    let answer: Json = serde_json::from_slice(&held.ask(&serde_json::to_vec(&request).unwrap())).unwrap();
    s.state = serde_json::from_slice(held.written()).unwrap();
    if !answer["error"].is_null() {
        assert_eq!(serde_json::to_vec(&s.state).unwrap(), before, "what is refused changes nothing");
        return Err(format!("{}: {}", answer["error"]["code"].as_str().unwrap(), answer["error"]["message"].as_str().unwrap()));
    }
    s.settle();
    Ok(answer["ok"]["result"].clone())
}
/// (That a version may wait and not run is another matter: tests/stops.rs.)
fn replaced(s: &mut Sim, version: &str, force: bool) -> Result<Json, String> {
    asks(s, json!({ "op": "replace", "scope": "main", "name": "a", "spec": spec(&format!("a@{version}")), "given": ["artifact"], "force": force, "stop": ["a"] }))
}
fn runs(s: &mut Sim, version: &str) -> Result<Json, String> {
    replaced(s, version, false)
}
fn installs(s: &mut Sim, scope: &str, name: &str, reference: &str) -> Result<Json, String> {
    asks(s, json!({ "op": "install", "scope": scope, "name": name, "spec": spec(reference), "force": false, "stop": [] }))
}
fn warned(s: &mut Sim) -> Vec<String> {
    serde_json::from_value(asks(s, json!({ "op": "outcome" })).unwrap()["warnings"].clone()).unwrap()
}
/// A version beside "a", for one in ten.
fn beside(version: &str, force: bool) -> Json {
    let EntrySpec { artifact, manifest, config, .. } = spec(&format!("a@{version}"));
    json!({ "op": "setVariant", "scope": "main", "name": "a", "variant": "next", "spec": { "artifact": artifact, "manifest": manifest, "config": config, "audience": { "percent": 10 } }, "force": force, "stop": [] })
}
/// Where these versions ran, one after the other.
fn after(versions: &[&str]) -> Sim {
    let mut s = Sim::new(&universe());
    installs(&mut s, "main", "a", &format!("a@{}", versions[0])).unwrap();
    for version in &versions[1..] {
        runs(&mut s, version).unwrap();
    }
    s
}

#[test]
fn a_version_that_cannot_read_what_is_stored_is_refused() {
    let mut s = after(&["1.0.0"]);
    assert_eq!(runs(&mut s, "2.0.1").unwrap_err(), "UNREADABLE: a@2.0.1 cannot read every \"thing\" there is in scope \"main\": some may still be at schema 1 (stored by a@1.0.0). \
        Once its code can read these, say \"reads\": [1] of \"thing\" in its manifest. With --force it is done all the same: such a record then answers with an error, and all others work.");
    // As a part of a whole composition, too.
    let whole = json!({ "scopes": { "main": { "components": { "a": spec("a@2.0.1") } } } });
    assert!(asks(&mut s, json!({ "op": "setDesired", "desired": whole, "force": false, "stop": [] })).unwrap_err().starts_with("UNREADABLE"));
    assert_eq!(s.fiber("main/a").unwrap().artifact.version, "1.0.0");
    // One that can takes its place.
    runs(&mut s, "2.0.0").unwrap();
    assert!(warned(&mut s).is_empty());
}

#[test]
fn a_record_may_be_older_than_the_version_before() {
    let mut s = after(&["1.0.0", "2.0.0"]);
    let refused = runs(&mut s, "3.0.0").unwrap_err();
    assert!(refused.contains("schema 1 (stored by a@1.0.0). ") && refused.contains("\"reads\": [1, 2]"), "{refused}");
    // Nor is it gone because its component is.
    asks(&mut s, json!({ "op": "remove", "scope": "main", "name": "a", "force": false })).unwrap();
    let refused = installs(&mut s, "main", "b", "a@2.0.1").unwrap_err();
    assert!(refused.contains("schema 1 (stored by a@1.0.0). "), "{refused}");
    installs(&mut s, "main", "b", "a@3.1.0").unwrap();
}

#[test]
fn going_back_is_refused_unless_the_version_before_could_read_what_the_next_one_stores() {
    let mut s = after(&["1.0.0", "2.0.0"]);
    assert!(runs(&mut s, "1.0.0").unwrap_err().contains("schema 2 (stored by a@2.0.0). "));
    let mut s = after(&["1.1.0", "2.0.0"]);
    runs(&mut s, "1.1.0").unwrap();
}

#[test]
fn what_is_done_by_force_is_said_and_not_asked_again() {
    let mut s = after(&["1.0.0", "2.0.0"]);
    replaced(&mut s, "1.0.0", true).unwrap();
    assert_eq!(s.fiber("main/a").unwrap().artifact.version, "1.0.0");
    let said = warned(&mut s);
    assert!(said.len() == 1 && said[0].starts_with("a@1.0.0 cannot read every \"thing\"") && said[0].ends_with("Until then such a record answers with an error, and all others work."), "{said:?}");
    // The same composition once more, or something else changed about it.
    let whole = json!(s.state.desired);
    asks(&mut s, json!({ "op": "setDesired", "desired": whole, "force": false, "stop": [] })).unwrap();
    asks(&mut s, json!({ "op": "replace", "scope": "main", "name": "a", "spec": EntrySpec { config: json!({ "days": 14 }), ..spec("a@1.0.0") }, "force": false, "stop": [] })).unwrap();
    assert_eq!(warned(&mut s).len(), 1);
    // Only that is not asked again which could not be read already: this one cannot read schema 1.
    assert!(runs(&mut s, "2.0.1").unwrap_err().contains("schema 1 (stored by a@1.0.0). "));
    // And what can read all of it ends the matter.
    runs(&mut s, "2.0.0").unwrap();
    assert!(warned(&mut s).is_empty());
}

#[test]
fn a_version_that_never_ran_has_stored_nothing() {
    // One waits for something, the other fails while it starts.
    for version in ["4.0.0", "5.0.0"] {
        let mut s = after(&["1.0.0", version]);
        assert_ne!(s.fiber("main/a").unwrap().state, Lifecycle::Active);
        runs(&mut s, "1.0.0").unwrap();
    }
}

#[test]
fn a_variant_reads_all_of_it_too() {
    let mut s = after(&["1.0.0", "2.0.0"]);
    // Each of the two reads what the other stores. Only one reads what was stored before.
    assert!(asks(&mut s, beside("2.0.1", false)).unwrap_err().contains("a@2.0.1 cannot read every \"thing\""));
    asks(&mut s, beside("2.0.1", true)).unwrap();
    assert_eq!(warned(&mut s).len(), 1);
}

#[test]
fn what_failed_is_tried_again_beside_a_variant_but_not_where_that_was_refused() {
    let mut s = after(&["1.0.0", "5.0.0"]);
    let failed = s.fiber("main/a").unwrap().failure.clone();
    assert!(failed.is_some());
    assert!(asks(&mut s, beside("5.1.0", false)).unwrap_err().starts_with("UNREADABLE"));
    assert_eq!(s.fiber("main/a").unwrap().failure, failed);
    asks(&mut s, beside("5.1.0", true)).unwrap();
    assert_ne!(s.fiber("main/a").unwrap().failure, failed, "it was tried again, and failed again");
}

#[test]
fn the_records_of_another_scope_are_others() {
    let mut s = after(&["1.0.0"]);
    installs(&mut s, "annex", "a", "a@2.0.1").unwrap();
}

#[test]
fn what_a_component_installs_itself_is_known_only_then_and_said() {
    let mut s = Sim::new(&universe());
    installs(&mut s, "main", "bundle", "bundle@1.0.0").unwrap();
    asks(&mut s, json!({ "op": "replace", "scope": "main", "name": "bundle", "spec": spec("bundle@2.0.0"), "force": false, "stop": [] })).unwrap();
    assert_eq!(s.fiber("main/bundle>a").unwrap().state, Lifecycle::Active);
    let said = warned(&mut s);
    assert!(said.len() == 1 && said[0].starts_with("a@2.0.1 cannot read every \"thing\""), "{said:?}");
}

#[test]
fn where_nobody_kept_it_what_runs_is_taken_to_read_all_of_it() {
    let from_before = |versions: &[&str]| {
        let mut s = after(versions);
        s.state.stored = None;
        s
    };
    let refused = runs(&mut from_before(&["1.0.0", "2.0.0"]), "3.0.0").unwrap_err();
    assert!(refused.contains("schema 1 (stored by a version that ran before a@2.0.0). "), "{refused}");
    // What this one does not say it can read nobody can know about.
    let mut s = from_before(&["2.0.1"]);
    runs(&mut s, "3.0.0").unwrap();
    // From then on it is kept.
    assert!(runs(&mut s, "2.0.1").unwrap_err().contains("schema 3 (stored by a@3.0.0). "));
}

#[test]
fn a_build_that_took_the_place_of_another_of_the_same_version_is_told_from_it() {
    let mut s = after(&["1.0.0"]);
    let mut anew = spec("a@2.0.1");
    (anew.artifact.version, anew.manifest.version) = ("1.0.0".into(), "1.0.0".into());
    let refused = asks(&mut s, json!({ "op": "replace", "scope": "main", "name": "a", "spec": anew, "force": false, "stop": [] })).unwrap_err();
    assert!(refused.contains("a@1.0.0 cannot read every \"thing\" there is in scope \"main\": some may still be at schema 1 (stored by an earlier build of it). "), "{refused}");
}
