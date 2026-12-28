//! Who has which book.
use appd::*;
component!(handle);

fn handle(r: &Request) -> Result {
    match r.target() {
        // POST /loans
        ("Lend", _) => {
            let (book, to) = (r.http().text("book")?, r.http().text("to")?);
            for rule in entries("loans", "rule")? {
                invoke_entry("loans", &rule, "may", json!([book, to]))?;
            }
            created(entity("loan", &book, "lend", json!([to]))?)
        }
        // GET /loans/:book
        ("Look", _) => ok(entity("loan", &r.http().param("book"), "look", json!([]))?),
        // What one loan does. Each is an object with a storage of its own.
        ("entity:loan", "lend") => {
            state::put("to", r.arg(0));
            Ok(json!({ "book": r.id, "to": r.arg(0) }))
        }
        ("entity:loan", "look") => Ok(json!({ "book": r.id, "to": state::get("to") })),
        _ => unknown(r),
    }
}
