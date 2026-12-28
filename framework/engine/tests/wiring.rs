//! How components hook into each other beyond requiring and providing: entries that have one
//! owner, entries that refer to other entries, addresses that are everything under a path, and
//! capabilities that say what they implement. One behaviour per test, at the level of the
//! engine alone. Nothing here knows what a screen is: the provider is a noticeboard.
mod common;
use common::*;
use appd_engine::*;
use serde_json::json;

const BOARD: &str = "main/cap:board";

/// A board has pages, each one team's. Anyone pins a note to a page, and anyone links to one.
fn universe() -> Universe {
    let board = json!({ "version": "1.0.0", "entrypoint": "Board", "implements": { "noticeboard": { "at": "/board" } }, "operations": {
        "page": { "exclusive": true },
        "note": { "refers": { "page": "page" } },
        "link": { "refers": { "to": "page" } },
        "reply": { "refers": { "note": "note" } },
        "ring": { "refers": { "next": "ring" } }
    } });
    serde_json::from_value(json!({
        "board@1.0.0": { "manifest": { "name": "board", "version": "1.0.0", "provides": { "board": board }, "routes": [{ "method": "GET", "path": "/board/*", "entrypoint": "Page" }] } },
        "news@1.0.0": { "manifest": { "name": "news", "version": "1.0.0", "requires": { "board": "^1.0.0" }, "claims": { "board": { "page": ["news"] } } },
            "behavior": { "registrations": [{ "capability": "board", "op": "page", "id": "news", "data": { "path": "news/:day" } }] } },
        "news@2.0.0": { "manifest": { "name": "news", "version": "2.0.0", "requires": { "board": "^1.0.0" }, "claims": { "board": { "page": ["news"] } } },
            "behavior": { "registrations": [{ "capability": "board", "op": "page", "id": "news", "data": { "path": "news/:day/:edition" } }] } },
        "gazette@1.0.0": { "manifest": { "name": "gazette", "version": "1.0.0", "requires": { "board": "^1.0.0" }, "claims": { "board": { "page": ["news"] } } },
            "behavior": { "registrations": [{ "capability": "board", "op": "page", "id": "news", "data": { "path": "gazette" } }] } },
        "squatter@1.0.0": { "manifest": { "name": "squatter", "version": "1.0.0", "requires": { "board": "^1.0.0" } },
            "behavior": { "registrations": [{ "capability": "board", "op": "page", "id": "jobs", "data": {} }] } },
        "weather@1.0.0": { "manifest": { "name": "weather", "version": "1.0.0", "requires": { "board": "^1.0.0" } },
            "behavior": { "registrations": [
                { "capability": "board", "op": "note", "id": "forecast", "data": { "page": "news" } },
                { "capability": "board", "op": "note", "id": "everywhere", "data": { "page": null } },
                { "capability": "board", "op": "link", "id": "to-news", "data": { "to": "news" } },
                { "capability": "board", "op": "link", "id": "to-jobs", "data": { "to": "jobs" } }
            ] } },
        "letters@1.0.0": { "manifest": { "name": "letters", "version": "1.0.0", "requires": { "board": "^1.0.0" } },
            "behavior": { "registrations": [
                { "capability": "board", "op": "reply", "id": "re-forecast", "data": { "note": "forecast" } },
                { "capability": "board", "op": "ring", "id": "a", "data": { "next": "b" } },
                { "capability": "board", "op": "ring", "id": "b", "data": { "next": "a" } }
            ] } },
        "column@1.0.0": { "manifest": { "name": "column", "version": "1.0.0", "requires": { "board": "^1.0.0" }, "claims": { "board": { "page": ["$name"] } },
            "entities": { "$name": { "schema": 1 } }, "sequences": { "$name": { "lease": 4 } } } },
        "stray@1.0.0": { "manifest": { "name": "stray", "version": "1.0.0", "claims": { "board": { "page": ["x"] } } } },
        "misreferring@1.0.0": { "manifest": { "name": "misreferring", "version": "1.0.0", "provides": { "wall": { "version": "1.0.0", "entrypoint": "Wall", "operations": { "note": { "refers": { "page": "page" } } } } } } },
        "wall@1.0.0": { "manifest": { "name": "wall", "version": "1.0.0",
            "provides": { "$name.wall": { "version": "1.0.0", "entrypoint": "Wall", "implements": { "noticeboard": { "at": "/$name", "more": ["/$name/x", 3] } }, "operations": { "page": { "exclusive": true } } } },
            "claims": { "$name.wall": { "page": ["home"] } },
            "routes": [{ "method": "GET", "path": "/$name/*", "entrypoint": "Page" }] },
            "behavior": { "registrations": [] } },
        "front@1.0.0": { "manifest": { "name": "front", "version": "1.0.0", "routes": [
            { "method": "GET", "path": "/site/*", "entrypoint": "Any" }, { "method": "GET", "path": "/site/about", "entrypoint": "About" }, { "method": "GET", "path": "/site/:page", "entrypoint": "One" }, { "method": "GET", "path": "/site/docs/*", "entrypoint": "Docs" }
        ] } },
        "rival-front@1.0.0": { "manifest": { "name": "rival-front", "version": "1.0.0", "routes": [{ "method": "GET", "path": "/site/*", "entrypoint": "Any" }] } },
        "starry@1.0.0": { "manifest": { "name": "starry", "version": "1.0.0", "routes": [{ "method": "GET", "path": "/a/*/b", "entrypoint": "Any" }] } },
        "starrier@1.0.0": { "manifest": { "name": "starrier", "version": "1.0.0", "routes": [{ "method": "GET", "path": "/a/b*", "entrypoint": "Any" }] } }
    })).unwrap()
}

fn spec(u: &Universe, reference: &str) -> EntrySpec {
    entry(u, reference, Json::Null)
}

fn with(u: &Universe, names: &[&str]) -> Sim {
    let mut s = Sim::new(u);
    for n in names {
        install_entry(&mut s.state, "main", n, spec(u, &format!("{n}@1.0.0"))).unwrap();
    }
    s
}

/// "owner op id" of every registration with the board, and what each waits for.
fn board(s: &Sim) -> Vec<String> {
    let mut out: Vec<String> = structure_of(&s.state).unwrap().registrations.get(BOARD).map(Vec::as_slice).unwrap_or_default().iter()
        .map(|r| {
            let waits: Vec<String> = r.waiting_for.iter().map(|w| format!("{} {}", w.op, w.id)).collect();
            format!("{} {} {}{}", r.owner, r.op, r.id, if waits.is_empty() { String::new() } else { format!(" waits for {}", waits.join(", ")) })
        })
        .collect();
    out.sort();
    out
}

#[test]
fn an_entry_with_one_owner_is_its_claimants_and_a_second_claimant_is_refused_before_anything_runs() {
    let u = universe();
    let mut s = with(&u, &["board", "news"]);
    s.settle();
    assert_eq!(board(&s), ["main/news page news"]);
    assert_eq!(json!(structure_of(&s.state).unwrap().claims), json!({ "main/cap:board#page:news": { "provider": "main/news" } }));
    let before = s.state.clone();
    let refused = install_entry(&mut s.state, "main", "gazette", spec(&u, "gazette@1.0.0")).unwrap_err();
    assert_eq!(refused.code, "CONFLICT", "{}", refused.message);
    assert!(refused.message.contains("main/gazette") && refused.message.contains("main/news") && refused.message.contains("page \"news\" of \"board\""), "{}", refused.message);
    assert_eq!(s.state, before, "a refused claim changes nothing");
    // Whichever of the two comes first, it is the other that is refused: who was first decides nothing else.
    let mut other = with(&u, &["board", "gazette"]);
    other.settle();
    assert_eq!(install_entry(&mut other.state, "main", "news", spec(&u, "news@1.0.0")).unwrap_err().code, "CONFLICT");
    // A composition that asks for both is refused whole.
    let both = Desired { scopes: [("main".to_string(), ScopeSpec { components: ["board@1.0.0", "news@1.0.0", "gazette@1.0.0"].iter().map(|r| (r.split('@').next().unwrap().to_string(), spec(&u, r))).collect(), ..Default::default() })].into(), ..Default::default() };
    assert_eq!(set_desired(&mut Sim::new(&u).state, both).unwrap_err().code, "CONFLICT");
}

#[test]
fn a_component_installed_under_two_names_has_an_entry_records_and_numbers_for_each() {
    let u = universe();
    let mut s = with(&u, &["board"]);
    for name in ["sports", "music"] {
        install_entry(&mut s.state, "main", name, spec(&u, "column@1.0.0")).unwrap();
    }
    s.settle();
    let structure = structure_of(&s.state).unwrap();
    assert_eq!(structure.entities.iter().map(|(key, e)| (key.as_str(), e.provider.as_str())).collect::<Vec<_>>(), [("main/entity:music", "main/music"), ("main/entity:sports", "main/sports")]);
    let claims = structure.claims;
    let owners: Vec<_> = claims.iter().filter(|(_, c)| ["main/sports", "main/music"].contains(&c.provider.as_str())).map(|(key, c)| (key.contains(c.provider.trim_start_matches("main/")), key.contains('$'))).collect();
    assert_eq!(owners, [(true, false), (true, false)], "{:?}", claims.keys().collect::<Vec<_>>());
}

#[test]
fn registering_an_entry_that_has_one_owner_without_claiming_it_fails_the_activation_and_says_what_to_write() {
    let u = universe();
    let mut s = with(&u, &["board", "squatter"]);
    s.settle();
    let failure = s.fiber("main/squatter").unwrap().failure.clone().unwrap();
    assert!(failure.message.contains("\"claims\": { \"board\": { \"page\": [\"jobs\"] } }"), "{}", failure.message);
    assert!(board(&s).is_empty());
}

#[test]
fn the_name_a_component_is_installed_under_is_its_variants_too() {
    use appd_engine::calculus::installed_under;
    assert_eq!(["main/music", "main/music~next", "main/hall>music", "main/hall~next>music"].map(installed_under), ["music"; 4]);
}

#[test]
fn a_component_claims_entries_only_of_a_capability_it_declared() {
    let u = universe();
    let mut s = with(&u, &["board"]);
    let refused = install_entry(&mut s.state, "main", "stray", spec(&u, "stray@1.0.0")).unwrap_err();
    assert_eq!(refused.code, "BAD_MANIFEST", "{}", refused.message);
    assert!(refused.message.contains("neither requires nor provides"), "{}", refused.message);
}

#[test]
fn the_variants_of_one_component_share_what_it_claims() {
    let u = universe();
    let mut s = with(&u, &["board", "news"]);
    s.settle();
    let e = spec(&u, "news@2.0.0");
    set_variant(&mut s.state, "main", "news", "next", VariantSpec { artifact: e.artifact, manifest: e.manifest, config: e.config, audience: Audience { percent: 50, subjects: Vec::new() } }).unwrap();
    s.settle();
    assert_eq!(board(&s), ["main/news page news", "main/news~next page news"]);
    assert_eq!(structure_of(&s.state).unwrap().claims.keys().collect::<Vec<_>>(), ["main/cap:board#page:news", "main/cap:board#page:news~next"]);
}

#[test]
fn an_entry_that_refers_to_another_waits_for_it_and_is_there_when_it_comes() {
    let u = universe();
    // The note's team arrives before the page's.
    let mut s = with(&u, &["board", "weather"]);
    s.settle();
    assert_eq!(s.fiber("main/weather").unwrap().state, Lifecycle::Active, "waiting is the entry's, not the component's: it runs");
    assert_eq!(board(&s), [
        "main/weather link to-jobs waits for page jobs",
        "main/weather link to-news waits for page news",
        "main/weather note everywhere",
        "main/weather note forecast waits for page news",
    ]);
    assert_eq!(summary_of(&structure_of(&s.state).unwrap()).waiting, 3);
    install_entry(&mut s.state, "main", "news", spec(&u, "news@1.0.0")).unwrap();
    s.settle();
    assert_eq!(board(&s), [
        "main/news page news",
        "main/weather link to-jobs waits for page jobs",
        "main/weather link to-news",
        "main/weather note everywhere",
        "main/weather note forecast",
    ]);
    // What the data path is given says what each refers to; it decides who it is there for.
    let table = snapshot_of(&s.state).unwrap().tables[BOARD].clone();
    let forecast = table.iter().find(|e| e.id == "forecast").unwrap();
    assert_eq!(json!(forecast.refers), json!([{ "field": "page", "op": "page", "id": "news" }]));
    assert!(table.iter().find(|e| e.id == "everywhere").unwrap().refers.is_empty(), "a field that holds no text refers to nothing");
    // The page goes: what refers to it waits again, and nothing else of its owner is touched.
    let weather = s.fiber("main/weather").unwrap().id.clone();
    remove_entry(&mut s.state, "main", "news", false).unwrap();
    s.settle();
    assert_eq!(s.fiber("main/weather").unwrap().id, weather, "it was not restarted");
    assert_eq!(summary_of(&structure_of(&s.state).unwrap()).waiting, 3);
}

#[test]
fn the_order_components_arrive_in_does_not_show_in_what_waits() {
    let u = universe();
    let mut first = with(&u, &["board", "news", "weather", "letters"]);
    first.settle();
    let mut second = with(&u, &["letters", "weather"]);
    second.settle();
    for n in ["news", "board"] {
        install_entry(&mut second.state, "main", n, spec(&u, &format!("{n}@1.0.0"))).unwrap();
        second.settle();
    }
    assert_eq!(structure_of(&first.state).unwrap(), structure_of(&second.state).unwrap());
}

#[test]
fn what_refers_to_a_waiting_entry_waits_too_and_entries_that_only_refer_to_each_other_all_wait() {
    let u = universe();
    let mut s = with(&u, &["board", "weather", "letters"]);
    s.settle();
    let waits = board(&s);
    // The reply names a note that is registered, and that note waits for its page.
    assert!(waits.contains(&"main/letters reply re-forecast waits for note forecast".to_string()), "{waits:?}");
    assert!(waits.contains(&"main/letters ring a waits for ring b".to_string()) && waits.contains(&"main/letters ring b waits for ring a".to_string()), "{waits:?}");
    install_entry(&mut s.state, "main", "news", spec(&u, "news@1.0.0")).unwrap();
    s.settle();
    assert!(board(&s).contains(&"main/letters reply re-forecast".to_string()), "{:?}", board(&s));
}

#[test]
fn an_operation_refers_only_to_an_operation_of_its_own_capability() {
    let u = universe();
    let refused = install_entry(&mut Sim::new(&u).state, "main", "misreferring", spec(&u, "misreferring@1.0.0")).unwrap_err();
    assert_eq!(refused.code, "BAD_MANIFEST", "{}", refused.message);
    assert!(refused.message.contains("has no operation \"page\""), "{}", refused.message);
}

#[test]
fn a_route_can_be_everything_under_an_address_and_a_request_goes_to_the_route_that_fixes_most_of_it() {
    let u = universe();
    let mut s = with(&u, &["front"]);
    s.settle();
    let order: Vec<String> = snapshot_of(&s.state).unwrap().routes["main"].iter().map(|r| r.path.clone()).collect();
    assert_eq!(order, ["/site/about", "/site/docs/*", "/site/:page", "/site/*"]);
    // Everything under an address is one claim, as an address is.
    let refused = install_entry(&mut s.state, "main", "rival-front", spec(&u, "rival-front@1.0.0")).unwrap_err();
    assert_eq!(refused.code, "CONFLICT", "{}", refused.message);
    assert!(refused.message.contains("GET /site/*"), "{}", refused.message);
    for bad in ["starry@1.0.0", "starrier@1.0.0"] {
        let refused = install_entry(&mut s.state, "main", "bad", spec(&u, bad)).unwrap_err();
        assert_eq!(refused.code, "BAD_MANIFEST", "{bad}: {}", refused.message);
    }
}

#[test]
fn a_capability_says_what_it_implements_to_whoever_looks_for_one_of_its_kind() {
    let u = universe();
    let mut s = with(&u, &["board"]);
    s.settle();
    let structure = structure_of(&s.state).unwrap();
    assert_eq!(json!(structure.capabilities[BOARD]), json!({ "version": "1.0.0", "provider": "main/board", "implements": { "noticeboard": { "at": "/board" } } }));
}

#[test]
fn the_wiring_says_who_uses_extends_owns_and_serves_what_and_everything_that_waits_with_the_reason() {
    let u = universe();
    let mut s = with(&u, &["board", "news", "weather", "squatter"]);
    install_entry(&mut s.state, "main", "front", spec(&u, "front@1.0.0")).unwrap();
    install_entry(&mut s.state, "side", "letters", spec(&u, "letters@1.0.0")).unwrap();
    s.settle();
    let wiring = wiring_of(&s.state).unwrap();
    let main = &wiring.scopes["main"];
    assert_eq!(json!(main["weather"].uses), json!([{ "capability": "board", "range": "^1.0.0", "from": "main/board" }]));
    assert_eq!(json!(main["news"].owns), json!([{ "capability": "board", "operation": "page", "id": "news", "registered": true }]));
    assert_eq!(json!(main["news"].extends), json!([{ "capability": "board", "of": "main/board", "operation": "page", "id": "news", "data": { "path": "news/:day" } }]));
    assert_eq!(json!(main["front"].serves[0]), json!({ "method": "GET", "path": "/site/*", "entrypoint": "Any", "open": false }));
    let board = &main["board"].provides[0];
    assert_eq!(json!(board.implements), json!({ "noticeboard": { "at": "/board" } }));
    assert_eq!(json!(board.operations["note"]), json!({ "refers": { "page": "page" }, "entries": 2, "waiting": 0, "from": 1 }));
    assert_eq!(json!(board.operations["link"]), json!({ "refers": { "to": "page" }, "entries": 2, "waiting": 1, "from": 1 }));
    assert_eq!(json!(board.operations["page"]), json!({ "exclusive": true, "entries": 1, "waiting": 0, "from": 1 }));
    // Three kinds of waiting, each with what it waits for in words.
    let lines: Vec<String> = wiring.waiting.iter().map(|w| format!("{}/{}: {}: {}", w.scope, w.component, w.what, w.why)).collect();
    assert_eq!(lines.len(), 3, "{lines:#?}");
    assert_eq!(lines[0], "main/squatter: the component: it did not start: main/squatter registers page \"jobs\" with \"board\", where each has one owner: its manifest has to claim it (\"claims\": { \"board\": { \"page\": [\"jobs\"] } })");
    assert_eq!(lines[1], "main/weather: link \"to-jobs\" of board: there is no page \"jobs\"");
    assert_eq!(lines[2], "side/letters: the component: nothing provides \"board\"");
    // It says the same whatever order the components arrived in.
    let mut other = Sim::new(&u);
    install_entry(&mut other.state, "side", "letters", spec(&u, "letters@1.0.0")).unwrap();
    for n in ["squatter", "weather", "front", "news", "board"] {
        install_entry(&mut other.state, "main", n, spec(&u, &format!("{n}@1.0.0"))).unwrap();
        other.settle();
    }
    assert_eq!(wiring_of(&other.state).unwrap(), wiring);
}

#[test]
fn one_artifact_installed_under_two_names_provides_two_capabilities_and_serves_two_sets_of_addresses() {
    let u = universe();
    let mut s = Sim::new(&u);
    install_entry(&mut s.state, "main", "north", spec(&u, "wall@1.0.0")).unwrap();
    install_entry(&mut s.state, "main", "south", spec(&u, "wall@1.0.0")).unwrap();
    s.settle();
    let structure = structure_of(&s.state).unwrap();
    assert_eq!(structure.capabilities.keys().collect::<Vec<_>>(), ["main/cap:north.wall", "main/cap:south.wall"]);
    assert_eq!(structure.routes.keys().collect::<Vec<_>>(), ["main/route:GET /north/*", "main/route:GET /south/*"]);
    assert_eq!(structure.claims.keys().collect::<Vec<_>>(), ["main/cap:north.wall#page:home", "main/cap:south.wall#page:home"]);
    assert_eq!(json!(structure.capabilities["main/cap:south.wall"].implements), json!({ "noticeboard": { "at": "/south", "more": ["/south/x", 3] } }));
    // Under one name twice it is one component twice, and refused as that.
    assert_eq!(install_entry(&mut s.state, "main", "north", spec(&u, "wall@1.0.0")).unwrap_err().code, "EXISTS");
}

#[test]
fn how_often_a_component_is_run_is_read_when_it_is_installed_or_it_is_not_installed() {
    let read = |said: serde_json::Value| serde_json::from_value::<appd_engine::Every>(said).map_err(|e| e.to_string()).and_then(|every| every.read());
    for (said, seconds) in [("30s", 30), ("1m", 60), ("6h", 21_600), ("1d", 86_400)] {
        assert_eq!(read(serde_json::json!(said)).unwrap().seconds, seconds);
    }
    let home = read(serde_json::json!({ "each": "1m", "offline": "never" })).unwrap();
    assert_eq!((home.seconds, home.offline.as_deref()), (60, Some("never")));
    for wrong in [serde_json::json!("soon"), serde_json::json!("0s"), serde_json::json!("2d"), serde_json::json!("m"), serde_json::json!(""), serde_json::json!({ "each": "1m", "offline": "sometimes" })] {
        assert!(read(wrong.clone()).is_err(), "{wrong}");
    }
}
