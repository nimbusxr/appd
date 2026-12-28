//! Who has which book, and others hear of it.
use appd::*;
component!(handle);

fn handle(r: &Request) -> Result {
    match r.target() {
        // POST /loans
        ("Lend", _) => {
            let (book, to) = (r.http().text("book")?, r.http().text("to")?);
            let loan = entity("loan", &book, "lend", json!([to]))?;
            event("loan.begun", &book, json!({ "to": to }))?;
            created(loan)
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
