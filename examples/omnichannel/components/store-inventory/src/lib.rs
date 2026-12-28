//! Store inventory: one store's window onto the shared inventory. The stock itself is the same
//! authoritative entity the online channel uses; this component only fixes the location to the
//! store it runs in (its scope) and adds what a shop floor does: receive, take, put back.
use appd::*;

component!(handle);

fn adjust(sku: &Value, delta: i64) -> Result {
    call("inventory", "adjust", json!([scope(), sku, delta]))
}

fn handle(r: &Request) -> Result {
    match r.target() {
        ("StoreInventory", "level") => call("inventory", "level", json!([scope(), r.arg(0)])),
        ("StoreInventory", "take") => adjust(r.arg(0), -int(r.arg(1))),
        ("StoreInventory", "restock") => adjust(r.arg(0), int(r.arg(1))),
        ("Level", _) => {
            let mut level = call("inventory", "level", json!([scope(), r.http().param("sku")]))?;
            level["location"] = json!(scope());
            ok(level)
        }
        ("Receive", _) => {
            let h = r.http();
            let quantity = int(&h.body["quantity"]);
            if quantity < 1 {
                return refuse(422, "quantity must be at least 1");
            }
            ok(adjust(&json!(h.param("sku")), quantity)?)
        }
        _ => unknown(r),
    }
}
