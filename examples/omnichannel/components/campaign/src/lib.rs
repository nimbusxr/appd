//! A campaign: several promotions that come and go as one. It does nothing itself. While it
//! activates it installs one `promotion` per configured entry as a child of its own, so the
//! promotions are installed with it, replaced with it and removed with it. Each child is an
//! ordinary component: it waits for pricing on its own account and owns its own adjustment.
use appd::*;

component!(handle);

fn handle(r: &Request) -> Result {
    match r.target() {
        ("activate", _) => {
            for p in list(&config()["promotions"]) {
                install(&text(&p["name"]), "promotion@1.0.0", json!({ "label": p["label"], "percentOff": p["percentOff"], "minSubtotal": p["minSubtotal"], "department": p["department"] }))?;
            }
            Ok(Value::Null)
        }
        _ => unknown(r),
    }
}
