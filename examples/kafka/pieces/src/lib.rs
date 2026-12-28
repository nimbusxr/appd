//! What the components of this console have in common where they put something on a screen. What a piece can say is written down in
//! `web/said.ts`, beside what draws it; a component writes it out as JSON.
use appd::*;

pub mod acl;

/// The shell all of them put their screens on, and whose they are: the console's own. What another team puts there says its own name.
pub const FACE: screens::Face = screens::Face { shell: "console.ui", team: "Level" };

/// A column of a table: what it is called, how what is in it is written, and how much it matters (1 is most).
pub fn column(name: &str, label: &str, is: &str, rank: i64) -> Value { json!({ "name": name, "label": label, "as": is, "rank": rank, "sorts": true }) }

/// One thing to be known about something, and how it is written.
pub fn fact(label: &str, is: &Value, how: &str) -> Value { json!({ "label": label, "is": is, "as": how }) }
/// What is on this screen comes from Kafka, which tells nobody that it is another way by now: it is asked for again every so many seconds.
pub fn again(seconds: i64) -> Value { json!({ "again": { "every": seconds } }) }
/// What `watch` says somebody should look at: how it is drawn, and a few words for where there is no room for its sentence.
pub fn sign(how: &Value) -> (&'static str, &'static str) {
    match text(how).as_str() {
        "offline" => ("broken", "No leader"), "stuck" => ("broken", "Stuck on one message"), "lost" => ("broken", "Lost messages"), "losing" => ("warn", "Will lose messages"),
        "stopped" => ("empty", "No members"), "rebalancing" => ("moving", "Rebalancing"), "copies" => ("warn", "Out of sync"), "late" => ("warn", "Far behind"), "failed" => ("warn", "Has failed messages"), "broken" => ("broken", "Has failed"), _ => ("warn", "Needs a look"),
    }
}
/// The same as a note above what it is about: its sentence, and since when. `ways`: where one looks next.
pub fn note(one: &Value, watched: &Value, ways: Vec<Value>) -> Value {
    let (sign, _) = sign(&one["how"]);
    let mut facts = vec![];
    // (What was so when anybody first looked began before that, and nobody knows when.)
    if !one["since"].is_null() { facts.push(json!({ "label": if one["since"] == watched["since"] { "Since before" } else { "Since" }, "is": one["since"], "as": "when", "before": true })); }
    if !one["at"].is_null() { facts.push(json!({ "label": "the first at", "is": one["at"], "as": "when", "before": true })); }
    json!({ "note": { "title": one["says"], "sign": sign, "tone": if sign == "broken" { json!("bad") } else { Value::Null }, "facts": facts, "ways": ways } })
}
/// Whether what waits to be read is worth a look: more than comes in within a minute. (As long as nobody knows how much that is, more than a thousand.)
pub fn late(lag: &Value, rate: &Value) -> bool { int(lag) as f64 > rate.as_f64().map_or(1000.0, |rate| rate * 60.0) }

/// What there is to show; or, where Kafka did not say it, why, and it is asked for again. A panel that only fails would say nothing of the reason.
pub fn pieces(said: Result<Vec<Value>>) -> Vec<Value> {
    said.unwrap_or_else(|e| vec![again(5), json!({ "trouble": { "title": match e.status { Some(404) => "Not here", Some(403) => "Not allowed", Some(409 | 422) => "This cannot be done", _ => "Kafka cannot be asked now" }, "text": e.message, "sign": "broken" } })])
}
pub fn shown(said: Result<Vec<Value>>) -> Result { screens::show(pieces(said)) }
/// Whether nobody answered: then what was seen last is worth more than nothing. (Whoever says no, or that something is not there, has answered.)
pub fn away(e: &Error) -> bool { !matches!(e.status, Some(400..=499)) }
/// Above what was seen last of something that cannot be asked now: why not, and from when it is.
pub fn last_seen(e: &Error, at: &Value) -> Value {
    json!({ "note": { "title": "Kafka cannot be asked now", "text": e.message, "sign": "broken", "tone": "bad", "facts": [{ "label": "What is below was last seen", "is": at, "as": "when", "before": true }] } })
}
/// The same, of something that has a name and may not be there: where one goes from there is a way back, "All topics".
pub fn named(said: Result<Vec<Value>>, back: &str, to: Value) -> Vec<Value> {
    match said {
        Err(e) if e.status == Some(404) => vec![again(5), json!({ "trouble": { "title": e.message, "text": "It may have another name, or it was deleted.", "ways": [{ "label": back, "to": to }] } })],
        said => pieces(said),
    }
}

/// What a change would come to, before anybody makes it (`Would` in `web/said.ts`). `said`: what the component that makes it answered when it was only tried. What the rules say
/// of it stands below `pieces`, each with whose rule it is, and the button is called by that: "Delete", or "Ask payments to agree". Where a rule refuses it there is none.
pub fn would(said: &Value, button: &str, loses: bool, mut pieces: Vec<Value>) -> Value {
    let says = list(&said["says"]);
    let mut agree: Vec<String> = says.iter().filter_map(|rule| Some(rule["agree"].as_str()?.to_string())).collect();
    agree.sort();
    agree.dedup();
    // (Of what is not done nobody has to read what it would come to.)
    if says.iter().any(|rule| rule["refuses"] == true) { return json!({ "pieces": rules(&says), "button": null }); }
    pieces.extend(rules(&says));
    let button = if agree.is_empty() { json!(button) } else { json!(format!("Ask {} to agree", agree.join(" and "))) };
    json!({ "pieces": pieces, "button": button, "lose": loses && agree.is_empty() })
}
/// What rules say of a change, one below the other.
pub fn rules(says: &[Value]) -> Vec<Value> {
    says.iter().map(|rule| {
        let (refuses, agree) = (rule["refuses"] == true, text(&rule["agree"]));
        let means = if refuses { "So this is not done.".to_string() } else if agree.is_empty() { String::new() } else { format!("Nothing is changed before somebody of {agree} has agreed.") };
        json!({ "note": { "title": rule["text"], "text": means, "sign": if refuses { "broken" } else { "warn" }, "tone": if refuses { json!("bad") } else { Value::Null }, "facts": [{ "label": "Rule", "is": rule["by"], "as": "text", "before": true }],
            "by": if rule["team"].is_null() { Value::Null } else { json!({ "team": rule["team"], "title": rule["by"], "from": rule["by"], "release": rule["release"] }) } } })
    }).collect()
}
/// How many of something there are, as a figure of its own.
pub fn many(of: &Value, one: &str) -> Value { fact(&format!("{one}{}", if *of == json!(1) { "" } else { "s" }), of, "number") }
/// What a setting was, and what it is then. Its name says what it is measured in, and nobody has to read milliseconds.
pub fn setting(name: &str, was: &Value, is: &Value) -> Value {
    let how = if name.ends_with(".ms") { "span" } else if name.ends_with(".bytes") { "size" } else { "code" };
    // (Below 0, and as high as numbers go, are how Kafka says that there is no limit.)
    let value = |v: &Value| match text(v).parse::<i64>() { Ok(n) if how != "code" => json!({ "is": Some(n).filter(|n| *n >= 0 && *n < i64::MAX), "none": "no limit" }), _ => json!({ "is": v, "none": "none" }) };
    json!({ "label": name, "was": value(was), "is": value(is), "as": how })
}
/// Where a group is in each partition that `groups` says it moves in, before and after; nothing where it stays.
pub fn offsets(said: &Value, was: &str, is: &str) -> Option<Value> {
    let one = said["topic"].is_string();
    let moved: Vec<Value> = list(&said["partitions"]).iter().filter(|p| p["from"] != p["to"]).map(|p| {
        let (topic, partition) = (text(&p["topic"]), int(&p["partition"]));
        json!({ "label": if one || topic.is_empty() { format!("partition {partition}") } else { format!("{topic} {partition}") }, "was": { "is": p["from"], "none": "none" }, "is": { "is": p["to"], "none": "none" }, "as": "id" })
    }).collect();
    (!moved.is_empty()).then(|| json!({ "turns": { "label": if one { said["topic"].clone() } else { json!("Offsets") }, "was": was, "is": is, "of": moved } }))
}
/// As much of a text as a line has room for.
const LINE: usize = 260;
/// A key or a value of a message, as `messages` tells it, in a line. `none`: what is said where there is nothing.
pub fn written(said: &Value, none: &str) -> Value {
    match text(&said["as"]).as_str() {
        "none" => json!({ "is": null, "none": none }),
        "bytes" => json!({ "is": null, "none": format!("{} bytes", int(&said["bytes"])) }),
        "packed" => json!({ "is": said["text"], "sign": "warn" }),
        _ => json!(text(&said["text"]).chars().take(LINE).collect::<String>()),
    }
}
/// A value. Where it is text, that is said before it: most of them are JSON, and half a JSON looks like a whole one at first.
pub fn value(said: &Value) -> Value {
    let is = written(said, "no value");
    if said["as"] == "text" { json!({ "is": is, "before": "no JSON" }) } else { is }
}
/// Headers in which a message says what it is, where a topic has several kinds: as CloudEvents has it, as an outbox does, and as many write it by hand.
const TYPES: [&str; 5] = ["type", "ce_type", "eventType", "event-type", "event_type"];
/// What a message is, if it says so.
pub fn kind(message: &Value) -> Value { list(&message["headers"]).into_iter().find(|h| TYPES.contains(&text(&h["name"]).as_str())).map_or(Value::Null, |h| h["value"].clone()) }
/// All settings of a topic or a broker (`own`), as Kafka tells them, and where each value comes from. Each leads to a screen of its own, where it is set.
pub fn settings(all: &[Value], own: &str, to: impl Fn(&str) -> Value) -> Value {
    let rows: Vec<Value> = all.iter().map(|s| {
        let (name, from) = (text(&s["name"]), text(&s["from"]));
        let here = if own == "topic" { from == "topic" } else { from != "default" };
        let whose = match (own, from.as_str()) { (_, "default") => "Kafka's default", ("topic", "topic") => "this topic", ("topic", _) => "the brokers", (_, "broker") => "this broker", (_, "brokers") => "all brokers", (_, "file") => "its own file", _ => from.as_str() };
        json!({ "id": name, "to": to(&name), "kinds": if here { vec!["all", "here"] } else { vec!["all"] }, "cells": [
            name, { "is": s["value"], "none": if s["secret"] == true { "not shown" } else { "none" } }, { "is": whose, "tone": if here { Value::Null } else { json!("quiet") } }, { "is": s["says"], "tone": "quiet" },
        ] })
    }).collect();
    json!({ "table": { "label": "Settings", "beside": true, "find": "Find a setting", "sorted": { "by": "name", "down": false }, "rows": rows,
        "kinds": [{ "is": "all", "label": "All" }, { "is": "here", "label": if own == "topic" { "Set for this topic" } else { "Not Kafka's default" } }],
        "columns": [column("name", "Setting", "code", 1), column("value", "Value", "code", 2), column("from", "Comes from", "text", 4), column("says", "What it does", "text", 3)] } })
}
/// Where there is one thing to fill in, whatever is wrong is said there, and not under the name somebody else has for it.
pub fn said_at(input: &str) -> impl Fn(Error) -> Error + '_ {
    move |e| {
        let said = e.fields.iter().map(|(_, says)| says.clone()).collect::<Vec<_>>().join(". ");
        if said.is_empty() { e } else { Error { fields: vec![(input.into(), said)], ..e } }
    }
}
/// Why somebody wants a change, for whoever has to agree to it, and for whoever looks later.
pub fn because() -> Value { json!({ "name": "because", "label": "Why", "long": true, "says": "It is kept with the change, for whoever has to agree and whoever looks later" }) }
/// What asks what a change would come to, while somebody fills it in. It only looks, and what was filled in is in no address: it can be long, or nobody else's to read.
pub fn checks(path: String, body: Value) -> Value { json!({ "label": "", "method": "QUERY", "path": path, "body": body }) }
/// The button that makes a change: it leads to the line that is kept about it, which says what came of it.
pub fn does(label: &str, method: &str, path: String, body: Value, cluster: &str) -> Value {
    json!({ "label": label, "method": method, "path": path, "body": body, "go": screens::to("cluster/change", &[("cluster", cluster), ("change", "{change.id}")]) })
}

/// `n` of something, in words: "1 topic", "41 topics", "287,248 messages".
pub fn count(n: i64, one: &str) -> String {
    let digits = n.unsigned_abs().to_string();
    let apart = digits.as_bytes().rchunks(3).rev().map(|three| String::from_utf8_lossy(three)).collect::<Vec<_>>().join(",");
    format!("{}{apart} {one}{}", if n < 0 { "-" } else { "" }, if n == 1 { "" } else { "s" })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_message_says_what_it_is_in_one_of_its_headers() {
        let says = |headers: Value| kind(&json!({ "headers": headers }));
        assert_eq!(says(json!([{ "name": "id", "value": "7" }, { "name": "ce_type", "value": "loan.ended" }])), "loan.ended");
        assert_eq!((says(json!([{ "name": "trace", "value": "a" }])), says(Value::Null)), (Value::Null, Value::Null));
    }

    #[test]
    fn half_a_json_is_not_taken_for_a_whole_one() {
        assert_eq!(value(&json!({ "as": "text", "text": "{\"title\":\"Mo" })), json!({ "is": "{\"title\":\"Mo", "before": "no JSON" }));
        assert_eq!(value(&json!({ "as": "json", "text": "{}" })), "{}");
        assert_eq!(value(&json!({ "as": "none", "text": null }))["none"], "no value");
    }

    #[test]
    fn numbers_in_sentences_have_commas() {
        let said: Vec<String> = [0, 1, 999, 1000, 287_248, 1_000_000].map(|n| count(n, "message")).into();
        assert_eq!(said, ["0 messages", "1 message", "999 messages", "1,000 messages", "287,248 messages", "1,000,000 messages"]);
    }

    #[test]
    fn a_setting_is_written_as_what_it_measures() {
        let kept = setting("retention.ms", &json!("604800000"), &json!("-1"));
        assert_eq!((&kept["as"], &kept["was"]["is"], &kept["is"]), (&json!("span"), &json!(604_800_000), &json!({ "is": null, "none": "no limit" })));
        assert_eq!(setting("cleanup.policy", &json!("delete"), &json!("compact"))["is"]["is"], "compact");
    }

    #[test]
    fn a_button_says_what_happens_when_it_is_pressed() {
        let rule = |more: Value| json!({ "says": [{ "text": "A rule", "by": "a-rule", "refuses": more["refuses"] == true, "agree": more["agree"] }] });
        let button = |said: Value| would(&said, "Delete", true, vec![json!({ "text": "what it comes to" })]);
        assert_eq!(button(json!({}))["button"], "Delete");
        assert_eq!(button(json!({}))["lose"], true);
        // (A rule that only says something changes nothing about it.)
        assert_eq!(button(rule(json!({})))["button"], "Delete");
        let asks = button(rule(json!({ "agree": "payments" })));
        assert_eq!((&asks["button"], &asks["lose"]), (&json!("Ask payments to agree"), &json!(false)));
        let refused = button(rule(json!({ "refuses": true })));
        assert_eq!((&refused["button"], list(&refused["pieces"]).len()), (&Value::Null, 1));
    }
}
