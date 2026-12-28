//! The POS's face. The register team's component, in a store.
//!
//! A sale on the register's screen: items scanned or tapped into a basket, a total, a way to
//! pay. The basket is a bag like any shopper's: the cart team's component, installed in the
//! store's scope, where it keeps one basket for each register instead of one for each
//! shopper. The ways to pay are whatever is registered with the POS right now. Paying turns
//! the basket into a sale, which the POS itself records.
//!
//! Configuration: `register`, the POS this screen is (by default "pos-1").
use appd::*;
use appd::screens::{Panel, Way};

component!(handle);

const REGISTER: screens::Face = screens::Face { shell: "register.ui", team: "Register" };

fn pos() -> String {
    let id = text(&config()["register"]);
    if id.is_empty() { "pos-1".to_string() } else { id }
}

fn handle(r: &Request) -> Result {
    let pos = pos();
    let items = format!("/carts/{pos}/items");
    match r.target() {
        ("activate", _) => {
            REGISTER.screen("home", "")?;
            REGISTER.nav(Way::new("sale").label("Sale").to("home").icon("tag"))?;
            REGISTER.panel(Panel::new("basket").screen("home").entrypoint("Basket").title("Basket"))?;
            REGISTER.panel(Panel::new("quick-keys").screen("home").entrypoint("Keys").title("Quick keys").order(20))?;
            REGISTER.panel(Panel::new("total").screen("home").entrypoint("Total").title("Total").slot("side"))?;
            Ok(Value::Null)
        }
        ("Basket", "render") => {
            if call("pos", "register", json!([pos]))?["open"] != json!(true) {
                return screens::show_titled("Sale", vec![
                    pieces::notice("info", "This register is closed."),
                    screens::action_then("Open the register", "POST", format!("/registers/{pos}/open"), Value::Null, "The register is open."),
                ]);
            }
            let basket = call("cart", "get", json!([pos]))?;
            let lines = list(&basket["lines"]);
            let mut blocks = vec![screens::with(pieces::scan("Scan an item", "POST", items.clone(), Value::Null), "done", json!("Added {added.name}"))];
            if lines.is_empty() {
                blocks.push(pieces::empty("tag", "Ready for the next customer", "Scan an item, or tap one of the quick keys."));
            } else {
                blocks.push(pieces::items(lines.iter().map(|l| {
                    let (sku, name, quantity) = (text(&l["sku"]), text(&l["name"]), int(&l["quantity"]));
                    let to = format!("{items}/{sku}");
                    let fewer = screens::with(screens::action("−", "PUT", to.clone(), json!({ "quantity": quantity - 1 })), "name", json!(format!("One fewer {name}")));
                    let more = screens::with(screens::action("+", "PUT", to.clone(), json!({ "quantity": quantity + 1 })), "name", json!(format!("One more {name}")));
                    let remove = screens::with(screens::action("Remove", "DELETE", to, Value::Null), "name", json!(format!("Remove {name}")));
                    let mut item = pieces::item(name);
                    item["picture"] = l["picture"].clone();
                    item["note"] = json!(format!("{} each", pieces::money(int(&l["unitPrice"]))));
                    item["value"] = json!(pieces::money(int(&l["amount"])));
                    item["count"] = pieces::count(quantity, fewer, more);
                    item["remove"] = remove["action"].clone();
                    item
                }).collect()));
            }
            screens::show_titled("Sale", blocks)
        }
        ("Keys", "render") => {
            let products: Vec<Value> = list(&call("catalog", "list", json!([]))?).into_iter().take(8).collect();
            let prices = list(&call("pricing", "prices", json!([products]))?);
            screens::show(vec![pieces::cards("keys", products.iter().zip(prices).map(|(p, price)| {
                let name = text(&p["name"]);
                let mut add = screens::action("Add", "POST", items.clone(), json!({ "sku": p["sku"] }));
                add = screens::with(add, "name", json!(format!("Add {name}")));
                let mut card = pieces::card(name);
                card["picture"] = p["picture"].clone();
                card["price"] = pieces::price(int(&price["now"]), price["was"].as_i64());
                card["action"] = add["action"].clone();
                card
            }).collect())])
        }
        ("Total", "render") => {
            let register = call("pos", "register", json!([pos]))?;
            let basket = call("cart", "get", json!([pos]))?;
            let totals = &basket["totals"];
            let mut lines = vec![pieces::line("Subtotal", "", pieces::money(int(&totals["subtotal"])))];
            for discount in list(&totals["discounts"]) {
                let mut line = pieces::line(text(&discount["label"]), "", pieces::money(-int(&discount["amount"])));
                line["by"] = discount["by"].clone();
                lines.push(line);
            }
            if int(&totals["tax"]) > 0 {
                lines.push(pieces::line("Tax", "", pieces::money(int(&totals["tax"]))));
            }
            lines.push(pieces::total("To pay", pieces::money(int(&totals["total"]))));
            let mut blocks = vec![pieces::lines(lines)];
            if !list(&basket["lines"]).is_empty() {
                let tenders: Vec<Value> = entries("pos", "tender")?.iter().map(|t| pieces::option(t.id.clone(), text(&t.data["label"]), "")).collect();
                if tenders.is_empty() {
                    blocks.push(pieces::notice("warn", "This store has no way to take payment installed."));
                } else {
                    blocks.push(pieces::choice("tender", "Paid by", tenders));
                    let mut pay = screens::action_then("Take payment", "POST", format!("/pos/{pos}/pay"), json!({ "tender": screens::chosen("tender") }), "Sale complete.");
                    pay = screens::with(pay, "style", json!("primary wide"));
                    blocks.push(pay);
                }
            }
            blocks.push(pieces::quiet(format!("This shift: {} sales, {}", int(&register["sales"]), pieces::money(int(&register["takings"])))));
            screens::show(blocks)
        }
        // The basket becomes a sale: the POS records it, and the basket is empty again.
        ("Pay", _) => {
            let h = r.http();
            let id = h.param("id");
            let basket = call("cart", "get", json!([id]))?;
            let lines: Vec<Value> = list(&basket["lines"]).iter().map(|l| json!({ "sku": l["sku"], "quantity": l["quantity"] })).collect();
            if lines.is_empty() {
                return refuse(409, "there is nothing in the basket");
            }
            let sale = call("pos", "sale", json!([id, { "lines": lines, "tender": { "type": h.body["tender"], "tendered": basket["totals"]["total"] } }]))?;
            call("cart", "clear", json!([id]))?;
            created(sale)
        }
        _ => unknown(r),
    }
}
