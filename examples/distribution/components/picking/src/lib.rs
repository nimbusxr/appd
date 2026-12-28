//! Picking: somebody walks to a shelf and takes what a shipment needs. The outbound team's
//! component. The shelf is scanned, so nobody picks from the one beside it, and then the batch
//! on the goods, because a shelf can hold two and only one may be the one that goes first.
//!
//! Where there are fewer than the count said, whoever is standing there says how many there were:
//! the shelf's figure goes to nothing, the shipment looks for the rest somewhere else, and stock
//! control is told, who will want it counted.
use appd::*;

component!(handle);

/// A number, as a program sends it or as somebody typed it.
fn whole(said: &Value) -> Option<i64> {
    said.as_i64().or_else(|| text(said).trim().parse().ok())
}

fn handle(r: &Request) -> Result {
    let (task, about) = (r.arg(0), &r.arg(0)["about"]);
    let (place, batch, wanted) = (text(&about["place"]), text(&about["batch"]), int(&about["quantity"]));
    match r.target() {
        ("activate", _) => {
            register("work", "kind", "pick", json!({ "title": "Pick", "steps": true }), Some("Pick"))?;
            Ok(Value::Null)
        }
        ("Pick", "show") => {
            call("stock", "where", json!([about["sku"]]))?;
            call("shipments", "get", json!([about["shipment"]]))?;
            let (done, there) = (format!("/work/{}/done", text(&task["id"])), !task["so"].is_null());
            let mut blocks = vec![
                pieces::eyebrow(format!("{} to {}", text(&about["shipment"]), text(&about["to"]))),
                pieces::title(format!("{wanted} × {}", text(&about["name"]))),
                pieces::steps(vec![
                    pieces::step(format!("Go to {place}"), "", if there { "done" } else { "now" }),
                    pieces::step(format!("Take {wanted} of batch {batch}"), if about["best"].is_null() { String::new() } else { format!("Best before {}", text(&about["best"])) }, if there { "now" } else { "next" }),
                ]),
                pieces::scan(if there { format!("Scan batch {batch}") } else { format!("Scan {place}") }, "POST", done.clone(), Value::Null),
            ];
            if there {
                blocks.push(pieces::field("quantity", "Fewer than that? How many are there", "number"));
                blocks.push(screens::with(screens::action("Take what is there", "POST", done, json!({ "quantity": screens::chosen("quantity") })), "style", json!("plain")));
            }
            Ok(json!(blocks))
        }
        ("Pick", "step") => {
            let (code, said) = (text(&r.arg(1)["code"]), &r.arg(1)["quantity"]);
            match task["so"].is_null() {
                true if code == place => Ok(json!({ "place": place })),
                true => refuse(409, format!("this is {code}, and the pick is at {place}")),
                false if !said.is_null() || code == batch => Ok(Value::Null),
                false => refuse(409, format!("this is batch {code}, and it is {batch} that goes")),
            }
        }
        ("Pick", "done") => {
            let said = &r.arg(1)["quantity"];
            let picked = if said.is_null() { Some(wanted) } else { whole(said) };
            let Some(picked) = picked.filter(|n| (0..=wanted).contains(n)) else {
                return refuse(422, format!("say how many you took: none, or up to {wanted}"));
            };
            if picked > 0 {
                call("stock", "move", json!([place, "lane", about, picked]))?;
            }
            if picked < wanted {
                call("stock", "empty", json!([place, about]))?;
            }
            count("picks", 1)?;
            if picked == wanted { count("found", 1)?; }
            let shipment = call("shipments", "picked", json!([about["shipment"], about["part"], picked]))?;
            Ok(json!({ "picked": picked, "place": place, "batch": batch, "shipment": shipment["state"] }))
        }
        _ => unknown(r),
    }
}
