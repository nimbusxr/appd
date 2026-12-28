//! Takes its time: registers one effect, waits, registers another. Gives a test a window in
//! which an activation is half done.
use appd::*;

component!(handle);

fn handle(r: &Request) -> Result {
    match r.target() {
        ("activate", _) => {
            register("pricing", "adjustment", "slow-first", json!({ "label": "First", "percentOff": 1 }), None)?;
            sleep(if config()["ms"].is_null() { 2500 } else { int(&config()["ms"]) as u64 });
            register("pricing", "adjustment", "slow-second", json!({ "label": "Second", "percentOff": 1 }), None)?;
            Ok(Value::Null)
        }
        ("Hello", _) => ok(json!({ "hello": "eventually" })),
        _ => unknown(r),
    }
}
