//! The stock control team's screen in the office: how many of each thing can be sent, which batch
//! is where, and the places whose count cannot be right. Other parts of it come from the same
//! team's other components, some only for supervisors.
use appd::*;
use appd::screens::{Panel, Way};

component!(handle);

const FACE: screens::Face = screens::Face { shell: "office.ui", team: "Stock control" };

fn handle(r: &Request) -> Result {
    match r.target() {
        ("activate", _) => {
            FACE.screen("stock", "Stock")?;
            FACE.nav(Way::new("stock").label("Stock").to("stock").icon("grid").order(20))?;
            FACE.panel(Panel::new("stock").screen("stock").entrypoint("Stock"))?;
            Ok(Value::Null)
        }
        ("Stock", "render") => {
            let mut blocks = Vec::new();
            for it in list(&call("stock", "below", json!([]))?) {
                blocks.push(pieces::notice("warn", format!("{} has {} of {}, batch {}. Somebody should count it", text(&it["place"]), int(&it["count"]), text(&it["name"]), text(&it["batch"]))));
            }
            for it in list(&call("stock", "all", json!([]))?) {
                blocks.push(pieces::title(text(&it["name"])));
                blocks.push(pieces::quiet(format!("{} can be sent, of {} here", int(&call("allocation", "free", json!([it["sku"]]))?), int(&it["total"]))));
                let rows = list(&it["rows"]);
                if rows.is_empty() { continue }
                blocks.push(pieces::table(&["Place", "Pallet or carton", "Batch", "Best before", "How many", "Promised"], rows.iter().map(|row| vec![
                    row["place"].clone(), json!(if row["from"] == row["place"] { String::new() } else { text(&row["from"]) }), row["batch"].clone(), json!(text(&row["best"])),
                    json!(int(&row["count"]).to_string()), json!(int(&row["promised"]).to_string()),
                ]).collect()));
            }
            screens::show(blocks)
        }
        _ => unknown(r),
    }
}
