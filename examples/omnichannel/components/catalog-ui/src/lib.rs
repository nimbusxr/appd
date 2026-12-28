//! The catalog's face in the shop. The catalog team's component.
//!
//! It puts the range on the shop's screens: the departments under the top bar, the home
//! screen's tiles and picks, a department, a product's pictures and what there is to say about
//! it. What each thing costs today it asks pricing; it never does that sum itself. Buying,
//! stock and where a thing is in a store are other teams' panels on the same screens.
use appd::{blocks::{column, Block, Press}, screens::{to, Panel, Room}, text as words, *};
use look::Card;

component!(handle);

const SHOP: screens::Face = screens::Face { shell: "shop.ui", team: "Catalog" };

/// One to choose from: a product, or a department.
fn card(of: &Value, press: impl Into<Press>) -> Card {
    Card { picture: of["picture"].clone(), name: words(&of["name"]), note: words(&of["blurb"]), press: press.into(), ..Card::default() }
}

/// Products, each with what it costs today.
fn products(all: Vec<Value>) -> Result<Block> {
    let prices = list(&call("pricing", "prices", json!([all]))?);
    Ok(look::cards(all.iter().zip(prices).map(|(product, price)| Card {
        price: Some((int(&price["now"]), price["was"].as_i64())),
        flag: words(&price["label"]),
        ..card(product, to("product", &[("sku", &words(&product["sku"]))]))
    })))
}

fn handle(r: &Request) -> Result {
    let asked = screens::Asked::of(r.arg(0));
    match r.target() {
        ("activate", _) => {
            // The Catalog team's screens: the shop's front, everything, a department, a product.
            SHOP.screen("home", "")?;
            SHOP.screen("shop", "Everything")?;
            SHOP.screen("department/:id", "")?;
            // What the teams say about one product reads as one column.
            SHOP.screen_with("product/:sku", "", Room { gap: 20, padding: 24 })?;
            SHOP.panel(Panel::new("departments").screen("*").entrypoint("Departments").title("Departments").slot("strip"))?;
            SHOP.panel(Panel::new("departments-tiles").screen("home").entrypoint("Tiles").title("Shop by department").order(20))?;
            SHOP.panel(Panel::new("picks").screen("home").entrypoint("Picks").title("Popular right now").order(30))?;
            SHOP.panel(Panel::new("everything").screen("shop").entrypoint("Everything").title("Everything"))?;
            SHOP.panel(Panel::new("department").screen("department").entrypoint("Department"))?;
            SHOP.panel(Panel::new("pictures").screen("product").entrypoint("Pictures"))?;
            SHOP.panel(Panel::new("product").screen("product").entrypoint("Product").slot("side"))?;
            SHOP.panel(Panel::new("about").screen("product").entrypoint("About").slot("side").order(60))?;
            SHOP.tool("find_product", "Find products in Hartwell's range by what they are: walking boots, a backpack. Answers each product's SKU, name, price in cents and department.", "GET", "/products",
                json!({ "type": "object", "properties": { "q": { "type": "string", "description": "Words that are in the product's name, department or description", "minLength": 1, "maxLength": 100 } }, "required": ["q"] }), false)?;
            Ok(Value::Null)
        }
        ("Departments", "render") => {
            let departments = list(&call("catalog", "departments", json!([]))?);
            let all = ("Shop all".to_string(), asked.screen == "shop", to("shop", &[]).into());
            look::show(r, [look::links([all].into_iter().chain(departments.iter().map(|d| {
                let id = words(&d["id"]);
                (words(&d["name"]), asked.screen == "department" && asked.id == id, to("department", &[("id", &id)]).into())
            })))])
        }
        ("Tiles", "render") => {
            let departments = list(&call("catalog", "departments", json!([]))?);
            if departments.is_empty() { screens::hide() } else { look::show(r, [look::tiles(departments.iter().map(|d| card(d, to("department", &[("id", &words(&d["id"]))]))))]) }
        }
        ("Picks", "render") => {
            // One from each department in turn, so the picks show the range.
            let all = list(&call("catalog", "list", json!([]))?);
            let departments: Vec<String> = list(&call("catalog", "departments", json!([]))?).iter().map(|d| words(&d["id"])).collect();
            let mut picks = Vec::new();
            for round in 0..2 {
                for department in &departments {
                    if let Some(p) = all.iter().filter(|p| words(&p["department"]) == *department).nth(round) {
                        picks.push(p.clone());
                    }
                }
            }
            if picks.is_empty() {
                picks = all.into_iter().take(8).collect();
            }
            look::show(r, [products(picks)?])
        }
        ("Everything", "render") => look::show_titled(r, "Shop all", [products(list(&call("catalog", "list", json!([]))?))?]),
        ("Department", "render") => {
            let Some(department) = list(&call("catalog", "departments", json!([]))?).into_iter().find(|d| words(&d["id"]) == asked.id) else {
                return look::show(r, [look::nothing("grid", "We could not find that department", "Try one of the departments above.")]);
            };
            let inside: Vec<Value> = list(&call("catalog", "list", json!([]))?).into_iter().filter(|p| words(&p["department"]) == asked.id).collect();
            let name = words(&department["name"]);
            look::show_titled(r, &name, [column([look::eyebrow(words(&department["blurb"])), look::title(name.as_str())]).style(style! { gap: 8 }), products(inside)?])
        }
        ("Pictures", "render") => match call("catalog", "find", json!([asked.id])) {
            Ok(product) => look::show(r, [look::photo(&product["picture"])]),
            Err(_) => look::show(r, [look::nothing("grid", "We could not find that", "It may have sold through. Have a look at what is new.")]),
        },
        ("Product", "render") => {
            let Some(product) = found(call("catalog", "find", json!([asked.id])))? else { return screens::hide() };
            let price = call("pricing", "price", json!([product]))?;
            let department = list(&call("catalog", "departments", json!([]))?).into_iter().find(|d| d["id"] == product["department"]).map(|d| words(&d["name"])).unwrap_or_default();
            let name = words(&product["name"]);
            look::show_titled(r, &name, [column([
                look::eyebrow(department),
                look::title(name.as_str()),
                look::price(int(&price["now"]), price["was"].as_i64(), words(&price["label"])),
                look::quiet(words(&product["blurb"])),
            ]).style(style! { gap: 8 })])
        }
        ("About", "render") => {
            let Some(product) = found(call("catalog", "find", json!([asked.id])))? else { return screens::hide() };
            let facts: Vec<String> = list(&product["features"]).iter().map(words).collect();
            look::show(r, [look::words(words(&product["description"])), look::facts(&facts)])
        }
        _ => unknown(r),
    }
}
