//! A row of dominoes. Somebody tips one over (`{ "of": 5 }`: there are five), and that is all they do: that a domino changed has
//! this component run, and it tips over the next. So one push goes through the row with nobody asking, one run for each.
//!
//! What stands in its way is said with the push: `ms` is how long each run takes, `until` how often its domino has to have been
//! pushed before a run is over, `sticks` how often the run after the `at`th domino fails before it goes on, and `leans` for how
//! many seconds that one stands askew before it takes the next with it.
//! In version 2.0.0 none sticks. With `all` nobody waits for the one before: so many are tipped over in one moment.
//!
//! Whoever wants to watch asks once, and is told of each domino as it falls, until the last one has.
use appd::*;

component!(handle);

/// What is said with a push: as JSON, or as a page's form says it (`of=5&ms=100`).
fn push(http: &Http) -> Value {
    if !http.content_type.starts_with("application/x-www-form-urlencoded") {
        return http.body.clone();
    }
    text(&http.body).split('&').filter_map(|one| one.split_once('=')).map(|(name, is)| (name.to_string(), is.parse::<i64>().ok())).collect()
}

fn handle(r: &Request) -> Result {
    match r.target() {
        // `runs`: how often this was run after it, which it notes in the domino itself. `by`: which version did, the last time.
        ("entity:domino", "tip") => {
            let pushed = state::get("pushed").map_or(0, |n| int(&n));
            state::put("pushed", &json!(pushed + 1));
            state::put("push", r.arg(0));
            Ok(json!(pushed + 1))
        }
        ("entity:domino", "ran") => {
            let runs = state::get("runs").map_or(0, |n| int(&n)) + 1;
            state::put("runs", &json!(runs));
            state::put("by", &info()["artifact"]);
            Ok(json!({ "runs": runs, "push": state::get("push"), "pushed": state::get("pushed") }))
        }
        ("entity:domino", "clear") => {
            for (key, _) in state::list("") {
                state::delete(&key);
            }
            Ok(json!(null))
        }
        ("entity:domino", _) => Ok(json!({ "pushed": state::get("pushed"), "runs": state::get("runs"), "by": state::get("by"), "of": state::get("push").map(|push| push["of"].clone()) })),
        ("Fallen", _) => {
            let id = text(&r.arg(0)["id"]);
            let (row, n) = id.rsplit_once('/').and_then(|(row, n)| Some((row, n.parse::<i64>().ok()?))).ok_or_else(|| Error::new(format!("{id} is no domino")))?;
            let it = entity("domino", &id, "ran", json!([]))?;
            let push = &it["push"];
            // Somebody took it away: what was in its place is noted in the one that is before the first.
            if push.is_null() {
                return entity("domino", &format!("{row}/0"), "tip", json!([{ "gone": n }]));
            }
            sleep(int(&push["ms"]) as u64);
            // (Half a minute at most: then nobody pushes it any more.)
            let mut waits = if push["until"].is_null() { 0 } else { 300 };
            while waits > 0 && int(&entity("domino", &id, "is", json!([]))?["pushed"]) < int(&push["until"]) {
                sleep(100);
                waits -= 1;
            }
            if cfg!(not(feature = "v2")) && n == int(&push["at"]) && int(&it["runs"]) <= int(&push["sticks"]) {
                return Err(Error::new("it sticks"));
            }
            if n == int(&push["at"]) && int(&it["runs"]) == 1 && int(&push["leans"]) > 0 {
                again(int(&push["leans"]) as u32)?;
                return Ok(json!("it leans"));
            }
            if n > 0 && n < int(&push["of"]) {
                entity("domino", &format!("{row}/{}", n + 1), "tip", json!([push]))?;
            }
            Ok(json!("it fell"))
        }
        ("Tip", _) => {
            let (row, push) = (r.http().param("row"), push(&r.http()));
            let from = push["from"].as_i64().unwrap_or(1);
            let pushed: Vec<Value> = (from..=int(&push["all"]).max(from)).map(|n| entity("domino", &format!("{row}/{n}"), "tip", json!([push]))).collect::<Result<_>>()?;
            created(json!({ "pushed": pushed[0] }))
        }
        ("Clear", _) => ok(entity("domino", &format!("{}/{}", r.http().param("row"), r.http().int("n")?), "clear", json!([]))?),
        ("Row", _) => {
            let (row, of) = (r.http().param("row"), text(&r.http().query["of"]).parse().unwrap_or(9));
            let all: Vec<Value> = (0..=of).map(|n| entity("domino", &format!("{row}/{n}"), "is", json!([]))).collect::<Result<_>>()?;
            ok(json!({ "fell": all.iter().skip(1).filter(|one| !one["runs"].is_null()).count(), "domino": all }))
        }
        // Events, as a browser reads them. `after`: up to which domino they had been told, which whoever asks again says
        // themselves (`?after=3`).
        ("Falling", _) => {
            let http = r.http();
            let told = if http.follows.is_empty() { text(&http.query["after"]) } else { http.follows.clone() };
            let (after, mut events) = (told.parse().unwrap_or(0), String::new());
            for n in after + 1.. {
                let it = entity("domino", &format!("{}/{n}", http.param("row")), "is", json!([]))?;
                if it["pushed"].is_null() {
                    return going_on("text/event-stream", events, (n - 1).to_string());
                }
                events += &format!("data: {}\n\n", json!({ "domino": n, "after": after, "from": info()["artifact"] }));
                if n >= int(&it["of"]) {
                    break;
                }
            }
            page("text/event-stream", events, "no-store")
        }
        _ => unknown(r),
    }
}
