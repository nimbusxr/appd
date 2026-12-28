//! Pickup's faces. The pickup team's component, in a store.
//!
//! Two shells, one component. On the handheld the store's staff carry: the orders waiting to
//! be put together, one order's items ticked off as each is scanned from the shelf, and the
//! hand-over, by scanning the code on the customer's phone. On the shop the customer uses,
//! which belongs to another scope: that code, on the order's own screen, once the order is
//! ready. The store reaches the shop's screen as it reaches the shop's checkout, by importing
//! it; take the store away and its panel leaves the customer's screen with it.
//!
//! Configuration: `name`, what the store is called.
use appd::*;
use appd::screens::{Panel, Way};

component!(handle);

const HANDHELD: screens::Face = screens::Face { shell: "handheld.ui", team: "Pickup" };
const SHOP: screens::Face = screens::Face { shell: "shop.ui", team: "Pickup" };

fn store() -> String {
    let name = text(&config()["name"]);
    if name.is_empty() { scope() } else { name }
}

fn number(id: &str) -> String {
    format!("Order {}", pieces::short(id))
}

fn picked(task: &Value) -> (i64, i64) {
    let lines = list(&task["lines"]);
    (lines.iter().map(|l| int(&l["picked"])).sum(), lines.iter().map(|l| int(&l["quantity"])).sum())
}

fn handle(r: &Request) -> Result {
    let asked = screens::Asked::of(r.arg(0));
    match r.target() {
        ("activate", _) => {
            HANDHELD.screen("home", "")?;
            HANDHELD.screen("order/:id", "")?;
            HANDHELD.nav(Way::new("pickups").label("Pickups").to("home").icon("box").entrypoint("Waiting"))?;
            HANDHELD.panel(Panel::new("hand-over").screen("home").entrypoint("HandOver").title("Hand over"))?;
            HANDHELD.panel(Panel::new("pickups").screen("home").entrypoint("Board").title("Pickup orders").order(20))?;
            HANDHELD.panel(Panel::new("pickup-order").screen("order").entrypoint("Task"))?;
            SHOP.panel(Panel::new("pickup-code").screen("order").entrypoint("Code").title("Pickup").slot("side"))?;
            Ok(Value::Null)
        }
        ("Waiting", "badge") => {
            let waiting = list(&call("store.fulfillment", "board", json!([]))?).len();
            Ok(if waiting > 0 { json!({ "badge": waiting }) } else { json!({}) })
        }
        ("HandOver", "render") => screens::show(vec![
            screens::with(pieces::scan("Scan a customer's pickup code", "POST", "/pickup/confirm", Value::Null), "done", json!("Handed over. The order is complete.")),
        ]),
        ("Board", "render") => {
            let tasks = list(&call("store.fulfillment", "board", json!([]))?);
            if tasks.is_empty() {
                return screens::show(vec![pieces::empty("box", "No orders waiting", "New pickup orders appear here the moment they are placed.")]);
            }
            screens::show(vec![pieces::items(tasks.iter().map(|task| {
                let id = text(&task["orderId"]);
                let (done, of) = picked(task);
                let ready = text(&task["status"]) == "ready";
                let mut item = pieces::item(number(&id));
                item["picture"] = task["lines"][0]["picture"].clone();
                item["note"] = json!(if ready { "Waiting for the customer".to_string() } else { format!("{done} of {of} picked") });
                item["tag"] = json!(if ready { "Ready" } else { "To pick" });
                item["tagTone"] = json!(if ready { "good" } else { "warn" });
                item["to"] = json!(format!("order/{id}"));
                item
            }).collect())])
        }
        ("Task", "render") => {
            let Ok(task) = call("store.fulfillment", "get", json!([asked.id])) else {
                return screens::show(vec![pieces::empty("box", "No pickup order with that number", ""), pieces::link("Pickup orders", "home")]);
            };
            let order = call("orders", "get", json!([asked.id]))?;
            let (done, of) = picked(&task);
            let status = text(&task["status"]);
            let mut blocks = vec![
                pieces::eyebrow(format!("For {}", text(&order["customer"]["name"]))),
                pieces::title(number(&asked.id)),
                pieces::items(list(&task["lines"]).iter().map(|l| {
                    let (have, want) = (int(&l["picked"]), int(&l["quantity"]));
                    let mut item = pieces::item(text(&l["name"]));
                    item["picture"] = l["picture"].clone();
                    item["note"] = json!(format!("{have} of {want} picked"));
                    item["state"] = json!(if have >= want { "done" } else { "now" });
                    item["tag"] = json!(if have >= want { "Picked" } else { "To pick" });
                    item["tagTone"] = json!(if have >= want { "good" } else { "warn" });
                    item
                }).collect()),
            ];
            match status.as_str() {
                "to-pick" if done < of => blocks.push(screens::with(pieces::scan("Scan an item", "POST", format!("/pick/{}", asked.id), Value::Null), "done", json!("Picked {name}"))),
                "to-pick" => {
                    let mut ready = screens::action_then("Ready for pickup", "POST", format!("/fulfillment/{}/ready", asked.id), Value::Null, "The customer has been told it is ready.");
                    ready = screens::with(ready, "style", json!("primary wide"));
                    blocks.push(pieces::notice("good", "Everything is picked."));
                    blocks.push(ready);
                }
                "ready" => {
                    blocks.push(pieces::notice("good", "Ready. Waiting for the customer."));
                    let mut scan = pieces::scan("Scan the customer's code", "POST", "/pickup/confirm", Value::Null);
                    scan = screens::with(scan, "done", json!("Handed over. The order is complete."));
                    blocks.push(screens::with(scan, "go", json!("home")));
                }
                _ => blocks.push(pieces::notice("good", "Handed over.")),
            }
            screens::show_titled(number(&asked.id), blocks)
        }
        // An item scanned from the shelf: its barcode says which of the order's lines it is.
        ("Pick", _) => {
            let h = r.http();
            let product = call("catalog", "find", json!([h.body["code"]]))?;
            let task = call("store.fulfillment", "pick", json!([h.param("orderId"), product["sku"]]))?;
            ok(json!({ "name": product["name"], "task": task }))
        }
        // On the customer's own screen, for their own order, when it is this store's.
        ("Code", "render") => {
            let Some(order) = found(call("orders", "get", json!([asked.id])))? else { return screens::hide() };
            if subject().map_or(true, |me| json!(me) != order["customer"]["id"]) || text(&order["fulfillment"]["method"]) != format!("pickup-{}", scope()) {
                return screens::hide();
            }
            look::show(r, [match text(&order["status"]).as_str() {
                "ready-for-pickup" => look::code(&asked.id, format!("Show this at the pickup desk at {}", store())),
                "picked-up" => look::notice("good", blocks::text(format!("Picked up at {}. Enjoy.", store()))),
                _ => look::notice("info", blocks::text(format!("We are putting your order together at {}. We will tell you the moment it is ready.", store()))),
            }])
        }
        _ => unknown(r),
    }
}
