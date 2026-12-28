//! Who has which book, and who has to be reminded.
use appd::*;
component!(handle);

fn handle(r: &Request) -> Result {
    let book = r.http().param("book");
    match r.target() {
        // After a loan was changed.
        ("Remind", _) => {
            let loan = text(&r.arg(0)["id"]);
            match entity("loan", &loan, "left", json!([]))?.as_i64() {
                None => {} // they were reminded
                Some(seconds) if seconds > 0 => again(seconds as u32)?,
                Some(_) => {
                    let to = entity("loan", &loan, "try", json!([]))?;
                    call("letters", "send", json!([to, loan]))?;
                    entity("loan", &loan, "reminded", json!([]))?;
                }
            }
            ok(Value::Null)
        }
        // POST /loans
        ("Lend", _) => {
            let (book, to) = (r.http().text("book")?, r.http().text("to")?);
            created(entity("loan", &book, "lend", json!([to]))?)
        }
        // GET /loans/:book
        ("Look", _) => ok(entity("loan", &book, "look", json!([]))?),
        // GET /loans/:book/live: an answer that goes on.
        ("Follow", _) => {
            let now = entity("loan", &book, "look", json!([]))?.to_string();
            let news = if now == r.http().follows { String::new() } else { format!("data: {now}\n\n") };
            going_on("text/event-stream", news, now)
        }
        // A loan. Here it lasts five seconds.
        ("entity:loan", "lend") => {
            state::put("to", r.arg(0));
            state::put("until", &json!(now() + 5_000));
            Ok(json!({ "book": r.id, "to": r.arg(0) }))
        }
        ("entity:loan", "left") => {
            let left = |until| (int(&until) - now() as i64 + 999) / 1000;
            Ok(json!(state::get("until").filter(|_| state::get("reminded").is_none()).map(left)))
        }
        ("entity:loan", "try") => {
            state::put("tried", &json!(state::get("tried").map_or(0, |n| int(&n)) + 1));
            Ok(json!(state::get("to")))
        }
        ("entity:loan", "reminded") => {
            state::put("reminded", &json!(true));
            Ok(Value::Null)
        }
        ("entity:loan", "look") => {
            let tried = state::get("tried").map_or(0, |n| int(&n));
            Ok(json!({ "to": state::get("to"), "tried": tried, "reminded": state::get("reminded").is_some() }))
        }
        _ => unknown(r),
    }
}
