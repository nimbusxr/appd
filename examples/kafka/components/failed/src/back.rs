//! What becomes of messages that failed: they are sent back, or left where they are because somebody has dealt with them otherwise.
use crate::{beside, through, Failed};
use appd::*;
use kafka::{change, refuse_fields, tries, Work};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// So many go at once at most, and so many bytes of them: with what is around them that is less than a producer of Kafka's own sends at once.
const MOST: usize = 2_000;
const BYTES: usize = 900_000;
/// And they are looked for so long.
const LOOKS_MS: u64 = 4_000;

/// What was done with each: `sent` or `left`, and when.
pub fn known(cluster: &str, topic: &str) -> Result<BTreeMap<(i64, i64), (String, i64)>> {
    Ok(list(&entity("dealt", &format!("{cluster} {topic}"), "all", json!([]))?).iter().flat_map(|some| list(&some["messages"]).into_iter().map(|m| ((int(&m[0]), int(&m[1])), (text(&some["as"]), int(&some["at"]))))).collect())
}

pub fn dealt(request: &Request) -> Result {
    let id = text(request.arg(0));
    match request.method.as_str() {
        "all" => Ok(state::list("").into_iter().map(|(_, some)| some).collect()),
        // Those of them that nobody else has.
        "take" => {
            if let Some(mine) = state::get(&id) { return Ok(mine["messages"].clone()); }
            let taken: BTreeSet<String> = state::list("").iter().flat_map(|(_, some)| list(&some["messages"])).map(|m| m.to_string()).collect();
            let mine: Vec<Value> = list(request.arg(2)).into_iter().filter(|m| !taken.contains(&m.to_string())).collect();
            state::put(&id, &json!({ "as": request.arg(1), "at": now(), "messages": mine }));
            Ok(json!(mine))
        }
        // Nothing became of it.
        "give" => { state::delete(&id); Ok(Value::Null) }
        _ => unknown(request),
    }
}

/// The oldest that failed for this reason and that nobody has dealt with go back to where they were (`to`: elsewhere), `first` so many of them. `set`: with these fields of their value corrected.
pub fn send(cluster: &str, with: &Value) -> Result {
    with_some(cluster, "failed.send", "sent", with, |some| {
        let to = with["to"].as_str().map(String::from).or(some[0].from.clone()).filter(|to| !to.is_empty());
        let Some(to) = to else { return refuse_fields(422, "Nothing was sent back", [("to", "These messages do not say which topic they were in")]) };
        let mut messages = Vec::new();
        for one in some { messages.push(message(one, &with["set"])?); }
        let made = call("messages", "asks", json!([cluster, { "topic": to, "messages": messages, "try": with["try"] }]))?;
        // Kafka sends to a topic, and not to one group: whoever else reads it is given them once more.
        let read_by = if tries(with) { found(call("groups", "list", json!([cluster, { "topic": to }])))?.map(|said| list(&said["groups"]).iter().map(|g| g["group"].clone()).collect::<Vec<_>>()) } else { None };
        Ok((to, json!({ "sent": made["sent"], "readBy": read_by }), list(&made["asks"])))
    })
}
/// They stay where they are, and are not counted any more: somebody has dealt with them otherwise.
pub fn leave(cluster: &str, with: &Value) -> Result {
    with_some(cluster, "failed.leave", "left", with, |_| Ok((text(&with["topic"]), json!({}), vec![])))
}

/// Finds them, and takes them before anything is done. If nothing comes of it, somebody else may have them. If nobody knows, nobody has them.
fn with_some(cluster: &str, what: &str, how: &str, with: &Value, work: impl FnOnce(&[Failed]) -> Result<(String, Value, Vec<Value>)>) -> Result {
    let (topic, reason) = (text(&with["topic"]), text(&with["reason"]));
    let (record, mine) = (format!("{cluster} {topic}"), with["agrees"].as_str().map_or_else(uuid, String::from));
    let done = change(cluster, what, with, || {
        let first = match &with["first"] { Value::Null => 10, n => match n.as_u64() { Some(n @ 1..) => (n as usize).min(MOST), _ => return refuse_fields(422, "Nothing was done", [("first", "A whole number, at least 1")]) } };
        let (dealt, mut some, mut bytes, mut done) = (known(cluster, &topic)?, VecDeque::new(), 0, false);
        let size = |one: &Failed| int(&one.is["value"]["bytes"]) as usize;
        // The newest come first, as in the list of the reasons: so whatever is in that is found here, however much came before it. Of those the oldest are kept.
        let looked = through(cluster, &topic, now() + LOOKS_MS, true, |one| {
            // (Those that a run before this one took are its own.)
            if one.id() == reason {
                if dealt.contains_key(&one.at()) { done = true; } else { bytes += size(&one); some.push_front(one); }
            }
            while some.len() > first || (bytes > BYTES && some.len() > 1) { bytes -= some.pop_back().as_ref().map_or(0, size); }
        })?;
        let mut some = Vec::from(some);
        if !tries(with) && !some.is_empty() {
            let taken: Vec<(i64, i64)> = list(&entity("dealt", &record, "take", json!([mine, how, some.iter().map(Failed::at).collect::<Vec<_>>()]))?).iter().map(|m| (int(&m[0]), int(&m[1]))).collect();
            some.retain(|one| taken.contains(&one.at()));
            done = true;
        }
        if some.is_empty() {
            return if let Some(one) = looked.missing.first() { refuse(503, format!("None of these were found, and not all of the topic can be read now: {}", text(&one["why"]))) }
                else if done { refuse(409, "None of these are left: they were sent back, or somebody has dealt with them") }
                else if looked.records < looked.all { refuse(503, format!("None of these were among the {} newest messages of {}, and no more are looked at", looked.records, looked.all)) }
                else { refuse(404, "Nothing in this topic failed for this reason") };
        }
        let (on, mut did, asks) = work(&some)?;
        (did["in"], did["to"], did["messages"]) = (json!(topic), json!(on), json!(some.iter().map(Failed::at).collect::<Vec<_>>()));
        Ok(Work::of(&on, with, Value::Null, did, asks))
    });
    let nothing = match &done { Ok(did) => did["change"]["outcome"] == "waits", Err(no) => no.status != Some(504) };
    if nothing { entity("dealt", &record, "give", json!([mine]))?; }
    done
}

/// A message as it was before it failed.
fn message(one: &Failed, set: &Value) -> Result {
    let bytes = |part: &Value| match part["as"].as_str() { Some("none") => Value::Null, Some("bytes") => json!({ "base64": part["text"] }), _ => part["text"].clone() };
    if one.is["value"]["as"] == "packed" { return refuse(409, format!("The message at offset {} of partition {} cannot be read: {}", one.offset, one.partition, text(&one.is["value"]["text"]))); }
    let mut value = bytes(&one.is["value"]);
    if let Some(set) = set.as_object().filter(|set| !set.is_empty()) {
        if one.is["value"]["as"] != "json" { return refuse_fields(422, "Nothing was sent back", [("set", format!("The message at offset {} of partition {} is no JSON", one.offset, one.partition))]); }
        let mut now = text(&value);
        for (path, to) in set {
            let Some((from, until, new)) = corrected(&now, &path.split('.').collect::<Vec<_>>(), to) else { return refuse_fields(422, "Nothing was sent back", [("set", format!("There is no \"{path}\" in the message at offset {} of partition {}", one.offset, one.partition))]) };
            now.replace_range(from..until, &new);
        }
        value = json!(now);
    }
    let headers: Vec<Value> = list(&one.is["headers"]).iter().filter(|h| !beside(&text(&h["name"]))).map(|h| json!({ "name": h["name"], "value": if h["as"] == "bytes" { json!({ "base64": h["value"] }) } else { h["value"].clone() } })).collect();
    Ok(json!({ "key": bytes(&one.is["key"]), "value": value, "headers": headers }))
}

/// Which part of a text that is JSON has to be replaced by what, so that a field has another value: every other byte of the message stays as it was. A field that is missing is added, if what it is in is there.
fn corrected(all: &str, path: &[&str], to: &Value) -> Option<(usize, usize, String)> {
    let space = |at: usize| at + all[at..].len() - all[at..].trim_start().len();
    // Where the value ends that begins here.
    let end = |at: usize| { let mut values = serde_json::Deserializer::from_str(&all[at..]).into_iter::<serde::de::IgnoredAny>(); values.next().map(|_| at + values.byte_offset()) };
    let (mut at, mut path) = (space(0), path);
    while let [name, rest @ ..] = path {
        if !all[at..].starts_with('{') { return None; }
        at = space(at + 1);
        let mut empty = true;
        loop {
            if all[at..].starts_with('}') { return rest.is_empty().then(|| (at, at, format!("{}{}:{to}", if empty { "" } else { "," }, json!(name)))); }
            if !empty { at = space(at + 1); } // the comma
            let after = end(at)?;
            let is = serde_json::from_str::<String>(&all[at..after]).ok()? == *name;
            at = space(space(after) + 1); // the colon
            if is { break; }
            (at, empty) = (space(end(at)?), false);
        }
        path = rest;
    }
    Some((at, end(at)?, to.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_field_is_corrected_and_nothing_else() {
        let set = |all: &str, path: &str, to: Value| corrected(all, &path.split('.').collect::<Vec<_>>(), &to).map(|(from, until, new)| { let mut all = all.to_string(); all.replace_range(from..until, &new); all });
        let all = r#" { "z": 1.10, "to": {"land":"DE" , "n":12345678901234567890123}, "a\"b": [1,{"to":2}] }"#;
        for (path, to, is) in [
            ("z", json!("2"), r#" { "z": "2", "to": {"land":"DE" , "n":12345678901234567890123}, "a\"b": [1,{"to":2}] }"#),
            ("to.land", json!("AT"), r#" { "z": 1.10, "to": {"land":"AT" , "n":12345678901234567890123}, "a\"b": [1,{"to":2}] }"#),
            ("to.city", json!("Graz"), r#" { "z": 1.10, "to": {"land":"DE" , "n":12345678901234567890123,"city":"Graz"}, "a\"b": [1,{"to":2}] }"#),
            ("a\"b", json!(null), r#" { "z": 1.10, "to": {"land":"DE" , "n":12345678901234567890123}, "a\"b": null }"#),
        ] { assert_eq!(set(all, path, to).as_deref(), Some(is), "{path}"); }
        assert_eq!(set("{}", "a", json!(1)).as_deref(), Some(r#"{"a":1}"#));
        for (all, path) in [(all, "z.a"), (all, "a\"b.to"), (all, "no.where"), ("[1]", "a"), ("7", "a")] { assert_eq!(set(all, path, json!(1)), None, "{path} in {all}"); }
    }
}
