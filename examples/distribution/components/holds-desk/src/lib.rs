//! Letting a batch go again, which is a supervisor's to say (`"when": ["supervisor"]`). The stock
//! control team's component.
use appd::*;
use appd::screens::Panel;

component!(handle);

const FACE: screens::Face = screens::Face { shell: "office.ui", team: "Stock control" };

fn handle(r: &Request) -> Result {
    match r.target() {
        ("activate", _) => {
            FACE.panel(Panel::new("free").screen("stock").entrypoint("Desk").title("Let a batch go again").slot("side").order(30))?;
            Ok(Value::Null)
        }
        ("Desk", "render") => {
            let held = call("holds", "all", json!([]))?["batches"].clone();
            let Some(held) = held.as_object().filter(|all| !all.is_empty()) else { return screens::hide() };
            screens::show(held.values().map(|b| screens::with(screens::action(format!("{} batch {} is fine", text(&b["name"]), text(&b["batch"])), "POST", "/holds/free", json!({ "sku": b["sku"], "batch": b["batch"] })), "style", json!("plain"))).collect::<Vec<_>>())
        }
        ("Free", _) => {
            let body = r.http().body;
            ok(call("holds", "free", json!([body]))?)
        }
        _ => unknown(r),
    }
}
