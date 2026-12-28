//! A cloakroom, for what becomes of a record (ADR 105). What people leave on a `hook` is there until they take it. What
//! they leave in a `box` is there for as long as its kind says after somebody last left or took something: a few seconds.
//!
//! Somebody who looks may leave and take something as well (`?leave=coat&note=…`, `?take=coat`). What a change did is remembered
//! beside the record for a day, and what a look did is not: so one that a look empties goes at once.
//!
//! Asked for `?by=now`, a record says which version of this looks after it.
//!
//! It breaks down when somebody leaves what its configuration names (`over`), as a version with a fault would; over some of it only
//! once it hangs there (`half`), and then it is taken down again, as it promised. Where nobody can do that, that breaks down too (`stuck`).
use appd::*;

component!(handle);

fn handle(r: &Request) -> Result {
    let all = || Value::Object(state::list("").into_iter().collect());
    let ask = |method: &str, args: Value| entity(&r.http().param("kind"), &r.http().param("id"), method, args);
    match r.target() {
        ("entity:hook" | "entity:box", "by") => Ok(info()["artifact"].clone()),
        ("entity:hook" | "entity:box", method) => {
            let thing = text(r.arg(0));
            match method {
                "leave" => state::put(&thing, r.arg(1)),
                "take" => state::delete(&thing),
                _ => {}
            }
            Ok(all())
        }
        ("Look", _) if !r.http().query["by"].is_null() => ok(json!({ "by": ask("by", json!([]))? })),
        ("Look", _) => {
            let query = &r.http().query;
            let (leave, take) = (text(&query["leave"]), text(&query["take"]));
            ok(json!({ "has": match (leave.is_empty(), take.is_empty()) {
                (false, _) => ask("leave", json!([leave, query["note"]]))?,
                (_, false) => ask("take", json!([take]))?,
                _ => ask("look", json!([]))?,
            } }))
        }
        ("Leave", _) if list(&config()["over"]).contains(&json!(r.http().param("thing"))) => panic!("it breaks down over this one"),
        ("Leave", _) if list(&config()["half"]).contains(&json!(r.http().param("thing"))) => {
            ask("leave", json!([r.http().param("thing"), r.http().body["note"]]))?;
            undo("Cloakroom", "takeDown", json!([r.http().param("kind"), r.http().param("id"), r.http().param("thing")]))?;
            panic!("it breaks down once this one hangs there")
        }
        ("Cloakroom", "takeDown") if config()["stuck"] == true => Err(Error::new("nobody is there to take it down")),
        ("Cloakroom", "takeDown") => entity(&text(r.arg(0)), &text(r.arg(1)), "take", json!([r.arg(2)])),
        ("Leave", _) => created(json!({ "has": ask("leave", json!([r.http().param("thing"), r.http().body["note"]]))? })),
        _ => unknown(r),
    }
}
