//! Inventory: the count of stock, per location and product. Every channel (the online
//! warehouse, each store) reads and writes the same entities: inventory/{location}/{sku}.
//!
//! A count is settled by merge (see the manifest): a store's own machine goes on counting
//! while it is cut off, what it added and took is kept apart from what anyone else did, and
//! the counts come together whenever two of them meet, in any order. What that gives up: two
//! places that cannot reach each other can both sell the last one. The shelf is the truth
//! then, and the count says so by going below zero.
use appd::*;

component!(handle);

fn stock(location: &Value, sku: &Value, method: &str, args: Value) -> Result {
    entity("inventory", &format!("{}/{}", text(location), text(sku)), method, args)
}

fn level() -> (i64, Map<String, Value>) {
    let on_hand = state::get("onHand").map(|v| int(&v)).unwrap_or(0);
    let reservations = state::get("reservations").and_then(|v| v.as_object().cloned()).unwrap_or_default();
    (on_hand, reservations)
}

fn view(on_hand: i64, reservations: &Map<String, Value>) -> Value {
    let reserved: i64 = reservations.values().map(int).sum();
    json!({ "onHand": on_hand, "reserved": reserved, "available": on_hand - reserved })
}

/// One stock entity. Its operations are serialised, so a reservation can never oversell.
fn on_entity(r: &Request) -> Result {
    let (mut on_hand, mut reservations) = level();
    let reserved: i64 = reservations.values().map(int).sum();
    match r.method.as_str() {
        "level" => return Ok(view(on_hand, &reservations)),
        "set" => on_hand = int(r.arg(0)),
        "adjust" => {
            let next = on_hand + int(r.arg(0));
            if next - reserved < 0 {
                return refuse(409, format!("insufficient stock of {}: {} available", r.id, on_hand - reserved));
            }
            on_hand = next;
        }
        "reserve" => {
            let (quantity, reference) = (int(r.arg(0)), text(r.arg(1)));
            // Somebody else's, or it would not be asked for again: the host sees to it that a
            // request which is run twice reserves once.
            if reservations.contains_key(&reference) {
                return refuse(409, format!("{} is already reserved for {reference}", r.id));
            }
            if on_hand - reserved < quantity {
                return refuse(409, format!("insufficient stock of {}: {} available", r.id, on_hand - reserved));
            }
            reservations.insert(reference, json!(quantity));
        }
        "held" => return Ok(json!(reservations.get(&text(r.arg(0))).map(int).unwrap_or(0))),
        "release" => {
            reservations.remove(&text(r.arg(0)));
        }
        "commit" => {
            if let Some(quantity) = reservations.remove(&text(r.arg(0))) {
                on_hand -= int(&quantity);
            }
        }
        _ => return unknown(r),
    }
    state::put("onHand", &json!(on_hand));
    state::put("reservations", &Value::Object(reservations.clone()));
    Ok(view(on_hand, &reservations))
}

fn handle(r: &Request) -> Result {
    match r.target() {
        ("entity:inventory", _) => on_entity(r),
        ("Inventory", "level") => stock(r.arg(0), r.arg(1), "level", json!([])),
        // What is taken is put back, and what is reserved let go, should the request it was for
        // come to nothing.
        ("Inventory", "adjust") => {
            let level = stock(r.arg(0), r.arg(1), "adjust", json!([r.arg(2)]))?;
            undo("Inventory", "adjust", json!([r.arg(0), r.arg(1), -int(r.arg(2))]))?;
            Ok(level)
        }
        ("Reservations", "reserve") => {
            let level = stock(r.arg(0), r.arg(1), "reserve", json!([r.arg(2), r.arg(3)]))?;
            undo("Reservations", "release", json!([r.arg(0), r.arg(1), r.arg(3)]))?;
            Ok(level)
        }
        // How many are set aside for somebody.
        ("Reservations", "held") => stock(r.arg(0), r.arg(1), "held", json!([r.arg(2)])),
        ("Reservations", "release") => stock(r.arg(0), r.arg(1), "release", json!([r.arg(2)])),
        ("Reservations", "commit") => stock(r.arg(0), r.arg(1), "commit", json!([r.arg(2)])),
        ("GetLevel", _) => {
            let h = r.http();
            ok(stock(&h.params["location"], &h.params["sku"], "level", json!([]))?)
        }
        ("SetLevel", _) => {
            let h = r.http();
            ok(stock(&h.params["location"], &h.params["sku"], "set", json!([h.body["onHand"]]))?)
        }
        _ => unknown(r),
    }
}
