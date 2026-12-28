//! Hands out turns: whoever asks gets the next one, and nobody else gets that. Only somebody who
//! knows of all of them can do it. Gives a test something that goes wrong as soon as two nodes
//! that could have asked each other each decide for themselves. Each turn has a ticket, numbered
//! in order, and a receipt; and a bell is rung for it, which is settled by merge.
use appd::*;

component!(handle);

fn handle(r: &Request) -> Result {
    let taken = || state::get("taken").map(|v| list(&v)).unwrap_or_default();
    match r.target() {
        ("entity:line", "take") => {
            let mut all = taken();
            let turn = json!({ "turn": all.len() + 1, "for": r.arg(0), "ticket": r.arg(1), "receipt": r.arg(2) });
            all.push(turn.clone());
            state::put("taken", &json!(all));
            Ok(turn)
        }
        ("entity:line", _) => Ok(json!(taken())),
        ("entity:bell", method) => {
            let rung = state::get("rung").map(|n| int(&n)).unwrap_or(0) + i64::from(method == "ring");
            if method == "ring" {
                state::put("rung", &json!(rung));
            }
            Ok(json!(rung))
        }
        ("Next", _) => {
            entity("bell", "one", "ring", json!([]))?;
            created(entity("line", "one", "take", json!([r.http().body["for"], sequence("tickets")?, uuid()]))?)
        }
        ("Line", _) => ok(json!({ "taken": entity("line", "one", "all", json!([]))?, "rung": entity("bell", "one", "read", json!([]))? })),
        _ => unknown(r),
    }
}
