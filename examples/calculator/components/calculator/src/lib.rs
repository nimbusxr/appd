//! A calculator: which keys it has, what each does, what comes of it and what is remembered. How it looks, how
//! numbers are written in somebody's language and what a key feels like is the app's (../../ios).
//!
//! One screen with three panels, each of one piece:
//!
//!   { "display": { "typed": [part], "of": [part], "result": number?, "exact": bool, "wrong": "zero" | "long" | null } }
//!   { "keypad":  { "upright": [row], "turned": [row] } }, a row being [{ "key", "kind": "digit" | "sign" | "edit" | "equals" | "more", "action" }]
//!   { "history": { "entries": [{ "id", "at", "typed": [part], "result": number, "exact", "use", "forget" }], "forget" } }
//!
//! A part of what is typed is { "number": "12." } or { "sign": "÷" }; { "number": "0.333", "more": true } goes on after
//! what is shown of it. A number is written with a point and nothing else in it: "1234.5", "-0.25", "1.5e25". While a
//! result is what is shown, `of` says what it came from.
use appd::*;
use appd::screens::Panel;

mod exact;
mod typed;
use exact::{Exact, Wrong};
use typed::Typed;

component!(handle);

const FACE: screens::Face = screens::Face { shell: "calculator.ui", team: "Calculator" };
/// As many digits as are shown of a number, and as many results as are remembered.
const DIGITS: usize = 18;
const REMEMBERED: usize = 100;

/// The keys, row by row: four that are always there, and one more for a phone that is turned and has room for it.
const KEYS: [[&str; 5]; 5] = [
    ["C", "±", "%", typed::OVER, "("],
    ["7", "8", "9", typed::TIMES, ")"],
    ["4", "5", "6", typed::MINUS, "²"],
    ["1", "2", "3", typed::PLUS, "³"],
    ["0", ".", "⌫", "=", "⁻¹"],
];

/// And a row above them on one that is held upright: what it had only when it was turned, since version 1.1.0.
const ABOVE: &[&str] = if cfg!(feature = "above") { &["(", ")", "²", "³"] } else { &[] };

fn handle(r: &Request) -> Result {
    match r.target() {
        ("activate", _) => {
            FACE.screen("keys", "Calculator")?;
            FACE.panel(Panel::new("display").screen("keys").entrypoint("display").order(1))?;
            FACE.panel(Panel::new("keypad").screen("keys").entrypoint("keypad").order(2))?;
            FACE.panel(Panel::new("history").screen("keys").entrypoint("history").title("History").slot("side").order(1))?;
            Ok(Value::Null)
        }
        ("display", "render") => screens::show(vec![json!({ "display": mine("shown", json!([]))? })]),
        ("history", "render") => screens::show(vec![json!({ "history": mine("remembered", json!([]))? })]),
        ("keypad", "render") => screens::show(vec![keypad()]),
        ("Press", _) => ok(mine("press", json!([r.http().body["key"]]))?),
        ("Use", _) => ok(mine("use", json!([r.http().param("id")]))?),
        ("Forget", _) => ok(mine("forget", json!([r.http().param("id")]))?),
        ("ForgetAll", _) => ok(mine("forget", json!([]))?),
        ("entity:calculation", method) => calculation(method, r.arg(0)),
        _ => unknown(r),
    }
}

/// Something about the calculation of whoever asks.
fn mine(method: &str, args: Value) -> Result {
    entity("calculation", &subject().unwrap_or_default(), method, args)
}

fn keypad() -> Value {
    let key = |key: &&str| {
        let kind = match *key {
            "=" => "equals",
            "C" | "⌫" | "±" | "%" => "edit",
            "(" | ")" | "²" | "³" | "⁻¹" => "more",
            _ if key.bytes().all(|b| b.is_ascii_digit() || b == b'.') => "digit",
            _ => "sign",
        };
        // (The same key twice is two of it, however quickly.)
        json!({ "key": key, "kind": kind, "action": { "method": "POST", "path": "/keys", "body": { "key": key }, "each": true } })
    };
    let row = |keys: &[&str]| keys.iter().map(key).collect::<Vec<_>>();
    let above = Some(row(ABOVE)).filter(|row| !row.is_empty());
    let upright: Vec<_> = above.into_iter().chain(KEYS.iter().map(|keys| row(&keys[..4]))).collect();
    json!({ "keypad": { "upright": upright, "turned": KEYS.iter().map(|keys| row(keys)).collect::<Vec<_>>() } })
}

/// One person's calculation: what is typed ("typed"), what the result in it came from ("of"), and what came of those
/// before ("past/00000012").
fn calculation(method: &str, said: &Value) -> Result {
    let mut now: Typed = state::get("typed").map(|typed| words(&typed)).unwrap_or_default();
    match method {
        "shown" => return Ok(shown(&now)),
        "remembered" => return Ok(remembered()),
        "forget" if said.is_null() => state::list("past/").iter().for_each(|(key, _)| state::delete(key)),
        "forget" => state::delete(&format!("past/{}", text(said))),
        "press" if text(said) == "=" => {
            if let Some(Ok(result)) = typed::result(&now) {
                let sum = typed::whole(&now);
                remember(&sum, &result);
                now = vec![format!("={}", result.write())];
                state::put("of", &json!(sum));
            }
        }
        "press" => {
            typed::press(&mut now, &text(said));
            state::delete("of");
        }
        "use" => match state::get(&format!("past/{}", text(said))) {
            Some(entry) => {
                typed::put(&mut now, &text(&entry["value"]));
                state::delete("of");
            }
            None => return refuse(404, "this result is not remembered any more"),
        },
        _ => return refuse(404, "a calculation cannot do that"),
    }
    state::put("typed", &json!(now));
    Ok(shown(&now))
}

/// Kept as it is shown, and with the value to go on with: nothing is worked out again to show it.
fn remember(sum: &Typed, result: &Exact) {
    let past = state::list("past/");
    let last = past.last().and_then(|(key, _)| key["past/".len()..].parse::<u64>().ok()).unwrap_or(0);
    for (key, _) in past.iter().take((past.len() + 1).saturating_sub(REMEMBERED)) {
        state::delete(key);
    }
    let (id, (number, exact)) = (format!("{:08}", last + 1), result.shown(DIGITS));
    state::put(&format!("past/{id}"), &json!({
        "id": id, "at": now(), "typed": parts(sum), "result": number, "exact": exact, "value": result.write(),
        "use": { "method": "POST", "path": format!("/history/{id}") }, "forget": { "method": "DELETE", "path": format!("/history/{id}") },
    }));
}

/// The newest first. (The value itself, which may be very long, is for `use` only.)
fn remembered() -> Value {
    let entries: Vec<Value> = state::list("past/").into_iter().rev().map(|(_, mut entry)| { entry.as_object_mut().map(|entry| entry.remove("value")); entry }).collect();
    json!({ "entries": entries, "forget": { "method": "DELETE", "path": "/history" } })
}

fn shown(now: &Typed) -> Value {
    let (result, exact, wrong) = match typed::result(now) {
        Some(Ok(result)) => { let (number, exact) = result.shown(DIGITS); (Some(number), exact, None) }
        Some(Err(why)) => (None, true, Some(match why { Wrong::ByZero => "zero", Wrong::TooLong => "long" })),
        None => (None, now.iter().all(|part| !part.starts_with('=') || number(&part[1..]).1), None),
    };
    json!({ "typed": parts(now), "of": state::get("of").map(|of| parts(&words(&of))).unwrap_or_default(), "result": result, "exact": exact, "wrong": wrong })
}

fn words(kept: &Value) -> Typed {
    list(kept).iter().map(text).collect()
}

fn parts(typed: &Typed) -> Vec<Value> {
    typed.iter().map(|part| match part.strip_prefix('=') {
        Some(result) => { let (number, exact) = number(result); json!({ "number": number, "more": !exact }) }
        None if part.bytes().any(|b| b.is_ascii_digit()) => json!({ "number": part }),
        None => json!({ "sign": part }),
    }).collect()
}

/// A result as it is shown, and whether that is all of it.
fn number(result: &str) -> (String, bool) {
    Exact::read(result).map(|it| it.shown(DIGITS)).unwrap_or_default()
}
