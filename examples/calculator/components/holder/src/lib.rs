//! Nobody signs in to a calculator: whoever holds the phone is who uses it.
use appd::*;

component!(handle);

fn handle(r: &Request) -> Result {
    match r.target() {
        ("Who", "resolve") => Ok(json!({ "subject": "holder" })),
        _ => unknown(r),
    }
}
