//! Returns' face in the shop. The returns team's component, in a store.
//!
//! On a customer's own order, once they have what they bought: a button for each thing they can
//! still bring back to this store. Pressing it makes a code on their phone that says who they
//! are, what the order is, and that they agree to this one return, so that a member of staff
//! can take it back even when neither of them has a connection.
//!
//! Configuration: `name`, what the store is called.
use appd::*;
use appd::screens::Panel;

component!(handle);

const SHOP: screens::Face = screens::Face { shell: "shop.ui", team: "Returns" };
/// Where an order stands once its customer has it.
const HAD: [&str; 3] = ["picked-up", "delivered", "completed"];

fn handle(r: &Request) -> Result {
    match r.target() {
        ("activate", _) => {
            SHOP.panel(Panel::new("bring-back").screen("order").entrypoint("Offer").title("Bring something back").slot("side").order(30))?;
            Ok(Value::Null)
        }
        ("Offer", "render") => {
            let asked = screens::Asked::of(r.arg(0));
            let Some(order) = subject().and_then(|me| call("orders", "get", json!([asked.id])).ok().filter(|order| order["customer"]["id"] == json!(me))) else {
                return screens::hide();
            };
            if !HAD.contains(&text(&order["status"]).as_str()) {
                return screens::hide();
            }
            let record = text(&call("orders", "record", json!([asked.id]))?);
            let store = text(&config()["name"]);
            let store = if store.is_empty() { scope() } else { store };
            let back = |sku: &str| -> i64 { list(&order["history"]).iter().filter(|h| text(&h["event"]["type"]) == "return" && text(&h["event"]["sku"]) == sku).map(|h| int(&h["event"]["quantity"])).sum() };
            let offers: Vec<Value> = list(&order["lines"]).iter().filter(|line| int(&line["quantity"]) > back(&text(&line["sku"]))).map(|line| {
                let does = screens::action("", "POST", "/returns", json!({ "orderId": asked.id, "sku": line["sku"], "quantity": 1 }));
                pieces::present(format!("Return {}", text(&line["name"])), scope(), does, vec![record.clone()], format!("Show this to a member of staff at {store}."))
            }).collect();
            if offers.is_empty() {
                return screens::hide();
            }
            let mut blocks = vec![pieces::quiet(format!("Take it to {store} and show a member of staff your phone. It works with no connection."))];
            blocks.extend(offers);
            screens::show(blocks)
        }
        _ => unknown(r),
    }
}
