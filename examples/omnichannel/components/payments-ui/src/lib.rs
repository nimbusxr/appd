//! Paying. The payments team's component.
//!
//! At checkout, the choice of what to pay with: the checkout team's button sends whatever is
//! chosen here, and neither knows more of the other than the panel's name. On an order's
//! screen, what was charged and what has gone back, read from the payment itself, so a refund
//! made at a store's POS is on the customer's phone the moment it is made.
//!
//! Configuration: `cards`, the cards on file (`token`, `label`, `note`); two by default, one
//! of which the simulated processor declines.
use appd::screens::Panel;
use appd::{blocks::{column, text}, text as words, *};

component!(handle);

const SHOP: screens::Face = screens::Face { shell: "shop.ui", team: "Payments" };

fn cards() -> Vec<Value> {
    let configured = list(&config()["cards"]);
    if !configured.is_empty() {
        return configured;
    }
    vec![
        json!({ "token": "tok_visa_4242", "label": "Visa ending 4242", "note": "Expires 08/29" }),
        json!({ "token": "tok_decline", "label": "Mastercard ending 0341", "note": "Expires 02/27" }),
    ]
}

fn handle(r: &Request) -> Result {
    let asked = screens::Asked::of(r.arg(0));
    match r.target() {
        ("activate", _) => {
            SHOP.panel(Panel::new("payment").screen("checkout").entrypoint("Method").title("Payment").order(30))?;
            SHOP.panel(Panel::new("paid").screen("order").entrypoint("Paid").title("Payment").slot("side").order(30))?;
            Ok(Value::Null)
        }
        ("Method", "render") => {
            // Someone who has not signed in is asked to, by the login team, before they pay.
            if subject().map_or(true, |me| me.starts_with("vis_")) {
                return screens::hide();
            }
            look::show(r, [
                look::options("method", "Pay with", cards().iter().map(|c| (words(&c["token"]), words(&c["label"]), text(words(&c["note"]))))),
                look::quiet("You are charged when you place the order, and not before."),
            ])
        }
        ("Paid", "render") => {
            let Some(order) = found(call("orders", "get", json!([asked.id])))? else { return screens::hide() };
            if subject().map_or(true, |me| json!(me) != order["customer"]["id"]) || order["payment"]["id"].is_null() {
                return screens::hide();
            }
            let payment = call("payments", "get", json!([order["payment"]["id"]]))?;
            let (amount, refunded) = (int(&payment["amount"]), int(&payment["refunded"]));
            let (paid, back) = if payment["method"] == "cash" { ("Paid in cash", "Refunded in cash") } else { ("Charged to your card", "Refunded to the same card") };
            let mut sums = vec![look::sum(paid, amount, "")];
            if refunded > 0 {
                sums.push(look::sum(back, -refunded, ""));
                sums.push(look::total("You paid", amount - refunded));
            }
            look::show(r, [column(sums).style(style! { gap: 10 })])
        }
        _ => unknown(r),
    }
}
