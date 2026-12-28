//! Whether there is any. The inventory team's component.
//!
//! One line on a product's screen: what the warehouse that ships online orders has of it now.
//! It reads the count where it is kept, so the line changes as the last ones sell.
use appd::{blocks::text, screens::Panel, *};

component!(handle);

const SHOP: screens::Face = screens::Face { shell: "shop.ui", team: "Inventory" };

fn handle(r: &Request) -> Result {
    match r.target() {
        ("activate", _) => {
            SHOP.panel(Panel::new("availability").screen("product").entrypoint("Availability").slot("side").order(30))?;
            SHOP.tool("store_stock", "How many of a product a store has on its shelves right now (onHand), and how many of those are set aside for orders.", "GET", "/inventory/{store}/{sku}",
                json!({ "type": "object", "properties": {
                    "store": { "type": "string", "description": "The store: store-001 is Hartwell Mission Street", "minLength": 1, "maxLength": 64 },
                    "sku": { "type": "string", "description": "The product's SKU, from find_product", "minLength": 1, "maxLength": 64 },
                }, "required": ["store", "sku"] }), false)?;
            Ok(Value::Null)
        }
        ("Availability", "render") => {
            let asked = screens::Asked::of(r.arg(0));
            let Some(product) = found(call("catalog", "find", json!([asked.id])))? else { return screens::hide() };
            let available = int(&call("inventory", "level", json!(["online", product["sku"]]))?["available"]);
            look::show(r, [match available {
                i64::MIN..=0 => look::notice("warn", text("Sold out online for now")),
                1..=5 => look::notice("warn", text(format!("Only {available} left to ship"))),
                _ => look::notice("good", text("In stock and ready to ship")),
            }])
        }
        _ => unknown(r),
    }
}
