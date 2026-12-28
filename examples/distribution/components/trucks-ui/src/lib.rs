//! The transport team's faces: on a handheld, so that a truck is sent off by whoever stands at
//! it, signal or none, and on the office's screen. What is on each truck, what of it may not go,
//! and how old the news of that is.
use appd::*;
use appd::screens::{Panel, Way};

component!(handle);

const HANDHELD: screens::Face = screens::Face { shell: "handheld.ui", team: "Transport" };
const OFFICE: screens::Face = screens::Face { shell: "office.ui", team: "Transport" };

fn truck(door: &Value) -> Vec<Value> {
    let (name, units) = (text(&door["door"]), list(&door["units"]));
    let mut blocks = vec![pieces::eyebrow(format!("{name} to {}", text(&door["to"])))];
    if units.is_empty() {
        blocks.push(pieces::quiet("Nothing on it yet"));
        return blocks;
    }
    let mut held = false;
    blocks.push(pieces::items(units.iter().map(|unit| {
        let id = text(&unit["unit"]);
        let mut row = pieces::item(id.clone());
        if let Some(batch) = list(&unit["held"]).first() {
            held = true;
            row["note"] = json!(format!("Batch {} of {} is on hold", text(&batch["batch"]), text(&batch["name"])));
            row["tag"] = json!("May not go");
            row["tagTone"] = json!("warn");
        } else {
            row["note"] = json!(format!("For {}", text(&unit["shipment"])));
        }
        row["action"] = screens::with(screens::with(screens::action("Take off", "POST", format!("/doors/{name}/off"), json!({ "code": id })), "name", json!(format!("Take {id} off {name}"))), "done", json!("Take {unit} to {to}."))["action"].clone();
        row
    }).collect()));
    let waits = list(&door["waits"]);
    for it in &waits {
        blocks.push(pieces::notice("warn", format!("{} is not all on it: {}", text(&it["shipment"]), list(&it["missing"]).iter().map(text).collect::<Vec<_>>().join(", "))));
    }
    blocks.push(pieces::quiet(if int(&door["heard"]) == 0 { "What is on hold elsewhere is not known here yet".to_string() } else { format!("News of what is on hold: {}", pieces::ago(int(&door["heard"]))) }));
    if !held && waits.is_empty() {
        blocks.push(screens::action_then(format!("The truck at {name} can go"), "POST", format!("/doors/{name}/depart"), Value::Null, "{door} is on its way to {to}."));
    }
    blocks
}

fn trucks() -> Result {
    let mut blocks: Vec<Value> = list(&call("loading", "missed", json!([]))?).iter().map(|m| pieces::notice("warn", format!("{} left {} for {} with batch {} of {}, which is on hold", text(&m["unit"]), pieces::ago(int(&m["left"])), text(&m["to"]), text(&m["batch"]), text(&m["name"])))).collect();
    blocks.extend(list(&call("loading", "all", json!([]))?).iter().flat_map(truck));
    screens::show(blocks)
}

fn handle(r: &Request) -> Result {
    match r.target() {
        ("activate", _) => {
            HANDHELD.screen("trucks", "Trucks")?;
            HANDHELD.nav(Way::new("trucks").label("Trucks").to("trucks").icon("truck").order(30))?;
            HANDHELD.panel(Panel::new("trucks").screen("trucks").entrypoint("Trucks"))?;
            OFFICE.panel(Panel::new("trucks").screen("home").entrypoint("Trucks").title("Trucks").slot("side"))?;
            Ok(Value::Null)
        }
        ("Trucks", "render") => trucks(),
        _ => unknown(r),
    }
}
