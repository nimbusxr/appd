//! Writes letters to readers.
use appd::*;
component!(handle);

fn handle(r: &Request) -> Result {
    match r.target() {
        // Somebody asks for a letter: to whom, and about which book?
        ("Letters", "send") => entity("letter", &text(r.arg(0)), "write", json!([r.arg(1)])),
        // GET /letters/:to
        ("Look", _) => ok(entity("letter", &r.http().param("to"), "look", json!([]))?),
        // One reader's last letter.
        ("entity:letter", "write") => {
            state::put("says", &json!(format!("Please bring back {}.", text(r.arg(0)))));
            Ok(Value::Null)
        }
        ("entity:letter", "look") => Ok(json!({ "to": r.id, "says": state::get("says") })),
        _ => unknown(r),
    }
}
