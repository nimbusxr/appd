//! What was changed, a line each. An id begins with the time at which it was made, in milliseconds, as twelve hexadecimal digits: so it says where its line is. A record has the lines of seven
//! weeks, and goes 400 days after the last of them (`keep` in the manifest): whoever looks once a year finds the whole year.
//!
//! As long as a change waits or is being done, what it takes to do it is kept beside its line: `asked`, what somebody wanted, all of it, and `asks`, what Kafka is to be asked. Then that goes: there may
//! be messages in it.
use appd::*;

const RECORD: usize = 4;
/// Lines are read by so much of it: those of four hours and a half.
const PART: usize = 6;
/// So many records there may be: what 400 days and seven weeks come to.
const RECORDS: u32 = 10;

pub fn lines(cluster: &str, id: &str, does: &str, args: Value) -> Result { entity("log", &format!("{cluster} {}", id.get(..RECORD).unwrap_or(id)), does, args) }

fn record_of(at: &str) -> u32 { u32::from_str_radix(at.get(..RECORD).unwrap_or(""), 16).unwrap_or(0) }

/// The lines of a cluster, newest first, a page at a time: all of them, or those `on` one topic or group, `by` one person, or with one `outcome`.
pub fn all(cluster: &str, with: &Value) -> Result {
    let limit = with["limit"].as_str().and_then(|n| n.parse().ok()).unwrap_or(100usize).clamp(1, 500);
    let newest = record_of(with["after"].as_str().unwrap_or(&format!("{:012x}", now())));
    let mut found = Vec::new();
    for record in (newest.saturating_sub(RECORDS)..=newest).rev() {
        found.extend(list(&lines(cluster, &format!("{record:04x}"), "list", json!([with, limit + 1 - found.len()]))?));
        if found.len() > limit { break; }
    }
    let more = found.len() > limit;
    found.truncate(limit);
    Ok(json!({ "next": found.last().filter(|_| more).map(|line| line["id"].clone()), "changes": found }))
}

/// What has waited since before `waits` waits no longer, and what was begun before `begun` is not asked for again. (It is in the last two records, since one has the lines of seven weeks.)
pub fn over(cluster: &str, waits: u64, begun: u64) -> Result<()> {
    let newest = record_of(&format!("{:012x}", now()));
    for record in newest.saturating_sub(1)..=newest { lines(cluster, &format!("{record:04x}"), "over", json!([waits, begun]))?; }
    Ok(())
}

pub fn log(request: &Request) -> Result {
    let line = request.arg(0);
    match request.method.as_str() {
        "list" => {
            let (with, limit) = (line, int(request.arg(1)) as usize);
            let (by, on, outcome, after) = (with["by"].as_str(), with["on"].as_str(), with["outcome"].as_str(), with["after"].as_str());
            let mut found = Vec::new();
            // Which there are: of one topic or one person, and of what waits, it is written down, and of all by the parts that have some.
            let listed = |of: &str| state::list(&format!("{of} ")).into_iter().map(|(at, _)| at[of.len() + 1..].to_string()).rev().collect::<Vec<_>>();
            let (ids, parts) = match (on, by, outcome) {
                (_, _, Some("waits")) => (listed("waits"), vec![]),
                (Some(on), ..) => (listed(&format!("on {on}")), vec![]),
                (_, Some(by), _) => (listed(&format!("by {by}")), vec![]),
                _ => (vec![], listed("part")),
            };
            let wanted = |id: &str, line: &Value| after.is_none_or(|after| id < after) && by.is_none_or(|by| line["by"]["id"] == by) && on.is_none_or(|on| line["on"] == on) && outcome.is_none_or(|outcome| line["outcome"] == outcome);
            for id in ids.iter().filter(|id| after.is_none_or(|after| id.as_str() < after)) {
                found.extend(state::get(id).filter(|line| wanted(id, line)));
                if found.len() >= limit { break; }
            }
            for part in parts {
                found.extend(state::list(&part).into_iter().rev().filter(|(id, line)| wanted(id, line)).map(|(_, line)| line));
                if found.len() >= limit { break; }
            }
            found.truncate(limit);
            Ok(json!(found))
        }
        // (What was worked out this time is said as well. A record answers what it did the first time where the same run asks it the same, and this is not to be the same.)
        "known" => Ok(known(&text(line))),
        "waits" => { put(line, Some(("asked", request.arg(1)))); Ok(line.clone()) }
        // Only what is new or waits begins. Whoever comes second goes on as the first began it.
        "begin" => {
            let id = text(&line["id"]);
            if state::get(&id).is_some_and(|known| known["outcome"] != "waits") { return Ok(known(&id)); }
            put(line, Some(("asks", request.arg(1))));
            Ok(json!({ "line": line, "asks": request.arg(1), "first": true }))
        }
        // Two runs may be at it at once: what one of them has seen done is done.
        "end" => match state::get(&text(&line["id"])) {
            Some(known) if known["outcome"] == "done" => Ok(known),
            _ => { put(line, None); Ok(line.clone()) }
        },
        // Somebody may have agreed to it at the same moment.
        "refuse" => match state::get(&text(&line["id"])) {
            Some(known) if known["outcome"] != "waits" => Ok(known),
            _ => { put(line, None); Ok(line.clone()) }
        },
        "over" => { close(int(line), int(request.arg(1))); Ok(Value::Null) }
        _ => unknown(request),
    }
}

fn close(waits: i64, begun: i64) {
    let all = |of: &str| state::list(of).into_iter().filter_map(|(at, _)| state::get(&at[of.len()..])).collect::<Vec<_>>();
    for mut old in all("waits ").into_iter().filter(|old| int(&old["at"]) < waits) {
        (old["outcome"], old["why"], old["status"]) = (json!("refused"), json!("Nobody agreed to it in seven days"), json!(403));
        put(&old, None);
    }
    // (One that waited was begun when the last of them agreed.)
    for mut old in all("begun ").into_iter().filter(|old| int(&list(&old["agreed"]).last().unwrap_or(old)["at"]) < begun) {
        (old["why"], old["status"]) = (json!("Nobody knows whether this was done: Kafka was asked for it and did not answer, and that is too long ago to ask again. Look whether it is there before you ask for it anew"), json!(504));
        let id = text(&old["id"]);
        state::put(&id, &old);
        state::delete(&format!("begun {id}"));
        forget(&id);
    }
}

/// A line, and what is kept beside it.
fn known(id: &str) -> Value { json!({ "line": state::get(id), "asks": state::get(&format!("asks {id}")), "asked": state::get(&format!("asked {id}")) }) }

/// Writes a line, and beside it what it takes to do it, if that is still to come.
fn put(line: &Value, takes: Option<(&str, &Value)>) {
    let (id, outcome) = (text(&line["id"]), text(&line["outcome"]));
    if state::get(&id).is_none() {
        for at in [format!("part {}", id.get(..PART).unwrap_or(&id)), format!("on {} {id}", text(&line["on"])), format!("by {} {id}", text(&line["by"]["id"]))] { state::put(&at, &json!(true)); }
    }
    for of in ["waits", "begun"] { if outcome == of { state::put(&format!("{of} {id}"), &json!(true)); } else { state::delete(&format!("{of} {id}")); } }
    if let Some((what, is)) = takes { state::put(&format!("{what} {id}"), is); }
    // (`begun` with a reason is what nobody knows the end of: it may be asked for once more, for as long as `over` leaves it.)
    if !["waits", "begun"].contains(&outcome.as_str()) { forget(&id); }
    state::put(&id, line);
}
fn forget(id: &str) { for what in ["asks", "asked"] { state::delete(&format!("{what} {id}")); } }

#[cfg(test)]
mod tests {
    use super::*;
    use std::{cell::RefCell, collections::BTreeMap};

    // A host that keeps a record's state, and nothing else.
    thread_local! { static KEPT: RefCell<(BTreeMap<String, Value>, Vec<u8>)> = RefCell::default(); }
    #[no_mangle]
    extern "C" fn call(asked: *const u8, many: u32) -> u32 {
        let asked: Value = std::str::from_utf8(unsafe { std::slice::from_raw_parts(asked, many as usize) }).unwrap().parse().unwrap();
        KEPT.with_borrow_mut(|(all, answer)| {
            let key = text(&asked["key"]);
            let is = match asked["op"].as_str().unwrap() {
                "state.get" => json!(all.get(&key)),
                "state.put" => { all.insert(key, asked["value"].clone()); Value::Null }
                "state.delete" => { all.remove(&key); Value::Null }
                "state.list" => all.iter().filter(|(key, _)| key.starts_with(asked["prefix"].as_str().unwrap())).map(|(key, value)| json!({ "key": key, "value": value })).collect(),
                other => panic!("{other}"),
            };
            *answer = json!({ "ok": is }).to_string().into_bytes();
            answer.len() as u32
        })
    }
    #[no_mangle]
    extern "C" fn result_read(to: *mut u8) { KEPT.with_borrow(|(_, answer)| unsafe { std::ptr::copy_nonoverlapping(answer.as_ptr(), to, answer.len()) }); }

    #[test]
    fn what_was_begun_long_ago_is_not_asked_for_again() {
        let line = |id: &str, at: i64, agreed: Value| json!({ "id": id, "at": at, "on": "orders", "by": Value::Null, "agreed": agreed, "outcome": "begun", "why": null });
        let asks = json!([{ "message": "Produce" }]);
        put(&line("01a2b2-old", 10, json!([])), Some(("asks", &asks)));
        put(&line("01a2b2-new", 90, json!([])), Some(("asks", &asks)));
        // It was asked for long ago, and somebody agreed to it just now.
        put(&line("01a2b2-agreed", 10, json!([{ "at": 90 }])), Some(("asks", &asks)));
        put(&json!({ "id": "01a2b2-waits", "at": 10, "on": "orders", "by": Value::Null, "outcome": "waits" }), Some(("asked", &json!({}))));
        close(0, 50);
        let old = known("01a2b2-old");
        assert!(old["asks"].is_null() && old["line"]["outcome"] == "begun" && old["line"]["status"] == 504, "{old}");
        for id in ["01a2b2-new", "01a2b2-agreed"] { let is = known(id); assert!(is["asks"] == asks && is["line"]["why"].is_null(), "{is}"); }
        assert_eq!(known("01a2b2-waits")["line"]["outcome"], "waits");
        // And it is not looked at again.
        assert_eq!(state::list("begun ").len(), 2);
    }
}
