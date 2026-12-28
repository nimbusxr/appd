//! Passes a letter from desk to desk, in the order that is written on it: `{ "id": "a", "by": ["anna", "ben"] }`. A desk notes
//! that it has the letter, hands it on to the next, and waits until all the desks after it have it too. So one that
//! comes back to a desk it is still on goes round in a circle, and two that go opposite ways cross. With `ms` each
//! desk waits that long before it hands the letter on, in which another can be on its way. A `careless` desk does not
//! mind what becomes of the letter after it: it says that all is well.
use appd::*;

component!(handle);

fn handle(r: &Request) -> Result {
    match r.target() {
        ("entity:desk", "take") => {
            let letter = r.arg(0);
            state::put(&text(&letter["id"]), &json!(true));
            if !list(&letter["by"]).is_empty() {
                sleep(int(&letter["ms"]) as u64);
            }
            match hand_on(letter) {
                Err(_) if letter["careless"] == true => Ok(json!("did not mind")),
                said => said,
            }
        }
        ("entity:desk", _) => Ok(state::list("").into_iter().map(|(letter, _)| json!(letter)).collect()),
        ("Send", _) => created(hand_on(&r.http().body)?),
        // The same for somebody who only looks: `?id=a&by=anna,ben`.
        ("Follow", _) => {
            let q = &r.http().query;
            ok(hand_on(&json!({ "id": q["id"], "by": text(&q["by"]).split(',').collect::<Vec<_>>(), "ms": text(&q["ms"]).parse().unwrap_or(0) }))?)
        }
        ("Desk", _) => ok(json!({ "has": entity("desk", &r.http().param("desk"), "has", json!([]))? })),
        _ => unknown(r),
    }
}

/// To the next desk that is written on the letter, with those after it. Whoever has none after them is the last.
fn hand_on(letter: &Value) -> Result {
    let by = list(&letter["by"]);
    let Some((next, after)) = by.split_first() else { return Ok(json!("arrived")) };
    let mut on = letter.clone();
    on["by"] = json!(after);
    entity("desk", &text(next), "take", json!([on]))
}
