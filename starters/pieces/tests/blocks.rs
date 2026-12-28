//! What the starter package says in blocks is what the schema knows: what it does not know is gone when it was read with its types and
//! written again.
use appd::{blocks::*, json, Value};
use appd_pieces::blocks::*;

// The SDK knows how to ask a host, and nobody here does: there is none.
#[no_mangle]
extern "C" fn call(_: *const u8, _: u32) -> u32 { unreachable!() }
#[no_mangle]
extern "C" fn result_read(_: *mut u8) { unreachable!() }

/// The same, whether a number was written as `16` or as `16.0`, and without what is `null`.
fn plain(value: Value) -> Value {
    match value {
        Value::Number(n) => n.as_f64().into(),
        Value::Array(all) => all.into_iter().map(plain).collect(),
        Value::Object(all) => all.into_iter().filter(|(_, value)| !value.is_null()).map(|(name, value)| (name, plain(value))).collect(),
        other => other,
    }
}

#[test]
fn all_of_it_is_in_the_schema() {
    let give_back = || post("/loans/emma/back", json!({}));
    let all = json!([
        title("Emma"),
        button("Borrow", give_back()),
        field("mail", "E-mail").kind(InputKind::Email).placeholder("ada@example.org"),
        sheet("lend", "Lend it", [text("For three weeks")]),
        dialog("sure", "Stop waiting", [text("Stop waiting?")]),
        carousel("new", 264, [text("Emma"), text("Walden")]),
        swiped("emma", text("Emma"), "Give it back", give_back()),
        heading("All books"),
        chart("month", "How often it was lent", &[("3 in May".into(), 3.0), ("5 in June".into(), 5.0)]),
    ]);
    let read: Blocks = serde_json::from_value(all.clone()).unwrap();
    assert_eq!(plain(serde_json::to_value(read).unwrap()), plain(all));
}
