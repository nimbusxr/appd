//! Fails on purpose: its activation registers two effects with two different providers and
//! then raises.
use appd::*;

component!(handle);

fn handle(r: &Request) -> Result {
    match r.target() {
        ("activate", _) => {
            register("pricing", "adjustment", "faulty-promotion", json!({ "label": "Never applied", "percentOff": 50 }), None)?;
            register("checkout", "fulfillment-method", "faulty-delivery", json!({ "label": "Never offered", "kind": "drone" }), Some("Faulty"))?;
            Err(Error::new("could not reach the drone fleet"))
        }
        ("Hello", _) => ok(json!({ "hello": "from a component that never activates" })),
        _ => unknown(r),
    }
}
