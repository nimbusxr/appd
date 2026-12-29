//! Tickets with a number, as at a counter: each takes the next one of a sequence, says it on the board, and makes a record of that name,
//! which is refused where there is one already. On a ticket stands what the composition says at the time (`says`). It waits where it is
//! asked to: once the number is on the board (`before`), and once the record is made (`after`), in milliseconds. So a test has a window
//! in which a request is that far.
use appd::*;

component!(handle);

fn handle(r: &Request) -> Result {
    match r.target() {
        ("entity:ticket", "make") => {
            if state::get("ticket").is_some() {
                return refuse(409, format!("ticket {} already exists", r.id));
            }
            state::put("ticket", r.arg(0));
            Ok(r.arg(0).clone())
        }
        ("entity:ticket", "get") => state::get("ticket").ok_or_else(|| Error::status(404, "no such ticket")),
        ("entity:board", "show") => {
            state::put("last", r.arg(0));
            Ok(Value::Null)
        }
        ("entity:board", "wipe") => {
            state::put("last", &Value::Null);
            Ok(Value::Null)
        }
        ("entity:board", "get") => Ok(json!({ "last": state::get("last") })),
        ("Give", _) => {
            let id = format!("T-{}", sequence("tickets")?);
            entity("board", "counter", "show", json!([id]))?;
            undo("Wipe", "wipe", json!([]))?;
            sleep(int(&r.http().body["before"]) as u64);
            let made = entity("ticket", &id, "make", json!([{ "id": id, "says": config()["says"] }]))?;
            sleep(int(&r.http().body["after"]) as u64);
            created(made)
        }
        ("Wipe", _) => entity("board", "counter", "wipe", json!([])),
        ("Look", _) => ok(entity("ticket", &text(&r.http().params["id"]), "get", json!([]))?),
        ("Board", _) => ok(entity("board", "counter", "get", json!([]))?),
        _ => unknown(r),
    }
}
