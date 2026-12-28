//! A shopper's wishlist: the products they want, kept in the entity wishlist/{id}.
//!
//! Nothing plugs into a wishlist, so it can run in more than one version at once, each for part
//! of the traffic, all on the same stored wishlists.
//!
//!   1.0.0  the list.
//!   1.1.0  (feature "sharing") also counts the items, and adds a route to share a wishlist. The
//!          route is marked as an offer in the manifest: only the shoppers this version is
//!          offered to can reach it. It stores what 1.0.0 stores, so the two run side by side.
//!   2.0.0  (feature "notes") keeps a note with each item: schema 2. It reads schema 1, but 1.x
//!          does not read schema 2, so the runtime refuses to run it beside either of them.
use appd::*;

component!(handle);

const NOTES: bool = cfg!(feature = "notes");
const SHARING: bool = NOTES || cfg!(feature = "sharing");

/// An item is a SKU in schema 1, and a SKU with a note in schema 2.
fn sku_of(item: &Value) -> String {
    if item.is_object() { text(&item["sku"]) } else { text(item) }
}

fn on_entity(r: &Request) -> Result {
    let mut items = state::get("items").map(|v| list(&v)).unwrap_or_default();
    match r.method.as_str() {
        "items" => {}
        "add" => {
            let sku = text(r.arg(0));
            if !items.iter().any(|item| sku_of(item) == sku) {
                items.push(if NOTES { json!({ "sku": sku, "note": r.arg(1) }) } else { json!(sku) });
                state::put("items", &json!(items));
            }
        }
        "share" if SHARING => state::put("shared", &json!(true)),
        _ => return unknown(r),
    }
    Ok(json!({ "items": items, "shared": state::get("shared").is_some() }))
}

/// The wishlist as its owner sees it: each item with the product's current name.
fn view(id: &str, stored: Value) -> Result {
    let mut items = Vec::new();
    for item in list(&stored["items"]) {
        let product = call("catalog", "get", json!([sku_of(&item)]))?;
        let mut line = json!({ "sku": product["sku"], "name": product["name"] });
        if NOTES {
            line["note"] = item["note"].clone();
        }
        items.push(line);
    }
    let mut out = json!({ "id": id, "items": items });
    if SHARING {
        out["count"] = json!(list(&out["items"]).len());
        out["shared"] = stored["shared"].clone();
    }
    Ok(out)
}

fn handle(r: &Request) -> Result {
    match r.target() {
        ("entity:wishlist", _) => on_entity(r),
        ("GetWishlist", _) => {
            let id = r.http().param("id");
            ok(view(&id, entity("wishlist", &id, "items", json!([]))?)?)
        }
        ("AddItem", _) => {
            let h = r.http();
            let product = call("catalog", "get", json!([h.body["sku"]]))?;
            let id = h.param("id");
            created(view(&id, entity("wishlist", &id, "add", json!([product["sku"], h.body["note"]]))?)?)
        }
        ("Share", _) if SHARING => {
            let id = r.http().param("id");
            ok(view(&id, entity("wishlist", &id, "share", json!([]))?)?)
        }
        _ => unknown(r),
    }
}
