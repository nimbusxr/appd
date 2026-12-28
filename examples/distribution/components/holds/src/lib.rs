//! Holds: the batches that may not be sent. The stock control team's component.
//!
//! Anybody who works here may put one on hold: whoever sees that something is wrong with it does
//! not go and find a supervisor first. Letting it go again is a supervisor's (holds-desk).
//!
//! What is on hold is settled by merge, so a handheld with no way out to the origin still hears
//! of it from any other device in the building that has. What nobody there has heard of, nobody
//! there can know. So the origin says once a minute that nothing else is on hold (`heard`), and
//! whoever has a copy can tell how old what they know is.
//!
//! Whoever has work with a batch registers with `when-held` and is told at once, and once a minute
//! after that, for as long as it is on hold: somebody who had not heard of it may have gone on and
//! picked some, and what they did is known here only when their handheld is back.
use appd::*;

component!(handle);

fn held() -> Result {
    entity("held", "all", "get", json!([]))
}

fn key(batch: &Value) -> String {
    format!("{} {}", text(&batch["sku"]), text(&batch["batch"]))
}

fn hold(sku: &str, batch: &str, why: &Value) -> Result {
    if batch.is_empty() {
        return refuse(422, "say which batch: it is printed on the pallet and on every box");
    }
    let item = call("stock", "item", json!([sku]))?;
    let batch = json!({ "sku": item["sku"], "name": item["name"], "batch": batch, "why": why, "at": now(), "by": subject() });
    entity("held", "all", "hold", json!([key(&batch), batch]))?;
    undo("Holds", "undone", json!([key(&batch)]))?;
    tell(&batch)?;
    Ok(batch)
}

/// Being told again changes nothing for whoever has seen to it.
fn tell(batch: &Value) -> Result<()> {
    for listener in entries("holds", "when-held")? {
        invoke_entry("holds", &listener, "held", json!([batch]))?;
    }
    Ok(())
}

fn handle(r: &Request) -> Result {
    match r.target() {
        ("entity:held", method) => {
            let (mut batches, mut heard) = (state::get("batches").unwrap_or(json!({})), state::get("heard").map(|v| int(&v)).unwrap_or(0));
            match method {
                "hold" => { batches[text(r.arg(0))] = r.arg(1).clone(); state::put("batches", &batches); }
                "free" => { batches.as_object_mut().map(|all| all.remove(&text(r.arg(0)))); state::put("batches", &batches); }
                "heard" => { heard = heard.max(int(r.arg(0))); state::put("heard", &json!(heard)); }
                _ => {}
            }
            Ok(json!({ "batches": batches, "heard": heard }))
        }
        ("Say", _) => {
            let all = entity("held", "all", "heard", json!([now()]))?;
            for (_, batch) in all["batches"].as_object().into_iter().flatten() { tell(batch)?; }
            Ok(Value::Null)
        }
        ("Holds", "all") => held(),
        ("Holds", "undone") => entity("held", "all", "free", json!([r.arg(0)])),
        ("Holds", "free") => entity("held", "all", "free", json!([key(r.arg(0))])),
        // Of these ({ sku, batch }), the ones that are on hold, as far as is known here.
        ("Holds", "check") => {
            let all = held()?;
            let mut known: Vec<Value> = Vec::new();
            for hold in list(r.arg(0)).iter().map(|batch| &all["batches"][key(batch)]) {
                if !hold.is_null() && !known.contains(hold) { known.push(hold.clone()); }
            }
            Ok(json!(known))
        }
        ("Held", _) => ok(held()?),
        ("Hold", _) => {
            let body = r.http().body;
            created(hold(&text(&body["sku"]), text(&body["batch"]).trim(), &body["why"])?)
        }
        _ => unknown(r),
    }
}
