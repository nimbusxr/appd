//! Sampling: some of what was packed is opened and counted again before it goes on a truck. The
//! assurance team's component, installed while the center is at work: from then on cartons wait for
//! their check, and people are given one now and then between their other work. No other team
//! changes anything for it.
//!
//! Which ones follows from the carton's number, so it is the same one wherever that is worked out.
//! Whoever checks is not told what should be in it. If it is not that, the carton is to be packed
//! again, and assurance has an issue of it.
//!
//! It holds every check it asked for until that check is done, so when it is removed it asks for
//! no more, and leaves when the last one is in.
//!
//! Configuration: `share`, how many cartons in a hundred (10).
use appd::*;

component!(handle);

/// What is in the carton, one line for each thing and batch.
fn inside(shipment: &Value, unit: &Value) -> Result<Vec<Value>> {
    Ok(list(&call("shipments", "get", json!([shipment]))?["parts"]).into_iter().filter(|p| p["unit"] == *unit).collect())
}

fn number(said: &Value) -> Option<i64> {
    said.as_i64().or_else(|| text(said).trim().parse().ok()).filter(|n| *n >= 0)
}

fn handle(r: &Request) -> Result {
    let (task, about) = (r.arg(0), &r.arg(0)["about"]);
    let unit = text(&about["unit"]);
    let counted = list(&task["so"]["counted"]);
    match r.target() {
        ("activate", _) => {
            register("work", "kind", "check", json!({ "title": "Check", "steps": true }), Some("Check"))?;
            register("shipments", "when-packed", "sampling", json!({}), Some("Hears"))?;
            Ok(Value::Null)
        }
        ("Hears", "packed") => {
            let (made, conf) = (r.arg(0), config());
            // A whole pallet was packed by whoever sent it here.
            let whole = list(&made["parts"]).iter().any(|p| p["whole"] == json!(true));
            let share = if conf["share"].is_null() { 10 } else { int(&conf["share"]) };
            let drawn = i64::from_str_radix(&screens::version(&made["unit"])[8..], 16).unwrap_or(0) % 100;
            if whole || drawn >= share {
                return Ok(Value::Null);
            }
            let id = format!("check-{}", text(&made["unit"]));
            call("work", "add", json!(["check", { "say": format!("Check {}", text(&made["unit"])), "unit": made["unit"], "shipment": made["shipment"] }, 0, { "id": id, "due": now() + 30 * 60_000 }]))?;
            hold(&id)?;
            Ok(json!({ "wait": true }))
        }
        ("Check", "show") => {
            let goods = inside(&about["shipment"], &about["unit"])?;
            let Some(this) = goods.get(counted.len()) else { return Ok(json!([pieces::quiet("There is nothing in it any more")])) };
            Ok(json!([
                pieces::eyebrow(format!("{} of {} things in it", counted.len() + 1, goods.len())),
                pieces::title(format!("Open {unit}")),
                pieces::notice("info", format!("Count {}, batch {}", text(&this["name"]), text(&this["batch"]))),
                pieces::field("quantity", "How many are in it", "number"),
                screens::action_then("That is how many", "POST", format!("/work/{}/done", text(&task["id"])), json!({ "quantity": screens::chosen("quantity") }), "{say}"),
            ]))
        }
        ("Check", "step") => {
            let Some(n) = number(&r.arg(1)["quantity"]) else { return refuse(422, "say how many there are: none, or more") };
            let mut counted = counted;
            counted.push(json!(n));
            Ok(if counted.len() < inside(&about["shipment"], &about["unit"])?.len() { json!({ "counted": counted, "say": "And the next." }) } else { Value::Null })
        }
        ("Check", "done") => {
            let goods = inside(&about["shipment"], &about["unit"])?;
            let mut counted = counted;
            counted.push(json!(number(&r.arg(1)["quantity"]).unwrap_or(0)));
            let wrong: Vec<String> = goods.iter().zip(&counted).filter(|(g, n)| int(&g["quantity"]) != int(n)).map(|(g, n)| format!("{} × {} where there should be {}", int(n), text(&g["name"]), int(&g["quantity"]))).collect();
            call("shipments", "cleared", json!([about["shipment"], unit, wrong.is_empty()]))?;
            if !wrong.is_empty() {
                call("assurance", "raise", json!([task["id"], "Outbound", format!("{unit} for {} held {}", text(&about["shipment"]), wrong.join(", "))]))?;
            }
            release(&text(&task["id"]))?;
            Ok(json!({ "right": wrong.is_empty(), "say": if wrong.is_empty() { "It is right, and can go." } else { "It is not right. It is packed again." } }))
        }
        _ => unknown(r),
    }
}
