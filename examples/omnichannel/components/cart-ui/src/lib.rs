//! The bag's face in the shop. The cart team's component.
//!
//! The button that puts a product in the bag, the bag's screen and its entry in the top bar
//! with how many it holds. The bag is whoever is looking's: the host says who that is, and
//! the id it gives is the bag's id. When a visitor signs in, this component hears of it from
//! the login team's component and has the cart move their bag to the account.
use appd::{blocks::{text, *}, screens::{to, Panel, Way}, text as words, *};

component!(handle);

const SHOP: screens::Face = screens::Face { shell: "shop.ui", team: "Cart" };

fn bag(me: &str) -> Result {
    call("cart", "get", json!([me]))
}

fn handle(r: &Request) -> Result {
    let asked = screens::Asked::of(r.arg(0));
    let Some(me) = subject() else {
        // Nothing here is for nobody: activation and the sign-in notice are the exceptions.
        return match r.target() {
            ("activate", _) => activate(),
            _ => screens::hide(),
        };
    };
    let items = format!("/carts/{me}/items");
    match r.target() {
        ("activate", _) => activate(),
        // The login team's component says a visitor is now an account.
        ("Adopt", "signedIn") => call("cart", "adopt", json!([r.arg(0)["from"], r.arg(0)["to"]])),
        ("Badge", "badge") => {
            let count: i64 = list(&bag(&me)?["lines"]).iter().map(|l| int(&l["quantity"])).sum();
            Ok(if count > 0 { json!({ "badge": count }) } else { json!({}) })
        }
        ("Add", "render") => {
            let Some(product) = found(call("catalog", "find", json!([asked.id])))? else { return screens::hide() };
            let name = words(&product["name"]);
            let mut blocks = vec![look::button("Add to bag", post(items, json!({ "sku": product["sku"] })).done("Added to your bag")).label(format!("Add {name} to bag"))];
            if let Some(line) = list(&bag(&me)?["lines"]).iter().find(|l| l["sku"] == product["sku"]) {
                blocks.push(look::quiet(format!("{} in your bag", int(&line["quantity"]))));
            }
            look::show(r, blocks)
        }
        ("Bag", "render") => {
            let bag = bag(&me)?;
            let lines = list(&bag["lines"]);
            if lines.is_empty() {
                return look::show_titled(r, "Your bag", [
                    look::nothing("bag", "Your bag is empty", "When you find something you like, it will wait for you here."),
                    look::link("Start shopping", to("shop", &[])),
                ]);
            }
            let entries: Vec<Block> = lines.iter().map(|l| {
                let (sku, name, quantity) = (words(&l["sku"]), words(&l["name"]), int(&l["quantity"]));
                let (at, page) = (format!("{items}/{sku}"), to("product", &[("sku", &sku)]));
                let put = |quantity: i64| send("PUT", &at, json!({ "quantity": quantity }));
                let about = [
                    text(name.as_str()).style(style! { font_weight: 600 }),
                    line([look::cents(int(&l["unitPrice"])), text(" each")]).style(style! { text_style: Caption, color: "soft" }),
                    look::count(quantity, name.as_str(), put(quantity - 1), put(quantity + 1)),
                ];
                let end = [look::cents(int(&l["amount"])).style(style! { font_weight: 600 }), look::aside("Remove", send("DELETE", &at, Value::Null)).label(format!("Remove {name}"))];
                look::entry(&l["picture"], about, end).press(page).label(name).key(sku)
            }).collect();
            look::show_titled(r, "Your bag", [column(entries).style(style! { gap: 16 })])
        }
        ("Summary", "render") => {
            let bag = bag(&me)?;
            if list(&bag["lines"]).is_empty() {
                return screens::hide();
            }
            let totals = &bag["totals"];
            let sum = |label: &str, of: &Value| look::sum(label, int(of), "");
            let mut sums = vec![sum("Subtotal", &totals["subtotal"])];
            sums.extend(list(&totals["discounts"]).iter().map(|less| look::sum(words(&less["label"]), -int(&less["amount"]), words(&less["by"]))));
            if int(&totals["tax"]) > 0 {
                sums.push(sum("Tax", &totals["tax"]));
            }
            sums.push(look::total("Total", int(&totals["total"])));
            look::show(r, [
                column(sums).style(style! { gap: 10 }),
                look::button("Check out", to("checkout", &[])),
                look::quiet("Delivery or free store pickup, chosen at checkout."),
            ])
        }
        _ => unknown(r),
    }
}

fn activate() -> Result {
    SHOP.screen("bag", "Your bag")?;
    SHOP.nav(Way::new("bag").label("Bag").to("bag").icon("bag").order(90).entrypoint("Badge").alike())?;
    SHOP.panel(Panel::new("add-to-bag").screen("product").entrypoint("Add").slot("side").order(20))?;
    SHOP.panel(Panel::new("bag").screen("bag").entrypoint("Bag").title("Your bag"))?;
    SHOP.panel(Panel::new("bag-summary").screen("bag").entrypoint("Summary").title("Summary").slot("side"))?;
    register("identity", "on-sign-in", "bag", Value::Null, Some("Adopt"))?;
    Ok(Value::Null)
}
