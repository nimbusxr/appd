//! Receiving: what is coming in, and what came. The inbound team's component.
//!
//! A supplier says beforehand what a truck brings (a delivery, and the pallets on it: what each
//! holds, of which batch and best before when). At the dock each pallet is scanned as it comes
//! off, by the number on its label: what is on it is then stock, standing on the dock, and
//! somebody is asked to put it away. What was counted is what counts: when a pallet holds fewer
//! or more than was said, or some of it is damaged, the delivery keeps the difference, and what is
//! damaged never becomes stock. A batch on hold goes to the place for what may not be sent.
//!
//! Configuration: `within`, how many minutes a pallet may stand on the dock (60).
use appd::*;

component!(handle);

/// A delivery, a pallet: one record under one key, written whole.
fn on_record(r: &Request) -> Result {
    let had = state::get("record").unwrap_or(Value::Null);
    match r.method.as_str() {
        "get" if had.is_null() => refuse(404, format!("nobody told us about {}", r.id)),
        "get" => Ok(had),
        "expect" if !had.is_null() => refuse(409, format!("{} is expected already", r.id)),
        "expect" => { state::put("record", r.arg(0)); Ok(r.arg(0).clone()) }
        "forget" => { state::delete("record"); Ok(Value::Null) }
        // A pallet came off the truck.
        "receive" if had.is_null() => refuse(404, format!("nobody told us about pallet {}: put it to one side and ask", r.id)),
        "receive" if !had["received"].is_null() => refuse(409, format!("pallet {} was received already", r.id)),
        "receive" => {
            let mut now = had;
            now["received"] = if r.arg(0).is_null() { now["quantity"].clone() } else { json!(int(r.arg(0))) };
            now["damaged"] = json!(int(r.arg(1)));
            state::put("record", &now);
            Ok(now)
        }
        "unreceive" => { let mut now = had; now["received"] = Value::Null; state::put("record", &now); Ok(now) }
        _ => unknown(r),
    }
}

/// The deliveries with something still to come: delivery-board/open.
fn on_board(r: &Request) -> Result {
    let mut ids = state::get("ids").map(|v| list(&v)).unwrap_or_default();
    match r.method.as_str() {
        "list" => return Ok(json!(ids)),
        "add" if !ids.contains(r.arg(0)) => ids.push(r.arg(0).clone()),
        "add" => {}
        "remove" => ids.retain(|id| id != r.arg(0)),
        _ => return unknown(r),
    }
    state::put("ids", &json!(ids));
    Ok(json!(ids))
}

fn pallet(id: &str, method: &str, args: Value) -> Result {
    entity("pallet", id, method, args)
}

/// A delivery, with what became of each of its pallets.
fn delivery(id: &str) -> Result {
    let mut found = entity("delivery", id, "get", json!([]))?;
    let pallets = list(&found["pallets"]).iter().map(|p| pallet(&text(p), "get", json!([]))).collect::<Result<Vec<Value>>>()?;
    let came = pallets.iter().filter(|p| !p["received"].is_null()).count();
    found["came"] = json!(came);
    found["of"] = json!(pallets.len());
    found["different"] = json!(pallets.iter().filter(|p| !p["received"].is_null() && (p["received"] != p["quantity"] || int(&p["damaged"]) > 0)).map(|p| json!({ "pallet": p["pallet"], "said": p["quantity"], "came": p["received"], "damaged": p["damaged"] })).collect::<Vec<_>>());
    found["pallets"] = json!(pallets);
    Ok(found)
}

fn expected() -> Result {
    list(&entity("delivery-board", "open", "list", json!([]))?).iter().map(|id| delivery(&text(id))).collect::<Result<Vec<Value>>>().map(|all| json!(all))
}

fn expect(body: &Value) -> Result {
    let (id, pallets) = (text(&body["id"]), list(&body["pallets"]));
    if id.is_empty() || pallets.is_empty() {
        return refuse(422, "a delivery has an id, and at least one pallet");
    }
    let mut ids = Vec::new();
    for p in &pallets {
        let (name, quantity) = (text(&p["pallet"]), int(&p["quantity"]));
        if name.is_empty() || quantity < 1 || text(&p["batch"]).is_empty() {
            return refuse(422, "a pallet has a number, and says what is on it, how many and of which batch");
        }
        let item = call("stock", "item", json!([p["sku"]]))?;
        pallet(&name, "expect", json!([{ "pallet": name, "delivery": id, "sku": item["sku"], "name": item["name"], "batch": p["batch"], "best": p["best"], "quantity": quantity, "received": Value::Null }]))?;
        undo("Receiving", "forget", json!(["pallet", name]))?;
        ids.push(json!(name));
    }
    entity("delivery", &id, "expect", json!([{ "id": id, "from": body["from"], "due": body["due"], "pallets": ids }]))?;
    undo("Receiving", "forget", json!(["delivery", id]))?;
    entity("delivery-board", "open", "add", json!([id]))?;
    delivery(&id)
}

/// Where a pallet should go: a batch on hold, to one side.
fn place(pallet: &str, goods: &Value) -> Result {
    if list(&call("holds", "check", json!([[goods]]))?).is_empty() { call("stock", "suggest", json!([pallet])) } else { call("stock", "aside", json!([])) }
}

/// What somebody counted, as a program sends it or as it was typed. Nothing said: the field was left empty, or emptied again.
fn counted(body: &Value, name: &str) -> Result<Option<i64>> {
    let said = text(&body[name]);
    match said.trim() {
        "" => Ok(None),
        said => match said.parse().ok().filter(|n| *n >= 0) {
            Some(n) => Ok(Some(n)),
            None => refuse(422, "count what is on the pallet: none, or more").at(name, "Write a whole number in digits only, like 1000"),
        },
    }
}

fn receive(body: &Value) -> Result {
    let id = text(&body["code"]);
    let (said, damaged) = (counted(body, "quantity")?, counted(body, "damaged")?.unwrap_or(0));
    let mut told = pallet(&id, "receive", json!([said, damaged]))?;
    undo("Receiving", "unreceive", json!([id]))?;
    let good = int(&told["received"]) - damaged;
    if good > 0 {
        let goods = json!({ "sku": told["sku"], "batch": told["batch"], "best": told["best"], "came": now(), "count": good });
        call("stock", "arrive", json!([id, "dock", [goods]]))?;
        let to = place(&id, &goods)?;
        let minutes = if config()["within"].is_null() { 60 } else { int(&config()["within"]) };
        call("work", "add", json!(["put-away", { "say": format!("Put away pallet {id}"), "pallet": id, "sku": told["sku"], "name": told["name"], "batch": told["batch"], "quantity": good, "to": to }, 1, { "id": format!("put-away-{id}"), "due": now() as i64 + minutes * 60_000 }]))?;
        told["to"] = to;
    }
    let all = delivery(&text(&told["delivery"]))?;
    if all["came"] == all["of"] {
        entity("delivery-board", "open", "remove", json!([told["delivery"]]))?;
    }
    Ok(told)
}

fn handle(r: &Request) -> Result {
    match r.target() {
        ("entity:delivery" | "entity:pallet", _) => on_record(r),
        ("entity:delivery-board", _) => on_board(r),
        ("Receiving", "expected") => expected(),
        // The trucks that were to have come by some time.
        ("Receiving", "promises") => Ok(json!(list(&expected()?).iter().filter(|d| !d["due"].is_null() && d["came"] == 0).map(|d| json!({ "id": d["id"], "what": format!("Delivery {} from {} should have come", text(&d["id"]), text(&d["from"])), "due": d["due"] })).collect::<Vec<_>>())),
        ("Receiving", "forget") => entity(&text(r.arg(0)), &text(r.arg(1)), "forget", json!([])),
        ("Receiving", "unreceive") => pallet(&text(r.arg(0)), "unreceive", json!([])),
        ("Expect", _) => created(expect(&r.http().body)?),
        ("Expected", _) => ok(json!({ "deliveries": expected()? })),
        ("Delivery", _) => ok(delivery(&r.http().param("id"))?),
        ("Receive", _) => ok(receive(&r.http().body)?),
        _ => unknown(r),
    }
}
