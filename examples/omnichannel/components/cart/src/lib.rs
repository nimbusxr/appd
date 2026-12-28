//! The bag. The cart team's component.
//!
//! A bag's contents live in the entity cart/{id}; this component is only the behaviour. The
//! id is opaque: whoever holds it has the bag. Where the scope says so
//! (`{ "owner": "subject" }`, as the shop does) a bag is its shopper's and nobody else's:
//! its id is the id the scope's identity component gave them, visitor or account, and the
//! host says who is asking. In a store's scope the same component is the POS's basket, one
//! per register, shared by the staff who work it.
//!
//! `adopt` moves a visitor's bag into the account they signed in to.
//!
//! Version 2 (feature "v2") adds an item count and a note, and reads version 1 carts.
use appd::*;

component!(handle);

const V2: bool = cfg!(feature = "v2");

fn lines() -> Map<String, Value> {
    state::get("lines").and_then(|v| v.as_object().cloned()).unwrap_or_default()
}

fn on_entity(r: &Request) -> Result {
    let mut items = lines();
    let said = |items: &Map<String, Value>| {
        let lines: Vec<Value> = items.iter().map(|(sku, quantity)| json!({ "sku": sku, "quantity": quantity })).collect();
        Ok(json!({ "lines": lines, "note": state::get("note") }))
    };
    match r.method.as_str() {
        "lines" => return said(&items),
        "add" => {
            let sku = text(r.arg(0));
            let quantity = int(items.get(&sku).unwrap_or(&Value::Null)) + int(r.arg(1));
            items.insert(sku, json!(quantity));
        }
        // Exactly this many; none takes the line away.
        "set" => {
            if int(r.arg(1)) < 1 {
                items.remove(&text(r.arg(0)));
            } else {
                items.insert(text(r.arg(0)), r.arg(1).clone());
            }
        }
        "remove" => {
            items.remove(&text(r.arg(0)));
        }
        // Another bag's lines, added to this one's.
        "absorb" => {
            for line in list(r.arg(0)) {
                let sku = text(&line["sku"]);
                let quantity = int(items.get(&sku).unwrap_or(&Value::Null)) + int(&line["quantity"]);
                items.insert(sku, json!(quantity));
            }
        }
        "clear" => {
            items.clear();
            state::delete("note");
        }
        "note" if V2 => state::put("note", r.arg(0)),
        _ => return unknown(r),
    }
    // Nothing is kept of a bag with nothing in it.
    if items.is_empty() {
        state::delete("lines");
    } else {
        state::put("lines", &Value::Object(items.clone()));
    }
    said(&items)
}

/// Whether whoever is asking may have this bag.
fn theirs(id: &str) -> Result<()> {
    if text(&config()["owner"]) != "subject" {
        return Ok(());
    }
    match subject() {
        Some(me) if me == id => Ok(()),
        Some(_) => refuse(403, "that bag is someone else's"),
        None => refuse(401, "a bag belongs to someone: start a session first"),
    }
}

fn stored(id: &str, method: &str, args: Value) -> Result {
    theirs(id)?;
    entity("cart", id, method, args)
}

/// The cart as others see it: its lines, priced now.
fn get(id: &str, stored: Value) -> Result {
    let quote = call("pricing", "quote", json!([{ "lines": stored["lines"] }]))?;
    let mut cart = json!({ "id": id, "lines": quote["lines"], "totals": {
        "subtotal": quote["subtotal"], "discounts": quote["discounts"], "discount": quote["discount"], "tax": quote["tax"], "total": quote["total"] } });
    if V2 {
        cart["itemCount"] = json!(list(&stored["lines"]).iter().map(|l| int(&l["quantity"])).sum::<i64>());
        cart["note"] = stored["note"].clone();
    }
    Ok(cart)
}

fn handle(r: &Request) -> Result {
    match r.target() {
        ("entity:cart", _) => on_entity(r),
        ("Cart", "get") => {
            let id = text(r.arg(0));
            get(&id, stored(&id, "lines", json!([]))?)
        }
        ("Cart", "clear") => stored(&text(r.arg(0)), "clear", json!([])),
        // A visitor's bag becomes the bag of the account they signed in to. Asked by the
        // visitor, who is the only one who may empty their bag.
        ("Cart", "adopt") => {
            let (from, to) = (text(r.arg(0)), text(r.arg(1)));
            let moved = stored(&from, "lines", json!([]))?;
            if !list(&moved["lines"]).is_empty() {
                entity("cart", &to, "absorb", json!([moved["lines"]]))?;
                entity("cart", &from, "clear", json!([]))?;
            }
            Ok(json!({ "moved": list(&moved["lines"]).len() }))
        }
        ("GetCart", _) => {
            let id = r.http().param("id");
            ok(get(&id, stored(&id, "lines", json!([]))?)?)
        }
        ("AddItem", _) => {
            let h = r.http();
            let quantity = if h.body["quantity"].is_null() { 1 } else { int(&h.body["quantity"]) };
            if quantity < 1 {
                return refuse(422, "quantity must be at least 1");
            }
            // What was chosen, or what was scanned.
            let product = if h.body["sku"].is_null() && !h.body["code"].is_null() { call("catalog", "find", json!([h.body["code"]]))? } else { call("catalog", "get", json!([h.body["sku"]]))? };
            let id = h.param("id");
            let kept = stored(&id, "add", json!([product["sku"], quantity]))?;
            if let [first] = &list(&kept["lines"])[..] {
                if int(&first["quantity"]) == quantity {
                    appd::count("started", 1)?;
                }
            }
            let mut cart = get(&id, kept)?;
            cart["added"] = json!({ "sku": product["sku"], "name": product["name"] });
            created(cart)
        }
        ("SetItem", _) => {
            let h = r.http();
            let quantity = int(&h.body["quantity"]);
            if quantity < 0 {
                return refuse(422, "quantity cannot be less than none");
            }
            let id = h.param("id");
            ok(get(&id, stored(&id, "set", json!([h.param("sku"), quantity]))?)?)
        }
        ("RemoveItem", _) => {
            let h = r.http();
            let id = h.param("id");
            ok(get(&id, stored(&id, "remove", json!([h.param("sku")]))?)?)
        }
        ("SetNote", _) if V2 => {
            let h = r.http();
            let id = h.param("id");
            ok(get(&id, stored(&id, "note", json!([h.body["note"]]))?)?)
        }
        _ => unknown(r),
    }
}
