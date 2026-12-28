//! A stock check, on the staff's handhelds and the POS. The inventory team's component.
//!
//! Scan anything, and see how many this store has: the store's own count, which the store's
//! devices keep between them when nothing else can be reached.
use appd::*;
use appd::screens::{Panel, Way};

component!(handle);

const SHELLS: [screens::Face; 2] = [screens::Face { shell: "handheld.ui", team: "Inventory" }, screens::Face { shell: "register.ui", team: "Inventory" }];

fn handle(r: &Request) -> Result {
    let asked = screens::Asked::of(r.arg(0));
    match r.target() {
        ("activate", _) => {
            for shell in SHELLS {
                shell.screen("stock-check", "Stock")?;
                shell.screen("stock/:sku", "")?;
                shell.nav(Way::new("stock").label("Stock").to("stock-check").icon("box").order(30))?;
                shell.panel(Panel::new("stock-check").screen("stock-check").entrypoint("Check").title("Stock"))?;
                shell.panel(Panel::new("stock").screen("stock").entrypoint("Stock"))?;
            }
            Ok(Value::Null)
        }
        ("Check", "render") => screens::show(vec![pieces::scan_to("Check stock", "stock/{code}")]),
        ("Stock", "render") => {
            let Ok(product) = call("catalog", "find", json!([asked.id])) else {
                return screens::show(vec![pieces::empty("tag", "Nothing we sell has that code", ""), pieces::link("Check another", "stock-check")]);
            };
            let level = call("inventory", "level", json!([scope(), product["sku"]]))?;
            let mut blocks = vec![pieces::eyebrow("Stock in this store"), pieces::title(text(&product["name"])), pieces::notice("info", format!("{} on hand", int(&level["onHand"])))];
            if int(&level["reserved"]) > 0 {
                blocks.push(pieces::quiet(format!("{} of them set aside for orders", int(&level["reserved"]))));
            }
            blocks.push(screens::with(pieces::scan_to("Check another", "stock/{code}"), "style", json!("plain")));
            screens::show_titled(text(&product["name"]), blocks)
        }
        _ => unknown(r),
    }
}
