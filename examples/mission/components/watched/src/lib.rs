//! One application that runs somewhere else, and what was last heard of it: which versions run
//! there, what was counted, and how long its answers took. The outcomes, promises and trials that
//! are about it read it here, so it is asked once for all of them.
//!
//! It asks the application itself (`outside.watched`, which let it look: `appd let-in`), and keeps
//! what it heard: when that application or this device cannot be reached there is something to
//! show, and how old it is.
//!
//! Where that application runs machines of its own, it is seen whether they are heard from. The
//! application says when each last asked it for anything, to whoever was let see that
//! (`appd let-in --nodes`); from when on that is called offline is said here.
//!
//! Configuration: `title`, what to call it; `places`: `[{ title, scope, text }]`, the scopes whose
//! machines are shown, once there are any; `quiet`, for how many minutes nothing was heard of a
//! machine that is offline (3, unless said: one that asks all the time is up to a minute behind).
use appd::*;

component!(handle);

const DAY: i64 = 24 * 60;
/// Twelve weeks and today.
const LONG: i64 = 85 * DAY;

/// The numbers, by component: a lot by the time twelve weeks were heard. They are kept beside the
/// rest, so that whoever only asks how it is, as every open screen does, is not handed them.
const NUMBERS: [&str; 3] = ["counts", "times", "hour"];

/// What was last heard, but for the numbers.
fn seen() -> Result {
    entity(&installed_as(), "now", "get", json!([]))
}

fn map(v: &Value, one: impl Fn(&Value) -> Value) -> Value {
    Value::Object(v.as_object().into_iter().flatten().map(|(k, v)| (k.clone(), one(v))).collect())
}

/// What of a day's answers anybody here reads.
fn brief(v: &Value) -> Value {
    json!({ "answered": v["answered"], "failed": { "total": v["failed"]["total"] }, "late": v["late"] })
}

/// Go and see. Several people have the same screen open: one of them asks for all, unless
/// something was just changed there. That nobody answers is worth knowing too.
///
/// What it counted day by day changes slowly and is a lot to add up: it is asked for less often.
fn look(at_once: bool) -> Result {
    let had = seen()?;
    let since = |what: &str| now() as i64 - int(&had[what]);
    if !at_once && since("asked") < 4_000 {
        return Ok(Value::Null);
    }
    let days = at_once || since("days") > 15_000;
    let heard = outside_look("watched", "/look", json!({ "minutes": 60, "step": 5 })).and_then(|hour| {
        let long = if days { Some(outside_look("watched", "/look", json!({ "minutes": LONG, "step": DAY }))?) } else { None };
        Ok((hour["body"].clone(), long.map(|l| l["body"].clone())))
    });
    let mut numbers = json!({});
    let mut kept = match heard {
        Ok((hour, long)) => {
            let mut kept = had.clone();
            if !kept.is_object() { kept = json!({}); }
            kept["releases"] = hour["releases"].clone();
            // How long each was quiet, by the clock of whoever heard it. Null: this may not be seen.
            kept["machines"] = if hour["nodes"].is_null() { Value::Null } else { list(&hour["nodes"]).iter().map(|n| json!({ "scopes": n["scopes"], "quiet": if n["asked"].is_null() { Value::Null } else { json!((int(&hour["at"]) - int(&n["asked"])).max(0)) }, "current": n["current"] })).collect() };
            numbers["hour"] = map(&hour["times"], |t| json!({ "answered": t["answered"], "failed": t["failed"], "late": t["late"], "places": map(&t["places"], brief), "arms": map(&t["arms"], |sides| map(sides, brief)), "when": map(&t["when"], brief) }));
            if let Some(long) = long {
                // What people did is shown for twelve weeks. What is promised of answers is about 28 days.
                let from = mission::today() - mission::MONTH + 1;
                let month = |when: &Value| Value::Object(when.as_object().into_iter().flatten().filter(|(at, _)| mission::day_of(at) >= from).map(|(at, took)| (at.clone(), brief(took))).collect());
                numbers["counts"] = map(&long["counts"], |names| map(names, |c| json!({ "when": c["when"], "arms": c["arms"] })));
                numbers["times"] = map(&long["times"], |t| json!({ "when": month(&t["when"]) }));
                kept["runs"] = runs(&long["times"]);
                kept["days"] = json!(now());
            }
            kept["heard"] = json!(now());
            kept["silent"] = json!(false);
            kept["refused"] = Value::Null;
            kept
        }
        // On a device with no connection this is not done, and nothing is kept of it: a look is not
        // for later, and what is shown stays as it is.
        Err(e) if e.offline() => return Err(e),
        Err(e) if e.status == Some(504) => with(had, "silent", json!(true)),
        Err(e) => with(had, "refused", json!(e.message)),
    };
    kept["asked"] = json!(now());
    entity(&installed_as(), "now", "put", json!([kept, numbers]))
}

fn with(mut value: Value, key: &str, to: Value) -> Value {
    if !value.is_object() {
        value = json!({});
    }
    value[key] = to;
    value
}

/// Where it runs, as far as its answers say: in so many regions, and so many were given by devices
/// on their own.
fn runs(times: &Value) -> Value {
    let mut regions: Vec<&String> = Vec::new();
    let mut alone = 0;
    for (name, p) in times.as_object().into_iter().flatten().flat_map(|(_, t)| t["places"].as_object().into_iter().flatten()) {
        if name == "nodes" {
            alone += int(&p["answered"]["total"]);
        } else if !regions.contains(&name) {
            regions.push(name);
        }
    }
    json!({ "regions": regions.len(), "alone": alone })
}

fn place(seen: &Value) -> Value {
    let alone = int(&seen["runs"]["alone"]);
    let regions = match int(&seen["runs"]["regions"]) { 0 => "No answers yet".to_string(), 1 => "One region".into(), 2 => "Two regions".into(), n => format!("{n} regions") };
    let title = text(&config()["title"]);
    let (state, wrong) = if !seen["refused"].is_null() { ("Not let in".to_string(), true) } else if seen["silent"] == json!(true) { ("Does not answer".into(), true) } else if seen["heard"].is_null() { ("Not heard from yet".into(), true) } else { (format!("Heard {}", mission::ago(int(&seen["heard"]))), false) };
    let more = if alone > 0 { format!("{regions}, and {alone} answers by devices on their own") } else { regions };
    let says = if wrong && !seen["heard"].is_null() { json!(format!("{title}: {}. Heard {}", mission::within(&state), mission::ago(int(&seen["heard"])))) } else { Value::Null };
    json!({ "title": title, "state": state, "wrong": wrong, "text": more, "heard": seen["heard"], "says": says })
}

/// The machines of one scope, as they were when the application was last heard. None: it has none
/// there, or that may not be seen.
fn machines(seen: &Value, place: &Value, quiet_after: i64) -> Option<Value> {
    let its: Vec<&Value> = seen["machines"].as_array()?.iter().filter(|m| list(&m["scopes"]).contains(&place["scope"])).collect();
    let quiet: Vec<i64> = its.iter().filter(|m| !m["quiet"].is_null()).map(|m| int(&m["quiet"])).collect();
    let (title, heard) = (text(&place["title"]), quiet.iter().filter(|q| **q <= quiet_after).count());
    let card = |state: &str, wrong: bool, more: String, says: Value| Some(json!({ "title": title, "state": state, "wrong": wrong, "text": more, "says": says }));
    let of = match its.len() { 0 => return None, 1 => "one machine".to_string(), n => format!("{n} machines") };
    let what = format!("{}, {of}", text(&place["text"]));
    if seen["silent"] == json!(true) || !seen["refused"].is_null() {
        return card("Not known", false, what, Value::Null);
    }
    match quiet.iter().min() {
        None => card("Not heard from yet", false, what, Value::Null),
        // Cut off or switched off: from here that looks the same.
        Some(least) if heard == 0 => {
            let since = mission::ago(minute() as i64 - least);
            card(&format!("Offline for {}", since.trim_end_matches(" ago")), true, "What is done there arrives once it is back".into(), json!(format!("{title} is offline. Last heard {since}")))
        }
        Some(_) if heard < its.len() => card("In step", false, format!("{}, {heard} of its {of} heard", text(&place["text"])), Value::Null),
        Some(_) if its.iter().any(|m| m["current"] != json!(true)) => card("Catching up", false, what, Value::Null),
        Some(_) => card("In step", false, what, Value::Null),
    }
}

/// The application, and each place it has machines in.
fn places(seen: &Value) -> Vec<Value> {
    let quiet = config()["quiet"].as_f64().unwrap_or(3.0) * 60_000.0;
    std::iter::once(place(seen)).chain(list(&config()["places"]).iter().filter_map(|p| machines(seen, p, quiet as i64))).collect()
}

fn handle(r: &Request) -> Result {
    match r.target() {
        ("activate", _) => {
            register("outcomes", "application", &installed_as(), json!({ "title": config()["title"], "order": config()["order"] }), Some("Watched"))?;
            Ok(Value::Null)
        }
        (kind, "get") if kind.starts_with("entity:") => Ok(state::get("seen").unwrap_or(json!({}))),
        (kind, "of") if kind.starts_with("entity:") => {
            let mut seen = state::get("seen").unwrap_or(json!({}));
            for part in NUMBERS { seen[part] = state::get(part).unwrap_or(json!({})); }
            Ok(mission::only(&seen, r.arg(0)))
        }
        // Of the numbers, those that were asked for this time: the others stay as they are.
        (kind, "put") if kind.starts_with("entity:") => {
            state::put("seen", r.arg(0));
            for part in NUMBERS.iter().filter(|part| !r.arg(1)[**part].is_null()) { state::put(part, &r.arg(1)[*part]); }
            Ok(Value::Null)
        }
        ("Watched", "seen") => entity(&installed_as(), "now", "of", json!([r.arg(0)])),
        ("Watched", "places") => Ok(json!(places(&seen()?))),
        ("Watched", "look") => look(r.arg(0) == &json!(true)),
        // What was last heard. A company's device reads it ahead, so it has it when the connection
        // goes even if nobody ever opened a screen there.
        ("Heard", _) => {
            let seen = seen()?;
            ok(json!({ "heard": seen["heard"], "asked": seen["asked"], "days": seen["days"], "place": place(&seen), "places": places(&seen) }))
        }
        _ => unknown(r),
    }
}
