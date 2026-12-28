//! The inbound team's face on a handheld: what is expected, and a scan for each pallet as it
//! comes off the truck.
use appd::*;
use appd::screens::{Panel, Way};

component!(handle);

const FACE: screens::Face = screens::Face { shell: "handheld.ui", team: "Inbound" };

fn handle(r: &Request) -> Result {
    match r.target() {
        ("activate", _) => {
            FACE.screen("dock", "Dock")?;
            FACE.nav(Way::new("dock").label("Dock").to("dock").icon("box").order(20))?;
            FACE.panel(Panel::new("dock").screen("dock").entrypoint("Dock"))?;
            Ok(Value::Null)
        }
        ("Dock", "render") => {
            let expected = list(&call("receiving", "expected", json!([]))?);
            if expected.is_empty() {
                return screens::show(vec![pieces::empty("store", "No truck is expected", "")]);
            }
            let mut blocks = vec![
                screens::with(pieces::scan("Scan a pallet", "POST", "/pallets/received", Value::Null), "done", json!("{name} is in. Take it to {to}.")),
            ];
            for delivery in expected {
                blocks.push(pieces::eyebrow(format!("{} from {}", text(&delivery["id"]), text(&delivery["from"]))));
                blocks.push(pieces::items(list(&delivery["pallets"]).iter().map(|p| {
                    let row = screens::with(pieces::item(text(&p["name"])), "note", json!(format!("{}, batch {}", text(&p["pallet"]), text(&p["batch"]))));
                    let row = screens::with(row, "value", if p["received"].is_null() { p["quantity"].clone() } else { p["received"].clone() });
                    screens::with(row, "state", json!(if p["received"].is_null() { "next" } else { "done" }))
                }).collect()));
            }
            // Not what the supplier said: the pallet, what was counted, and what of that is broken.
            blocks.push(pieces::eyebrow("Not as the supplier said"));
            blocks.push(pieces::field("pallet", "Number of the pallet", "text"));
            blocks.push(pieces::field("quantity", "How many are on it", "number"));
            blocks.push(pieces::field("damaged", "How many of those are damaged", "number"));
            blocks.push(screens::with(screens::action_then("Receive it like that", "POST", "/pallets/received", json!({ "code": screens::chosen("pallet"), "quantity": screens::chosen("quantity"), "damaged": screens::chosen("damaged") }), "The difference is kept with the delivery."), "style", json!("plain")));
            screens::show(blocks)
        }
        _ => unknown(r),
    }
}
