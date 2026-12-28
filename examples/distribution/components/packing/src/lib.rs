//! Packing: what was picked loose for a shipment goes into a carton with a number of its own.
//! The outbound team's component. From then on the carton is what is scanned, not the goods.
//!
//! Its number comes from the host's sequence, of which a machine in the building holds some
//! beforehand: a label can be printed there with no way out to the origin, and nobody else is
//! given the same one.
use appd::*;

component!(handle);

fn loose(it: &Value) -> Vec<Value> {
    list(&it["parts"]).into_iter().filter(|p| p["at"] == "picked").collect()
}

fn handle(r: &Request) -> Result {
    let (task, about) = (r.arg(0), &r.arg(0)["about"]);
    match r.target() {
        ("activate", _) => {
            register("work", "kind", "pack", json!({ "title": "Pack" }), Some("Pack"))?;
            register("shipments", "when-picked", "packing", json!({}), Some("Hears"))?;
            Ok(Value::Null)
        }
        ("Hears", "picked") => {
            let it = r.arg(0);
            call("work", "add", json!(["pack", { "say": format!("Pack {}", text(&it["id"])), "shipment": it["id"], "to": it["to"] }, 0, { "id": format!("pack-{}", text(&it["id"])), "due": int(&it["due"]) - 30 * 60_000 }]))
        }
        ("Hears", "not") => call("work", "drop", json!([format!("pack-{}", text(&r.arg(0)["id"]))])),
        ("Pack", "show") => {
            let it = call("shipments", "get", json!([about["shipment"]]))?;
            for part in loose(&it) { call("stock", "where", json!([part["sku"]]))?; }
            Ok(json!([
                pieces::eyebrow(format!("{} to {}", text(&about["shipment"]), text(&about["to"]))),
                pieces::title("Into one carton"),
                pieces::lines(loose(&it).iter().map(|p| pieces::line(text(&p["name"]), format!("Batch {}", text(&p["batch"])), format!("× {}", int(&p["quantity"])))).collect()),
                screens::action_then("Close it and print the label", "POST", format!("/work/{}/done", text(&task["id"])), json!({}), "{say}"),
            ]))
        }
        ("Pack", "done") => {
            let id = text(&about["shipment"]);
            let parts = loose(&call("shipments", "get", json!([id]))?);
            if parts.is_empty() {
                return refuse(409, format!("there is nothing of {id} to pack"));
            }
            let unit = format!("C-{}", 1000 + sequence("labels")?);
            call("stock", "stand", json!([unit, "lane"]))?;
            for part in &parts {
                call("stock", "move", json!(["lane", unit, part, part["quantity"]]))?;
            }
            let it = call("shipments", "packed", json!([id, unit, parts.iter().map(|p| p["id"].clone()).collect::<Vec<_>>()]))?;
            Ok(json!({ "unit": unit, "shipment": it["state"], "say": format!("Put label {unit} on it, and take it to the lane.") }))
        }
        _ => unknown(r),
    }
}
