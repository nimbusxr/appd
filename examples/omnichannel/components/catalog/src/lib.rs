//! The catalog: what is for sale. The catalog team's component.
//!
//! It owns the range and nothing else: a product's name, price, department, description,
//! picture and barcode. It keeps no state; its range is its configuration (`products`, and
//! `departments`), or the range it is built with (`range.json`). What a product costs today,
//! whether there is any, and where it is in a store are other teams' answers.
//!
//! A picture is a key in the media store, not an address: the shell knows where pictures are.
use appd::*;
use std::sync::LazyLock;

component!(handle);

/// The range this comes with, read once.
static RANGE: LazyLock<Value> = LazyLock::new(|| parse(include_str!("range.json")));

fn range(of: &str) -> &'static [Value] {
    let configured = items(&config()[of]);
    if !configured.is_empty() || (of == "departments" && !config()["products"].is_null()) {
        return configured;
    }
    items(&RANGE[of])
}
fn items(of: &'static Value) -> &'static [Value] {
    of.as_array().map(Vec::as_slice).unwrap_or_default()
}

fn get(sku: &str) -> Result {
    match range("products").iter().find(|p| text(&p["sku"]) == sku) {
        Some(product) => Ok(product.clone()),
        None => refuse(404, format!("no product \"{sku}\"")),
    }
}

/// A product by what was scanned or typed: its barcode, or its SKU.
fn find(code: &str) -> Result {
    match range("products").iter().find(|p| text(&p["barcode"]) == code || text(&p["sku"]) == code) {
        Some(product) => Ok(product.clone()),
        None => refuse(404, format!("nothing we sell has the code \"{code}\"")),
    }
}

fn handle(r: &Request) -> Result {
    match r.target() {
        ("Catalog", "get") => get(&text(r.arg(0))),
        ("Catalog", "find") => find(&text(r.arg(0))),
        ("Catalog", "list") => Ok(json!(range("products"))),
        ("Catalog", "departments") => Ok(json!(range("departments"))),
        ("ListProducts", _) => {
            let department = text(&r.http().query["department"]);
            // `q`: words, each of which is in the product's name, department or description.
            let words: Vec<String> = text(&r.http().query["q"]).to_lowercase().split_whitespace().map(String::from).collect();
            let products: Vec<&Value> = range("products").iter()
                .filter(|p| department.is_empty() || text(&p["department"]) == department)
                .filter(|p| {
                    let about = format!("{} {} {}", text(&p["name"]), text(&p["department"]), text(&p["description"])).to_lowercase();
                    words.iter().all(|w| about.contains(w.as_str()))
                })
                .collect();
            ok(json!({ "products": products }))
        }
        ("GetProduct", _) => ok(get(&r.http().param("sku"))?),
        ("Departments", _) => ok(json!({ "departments": range("departments") })),
        _ => unknown(r),
    }
}
