//! A change of two steps with a wait between them: it counts one, waits, and counts the other.
//! It counts that it was taken, and tells of it, before the wait, which holds only if it comes to something. What it
//! tells is about "tally", or about what the request names ("about").
//! Gives a test a window in which a request is half done. The two counts are the same only
//! if every request that took the first step took the second, once.
use appd::*;

component!(handle);

fn handle(r: &Request) -> Result {
    match r.target() {
        ("entity:tally", "add") => {
            let n = state::get("n").map(|n| int(&n)).unwrap_or(0) + 1;
            state::put("n", &json!(n));
            Ok(json!(n))
        }
        ("entity:tally", "get") => Ok(state::get("n").unwrap_or(json!(0))),
        ("Take", _) => {
            let first = entity("tally", "first", "add", json!([]))?;
            count("taken", 1)?;
            event("steps.taken", r.http().body["about"].as_str().unwrap_or("tally"), json!({ "first": first }))?;
            sleep(int(&r.http().body["ms"]) as u64);
            if r.http().body["refuse"] == true {
                return refuse(409, "asked to refuse, after the first step was counted");
            }
            if r.http().body["break"] == true {
                return Err(Error::new("asked to break, between the two steps"));
            }
            let second = entity("tally", "second", "add", json!([]))?;
            created(json!({ "first": first, "second": second, "receipt": uuid() }))
        }
        ("Count", _) => ok(json!({ "first": entity("tally", "first", "get", json!([]))?, "second": entity("tally", "second", "get", json!([]))? })),
        _ => unknown(r),
    }
}
