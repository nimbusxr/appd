//! Picking a whole pallet: it goes to the lane as it is, under the number it came with. The
//! outbound team's component, for whoever may drive a lift.
use appd::*;

component!(handle);

fn handle(r: &Request) -> Result {
    let (task, about) = (r.arg(0), &r.arg(0)["about"]);
    let pallet = text(&about["from"]);
    match r.target() {
        ("activate", _) => {
            register("work", "kind", "pick-pallet", json!({ "title": "Bring a pallet" }), Some("Bring"))?;
            Ok(Value::Null)
        }
        ("Bring", "show") => {
            call("stock", "in", json!([pallet]))?;
            call("stock", "where", json!([about["sku"]]))?;
            call("shipments", "get", json!([about["shipment"]]))?;
            let done = format!("/work/{}/done", text(&task["id"]));
            Ok(json!([
                pieces::eyebrow(format!("{} to {}", text(&about["shipment"]), text(&about["to"]))),
                pieces::title(format!("Pallet {pallet}")),
                pieces::notice("info", format!("At {}: {} × {}, batch {}", text(&about["place"]), int(&about["quantity"]), text(&about["name"]), text(&about["batch"]))),
                pieces::scan("Scan the pallet, and take it to the lane", "POST", done.clone(), Value::Null),
                screens::with(screens::action("It is not there", "POST", done, json!({ "code": pallet, "quantity": 0 })), "style", json!("quiet")),
            ]))
        }
        ("Bring", "done") => {
            let (code, there) = (text(&r.arg(1)["code"]), r.arg(1)["quantity"].is_null());
            if code != pallet {
                return refuse(409, format!("this is {code}, and it is pallet {pallet} that goes"));
            }
            if there { call("stock", "stand", json!([pallet, "lane"]))?; } else { call("stock", "empty", json!([pallet, about]))?; }
            let shipment = call("shipments", "picked", json!([about["shipment"], about["part"], if there { int(&about["quantity"]) } else { 0 }]))?;
            Ok(json!({ "pallet": pallet, "shipment": shipment["state"] }))
        }
        _ => unknown(r),
    }
}
