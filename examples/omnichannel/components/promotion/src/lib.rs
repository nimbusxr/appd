//! A promotion: one price adjustment, described entirely by configuration. Install it as many
//! times as there are promotions; each instance owns its own entry in pricing's table.
use appd::*;

component!(handle);

fn handle(r: &Request) -> Result {
    match r.target() {
        ("activate", _) => {
            let c = config();
            register("pricing", "adjustment", "promotion", json!({ "label": c["label"], "percentOff": c["percentOff"], "minSubtotal": c["minSubtotal"], "department": c["department"] }), None)?;
            Ok(Value::Null)
        }
        _ => unknown(r),
    }
}
