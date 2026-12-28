//! Quarantine: what was picked already when its batch is put on hold goes to one side. The stock
//! control team's component.
//!
//! What stands on a shelf or on a pallet stays there: nobody is sent to it any more. What waits in
//! the lane or is on a truck would leave, so somebody is asked to take it away, before anything else.
use appd::*;

component!(handle);

fn handle(r: &Request) -> Result {
    let (task, about) = (r.arg(0), &r.arg(0)["about"]);
    match r.target() {
        ("activate", _) => {
            register("work", "kind", "set-aside", json!({ "title": "Set aside" }), Some("SetAside"))?;
            register("holds", "when-held", "quarantine", json!({}), Some("Hears"))?;
            Ok(Value::Null)
        }
        ("Hears", "held") => {
            let (held, aside, mut wanted) = (r.arg(0), call("stock", "aside", json!([]))?, Vec::new());
            for row in list(&call("stock", "where", json!([held["sku"]]))?["rows"]) {
                if row["batch"] != held["batch"] || (row["is"] != "lane" && row["is"] != "door") || int(&row["count"]) < 1 { continue }
                let (from, loose) = (text(&row["from"]), row["from"] == "lane");
                let id = format!("aside-{from}-{}-{}", text(&held["sku"]), text(&held["batch"]));
                wanted.push(json!(id));
                let say = if loose { format!("Take {} × {} of batch {} to {}", int(&row["count"]), text(&held["name"]), text(&held["batch"]), text(&aside)) } else { format!("Take {from} to {}", text(&aside)) };
                call("work", "add", json!(["set-aside", { "say": say, "from": from, "loose": loose, "place": row["place"], "sku": held["sku"], "name": held["name"], "batch": held["batch"], "quantity": row["count"], "to": aside, "why": held["why"] }, -1, { "id": id, "due": now() + 15 * 60_000 }]))?;
            }
            // It left, or somebody took it away without being asked.
            let of = format!("-{}-{}", text(&held["sku"]), text(&held["batch"]));
            for row in list(&call("work", "open", json!([]))?) {
                if row["kind"] == "set-aside" && text(&row["id"]).ends_with(&of) && !wanted.contains(&row["id"]) { call("work", "drop", json!([row["id"]]))?; }
            }
            Ok(Value::Null)
        }
        ("SetAside", "show") => {
            call("stock", "in", json!([about["from"]]))?;
            call("stock", "where", json!([about["sku"]]))?;
            Ok(json!([
                pieces::eyebrow(format!("{}, batch {}", text(&about["name"]), text(&about["batch"]))),
                pieces::title(text(&about["say"])),
                pieces::notice("warn", if text(&about["why"]).is_empty() { "This batch is on hold".to_string() } else { format!("This batch is on hold: {}", text(&about["why"])) }),
                pieces::quiet(format!("It is {}", if about["place"] == "lane" { "in the lane".to_string() } else { format!("on the truck at {}", text(&about["place"])) })),
                pieces::scan(format!("Scan {} when it is there", text(&about["to"])), "POST", format!("/work/{}/done", text(&task["id"])), Value::Null),
            ]))
        }
        ("SetAside", "done") => {
            if r.arg(1)["code"] != about["to"] {
                return refuse(409, format!("this is {}, and it goes to {}", text(&r.arg(1)["code"]), text(&about["to"])));
            }
            if about["loose"] == json!(true) {
                call("stock", "move", json!(["lane", about["to"], about, about["quantity"]]))?;
            } else {
                call("stock", "stand", json!([about["from"], about["to"]]))?;
            }
            Ok(json!({ "place": about["to"] }))
        }
        _ => unknown(r),
    }
}
