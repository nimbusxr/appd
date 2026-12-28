//! Orders' face in the shop. The orders team's component.
//!
//! Someone's orders, and one order: where it stands on its way, what is in it and what it
//! came to. The steps are whatever the order's way of being fulfilled says they are (the
//! workflow its fulfillment component registered), so a new way to fulfil orders needs
//! nothing changed here. An order is shown to its customer and to nobody else.
//!
//! A sale in a store is someone's once their phone reads its receipt's code at the POS, and
//! from then on its receipt is on their phone: the code staff scan to take something back.
use appd::screens::{to, Panel, Way};
use appd::{blocks::{column, line, post, text, time, Block, Format, TextStyle::Caption}, text as words, *};

component!(handle);

const SHOP: screens::Face = screens::Face { shell: "shop.ui", team: "Orders" };

/// A status, as a customer reads it.
fn says(status: &str) -> String {
    match status {
        "placed" => "Order placed".to_string(),
        "paid" => "Order placed".to_string(),
        "shipped" => "Shipped".to_string(),
        "delivered" => "Delivered".to_string(),
        "ready-for-pickup" => "Ready for pickup".to_string(),
        "picked-up" => "Picked up".to_string(),
        "completed" => "Bought in store".to_string(),
        "cancelled" => "Cancelled".to_string(),
        other => other.replace('-', " "),
    }
}

fn state(order: &Value) -> Block {
    let status = words(&order["status"]);
    let kind = match status.as_str() {
        "ready-for-pickup" => "good",
        "cancelled" => "warn",
        _ if order["open"] == true => "info",
        _ => "",
    };
    look::tag(kind, says(&status))
}

fn number(order: &Value) -> String {
    format!("Order {}", look::short(&words(&order["id"])))
}

fn day(at: &Value) -> Block {
    time(int(at), Format::Day)
}

fn count(order: &Value) -> String {
    let n: i64 = list(&order["lines"]).iter().map(|l| int(&l["quantity"])).sum();
    if n == 1 { "1 item".to_string() } else { format!("{n} items") }
}

/// The order, if it is there and the one asking is its customer. A failure on the way is an error.
fn mine(id: &str) -> Result<Option<Value>> {
    let Some(me) = subject() else { return Ok(None) };
    Ok(found(call("orders", "get", json!([id])))?.filter(|order| order["customer"]["id"] == json!(me)))
}

fn handle(r: &Request) -> Result {
    let asked = screens::Asked::of(r.arg(0));
    let account = subject().filter(|me| !me.starts_with("vis_"));
    match r.target() {
        ("activate", _) => {
            SHOP.screen("orders", "Your orders")?;
            SHOP.screen("order/:id", "")?;
            SHOP.nav(Way::new("orders").label("Orders").to("orders").icon("box").order(80).entrypoint("Mine").alike())?;
            SHOP.panel(Panel::new("orders").screen("orders").entrypoint("Orders").title("Your orders"))?;
            SHOP.panel(Panel::new("order").screen("order").entrypoint("Order"))?;
            SHOP.panel(Panel::new("order-total").screen("order").entrypoint("Total").title("Order total").slot("side").order(20))?;
            SHOP.panel(Panel::new("keep-receipt").screen("orders").entrypoint("Keep").title("Bought in a store?").slot("side"))?;
            SHOP.panel(Panel::new("receipt").screen("order").entrypoint("Receipt").title("Receipt").slot("side").order(5))?;
            Ok(Value::Null)
        }
        // Orders are in the top bar for people who can have some.
        ("Mine", "badge") => Ok(if account.is_some() { json!({}) } else { Value::Null }),
        ("Orders", "render") => {
            let Some(me) = account else {
                return look::show_titled(r, "Your orders", [
                    look::nothing("box", "Sign in to see your orders", "Everything you have bought, online or in a store, in one place."),
                    look::link("Sign in", to("account", &[("then", "orders")])),
                ]);
            };
            let mut orders = list(&call("orders", "of", json!([me]))?);
            orders.reverse();
            if orders.is_empty() {
                return look::show_titled(r, "Your orders", [
                    look::nothing("box", "No orders yet", "When you buy something it will be here, with where it is on its way."),
                    look::link("Start shopping", to("shop", &[])),
                ]);
            }
            let entries = orders.iter().map(|order| {
                let id = words(&order["id"]);
                let got = Some(words(&order["fulfillment"]["label"])).filter(|got| !got.is_empty()).map(|got| format!(" · {got}")).unwrap_or_default();
                let placed = [day(&order["history"][0]["at"]), text(format!(" · {}{got}", count(order)))];
                let about = [text(number(order)).style(style! { font_weight: 600 }), line(placed).style(style! { text_style: Caption, color: "soft" })];
                let end = [look::cents(int(&order["totals"]["total"])).style(style! { font_weight: 600 }), state(order)];
                look::entry(&order["lines"][0]["picture"], about, end).press(to("order", &[("id", &id)])).label(number(order)).key(id)
            });
            look::show_titled(r, "Your orders", [column(entries.collect::<Vec<_>>()).style(style! { gap: 16 })])
        }
        ("Keep", "render") => {
            if account.is_none() {
                return screens::hide();
            }
            look::show(r, [
                look::quiet("Scan the code on the POS after you pay, and the receipt is kept here."),
                look::scan("Keep a receipt", post("/orders/receipts", Value::Null).done("Receipt kept").go("order/{id}")),
            ])
        }
        ("Receipt", "render") => match mine(&asked.id)? {
            Some(order) if words(&order["channel"]) == "pos" => look::show(r, [look::code(&asked.id, "Show this at the POS to bring something back.")]),
            _ => screens::hide(),
        },
        ("Order", "render") => {
            let Some(order) = mine(&asked.id)? else {
                return look::show_titled(r, "Order", [look::nothing("box", "We could not find that order", "It may belong to another account."), look::link("Your orders", to("orders", &[]))]);
            };
            let (status, history) = (words(&order["status"]), list(&order["history"]));
            let placed = line([text("Placed "), time(int(&history[0]["at"]), Format::Date)]).style(style! { text_style: Caption, color: "soft" });
            let mut panel = vec![column([placed, look::title(number(&order))]).style(style! { gap: 4 }), state(&order)];
            let flow: Vec<String> = list(&call("orders", "flow", json!([order["fulfillment"]["method"]]))?).iter().map(words).collect();
            if flow.len() > 1 {
                let at = flow.iter().position(|step| *step == status);
                panel.push(look::steps(flow.iter().enumerate().map(|(i, step)| {
                    let note = history.iter().find(|h| words(&h["status"]) == *step).map_or(text(""), |h| {
                        let said = words(&h["note"]);
                        if said.is_empty() { day(&h["at"]) } else { line([day(&h["at"]), text(format!(" · {said}"))]) }
                    });
                    // What has happened is done; what has not is still to come.
                    (says(step), note, at.is_some_and(|at| i <= at))
                })));
            }
            panel.extend(history.iter().map(|h| &h["event"]).filter(|event| words(&event["type"]) == "return").map(|event| {
                let so = if event["owed"] == true { "on its way back to you" } else { "refunded" };
                look::notice("good", line([text(format!("{} × {} returned · ", int(&event["quantity"]), words(&event["name"]))), look::cents(int(&event["refunded"])), text(format!(" {so}"))]))
            }));
            let lines = list(&order["lines"]);
            let entries = lines.iter().map(|l| {
                let (sku, name) = (words(&l["sku"]), words(&l["name"]));
                let each = [text(format!("Quantity {} · ", int(&l["quantity"]))), look::cents(int(&l["unitPrice"])), text(" each")];
                let about = [text(name.as_str()).style(style! { font_weight: 600 }), line(each).style(style! { text_style: Caption, color: "soft" })];
                look::entry(&l["picture"], about, [look::cents(int(&l["amount"])).style(style! { font_weight: 600 })]).press(to("product", &[("sku", &sku)])).label(name).key(sku)
            });
            panel.push(column(entries.collect::<Vec<_>>()).style(style! { gap: 16 }));
            look::show_titled(r, number(&order), panel)
        }
        ("Total", "render") => {
            let Some(order) = mine(&asked.id)? else { return screens::hide() };
            let totals = &order["totals"];
            let mut sums = vec![];
            if !totals["subtotal"].is_null() {
                sums.push(look::sum("Subtotal", int(&totals["subtotal"]), ""));
            }
            sums.extend(list(&totals["discounts"]).iter().map(|less| look::sum(words(&less["label"]), -int(&less["amount"]), "")));
            if int(&totals["tax"]) > 0 {
                sums.push(look::sum("Tax", int(&totals["tax"]), ""));
            }
            match (words(&order["fulfillment"]["label"]).as_str(), int(&totals["fulfillment"])) {
                // (Bought in a store, and taken along.)
                ("", _) => {}
                (got, 0) => sums.push(look::detail(got, "Free")),
                (got, cost) => sums.push(look::sum(got, cost, "")),
            }
            sums.push(look::total("Total", int(&totals["total"])));
            look::show(r, [column(sums).style(style! { gap: 10 })])
        }
        _ => unknown(r),
    }
}
