//! The stock control team's screen on a handheld, and the same in the office: whoever sees that something is wrong with a
//! batch puts it on hold there and then, and sees what is on hold already.
use appd::*;
use appd::screens::{Panel, Way};

component!(handle);

const FACE: screens::Face = screens::Face { shell: "handheld.ui", team: "Stock control" };
const OFFICE: screens::Face = screens::Face { shell: "office.ui", team: "Stock control" };

fn handle(r: &Request) -> Result {
    match r.target() {
        ("activate", _) => {
            FACE.screen("hold", "Something wrong")?;
            FACE.nav(Way::new("hold").label("Hold").to("hold").icon("stop").order(40).entrypoint("Held"))?;
            FACE.panel(Panel::new("hold").screen("hold").entrypoint("Hold"))?;
            FACE.panel(Panel::new("held").screen("hold").entrypoint("Held").title("On hold").order(20))?;
            OFFICE.panel(Panel::new("held").screen("stock").entrypoint("Held").title("On hold").slot("side").order(20))?;
            OFFICE.panel(Panel::new("hold").screen("stock").entrypoint("Hold").title("Put a batch on hold").slot("side").order(40))?;
            Ok(Value::Null)
        }
        ("Held", "badge") => {
            let n = call("holds", "all", json!([]))?["batches"].as_object().map(|all| all.len()).unwrap_or(0);
            Ok(if n > 0 { json!({ "badge": n }) } else { json!({}) })
        }
        ("Hold", "render") => screens::show(vec![
            pieces::text("Nothing of a batch on hold is sent. It says on the pallet and on every box which batch it is."),
            pieces::choice("sku", "What is it", list(&call("stock", "items", json!([]))?).iter().map(|i| pieces::option(text(&i["sku"]), text(&i["name"]), "")).collect()),
            pieces::field("batch", "Batch", "text"),
            pieces::field("why", "What is wrong with it", "text"),
            screens::action_then("Put it on hold", "POST", "/holds", json!({ "sku": screens::chosen("sku"), "batch": screens::chosen("batch"), "why": screens::chosen("why") }), "Batch {batch} is on hold."),
        ]),
        ("Held", "render") => {
            let all = call("holds", "all", json!([]))?;
            let mut blocks: Vec<Value> = Vec::new();
            match all["batches"].as_object().filter(|held| !held.is_empty()) {
                Some(held) => blocks.push(pieces::lines(held.values().map(|b| pieces::line(format!("{}, batch {}", text(&b["name"]), text(&b["batch"])), text(&b["why"]), pieces::ago(int(&b["at"])))).collect())),
                None => blocks.push(pieces::quiet("Nothing, as far as is known here")),
            }
            blocks.push(pieces::quiet(if int(&all["heard"]) == 0 { "Not heard from the rest of the company yet".to_string() } else { format!("Last heard from the rest of the company {}", pieces::ago(int(&all["heard"]))) }));
            screens::show(blocks)
        }
        _ => unknown(r),
    }
}
