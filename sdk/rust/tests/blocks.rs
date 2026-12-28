//! The book's page is there twice: as JSON, which every platform draws the same, and in Rust.
use appd::{blocks::*, json, screens, style, Value};

#[path = "../../conformance/rust/src/book.rs"]
#[allow(dead_code)]
mod book;

// The SDK knows how to ask a host, and nobody here does: there is none.
#[no_mangle]
extern "C" fn call(_: *const u8, _: u32) -> u32 { unreachable!() }
#[no_mangle]
extern "C" fn result_read(_: *mut u8) { unreachable!() }

/// The same, whether a number was written as `16` or as `16.0`, and without what is `null`, which the generated types say for some.
fn plain(value: Value) -> Value {
    match value {
        Value::Number(n) => n.as_f64().into(),
        Value::Array(all) => all.into_iter().map(plain).collect(),
        Value::Object(all) => all.into_iter().filter(|(_, value)| !value.is_null()).map(|(name, value)| (name, plain(value))).collect(),
        other => other,
    }
}
fn page() -> Value {
    serde_json::from_str(include_str!("../../schemas/book.json")).unwrap()
}

/// What the schema does not know is gone when it was read with its types and written again.
#[test]
fn what_is_said_in_blocks_is_what_the_schema_knows() {
    for said in [page(), json!([book::page()]), book::all().unwrap()["blocks"][0]["blocks"].clone()] {
        let read: Blocks = serde_json::from_value(said.clone()).unwrap();
        assert_eq!(plain(serde_json::to_value(read).unwrap()), plain(said.clone()));
        assert!(!said.to_string().contains(":null"));
    }
}

#[test]
fn what_another_component_gave_stays_as_it_said_it() {
    let given = json!({ "hologram": { "of": "emma" }, "style": { "glow": 3, "gap": 4 } });
    let shown = Block::from(given).key("emma").style(style! { gap: 8 });
    assert_eq!(plain(json!(column([shown]))), plain(json!({ "column": { "children": [{ "hologram": { "of": "emma" }, "style": { "glow": 3, "gap": 8 }, "key": "emma" }] } })));
}

#[test]
fn the_page_in_rust_is_the_page_in_json() {
    assert_eq!(plain(serde_json::to_value([book::page()]).unwrap()), plain(page()));
}

#[test]
fn a_text_can_be_what_the_device_writes_or_somebody_chose() {
    assert_eq!(plain(json!(text(screens::chosen("stars")))), json!({ "text": { "$value": "stars" } }));
    assert_eq!(plain(json!(refusal("due"))), json!({ "text": { "$refusal": "due" } }));
    let due = line([text("Due back on "), time(1766440000000, Format::Date).style(style! { font_weight: 600 })]);
    let spans = json!([{ "value": "Due back on " }, { "time": 1766440000000i64, "format": "date", "style": { "fontWeight": 600 } }]);
    assert_eq!(plain(json!(due)), plain(json!({ "text": { "spans": spans } })));
}

#[test]
fn a_day_is_that_day_and_no_moment_of_it() {
    assert_eq!(plain(json!(line([text("Due back on "), day("2027-01-07")]))), json!({ "text": { "spans": [{ "value": "Due back on " }, { "date": "2027-01-07" }] } }));
    assert_eq!(plain(json!(text("No connection").show(Away)))["show"], json!({ "state": "away" }));
}

/// A press is the button that components have, with every word of it, and not another one beside it.
#[test]
fn a_press_is_what_the_screens_of_the_sdk_give() {
    let words = [("name", json!("Borrow Emma")), ("done", json!("Yours.")), ("go", json!("loan/{id}")), ("session", json!("token")), ("each", json!(true)), ("aside", json!(true))];
    let action = words.into_iter().fold(screens::action("Borrow", "POST", "/loans", json!({ "book": "emma" })), |action, (word, says)| screens::with(action, word, says));
    assert_eq!(plain(json!(text("Emma").press(action.clone())))["press"], plain(action["action"].clone()));
    let to = screens::to("book", &[("id", "emma")]);
    assert_eq!(plain(json!(text("Emma").press(to.clone())))["press"], json!({ "to": to }));
    let words = ["done", "go", "session", "each", "aside"].iter().fold(json!({ "method": "POST", "path": "/loans", "body": {} }), |mut press, word| { press[word] = action["action"][word].clone(); press });
    assert_eq!(plain(json!(post("/loans", json!({})).done("Yours.").go("loan/{id}").session("token").each().aside())), words);
}

#[test]
fn a_style_said_twice_keeps_what_the_later_one_leaves_open_and_conditions_add_up() {
    let title = plain(json!(text("Emma").style(style! { text_style: Title, color: "ink" }).style(style! { color: "accent" })));
    assert_eq!(title["style"], json!({ "textStyle": "title", "color": "accent" }));
    let wide = plain(json!(text("Emma").when(at_least("stars", 1).and(min_width(480)), style! { opacity: 1 })));
    assert_eq!(wide["states"], plain(json!([{ "$value": "stars", "atLeast": 1, "minWidth": 480, "style": { "opacity": 1 } }])));
}

#[test]
fn a_panel_shows_blocks_with_room_between_them_or_one_as_it_is() {
    let two = plain(screens::show([text("Emma"), column([text("E-mail"), input("mail")]).kind(InputKind::Email)]).unwrap());
    let column = &two["blocks"][0]["blocks"][0];
    assert_eq!((&column["style"], &column["column"]["children"][1]["column"]["children"][1]["input"]), (&plain(json!({ "gap": 12 })), &json!({ "name": "mail", "kind": "email" })));
    assert_eq!(plain(screens::show(text("Emma")).unwrap()), json!({ "blocks": [{ "blocks": [{ "text": { "value": "Emma" } }] }] }));
}
