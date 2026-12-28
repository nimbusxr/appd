//! Shipping: fulfils online orders from the warehouse (inventory location "online").
//!
//! Configuration: `cost` in cents (500), `label`, what a shopper reads, and `days`, how long it may
//! take, where that is said. With a carrier (`outside: { carrier: ... }`; provider.mjs stands in for
//! one) every parcel is booked with it when it is ordered. The carrier knows it by the order's number.
use appd::*;

component!(handle);

const WAREHOUSE: &str = "online";
/// From so many days on, whoever chose it is in no hurry.
const NO_RUSH: i64 = 5;

fn each_line(lines: &Value, method: &str, reference: &Value) -> Result<()> {
    for line in list(lines) {
        let args = if method == "reserve" { json!([WAREHOUSE, line["sku"], line["quantity"], reference]) } else { json!([WAREHOUSE, line["sku"], reference]) };
        call("inventory.reservations", method, args)?;
    }
    Ok(())
}

fn handle(r: &Request) -> Result {
    match r.target() {
        ("activate", _) => {
            let cost = if config()["cost"].is_null() { 500 } else { int(&config()["cost"]) };
            let label = if config()["label"].is_null() { "Ship to an address".to_string() } else { text(&config()["label"]) };
            register("checkout", "fulfillment-method", "shipping", json!({ "label": label, "kind": "shipping", "location": WAREHOUSE, "cost": cost, "days": config()["days"] }), Some("Shipping"))?;
            register("orders", "workflow", "shipping", json!({ "method": "shipping", "statuses": ["shipped", "delivered"] }), None)?;
            Ok(Value::Null)
        }
        // Checkout's side of the fulfillment contract.
        ("Shipping", "prepare") => {
            let draft = r.arg(0);
            each_line(&draft["lines"], "reserve", &draft["orderId"])?;
            Ok(json!({ "location": WAREHOUSE, "cost": if config()["cost"].is_null() { 500 } else { int(&config()["cost"]) } }))
        }
        ("Shipping", "confirm") => {
            count("chosen", 1)?;
            if int(&config()["days"]) >= NO_RUSH { count("no-rush", 1)?; }
            if list(&config()["outside"]).contains(&json!("carrier")) {
                let order = &r.arg(0)["id"];
                outside("carrier", "/parcels", json!({ "reference": order, "days": config()["days"] }))?;
                undo("Shipping", "unbook", json!([order]))?;
            }
            Ok(Value::Null)
        }
        ("Shipping", "unbook") => {
            outside("carrier", "/cancellations", json!({ "reference": r.arg(0) }))?;
            Ok(Value::Null)
        }
        ("Ship", _) => {
            let id = r.http().param("orderId");
            let order = call("orders", "get", json!([id]))?;
            let shipped = call("orders", "transition", json!([id, "shipped", "left the warehouse"]))?;
            each_line(&order["lines"], "commit", &json!(id))?;
            count("sent", 1)?;
            ok(shipped)
        }
        ("Deliver", _) => {
            let delivered = call("orders", "transition", json!([r.http().param("orderId"), "delivered", "handed to the customer"]))?;
            count("arrived", 1)?;
            ok(delivered)
        }
        _ => unknown(r),
    }
}
