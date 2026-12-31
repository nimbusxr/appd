//! Who has which book. The city's register knows the readers, and a slip is printed for each loan.
use appd::*;
component!(handle);

fn handle(r: &Request) -> Result {
    match r.target() {
        // POST /loans
        ("Lend", _) => {
            let (book, to) = (r.http().text("book")?, r.http().text("to")?);
            let slip = json!({ "book": book, "to": to });
            outside_look("register", "/readers", slip.clone())?;
            let loan = entity("loan", &book, "lend", json!([to]))?;
            undo("Undo", "lend", json!([book]))?;
            outside("printer", "/slips", slip)?;
            created(loan)
        }
        // The lending came to nothing after all.
        ("Undo", "lend") => entity("loan", &text(r.arg(0)), "back", json!([])),
        // What one loan does. Each is an object with a storage of its own.
        ("entity:loan", "lend") => {
            state::put("to", r.arg(0));
            Ok(json!({ "book": r.id, "to": r.arg(0) }))
        }
        ("entity:loan", "back") => {
            state::delete("to");
            Ok(Value::Null)
        }
        _ => unknown(r),
    }
}
