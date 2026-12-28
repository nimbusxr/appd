//! Checkout's face in the shop. The checkout team's component.
//!
//! The ways to get an order are whatever is registered with checkout when the screen is
//! drawn: shipping, and a store's pickup while that store offers it. This component lists
//! them and knows none of them. Its button sends the chosen way, the chosen payment (the
//! payments team's panel, by name) and who the order is for.
use appd::screens::{chosen, to, Panel};
use appd::{blocks::{column, line, post, text, TextStyle::Caption}, text as words, *};

component!(handle);

const SHOP: screens::Face = screens::Face { shell: "shop.ui", team: "Checkout" };

fn handle(r: &Request) -> Result {
    let Some(me) = subject() else {
        return match r.target() {
            ("activate", _) => activate(),
            _ => screens::hide(),
        };
    };
    let visitor = me.starts_with("vis_");
    match r.target() {
        ("activate", _) => activate(),
        ("Delivery", "render") => {
            let bag = call("cart", "get", json!([me]))?;
            if list(&bag["lines"]).is_empty() {
                return look::show_titled(r, "Checkout", [look::nothing("bag", "There is nothing to check out", "Your bag is empty."), look::link("Start shopping", to("shop", &[]))]);
            }
            if visitor {
                let on = [("then", "checkout")];
                return look::show_titled(r, "Checkout", [
                    look::notice("info", text("Sign in to check out. Your bag comes with you.")),
                    look::button("Sign in to check out", to("account", &on)),
                    look::link("New here? Create an account", to("join", &on)),
                ]);
            }
            let options = list(&call("checkout", "options", json!([]))?);
            if options.is_empty() {
                return look::show_titled(r, "Checkout", [look::notice("warn", text("We cannot take orders right now. Your bag is safe; please try again shortly."))]);
            }
            let options = options.iter().map(|o| {
                let cost = if int(&o["cost"]) == 0 { text("Free") } else { look::cents(int(&o["cost"])) };
                let note = words(&o["note"]);
                (words(&o["method"]), words(&o["label"]), if note.is_empty() { cost } else { line([cost, text(format!(" · {note}"))]) })
            });
            look::show_titled(r, "Checkout", [look::options("fulfillment", "How would you like to get it?", options)])
        }
        ("Summary", "render") => {
            let bag = call("cart", "get", json!([me]))?;
            let lines = list(&bag["lines"]);
            if lines.is_empty() {
                return screens::hide();
            }
            let entries = lines.iter().map(|l| {
                let about = [text(words(&l["name"])).style(style! { font_weight: 600 }), text(format!("Quantity {}", int(&l["quantity"]))).style(style! { text_style: Caption, color: "soft" })];
                look::entry(&l["picture"], about, [look::cents(int(&l["amount"])).style(style! { font_weight: 600 })]).key(words(&l["sku"]))
            });
            let totals = &bag["totals"];
            let mut sums = vec![look::sum("Subtotal", int(&totals["subtotal"]), "")];
            sums.extend(list(&totals["discounts"]).iter().map(|less| look::sum(words(&less["label"]), -int(&less["amount"]), words(&less["by"]))));
            if int(&totals["tax"]) > 0 {
                sums.push(look::sum("Tax", int(&totals["tax"]), ""));
            }
            sums.push(look::total("Total before delivery", int(&totals["total"])));
            let mut panel = vec![column(entries.collect::<Vec<_>>()).style(style! { gap: 16 }), column(sums).style(style! { gap: 10 })];
            if !visitor {
                let who = call("identity", "profile", json!([me]))?;
                let order = json!({
                    "fulfillment": chosen("delivery/fulfillment"),
                    "customer": { "name": who["name"], "email": who["login"] },
                    "payment": { "method": "card", "token": chosen("payment/method") },
                });
                panel.push(look::button("Place order", post(format!("/checkout/{me}"), order).done("Thank you. Your order is placed.").go("order/{id}")));
            }
            look::show(r, panel)
        }
        _ => unknown(r),
    }
}

fn activate() -> Result {
    SHOP.screen("checkout", "Checkout")?;
    SHOP.panel(Panel::new("delivery").screen("checkout").entrypoint("Delivery").title("Delivery"))?;
    SHOP.panel(Panel::new("summary").screen("checkout").entrypoint("Summary").title("Your order").slot("side"))?;
    Ok(Value::Null)
}
