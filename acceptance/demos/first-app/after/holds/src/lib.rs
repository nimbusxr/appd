//! Keeps a book for somebody.
use appd::*;
component!(handle);

fn handle(r: &Request) -> Result {
    match r.target() {
        // When it starts: "ask me before you lend a book".
        ("activate", _) => register("loans", "rule", "held", json!({}), Some("Rule")).map(Value::from),
        // `loans` asks: may this book go to this person?
        ("Rule", "may") => match entity("hold", &text(r.arg(0)), "look", json!([]))? {
            who if who.is_null() || who == *r.arg(1) => Ok(Value::Null),
            who => refuse(409, format!("kept for {}", text(&who))),
        },
        // POST /holds
        ("Hold", _) => {
            let (book, who) = (r.http().text("book")?, r.http().text("for")?);
            created(entity("hold", &book, "keep", json!([who]))?)
        }
        // What one hold does.
        ("entity:hold", "keep") => {
            state::put("for", r.arg(0));
            Ok(json!({ "book": r.id, "for": r.arg(0) }))
        }
        ("entity:hold", "look") => Ok(state::get("for").unwrap_or(Value::Null)),
        _ => unknown(r),
    }
}
