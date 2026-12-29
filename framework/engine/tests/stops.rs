//! A release stops nothing that runs, unless whoever makes it names what may stop. What is refused, what somebody is told, and that
//! it is neither too much nor too little: compared with what becomes of a release that is carried out.
mod common;
use common::*;
use appd_engine::*;
use proptest::collection::vec;
use proptest::prelude::*;
use proptest::sample::select;
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};

fn component(name: &str, version: &str, says: Json) -> (String, Json) {
    let mut manifest = json!({ "name": name, "version": version });
    let behavior = says.get("behavior").cloned().unwrap_or(json!({}));
    manifest.as_object_mut().unwrap().extend(says.as_object().unwrap().iter().filter(|(key, _)| *key != "behavior").map(|(k, v)| (k.clone(), v.clone())));
    (format!("{name}@{version}"), json!({ "manifest": manifest, "behavior": behavior }))
}
fn offers(name: &str, version: &str) -> Json {
    json!({ name: { "version": version, "entrypoint": "E" } })
}

/// A library: `loans` needs `books`, `shelf` needs `loans`, and `finder` is better with `tags`, and does without.
fn library() -> Universe {
    let all: serde_json::Map<String, Json> = [
        component("books", "1.0.0", json!({ "provides": offers("books", "1.0.0") })),
        component("books", "1.1.0", json!({ "provides": offers("books", "1.1.0") })),
        component("books", "2.0.0", json!({ "provides": offers("books", "2.0.0") })),
        component("books", "3.0.0", json!({ "provides": offers("books", "1.3.0"), "behavior": { "fail": true } })),
        component("loans", "1.0.0", json!({ "requires": { "books": "^1.0.0" }, "provides": offers("loans", "1.0.0") })),
        component("loans", "2.0.0", json!({ "requires": { "books": "^2.0.0" }, "provides": offers("loans", "1.0.0") })),
        component("shelf", "1.0.0", json!({ "requires": { "loans": "^1.0.0" } })),
        component("tags", "1.0.0", json!({ "provides": offers("tags", "1.0.0") })),
        component("tags", "2.0.0", json!({ "requires": { "nowhere": "*" }, "provides": offers("tags", "1.0.0") })),
        component("finder", "1.0.0", json!({ "optional": { "tags": "^1.0.0" } })),
        component("clock", "1.0.0", json!({ "provides": offers("open", "1.0.0") })),
        component("desk", "1.0.0", json!({ "when": ["open"] })),
        component("reading", "1.0.0", json!({})),
        component("reading", "2.0.0", json!({ "requires": { "books": "^2.0.0" } })),
        // Made of others: one that needs books, one that offers a catalog.
        component("annex", "1.0.0", json!({ "behavior": { "children": [{ "name": "loans", "component": "loans@1.0.0" }] } })),
        component("stacks", "1.0.0", json!({ "requires": { "books": "*" }, "behavior": { "children": [{ "name": "list", "component": "list@1.0.0" }] } })),
        component("stacks", "2.0.0", json!({ "behavior": { "children": [{ "name": "list", "component": "list@1.0.0" }] } })),
        component("stacks", "3.0.0", json!({ "requires": { "books": "^1.0.0" }, "behavior": { "children": [{ "name": "list", "component": "list@1.0.0" }] } })),
        component("list", "1.0.0", json!({ "provides": offers("catalog", "1.0.0") })),
        // Better with a catalog, and it installs a bell, which the porter needs.
        component("hall", "1.0.0", json!({ "optional": { "catalog": "*" }, "behavior": { "children": [{ "name": "bell", "component": "bell@1.0.0" }] } })),
        component("bell", "1.0.0", json!({ "provides": offers("bell", "1.0.0") })),
        component("porter", "1.0.0", json!({ "requires": { "bell": "*" } })),
        component("guide", "0.9.0", json!({})),
        component("guide", "1.0.0", json!({ "requires": { "catalog": "^1.0.0" } })),
        component("guide", "2.0.0", json!({ "requires": { "catalog": "^2.0.0" } })),
    ].into_iter().collect();
    serde_json::from_value(json!(all)).unwrap()
}

fn spec(reference: &str) -> EntrySpec {
    entry(&library(), reference, json!({}))
}
fn composed(components: &[&str]) -> Json {
    let components: BTreeMap<&str, EntrySpec> = components.iter().map(|reference| (reference.split('@').next().unwrap(), spec(reference))).collect();
    json!({ "scopes": { "main": { "components": components } } })
}

/// One request, as a host hands it on. An edit is carried through; one that is refused has changed nothing.
fn asks(s: &mut Sim, request: Json) -> Result<Json, Json> {
    let answer = dispatch(&json!({ "state": s.state, "request": request }));
    if !answer["error"].is_null() {
        return Err(answer["error"].clone());
    }
    if let Some(state) = answer["ok"].get("state") {
        s.state = serde_json::from_value(state.clone()).unwrap();
    }
    s.settle();
    Ok(answer["ok"]["result"].clone())
}
fn applies(s: &mut Sim, components: &[&str], stop: &[&str]) -> Result<Json, Json> {
    asks(s, json!({ "op": "setDesired", "desired": composed(components), "force": false, "stop": stop }))
}
fn replaces(s: &mut Sim, reference: &str, stop: &[&str]) -> Result<Json, Json> {
    asks(s, json!({ "op": "replace", "scope": "main", "name": reference.split('@').next().unwrap(), "spec": spec(reference), "given": ["artifact"], "force": false, "stop": stop }))
}
/// An application in which all of this runs.
fn with(components: &[&str]) -> Sim {
    let mut s = Sim::new(&library());
    applies(&mut s, components, &[]).unwrap();
    s
}
fn runs(s: &Sim, name: &str) -> bool {
    s.fiber(&format!("main/{name}")).is_some_and(|f| f.state == Lifecycle::Active)
}
/// What somebody is told, up to what is the same in each.
fn told(refused: Json) -> String {
    assert_eq!(refused["code"], "WOULD_STOP");
    refused["message"].as_str().unwrap().to_string()
}
const ALL_THE_SAME: &str = "Nothing was changed. To do it all the same, and have it wait until what is missing is there: --stop";

#[test]
fn a_version_that_no_longer_offers_what_another_requires_is_refused() {
    let mut s = with(&["books@1.0.0", "loans@1.0.0"]);
    let refused = replaces(&mut s, "books@2.0.0", &[]).unwrap_err();
    assert_eq!(refused["detail"], json!({ "stops": ["main/loans"], "why": ["loans in scope \"main\" would stop: loans@1.0.0 requires \"books\" ^1.0.0, and books@2.0.0 provides 2.0.0."] }));
    assert_eq!(told(refused), format!("loans in scope \"main\" would stop: loans@1.0.0 requires \"books\" ^1.0.0, and books@2.0.0 provides 2.0.0. {ALL_THE_SAME} loans"));
    assert_eq!(s.fiber("main/books").unwrap().artifact.version, "1.0.0");
    assert!(runs(&s, "loans"));
    // One that still does takes its place, and as a part of a whole composition the other is refused as well.
    replaces(&mut s, "books@1.1.0", &[]).unwrap();
    assert!(told(applies(&mut s, &["books@2.0.0", "loans@1.0.0"], &[]).unwrap_err()).starts_with("loans in scope \"main\" would stop"));
    // Both at once is no harm to anybody.
    applies(&mut s, &["books@2.0.0", "loans@2.0.0"], &[]).unwrap();
    assert!(runs(&s, "loans"));
}

#[test]
fn what_is_named_may_stop_and_nothing_else() {
    let mut s = with(&["books@1.0.0", "loans@1.0.0", "shelf@1.0.0"]);
    let refused = told(replaces(&mut s, "books@2.0.0", &[]).unwrap_err());
    assert!(refused.contains("shelf in scope \"main\" would stop: shelf@1.0.0 requires \"loans\" ^1.0.0, and loans@1.0.0 would not run.") && refused.ends_with("and have them wait until what is missing is there: --stop loans,shelf"), "{refused}");
    // One is named: the other is still a reason, and the words to add are all of them.
    let refused = told(replaces(&mut s, "books@2.0.0", &["loans"]).unwrap_err());
    assert!(refused.starts_with("shelf in") && !refused.contains("loans in") && refused.ends_with("--stop loans,shelf"), "{refused}");
    // With its scope or without.
    replaces(&mut s, "books@2.0.0", &["main/loans", "shelf"]).unwrap();
    assert!(runs(&s, "books") && !runs(&s, "loans") && !runs(&s, "shelf"));
    // What waits is no reason any more, and to name it once more does no harm.
    applies(&mut s, &["books@2.0.0", "loans@1.0.0", "shelf@1.0.0"], &[]).unwrap();
    applies(&mut s, &["books@2.0.0", "loans@1.0.0", "shelf@1.0.0", "reading@1.0.0"], &["loans", "shelf"]).unwrap();
}

#[test]
fn a_version_that_would_wait_itself_is_refused() {
    let mut s = with(&["books@1.0.0", "reading@1.0.0"]);
    assert_eq!(told(replaces(&mut s, "reading@2.0.0", &[]).unwrap_err()), format!("reading in scope \"main\" would stop: reading@2.0.0 requires \"books\" ^2.0.0, and books@1.0.0 provides 1.0.0. {ALL_THE_SAME} reading"));
    // Added anew it stops nobody.
    asks(&mut s, json!({ "op": "install", "scope": "main", "name": "later", "spec": spec("reading@2.0.0"), "force": false, "stop": [] })).unwrap();
    assert!(!runs(&s, "later"));
}

#[test]
fn a_composition_that_leaves_out_what_others_need_is_refused_and_taking_it_out_is_not() {
    let mut s = with(&["books@1.0.0", "loans@1.0.0"]);
    assert_eq!(told(applies(&mut s, &["loans@1.0.0"], &[]).unwrap_err()), format!("loans in scope \"main\" would stop: loans@1.0.0 requires \"books\" ^1.0.0, and nobody would provide it. {ALL_THE_SAME} loans"));
    // One that leaves out both leaves nobody behind.
    let mut both = with(&["books@1.0.0", "loans@1.0.0", "reading@1.0.0"]);
    applies(&mut both, &["reading@1.0.0"], &[]).unwrap();
    // Whoever takes it out says so outright.
    asks(&mut s, json!({ "op": "remove", "scope": "main", "name": "books", "force": false })).unwrap();
    assert!(!runs(&s, "loans"));
}

#[test]
fn a_condition_that_nobody_answers_any_more_is_a_requirement_like_any_other() {
    let mut s = with(&["clock@1.0.0", "desk@1.0.0"]);
    assert_eq!(told(applies(&mut s, &["desk@1.0.0"], &[]).unwrap_err()), format!("desk in scope \"main\" would stop: desk@1.0.0 is only used while \"open\" holds, and nobody would say whether it does. {ALL_THE_SAME} desk"));
    // So is one that a composition adds.
    let mut s = with(&["reading@1.0.0"]);
    let refused = asks(&mut s, json!({ "op": "replace", "scope": "main", "name": "reading", "spec": EntrySpec { when: vec!["open".into()], ..spec("reading@1.0.0") }, "given": ["when"], "force": false, "stop": [] })).unwrap_err();
    assert!(told(refused).contains("reading@1.0.0 is only used while \"open\" holds"));
}

#[test]
fn what_can_be_done_without_counts_once_it_is_there_and_does_not_run() {
    let mut s = with(&["finder@1.0.0"]);
    // It ran without anybody who offers tags. This one offers them and never starts, so it would wait for that.
    let refused = told(asks(&mut s, json!({ "op": "install", "scope": "main", "name": "tags", "spec": spec("tags@2.0.0"), "force": false, "stop": [] })).unwrap_err());
    assert!(refused.starts_with("finder in scope \"main\" would stop: finder@1.0.0 makes use of \"tags\" ^1.0.0, and tags@2.0.0 would not run."), "{refused}");
    applies(&mut s, &["finder@1.0.0", "tags@1.0.0"], &[]).unwrap();
    // Left out again it is gone without.
    applies(&mut s, &["finder@1.0.0"], &[]).unwrap();
    assert!(runs(&s, "finder"));
}

#[test]
fn a_variant_and_making_it_everybodys_are_held_to_it_and_taking_it_away_is_not() {
    let mut s = with(&["books@1.0.0", "reading@1.0.0"]);
    let beside = |reference: &str| {
        let EntrySpec { artifact, manifest, config, .. } = spec(reference);
        json!({ "op": "setVariant", "scope": "main", "name": "reading", "variant": "next", "spec": { "artifact": artifact, "manifest": manifest, "config": config, "audience": { "percent": 10 } }, "force": false, "stop": [] })
    };
    // Beside the other it waits, and nobody loses anything.
    asks(&mut s, beside("reading@2.0.0")).unwrap();
    assert!(runs(&s, "reading") && !runs(&s, "reading~next"));
    let promoted = |stop: &[&str]| json!({ "op": "promote", "scope": "main", "name": "reading", "variant": "next", "stop": stop });
    assert!(told(asks(&mut s, promoted(&[])).unwrap_err()).starts_with("reading in scope \"main\" would stop: reading@2.0.0 requires \"books\" ^2.0.0"));
    // The same, as somebody asks it who steers from another application: nobody can name anything there.
    let seen = asks(&mut s, json!({ "op": "releases" })).unwrap()["main/reading"]["seen"].clone();
    told(asks(&mut s, json!({ "op": "promoteSeen", "scope": "main", "name": "reading", "variant": "next", "seen": seen })).unwrap_err());
    // One that ran, and would not in the next version. Whoever takes it away has said so.
    asks(&mut s, beside("reading@1.0.0")).unwrap();
    let refused = told(asks(&mut s, beside("reading@2.0.0")).unwrap_err());
    assert!(refused.starts_with("reading~next in") && refused.ends_with("--stop reading~next"), "{refused}");
    asks(&mut s, json!({ "op": "removeVariant", "scope": "main", "name": "reading", "variant": "next" })).unwrap();
    asks(&mut s, beside("reading@2.0.0")).unwrap();
    asks(&mut s, promoted(&["reading"])).unwrap();
    assert!(!runs(&s, "reading"));
}

#[test]
fn what_waits_or_failed_already_is_no_reason() {
    // Nothing runs before the first time.
    let mut s = with(&["loans@1.0.0"]);
    applies(&mut s, &["loans@1.0.0", "books@3.0.0"], &[]).unwrap();
    assert!(s.fiber("main/books").unwrap().failure.is_some() && !runs(&s, "loans"));
    // Neither ran: whatever becomes of them, nothing is lost.
    applies(&mut s, &["loans@1.0.0", "books@2.0.0"], &[]).unwrap();
    applies(&mut s, &["loans@1.0.0"], &[]).unwrap();
}

#[test]
fn what_failed_counts_as_running_where_it_will_be_tried_again() {
    // `loans` failed with what there was; with another version of that it may well start, and nobody can know that it will not.
    let mut u = library();
    let (reference, def) = component("loans", "3.0.0", json!({ "requires": { "books": "^1.0.0" }, "provides": offers("loans", "2.0.0"), "behavior": { "fail": true } }));
    u.insert(reference, serde_json::from_value(def).unwrap());
    let (reference, def) = component("shelf", "2.0.0", json!({ "requires": { "loans": "^2.0.0" } }));
    u.insert(reference, serde_json::from_value(def).unwrap());
    let whole = |books: &str, shelf: &str| json!({ "scopes": { "main": { "components": { "books": entry(&u, books, json!({})), "loans": entry(&u, "loans@3.0.0", json!({})), "reading": entry(&u, shelf, json!({})) } } } });
    let mut s = Sim::new(&u);
    asks(&mut s, json!({ "op": "setDesired", "desired": whole("books@1.0.0", "reading@1.0.0"), "force": false, "stop": [] })).unwrap();
    assert!(s.fiber("main/loans").unwrap().failure.is_some());
    // It would fail again as things are, and that is known.
    let refused = told(asks(&mut s, json!({ "op": "setDesired", "desired": whole("books@1.0.0", "shelf@2.0.0"), "force": false, "stop": [] })).unwrap_err());
    assert!(refused.contains("shelf@2.0.0 requires \"loans\" ^2.0.0, and loans@3.0.0 would not run."), "{refused}");
    asks(&mut s, json!({ "op": "setDesired", "desired": whole("books@1.1.0", "shelf@2.0.0"), "force": false, "stop": [] })).unwrap();
}

#[test]
fn what_a_component_installed_itself_is_there_for_as_long_as_that_stays() {
    let mut s = with(&["books@1.0.0", "annex@1.0.0"]);
    assert!(runs(&s, "annex>loans"));
    let refused = told(replaces(&mut s, "books@2.0.0", &[]).unwrap_err());
    assert!(refused.starts_with("annex>loans in scope \"main\" would stop: loans@1.0.0 requires") && refused.ends_with("--stop 'annex>loans'"), "{refused}");
    // One that others installed may offer something as well.
    let mut s = with(&["books@1.0.0", "stacks@1.0.0", "guide@1.0.0"]);
    assert!(runs(&s, "guide"));
    assert!(told(replaces(&mut s, "guide@2.0.0", &[]).unwrap_err()).contains("requires \"catalog\" ^2.0.0, and list@1.0.0 provides 1.0.0."));
    let refused = applies(&mut s, &["stacks@1.0.0", "guide@1.0.0"], &[]).unwrap_err();
    assert_eq!(refused["detail"]["stops"], json!(["main/guide", "main/stacks"]), "it goes with whoever installed it, and is no reason of its own");
    // What another version will install nobody knows before that starts: it is let through.
    replaces(&mut s, "stacks@2.0.0", &[]).unwrap();
    assert!(runs(&s, "guide"));
}

#[test]
fn what_somebody_installed_stays_where_they_can_do_without_what_goes() {
    let mut s = with(&["books@1.0.0", "stacks@3.0.0", "hall@1.0.0", "porter@1.0.0"]);
    // `stacks` stops, and its catalog goes with it. `hall` goes on without that, and so do its bell and whoever needs the bell.
    let refused = replaces(&mut s, "books@2.0.0", &[]).unwrap_err();
    assert_eq!(refused["detail"]["stops"], json!(["main/stacks"]), "{refused}");
    replaces(&mut s, "books@2.0.0", &["stacks"]).unwrap();
    assert!(!runs(&s, "stacks") && ["hall", "hall>bell", "porter"].iter().all(|name| runs(&s, name)));
}

#[test]
fn what_one_that_waited_until_now_installs_is_not_known_before() {
    // With the books `stacks` starts, and installs the catalog that `guide` requires. Nobody knows that before, so `guide` is refused; and it would
    // have run. Released one after the other nothing is refused.
    let (waits, all) = (["stacks@3.0.0", "guide@0.9.0"], ["books@1.0.0", "stacks@3.0.0", "guide@1.0.0"]);
    let mut s = with(&waits);
    let refused = applies(&mut s, &all, &[]).unwrap_err();
    assert_eq!(refused["detail"]["stops"], json!(["main/guide"]), "{refused}");
    applies(&mut s, &all, &["guide"]).unwrap();
    assert!(runs(&s, "guide"));
    let mut s = with(&waits);
    applies(&mut s, &["books@1.0.0", "stacks@3.0.0", "guide@0.9.0"], &[]).unwrap();
    applies(&mut s, &all, &[]).unwrap();
}

#[test]
fn many_scopes_that_lose_the_same_are_said_once() {
    let mut s = Sim::new(&library());
    let scopes = |books: &str, own: Option<&str>| {
        let mut all = json!({ "house": { "abstract": true, "components": { "books": spec(books), "loans": spec("loans@1.0.0") } } });
        for n in 1..=5 {
            all[format!("branch-{n}")] = json!({ "extends": "house", "components": {} });
        }
        if let Some(own) = own {
            all["branch-1"]["components"]["books"] = json!(spec(own));
        }
        json!({ "scopes": all })
    };
    asks(&mut s, json!({ "op": "setDesired", "desired": scopes("books@1.0.0", None), "force": false, "stop": [] })).unwrap();
    let refused = asks(&mut s, json!({ "op": "setDesired", "desired": scopes("books@2.0.0", None), "force": false, "stop": [] })).unwrap_err();
    assert_eq!(told(refused), "loans in the scopes \"branch-1\", \"branch-2\" and 3 more would stop: loans@1.0.0 requires \"books\" ^1.0.0, and books@2.0.0 provides 2.0.0. \
        Nothing was changed. To do it all the same, and have them wait until what is missing is there: --stop loans");
    // Where one of that name goes on, the others are named with their scope.
    let refused = told(asks(&mut s, json!({ "op": "setDesired", "desired": scopes("books@1.0.0", Some("books@2.0.0")), "force": false, "stop": [] })).unwrap_err());
    assert!(refused.starts_with("loans in scope \"branch-1\" would stop") && refused.ends_with("--stop branch-1/loans"), "{refused}");
    asks(&mut s, json!({ "op": "setDesired", "desired": scopes("books@2.0.0", None), "force": false, "stop": ["loans"] })).unwrap();
}

// ---------------------------------------------------------------- as it says, so it comes

const NAMES: [&str; 6] = ["a0", "a1", "a2", "a3", "a4", "a5"];
const OFFERED: [&str; 3] = ["1.0.0", "1.1.0", "2.0.0"];
const RANGES: [&str; 5] = ["*", "^1.0.0", "^1.1.0", "^2.0.0", "^3.0.0"];

/// One version of a component: what it offers, what it needs of which others (their own, or what one that they install offers), whether it
/// can do without, and what it installs.
type Says = (Option<usize>, Vec<(usize, usize, bool, bool)>, Option<(usize, Vec<(usize, usize)>)>, bool);

/// Six components in three versions each. Where they may need each other in a circle, none can do without anything: which of two that are
/// better with each other begins is a matter of who came first.
fn universe() -> impl Strategy<Value = Universe> {
    let needs = |most: usize| vec((0..NAMES.len(), 0..RANGES.len(), (0..3u8).prop_map(|n| n == 0), (0..4u8).prop_map(|n| n == 0)), 0..=most);
    let installs = (0..OFFERED.len(), vec((0..NAMES.len(), 0..RANGES.len()), 0..=1));
    let says = (proptest::option::weighted(0.8, 0..OFFERED.len()), needs(2), proptest::option::weighted(0.25, installs), (0..14u8).prop_map(|n| n == 0));
    (vec(says, 18), any::<bool>()).prop_map(|(all, circles): (Vec<Says>, bool)| {
        let mut u = Universe::new();
        for (n, (offered, needs, installs, fail)) in all.into_iter().enumerate() {
            let (i, version) = (n / 3, format!("{}.0.0", n % 3 + 1));
            let may = |other: usize| other != i && (circles || other < i);
            let provided = |capability: String, version: usize| [(capability, Provided { version: OFFERED[version].into(), entrypoint: "E".into(), ..Default::default() })].into();
            let mut manifest = Manifest { name: NAMES[i].into(), version: version.clone(), provides: offered.map(|v| provided(NAMES[i].into(), v)).unwrap_or_default(), ..Default::default() };
            for (other, range, optional, installed) in needs.into_iter().filter(|(other, ..)| may(*other)) {
                let capability = if installed { format!("{}-kid", NAMES[other]) } else { NAMES[other].to_string() };
                if !manifest.requires.contains_key(&capability) && !manifest.optional.contains_key(&capability) {
                    if optional && !circles { &mut manifest.optional } else { &mut manifest.requires }.insert(capability, RANGES[range].into());
                }
            }
            let mut children = Vec::new();
            if let Some((version, needs)) = installs {
                let kid = format!("{}-{}-kid", NAMES[i], n % 3);
                let requires = needs.into_iter().filter(|(other, _)| may(*other)).map(|(other, range)| (NAMES[other].to_string(), RANGES[range].to_string())).collect();
                u.insert(format!("{kid}@1.0.0"), Def { manifest: Manifest { name: kid.clone(), version: "1.0.0".into(), requires, provides: provided(format!("{}-kid", NAMES[i]), version), ..Default::default() }, behavior: Behavior::default() });
                children.push(Child { name: "kid".into(), component: format!("{kid}@1.0.0"), config: Json::Null });
            }
            u.insert(format!("{}@{version}", NAMES[i]), Def { manifest, behavior: Behavior { fail, children, ..Default::default() } });
        }
        u
    })
}

/// Some of them, each in a version, in a main scope and in one that has some capabilities from there.
type Choice = (Vec<Option<usize>>, Vec<Option<usize>>, Vec<bool>);
fn choice() -> impl Strategy<Value = Choice> {
    let versions = || vec(proptest::option::weighted(0.85, 0..3usize), NAMES.len());
    (versions(), versions(), vec(any::<bool>(), NAMES.len()))
}
fn desired(u: &Universe, (main, other, imported): &Choice) -> Desired {
    let components = |chosen: &[Option<usize>]| chosen.iter().zip(NAMES).filter_map(|(version, name)| Some((name.to_string(), entry(u, &format!("{name}@{}.0.0", (*version)? + 1), json!({}))))).collect();
    let imports: Vec<String> = imported.iter().zip(NAMES).filter(|(yes, _)| **yes).map(|(_, name)| name.to_string()).collect();
    Desired { scopes: [
        ("main".to_string(), ScopeSpec { components: components(main), ..Default::default() }),
        ("other".to_string(), ScopeSpec { components: components(other), imports: if imports.is_empty() { BTreeMap::new() } else { [("main".to_string(), imports)].into() }, ..Default::default() }),
    ].into(), ..Default::default() }
}
/// The next composition: another altogether, or the one before with one component in another version or gone.
fn next() -> impl Strategy<Value = Result<Choice, (bool, usize, Option<usize>)>> {
    prop_oneof![choice().prop_map(Ok), (any::<bool>(), 0..NAMES.len(), proptest::option::weighted(0.8, 0..3usize)).prop_map(Err), (any::<bool>(), 0..NAMES.len(), select(vec![Some(0), Some(1), Some(2)])).prop_map(Err)]
}

/// Which components run: those of the composition, and what they installed.
fn active(s: &Sim) -> BTreeSet<String> {
    s.state.fibers.values().filter(|f| f.state == Lifecycle::Active && !f.retired).map(|f| f.entry.clone()).collect()
}

proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: None, ..ProptestConfig::default() })]

    /// What is refused would stop, all of it and nothing else, and what is let through stops nothing: as the engine then really does it, and
    /// in whatever order. Two things nobody knows before. A component that is new, or another one by then, installs what it wants to: until then
    /// it is taken to install what the one before it did, and one that is new, or did not run so far, nothing. And one may fail when it starts.
    #[test]
    fn a_release_is_refused_if_and_only_if_something_would_stop((u, first, edits, seed) in universe().prop_flat_map(|u| (Just(u), choice(), vec(next(), 1..=5), any::<u32>()))) {
        let (mut s, mut now) = (Sim::random(&u, seed), first);
        set_desired(&mut s.state, desired(&u, &now)).unwrap();
        s.settle();
        for edit in edits {
            match edit {
                Ok(whole) => now = whole,
                Err((main, which, version)) => if main { now.0[which] = version } else { now.1[which] = version },
            }
            let (will, ran, begun) = (desired(&u, &now), active(&s), s.state.seq);
            let was: BTreeMap<String, String> = s.state.fibers.values().map(|f| (f.entry.clone(), f.spec.clone())).collect();
            let entries = effective_entries(&will).unwrap();
            let ask = |stop: &BTreeSet<String>| dispatch(&json!({ "state": s.state, "request": { "op": "setDesired", "desired": will, "force": false, "stop": stop } }));
            let answer = ask(&BTreeSet::new());
            let refused: BTreeSet<String> = match answer["error"]["code"].as_str() {
                None => BTreeSet::new(),
                Some("WOULD_STOP") => serde_json::from_value(answer["error"]["detail"]["stops"].clone()).unwrap(),
                Some(other) => panic!("{other}: {}", answer["error"]["message"]),
            };
            // Naming all but one of them is not enough, and naming all of them is.
            if let Some(one) = refused.first() {
                prop_assert_eq!(&ask(&refused.iter().filter(|other| *other != one).cloned().collect())["error"]["code"], "WOULD_STOP");
            }
            let taken = ask(&refused);
            prop_assert!(taken["error"].is_null(), "{}", taken["error"]);
            set_desired(&mut s.state, will.clone()).unwrap();
            s.settle();
            // Who ran, is still asked for, and does not run any more.
            let runs = active(&s);
            let same = |entry: &str| entries.get(entry).is_some_and(|e| was.get(entry) == Some(&e.signature));
            let still = |entry: &str| match entry.rsplit_once('>') {
                None => entries.contains_key(entry),
                Some((by, _)) => same(by) && runs.contains(by),
            };
            let stopped: BTreeSet<String> = ran.iter().filter(|entry| still(entry) && !runs.contains(*entry)).cloned().collect();
            let failed = s.state.fibers.values().any(|f| f.failure.as_ref().is_some_and(|failure| failure.episode > begun));
            let is: Vec<&String> = s.state.fibers.values().filter(|f| !f.retired).map(|f| &f.entry).collect();
            if was.keys().chain(is).filter_map(|entry| entry.rsplit_once('>')).any(|(by, _)| entries.contains_key(by) && !(same(by) && ran.contains(by))) {
                continue;
            }
            prop_assert!(refused.is_subset(&stopped), "refused for {refused:?}, and what stopped is {stopped:?}");
            if !failed {
                prop_assert_eq!(refused, stopped);
            }
        }
    }
}
