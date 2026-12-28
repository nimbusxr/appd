//! Orders: the record of what was bought and where it stands. How an order is fulfilled is not
//! orders' business: fulfillment components register a workflow (the statuses an order of their
//! kind moves through), and orders enforces whatever workflows are registered right now.
//!
//! A customer's own device may hold a copy of their orders, and nobody else's: an order says
//! whose it is (`order.customer.id`).
use appd::*;

component!(handle);

const BASE: [&str; 4] = ["placed", "paid", "completed", "cancelled"];

/// The `workflow` operation's hook.
fn workflow(registration: &Value) -> Result {
    let data = &registration["data"];
    let statuses: Vec<String> = list(&data["statuses"]).iter().map(text).collect();
    if text(&data["method"]).is_empty() || statuses.is_empty() {
        return refuse(422, "a workflow needs the fulfillment method it is for and at least one status");
    }
    if let Some(taken) = statuses.iter().find(|s| BASE.contains(&s.as_str())) {
        return refuse(422, format!("a workflow cannot redefine the status \"{taken}\""));
    }
    Ok(json!({ "method": data["method"], "statuses": statuses }))
}

fn on_entity(r: &Request) -> Result {
    let mut order = state::get("order").unwrap_or(Value::Null);
    match r.method.as_str() {
        "get" => {}
        "create" => {
            if !order.is_null() {
                return refuse(409, format!("order {} already exists", r.id));
            }
            order = r.arg(0).clone();
            order["id"] = json!(r.id);
            order["history"] = json!([{ "status": order["status"], "at": r.arg(1) }]);
        }
        "transition" | "annotate" | "claim" if order.is_null() => {}
        // A sale in a store with nobody's name on it becomes the customer's who keeps its
        // receipt: the first to, and only them.
        "claim" => {
            let had = text(&order["customer"]["id"]);
            if had.is_empty() {
                order["customer"] = r.arg(0).clone();
            } else if had != text(&r.arg(0)["id"]) {
                return refuse(409, "that receipt is someone else's");
            }
        }
        "transition" => {
            order["status"] = r.arg(0).clone();
            order["open"] = r.arg(3).clone();
            if let Some(history) = order["history"].as_array_mut() {
                history.push(json!({ "status": r.arg(0), "note": r.arg(1), "at": r.arg(2) }));
            }
        }
        "annotate" => {
            if let Some(history) = order["history"].as_array_mut() {
                history.push(json!({ "event": r.arg(0), "at": r.arg(1) }));
            }
        }
        _ => return unknown(r),
    }
    if order.is_null() {
        return refuse(404, format!("no order {}", r.id));
    }
    state::put("order", &order);
    Ok(order)
}

/// The ids of one customer's orders, oldest first: the entity customer-orders/{customer id}.
/// The id is the one the customer's session stands for, never their name or their email.
fn on_customer(r: &Request) -> Result {
    let mut ids = state::get("ids").map(|v| list(&v)).unwrap_or_default();
    match r.method.as_str() {
        "list" => {}
        "add" => {
            if !ids.contains(r.arg(0)) {
                ids.push(r.arg(0).clone());
                state::put("ids", &json!(ids));
            }
        }
        _ => return unknown(r),
    }
    Ok(json!(ids))
}

/// What others hear of an order when something happens to it: what was bought and where it stands. Of who bought it,
/// nothing but the id their session stands for.
fn told(order: &Value) -> Value {
    let lines: Vec<Value> = list(&order["lines"]).iter().map(|line| json!({ "sku": line["sku"], "quantity": line["quantity"] })).collect();
    json!({ "order": order["id"], "status": order["status"], "channel": order["channel"], "customer": order["customer"]["id"], "lines": lines, "total": order["totals"]["total"], "fulfillment": order["fulfillment"]["method"] })
}

fn transition(id: &str, status: &str, note: &Value) -> Result {
    let order = entity("order", id, "get", json!([]))?;
    let method = text(&order["fulfillment"]["method"]);
    let mut last = false;
    if status != "cancelled" {
        let workflows = entries("orders", "workflow")?;
        let Some(flow) = workflows.iter().find(|w| text(&w.data["method"]) == method) else {
            return refuse(409, format!("order {id} is fulfilled by \"{method}\", and no workflow for it is installed"));
        };
        let statuses: Vec<String> = list(&flow.data["statuses"]).iter().map(text).collect();
        let Some(to) = statuses.iter().position(|s| s == status) else {
            return refuse(422, format!("\"{status}\" is not a status of the \"{method}\" workflow"));
        };
        let current = text(&order["status"]);
        if let Some(from) = statuses.iter().position(|s| *s == current) {
            if to <= from {
                return refuse(409, format!("order {id} is already \"{current}\""));
            }
        }
        last = to == statuses.len() - 1;
    }
    entity("order", id, "transition", json!([status, note, now(), !(last || status == "cancelled")]))
}

/// A store's sale, with nobody's name on it, becomes this customer's: it is in their orders
/// from now on, on their devices too. Only a sale: an order placed online is its customer's already.
fn claim(id: &str, customer: &Value) -> Result {
    let order = entity("order", id, "get", json!([])).map_err(|_| Error::status(404, "that is not a receipt of ours"))?;
    if text(&order["channel"]) != "pos" {
        return refuse(409, "that is not a receipt from a store");
    }
    let order = entity("order", id, "claim", json!([customer]))?;
    entity("customer-orders", &text(&customer["id"]), "add", json!([id]))?;
    Ok(order)
}

fn handle(r: &Request) -> Result {
    match r.target() {
        ("entity:order", _) => on_entity(r),
        ("entity:customer-orders", _) => on_customer(r),
        // The next order number: "HW-21490". Short enough to read out at a desk. The scope's
        // one count (the host keeps it, and a store's own machine is given some of it ahead
        // of time, to number sales while it is cut off), shuffled, so that numbers do not
        // follow one another and say nothing of how many orders there have been.
        ("Orders", "number") => {
            let n = sequence("orders")? as i64;
            let prefix = text(&config()["numbers"]);
            Ok(json!(format!("{}-{}", if prefix.is_empty() { "ORD" } else { prefix.as_str() }, 10_000 + (n * 7_919 + 3_571) % 90_000)))
        }
        ("Orders", "workflow") => workflow(r.arg(0)),
        ("Orders", "create") => {
            let mut order = r.arg(0).clone();
            if order["status"].is_null() {
                order["status"] = json!("paid");
            }
            order["open"] = json!(text(&order["status"]) != "completed");
            let created = entity("order", &text(&order["id"]), "create", json!([order, now()]))?;
            let customer = text(&created["customer"]["id"]);
            if !customer.is_empty() {
                entity("customer-orders", &customer, "add", json!([created["id"]]))?;
            }
            undo("Orders", "withdraw", json!([created["id"]]))?;
            event("order.placed", &text(&created["id"]), told(&created))?;
            Ok(created)
        }
        // The request it was placed in came to nothing. Its number stays used.
        ("Orders", "withdraw") => transition(&text(r.arg(0)), "cancelled", &json!("it could not be completed")),
        ("Orders", "of") => {
            let mut orders = Vec::new();
            for id in list(&entity("customer-orders", &text(r.arg(0)), "list", json!([]))?) {
                orders.push(entity("order", &text(&id), "get", json!([]))?);
            }
            Ok(json!(orders))
        }
        // What an order is stored as, for its customer's own device to show someone.
        ("Orders", "record") => Ok(json!(format!("{}/order/{}", scope(), text(r.arg(0))))),
        ("Orders", "get") => entity("order", &text(r.arg(0)), "get", json!([])),
        ("Orders", "claim") => claim(&text(r.arg(0)), r.arg(1)),
        // The customer's phone read a receipt's code: that sale is theirs now.
        ("KeepReceipt", _) => {
            let Some(me) = subject().filter(|me| !me.starts_with("vis_")) else {
                return refuse(401, "sign in to keep a receipt");
            };
            ok(claim(&text(&r.http().body["code"]), &json!({ "id": me }))?)
        }
        // The statuses an order fulfilled this way moves through, first to last.
        ("Orders", "flow") => {
            let method = text(r.arg(0));
            let mut statuses = vec![json!("paid")];
            if let Some(flow) = entries("orders", "workflow")?.iter().find(|w| text(&w.data["method"]) == method) {
                statuses.extend(list(&flow.data["statuses"]));
            }
            Ok(json!(statuses))
        }
        ("Orders", "transition") => {
            let order = transition(&text(r.arg(0)), &text(r.arg(1)), r.arg(2))?;
            event(&format!("order.{}", text(&order["status"])), &text(&order["id"]), told(&order))?;
            Ok(order)
        }
        ("Orders", "annotate") => entity("order", &text(r.arg(0)), "annotate", json!([r.arg(1), now()])),
        // An order with a customer is that customer's to read. Others reach orders through
        // the capability, as the components of a store do.
        ("GetOrder", _) => {
            let id = r.http().param("id");
            let order = entity("order", &id, "get", json!([]))?;
            let customer = text(&order["customer"]["id"]);
            match subject() {
                Some(me) if !customer.is_empty() && me != customer => refuse(404, format!("no order {id}")),
                _ => ok(order),
            }
        }
        ("MyOrders", _) => match subject() {
            Some(me) => {
                let mut orders = Vec::new();
                for id in list(&entity("customer-orders", &me, "list", json!([]))?) {
                    orders.push(entity("order", &text(&id), "get", json!([]))?);
                }
                ok(json!({ "orders": orders }))
            }
            None => refuse(401, "sign in to see your orders"),
        },
        _ => unknown(r),
    }
}
