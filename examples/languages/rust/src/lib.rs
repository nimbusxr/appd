//! A component in Rust, with the SDK.
use appd::*;

component!(handle);

fn handle(r: &Request) -> Result {
    match r.target() {
        ("entity:tally", method) => {
            let mut n = state::get("n").map_or(0, |n| int(&n));
            if method == "add" {
                n += 1;
                state::put("n", &json!(n));
            }
            Ok(json!(n))
        }
        ("Add", _) => tally(r, "add", 201),
        ("Get", _) => tally(r, "get", 200),
        _ => unknown(r),
    }
}

fn tally(r: &Request, method: &str, status: u16) -> Result {
    let id = r.http().param("id");
    let count = entity("tally", &id, method, json!([]))?;
    log(format!("{method} {id}"));
    respond(status, json!({ "language": "rust", "id": id, "count": count, "at": now() }))
}
