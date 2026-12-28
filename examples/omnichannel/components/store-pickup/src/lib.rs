//! Buy online, pick up in store.
//!
//! Nothing else in the application knows this feature exists. It appears when this component's
//! requirements are all present in a store: online checkout and orders (shared with the online
//! channel), stock reservations, the store's own fulfillment, and notifications. On activation
//! it adds itself to three tables it does not own; when it leaves, the runtime takes those
//! entries out again.
//!
//! Lifecycle policy (`"drain": true` in the manifest): every pickup order that has been paid for
//! is held as an obligation until the customer has collected it. If this component is removed
//! meanwhile, it stops being offered at checkout at once, but its workflow, its listener and its
//! confirm route stay until the last such order is collected.
use appd::*;

component!(handle);

fn method() -> String {
    format!("pickup-{}", scope())
}

/// Configuration: `name`, and `note`, a few words for whoever is choosing ("Ready within the hour").
/// What the store is called: its configured `name`, or the name of its scope.
fn store() -> String {
    let name = text(&config()["name"]);
    if name.is_empty() { scope() } else { name }
}

fn each_line(lines: &Value, operation: &str, reference: &Value) -> Result<()> {
    for line in list(lines) {
        let args = if operation == "reserve" { json!([scope(), line["sku"], line["quantity"], reference]) } else { json!([scope(), line["sku"], reference]) };
        call("inventory.reservations", operation, args)?;
    }
    Ok(())
}

fn notify(order: &Value, subject: &str) -> Result {
    call("notifications", "send", json!([{ "to": order["customer"]["id"], "email": order["customer"]["email"], "orderId": order["id"], "subject": subject }]))
}

fn handle(r: &Request) -> Result {
    match r.target() {
        ("activate", _) => {
            register("checkout", "fulfillment-method", &method(), json!({ "label": format!("Pick up at {}", store()), "kind": "pickup", "location": scope(), "cost": 0, "note": config()["note"] }), Some("Pickup"))?;
            register("orders", "workflow", &method(), json!({ "method": method(), "statuses": ["ready-for-pickup", "picked-up"] }), None)?;
            register("store.fulfillment", "listener", "pickup", Value::Null, Some("Pickup"))?;
            Ok(Value::Null)
        }
        // Checkout's side of the fulfillment contract.
        ("Pickup", "prepare") => {
            let draft = r.arg(0);
            each_line(&draft["lines"], "reserve", &draft["orderId"])?;
            Ok(json!({ "location": scope(), "cost": 0 }))
        }
        ("Pickup", "forget") => {
            release(&text(r.arg(0)))?;
            Ok(Value::Null)
        }
        ("Pickup", "confirm") => {
            let order = r.arg(0);
            let id = text(&order["id"]);
            hold(&id)?;
            undo("Pickup", "forget", json!([id]))?;
            call("store.fulfillment", "open", json!([id, order["lines"]]))?;
            count("chosen", 1)?;
            notify(order, &format!("We have your order. We will tell you when it is ready at {}.", store()))?;
            Ok(Value::Null)
        }
        // Store fulfillment's side: staff have put the order together.
        ("Pickup", "taskReady") => {
            let id = text(&r.arg(0)["orderId"]);
            let order = call("orders", "transition", json!([id, "ready-for-pickup", format!("waiting at {}", store())]))?;
            count("ready", 1)?;
            notify(&order, &format!("Your order is ready to collect at {}.", store()))?;
            Ok(Value::Null)
        }
        // The orders waiting at this store, how far each has been put together, and how many
        // items are set aside for it. The store's own machine reads this ahead (`warm` in the
        // manifest), so it holds all that handing one over touches, the stock included, and can
        // go on doing so when it cannot reach the origin. (That is why each task is asked for
        // here, although the board shows how it stands.)
        ("Waiting", _) => {
            let mut waiting = Vec::new();
            for task in list(&call("store.fulfillment", "board", json!([]))?) {
                let task = call("store.fulfillment", "get", json!([task["orderId"]]))?;
                let order = call("orders", "get", json!([task["orderId"]]))?;
                let mut aside = 0;
                for line in list(&order["lines"]) {
                    aside += int(&call("inventory.reservations", "held", json!([scope(), line["sku"], task["orderId"]]))?);
                }
                waiting.push(json!({ "setAside": aside, "orderId": task["orderId"], "customer": order["customer"]["name"], "status": order["status"], "task": task["status"] }));
            }
            ok(json!({ "store": store(), "waiting": waiting }))
        }
        ("ConfirmPickup", _) => {
            // The order's id, as it was typed or as it was read from the customer's code.
            let body = r.http().body;
            let id = if body["orderId"].is_null() { text(&body["code"]) } else { text(&body["orderId"]) };
            let order = call("orders", "get", json!([id]))?;
            if text(&order["fulfillment"]["method"]) != method() {
                return refuse(409, format!("order {id} is not a pickup at {}", store()));
            }
            if text(&order["status"]) != "ready-for-pickup" {
                return refuse(409, format!("order {id} is \"{}\", not ready for pickup", text(&order["status"])));
            }
            each_line(&order["lines"], "commit", &json!(id))?;
            call("store.fulfillment", "close", json!([id]))?;
            let done = call("orders", "transition", json!([id, "picked-up", "collected by the customer"]))?;
            release(&id)?;
            count("picked-up", 1)?;
            ok(done)
        }
        _ => unknown(r),
    }
}
