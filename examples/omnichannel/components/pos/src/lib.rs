//! Point of sale: sells what is on the shelf of the store it runs in.
//!
//! It shares pricing and orders with the online channel and takes stock through the store's
//! inventory. How a sale is paid for, and what happens after one, is left to others: tender
//! types register with the `tender` operation, and anything that wants to follow a sale (a
//! receipt printer, say) with `after-sale`.
//!
//! Version 2 (feature "v2") records who served the customer and can close a register.
use appd::*;

component!(handle);

const V2: bool = cfg!(feature = "v2");

fn on_entity(r: &Request) -> Result {
    let mut register = state::get("register").unwrap_or(json!({ "id": r.id, "open": false, "sales": 0, "takings": 0 }));
    match r.method.as_str() {
        "get" => return Ok(register),
        "open" => register["open"] = json!(true),
        "close" => register["open"] = json!(false),
        "strike" => {
            register["sales"] = json!(int(&register["sales"]) - 1);
            register["takings"] = json!(int(&register["takings"]) - int(r.arg(0)));
        }
        "record" => {
            if register["open"] != json!(true) {
                return refuse(409, format!("register {} is not open", r.id));
            }
            register["sales"] = json!(int(&register["sales"]) + 1);
            register["takings"] = json!(int(&register["takings"]) + int(r.arg(0)));
        }
        _ => return unknown(r),
    }
    state::put("register", &register);
    Ok(register)
}

fn sale(register_id: &str, body: &Value) -> Result {
    if entity("register", register_id, "get", json!([]))?["open"] != json!(true) {
        return refuse(409, format!("register {register_id} is not open"));
    }
    let quote = call("pricing", "quote", json!([{ "lines": body["lines"] }]))?;
    let wanted = text(&body["tender"]["type"]);
    let tenders = entries("pos", "tender")?;
    let Some(tender) = tenders.iter().find(|t| t.id == wanted) else {
        return refuse(409, format!("this store does not accept \"{wanted}\""));
    };
    let order_id = if body["reference"].is_null() { number()? } else { text(&body["reference"]) };
    // Whoever does one of these says how it is undone, and the host does that if the sale comes
    // to nothing: nothing is put back here.
    for line in list(&quote["lines"]) {
        call("store.inventory", "take", json!([line["sku"], line["quantity"]]))?;
    }
    let collected = invoke_entry("pos", tender, "collect", json!([{ "orderId": order_id, "amount": quote["total"], "tender": body["tender"] }]))?;
    let mut order = json!({
        "id": order_id, "channel": "pos", "location": scope(), "register": register_id, "status": "completed",
        "lines": quote["lines"], "totals": { "subtotal": quote["subtotal"], "discounts": quote["discounts"], "tax": quote["tax"], "items": quote["total"], "fulfillment": 0, "total": quote["total"] },
        "fulfillment": { "method": "carry-out", "kind": "carry-out", "location": scope() },
        "payment": { "id": collected["paymentId"], "method": collected["method"], "status": if collected["status"].is_null() { json!("captured") } else { collected["status"].clone() } },
    });
    if V2 {
        order["cashier"] = body["cashier"].clone();
    }
    let order = call("orders", "create", json!([order]))?;
    let register = entity("register", register_id, "record", json!([quote["total"]]))?;
    undo("Pos", "strike", json!([register_id, quote["total"]]))?;
    let mut extras = Map::new();
    for follower in entries("pos", "after-sale")? {
        if let Ok(extra) = invoke_entry("pos", &follower, "saleCompleted", json!([order])) {
            extras.insert(follower.id.clone(), extra);
        }
    }
    created(json!({ "order": order, "change": collected["change"], "register": register, "extras": extras, "pos": if V2 { 2 } else { 1 } }))
}

/// A sale's id: a UUIDv7, made where the sale is, the origin, a store's machine or a device the
/// store gave a POS to, with nobody to ask for it. It sorts by when the sale was made, and a sale
/// run again at the origin is given the same one.
fn number() -> Result<String> {
    Ok(uuid())
}

fn handle(r: &Request) -> Result {
    match r.target() {
        ("entity:register", _) => on_entity(r),
        ("Pos", "register") => entity("register", &text(r.arg(0)), "get", json!([])),
        // A sale, for a component that is the POS's face: as the route, without the HTTP.
        ("Pos", "sale") => Ok(sale(&text(r.arg(0)), r.arg(1))?["body"].clone()),
        ("Pos", "strike") => entity("register", &text(r.arg(0)), "strike", json!([r.arg(1)])),
        ("Pos", "open") => entity("register", &text(r.arg(0)), "open", json!([])),
        ("OpenRegister", _) => ok(entity("register", &r.http().param("id"), "open", json!([]))?),
        ("CloseRegister", _) if V2 => ok(entity("register", &r.http().param("id"), "close", json!([]))?),
        ("GetRegister", _) => ok(entity("register", &r.http().param("id"), "get", json!([]))?),
        ("Sale", _) => {
            let h = r.http();
            sale(&h.param("id"), &h.body)
        }
        _ => unknown(r),
    }
}
