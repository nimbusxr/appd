//! Who has which book, and who waits for one.
use appd::*;
mod told;
component!(handle);

fn handle(r: &Request) -> Result {
    let book = r.http().param("book");
    match r.target() {
        // GET /loans/:book/live: an answer that goes on.
        ("Follow", _) => {
            let now = entity("loan", &book, "look", json!([]))?.to_string();
            let news = if now == r.http().follows { String::new() } else { format!("data: {now}\n\n") };
            going_on("text/event-stream", news, now)
        }
        ("Lend", _) => {
            let (book, to) = (r.http().text("book")?, r.http().text("to")?);
            created(entity("loan", &book, "lend", json!([to]))?)
        }
        ("Look", _) => ok(entity("loan", &book, "look", json!([]))?),
        ("Return", _) => ok(entity("loan", &book, "end", json!([]))?),
        ("entity:loan", "lend") => {
            state::put("to", r.arg(0));
            Ok(json!({ "book": r.id, "to": r.arg(0) }))
        }
        ("entity:loan", "end") => {
            state::delete("to");
            Ok(json!({ "book": r.id, "to": null }))
        }
        ("entity:loan", "look") => Ok(told::told(&r.id, state::get("to"))),
        _ => unknown(r),
    }
}
