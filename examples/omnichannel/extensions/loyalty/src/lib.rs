//! Loyalty: a component the application has never heard of. It is not part of the starting set;
//! it is built, published and installed while the application is running.
use appd::*;

component!(handle);

const PERCENT: i64 = 10;

fn handle(r: &Request) -> Result {
    match r.target() {
        ("activate", _) => {
            register("pricing", "adjustment", "members", json!({ "label": "Member discount", "percentOff": PERCENT }), None)?;
            Ok(Value::Null)
        }
        ("Offers", _) => ok(json!({ "offers": [{ "id": "members", "label": "Member discount", "percentOff": PERCENT }] })),
        _ => unknown(r),
    }
}
