//! Refill: a pick shelf that runs low is filled again from a pallet. The replenishment team's
//! component.
//!
//! It hears from stock that a shelf is below its least, or from outbound that somebody waits for
//! what is only on pallets, and asks for one pallet's worth to be brought down: one at a time for
//! each shelf. Who can do that work is another component's to say (refill-work): this one has to
//! be there for whoever took the last one off the shelf, lift or no lift.
//!
//! Configuration: `within`, how many minutes a refill may take (30).
use appd::*;

component!(handle);

fn job(face: &Value) -> String {
    format!("refill-{}", text(&face["place"]))
}

/// Fill a thing's shelf up, or by at least so many. Nothing where that is being done, or where
/// there is nothing to fill it with.
fn ask(sku: &str, least: i64) -> Result {
    let face = call("stock", "face", json!([sku]))?;
    if face.is_null() || (least == 0 && int(&face["have"]) >= int(&face["min"])) {
        return Ok(Value::Null);
    }
    let id = job(&face);
    if call("work", "has", json!([id]))? == json!(true) {
        return Ok(Value::Null);
    }
    let picks = list(&call("allocation", "refill", json!([sku, least.max(int(&face["max"]) - int(&face["have"]))]))?["picks"]);
    let Some(pick) = picks.first() else { return Ok(Value::Null) };
    let (item, minutes) = (call("stock", "item", json!([sku]))?, if config()["within"].is_null() { 30 } else { int(&config()["within"]) });
    call("stock", "promise", json!([id, sku, { "from": pick["from"], "batch": pick["batch"], "quantity": pick["quantity"] }]))?;
    let about = json!({ "say": format!("Refill {}", text(&face["place"])), "sku": sku, "name": item["name"], "batch": pick["batch"], "quantity": pick["quantity"], "from": pick["from"], "place": pick["place"], "to": face["place"] });
    call("work", "add", json!(["refill", about, if least > 0 { 0 } else { 1 }, { "id": id, "due": now() as i64 + minutes * 60_000 }]))
}

fn handle(r: &Request) -> Result {
    match r.target() {
        ("activate", _) => {
            register("stock", "when-low", "refill", json!({}), Some("Hears"))?;
            register("holds", "when-held", "refill", json!({}), Some("Hears"))?;
            Ok(Value::Null)
        }
        ("Hears", "low") => ask(&text(&r.arg(0)["sku"]), 0),
        // What was to be brought down may not be sent any more: another pallet, then.
        ("Hears", "held") => {
            let (sku, face) = (text(&r.arg(0)["sku"]), call("stock", "face", json!([r.arg(0)["sku"]]))?);
            let had = if face.is_null() { Value::Null } else { call("stock", "promised", json!([job(&face), sku]))? };
            if had.is_null() || had["batch"] != r.arg(0)["batch"] {
                return Ok(Value::Null);
            }
            call("work", "drop", json!([job(&face)]))?;
            call("stock", "release", json!([job(&face), sku]))?;
            ask(&sku, int(&had["quantity"]))
        }
        ("Refill", "ask") => ask(&text(r.arg(0)), int(r.arg(1))),
        // It was brought down: whoever waits for it is told, and a shelf that is still low is filled further.
        ("Refill", "filled") => {
            let about = r.arg(0);
            let id = format!("refill-{}", text(&about["to"]));
            // (Unless another pallet was asked for meanwhile: that promise is not this one's.)
            if call("stock", "promised", json!([id, about["sku"]]))?["from"] == about["from"] {
                call("stock", "release", json!([id, about["sku"]]))?;
            }
            for listener in entries("refill", "when-filled")? {
                invoke_entry("refill", &listener, "filled", json!([about["sku"]]))?;
            }
            ask(&text(&about["sku"]), 0)
        }
        _ => unknown(r),
    }
}
