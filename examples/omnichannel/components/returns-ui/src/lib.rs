//! Returns' face. The returns team's component, in a store.
//!
//! On the register's screen and on the handhelds staff carry: find an order by the code on the customer's phone or receipt,
//! see what was bought and what has come back already, and take an item back with one press.
//! The order may have been placed anywhere, online included; the store reads it through the
//! orders it imports. The refund itself is the returns component's business, not this one's.
//!
//! When nothing can be looked up, the customer's own phone says it all: who they are, the
//! order, and what they want to bring back. Reading its code opens one screen (`shown`) with
//! just that on it, to take back or not; and then this store's signed word on it, for the
//! customer's phone to read in turn.
use appd::*;
use appd::screens::{Panel, Way};

component!(handle);

const SHELLS: [screens::Face; 2] = [screens::Face { shell: "register.ui", team: "Returns" }, screens::Face { shell: "handheld.ui", team: "Returns" }];

fn returned(order: &Value, sku: &str) -> i64 {
    list(&order["history"]).iter().filter(|h| text(&h["event"]["type"]) == "return" && text(&h["event"]["sku"]) == sku).map(|h| int(&h["event"]["quantity"])).sum()
}

fn handle(r: &Request) -> Result {
    let asked = screens::Asked::of(r.arg(0));
    match r.target() {
        ("activate", _) => {
            for shell in SHELLS {
                shell.screen("returns", "Returns")?;
                shell.screen("return/:id", "")?;
                shell.screen("shown/:id", "")?;
                shell.nav(Way::new("returns").label("Returns").to("returns").icon("return").order(20))?;
                shell.panel(Panel::new("find-order").screen("returns").entrypoint("Find").title("Returns"))?;
                shell.panel(Panel::new("return").screen("return").entrypoint("Order"))?;
                shell.panel(Panel::new("refunds").screen("return").entrypoint("Refunds").title("Refunds").slot("side"))?;
                shell.panel(Panel::new("return-shown").screen("shown").entrypoint("Shown"))?;
            }
            Ok(Value::Null)
        }
        ("Find", "render") => screens::show_titled("Returns", vec![
            pieces::text("Ask for the code on the customer's phone, or the number on their receipt."),
            pieces::scan_to("Scan the order code", "return/{code}"),
        ]),
        // A customer's phone said who they are and what they want to bring back.
        ("Shown", "render") => {
            let Some(who) = presented().filter(|who| who.id == asked.id) else {
                return screens::show_titled("Return", vec![pieces::notice("warn", "That code is not good any more. Ask the customer to show a new one."), pieces::link("Returns", "returns")]);
            };
            if who.path != "/returns" {
                return screens::hide();
            }
            let (id, sku, quantity) = (text(&who.body["orderId"]), text(&who.body["sku"]), int(&who.body["quantity"]).max(1));
            let order = call("orders", "get", json!([id])).ok().filter(|order| order["customer"]["id"] == json!(who.subject));
            let (Some(order), Ok(quoted)) = (order, call("returns", "quote", json!([id, sku, quantity]))) else {
                return screens::show_titled("Return", vec![pieces::notice("warn", "That is not an order of this customer's."), pieces::link("Returns", "returns")]);
            };
            let (line, amount) = (&quoted["line"], int(&quoted["amount"]));
            let mut item = pieces::item(text(&line["name"]));
            item["picture"] = line["picture"].clone();
            item["note"] = json!(format!("{quantity} of {} bought", int(&quoted["bought"])));
            item["value"] = json!(pieces::money(amount));
            let mut blocks = vec![pieces::eyebrow(format!("{} is here", if order["customer"]["name"].is_null() { "The customer".to_string() } else { text(&order["customer"]["name"]) })), pieces::title(format!("Return from order {}", pieces::short(&id)))];
            let done = list(&order["history"]).into_iter().find(|h| h["event"]["consent"] == json!(who.id));
            match done {
                Some(done) => {
                    item["tag"] = json!("Returned");
                    item["tagTone"] = json!("good");
                    let refund = if done["event"]["owed"] == json!(true) { "goes back to them as soon as the store is online" } else { "is on its way back to them" };
                    blocks.extend([pieces::items(vec![item]), pieces::notice("good", format!("Taken back. {} {refund}.", pieces::money(amount))), pieces::slip(&who.id, "Let the customer's phone read this. It is their receipt for the return."), pieces::link("Another return", "returns")]);
                }
                None if int(&quoted["left"]) < quantity => {
                    item["tag"] = json!("Returned");
                    blocks.extend([pieces::items(vec![item]), pieces::notice("warn", "This has come back already."), pieces::link("Returns", "returns")]);
                }
                None => {
                    // Nothing is said over the screen afterwards: what is there then is a code to read.
                    let take = screens::with(screens::action("Take it back", "POST", "/returns", who.body.clone()), "style", json!("primary wide"));
                    blocks.extend([pieces::items(vec![item]), pieces::quiet("The customer's phone showed who they are, their order, and that they agree to this return."), take, pieces::link("Not now", "returns")]);
                }
            }
            screens::show_titled("Return", blocks)
        }
        ("Order", "render") => {
            // Cut off, this device knows only the orders begun on it: the customer's phone knows theirs.
            let Ok(order) = call("orders", "get", json!([asked.id])) else {
                return screens::show_titled("Returns", vec![
                    pieces::notice("warn", "There is no order with that code on this device."),
                    pieces::text("If the store is offline, ask the customer to open the order on their phone and press Return. Then scan the code it shows."),
                    pieces::link("Try another", "returns"),
                ]);
            };
            let who = text(&order["customer"]["name"]);
            let bought = if text(&order["channel"]) == "online" { "Bought online".to_string() } else { format!("Bought at {}", text(&order["location"])) };
            screens::show_titled("Return", vec![
                pieces::eyebrow(if who.is_empty() { bought } else { format!("{bought} · {who}") }),
                pieces::title(format!("Order {}", pieces::short(&asked.id))),
                pieces::items(list(&order["lines"]).iter().map(|l| {
                    let (sku, name, bought) = (text(&l["sku"]), text(&l["name"]), int(&l["quantity"]));
                    let back = returned(&order, &sku);
                    let mut item = pieces::item(name.clone());
                    item["picture"] = l["picture"].clone();
                    item["note"] = json!(if back > 0 { format!("Bought {bought} · {back} returned") } else { format!("Bought {bought}") });
                    if back >= bought {
                        item["state"] = json!("done");
                        item["tag"] = json!("Returned");
                        item["tagTone"] = json!("good");
                    } else {
                        let mut take = screens::action_then("Return 1", "POST", "/returns", json!({ "orderId": asked.id, "sku": sku, "quantity": 1 }), "Refunded, and back on the shelf.");
                        take = screens::with(take, "name", json!(format!("Return 1 {name}")));
                        item["action"] = take["action"].clone();
                    }
                    item
                }).collect()),
                pieces::link("Another return", "returns"),
            ])
        }
        ("Refunds", "render") => {
            let Some(order) = found(call("orders", "get", json!([asked.id])))? else { return screens::hide() };
            let mut lines = Vec::new();
            let mut sum = 0;
            for h in list(&order["history"]).iter().filter(|h| text(&h["event"]["type"]) == "return") {
                sum += int(&h["event"]["refunded"]);
                lines.push(pieces::line(format!("{} × {}", int(&h["event"]["quantity"]), text(&h["event"]["name"])), "", pieces::money(int(&h["event"]["refunded"]))));
            }
            if lines.is_empty() {
                return screens::show(vec![pieces::quiet("Nothing from this order has come back yet."), pieces::lines(vec![pieces::total("Paid", pieces::money(int(&order["totals"]["total"])))])]);
            }
            lines.push(pieces::total("Refunded", pieces::money(sum)));
            screens::show(vec![pieces::lines(lines), pieces::quiet(format!("Back to the customer's {}.", text(&order["payment"]["method"])))])
        }
        _ => unknown(r),
    }
}
