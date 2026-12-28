//! Bringing goods down from a pallet to a pick shelf: the work itself. The replenishment team's
//! component, for whoever may drive a lift. The pallet is scanned, then the shelf.
use appd::*;

component!(handle);

fn handle(r: &Request) -> Result {
    let (task, about) = (r.arg(0), &r.arg(0)["about"]);
    let (pallet, shelf, n) = (text(&about["from"]), text(&about["to"]), int(&about["quantity"]));
    match r.target() {
        ("activate", _) => {
            register("work", "kind", "refill", json!({ "title": "Refill", "steps": true }), Some("Fill"))?;
            Ok(Value::Null)
        }
        ("Fill", "show") => {
            call("stock", "in", json!([pallet]))?;
            call("stock", "where", json!([about["sku"]]))?;
            let (done, taken) = (format!("/work/{}/done", text(&task["id"])), !task["so"].is_null());
            Ok(json!([
                pieces::eyebrow(format!("Batch {}", text(&about["batch"]))),
                pieces::title(format!("{n} × {}", text(&about["name"]))),
                pieces::steps(vec![
                    pieces::step(format!("Take {n} from pallet {pallet}"), text(&about["place"]), if taken { "done" } else { "now" }),
                    pieces::step(format!("Put them on {shelf}"), "", if taken { "now" } else { "next" }),
                ]),
                pieces::scan(if taken { format!("Scan {shelf}") } else { format!("Scan pallet {pallet}") }, "POST", done, Value::Null),
            ]))
        }
        ("Fill", "step") => {
            let code = text(&r.arg(1)["code"]);
            match task["so"].is_null() {
                true if code == pallet => Ok(json!({ "pallet": true })),
                true => refuse(409, format!("this is {code}, and it comes from pallet {pallet}")),
                false if code == shelf => Ok(Value::Null),
                false => refuse(409, format!("this is {code}, and it goes on {shelf}")),
            }
        }
        ("Fill", "done") => {
            call("stock", "move", json!([pallet, shelf, about, n]))?;
            call("refill", "filled", json!([about]))?;
            Ok(json!({ "place": shelf, "quantity": n }))
        }
        _ => unknown(r),
    }
}
