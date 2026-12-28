//! The messages of a topic: a list on the topic's screen that goes on as far as one scrolls, and each of them as a screen of its own beside it.
//!
//! Whoever knows what the messages of some topics say can have a column of their own in that list: a `reader` of `messages.words`, registered with the `topics` it reads
//! (`["payments.*"]`), the `label` of its column, and its `team` and `title` for whoever wants to know whose it is. Its handler is asked to `read` with a topic and some
//! of its messages, and answers with a text for each of them, or null for one that it cannot read.
//!
//! Configuration: `releases`: true, and such a column says which release of its component it is from.
use appd::*;
use appd::screens::Panel;
use kafka_pieces::{column, kind, named, shown, value, written, FACE};

component!(handle);

fn handle(request: &Request) -> Result {
    match request.target() {
        ("activate", _) => {
            FACE.screen("cluster/:cluster/topic/:topic/message/:partition/:offset", "Message")?;
            FACE.panel(Panel::new("messages").screen("cluster/topic").entrypoint("Messages"))?;
            FACE.panel(Panel::new("message").screen("cluster/topic/message").entrypoint("Message"))?;
            Ok(Value::Null)
        }
        ("Messages", "render") => {
            let asked = screens::Asked::of(request.arg(0));
            shown(messages(&asked.param("cluster"), &asked.param("topic"), filled(&asked.param("asked"))))
        }
        ("Message", "render") => {
            let asked = screens::Asked::of(request.arg(0));
            let title = format!("Partition {}, offset {}", asked.param("partition"), asked.param("offset"));
            let topic = screens::to("cluster/topic", &[("cluster", &asked.param("cluster")), ("topic", &asked.param("topic"))]);
            screens::show_titled(title, named(message(&asked), "The messages there are", topic))
        }
        ("Rows", _) => {
            let http = request.http();
            ok(rows(&http.param("cluster"), &http.param("topic"), &http.query)?)
        }
        ("Counts", _) => {
            let http = request.http();
            let to = now() as i64;
            let (_, span, slices) = SPANS.iter().find(|(_, span, _)| text(&http.query["span"]) == span.to_string()).unwrap_or(&SPANS[1]);
            let shape = call("messages", "shape", json!([http.param("cluster"), { "topic": http.param("topic"), "from": to - span, "to": to, "slices": slices }]))?;
            ok(json!({ "from": shape["from"], "step": shape["step"], "counts": shape["records"] }))
        }
        _ => unknown(request),
    }
}

/// Of how long one can see how many there were, and in how many steps.
const SPANS: [(&str, i64, i64); 3] = [("1 hour", 3_600_000, 60), ("24 hours", 86_400_000, 144), ("7 days", 604_800_000, 168)];
/// So many come with the screen, and so many each time after that.
const FIRST: i64 = 200;
const MORE: i64 = 500;

fn messages(cluster: &str, topic: &str, filled: Value) -> Result<Vec<Value>> {
    // (What is looked for may take a while: the list asks for it by itself, and the page is there meanwhile.)
    let first = if filled == json!({}) { rows(cluster, topic, &json!({ "limit": FIRST }))? } else { Value::Null };
    let sorted = |name: &str, label: &str, is: &str, rank: i64| screens::with(column(name, label, is, rank), "sorts", json!(false));
    let readers = readers(topic)?;
    let mut columns = vec![sorted("time", "Timestamp", "moment", 2), sorted("partition", "Partition", "id", 6), sorted("offset", "Offset", "id", 5), sorted("key", "Key", "code", 3), screens::with(sorted("type", "Type", "text", 4), "some", json!(true))];
    columns.extend(readers.iter().map(|r| {
        let mut by = json!({ "team": r.data["team"], "title": r.data["title"], "from": r.owner });
        if config()["releases"] == true { by["release"] = json!({ "name": r.release.name, "version": r.release.version }); }
        screens::with(sorted(&r.owner, &text(&r.data["label"]), "text", 1), "by", by)
    }));
    columns.push(sorted("value", "Value", "data", 1));
    Ok(vec![json!({ "feed": {
        "label": "Messages",
        "columns": columns,
        "ask": { "method": "GET", "path": format!("/clusters/{cluster}/topics/{topic}/rows") },
        "to": screens::to("cluster/topic/message", &[("cluster", cluster), ("topic", topic), ("partition", "{cells.1}"), ("offset", "{cells.2}")]),
        "self": { "to": screens::to("cluster/topic", &[("cluster", cluster), ("topic", topic), ("asked", "{asked}")]) },
        "first": first, "filled": filled,
        "inputs": [
            { "name": "from", "label": "Where to begin", "options": [
                { "is": "newest", "label": "Newest", "live": true }, { "is": "oldest", "label": "Oldest" },
                { "is": "time:", "label": "Time", "asks": { "label": "Go to a time", "as": "moment" } }, { "is": "offset:", "label": "Offset", "asks": { "label": "Go to an offset, in each partition", "as": "id" } },
            ] },
            { "name": "find", "label": "total>100, key=order-0881, partition=3, or any text", "many": true },
        ],
        "over": { "label": "Messages of the last", "span": SPANS[1].1, "spans": SPANS.map(|(label, is, _)| json!({ "label": label, "is": is })), "ask": { "method": "GET", "path": format!("/clusters/{cluster}/topics/{topic}/counts") }, "fills": "from", "is": "time:" },
        "every": 1, "beside": true,
        "says": { "live": "Live", "newer": "newer", "show": "Show them", "found": "found", "stop": "Stop", "on": "Search further" },
        "none": { "title": "No messages here yet", "text": "The first one shows up here by itself." },
        "missed": { "title": "No message fits", "text": "Nothing in this topic has all of it." },
    } })])
}

/// Who has something to say of the messages in a topic.
fn readers(topic: &str) -> Result<Vec<Entry>> {
    let reads = |name: &str| name.strip_suffix('*').map_or(name == topic, |begins| topic.starts_with(begins));
    Ok(entries("messages.words", "reader")?.into_iter().filter(|r| list(&r.data["topics"]).iter().any(|name| reads(&text(name)))).collect())
}

/// What is looked for in a topic, as it is in the address of its screen: "from=oldest&find=total>100&find=key=order-0881".
fn filled(asked: &str) -> Value {
    let (mut filled, mut find) = (json!({}), vec![]);
    for (name, is) in asked.split('&').filter_map(|one| one.split_once('=')) {
        let is = is.replace("%26", "&").replace("%2F", "/").replace("%25", "%");
        match name { "from" => filled["from"] = json!(is), "find" => find.push(is), _ => {} }
    }
    if !find.is_empty() { filled["find"] = json!(find); }
    filled
}

/// Some of them, for the list: from where, and with what in them, is what whoever asks says.
fn rows(cluster: &str, topic: &str, asked: &Value) -> Result {
    let readers = readers(topic)?;
    let mut with = json!({ "topic": topic, "letters": if readers.is_empty() { LINE } else { READ }, "limit": if asked["limit"].is_null() { json!(MORE) } else { asked["limit"].clone() } });
    for name in ["from", "after", "partitions"] { if !text(&asked[name]).is_empty() { with[name] = asked[name].clone(); } }
    let (mut headers, mut fields) = (vec![], vec![]);
    let wanted: Vec<String> = match (parse(&text(&asked["find"])), &asked["find"]) { (Value::Array(all), _) => all.iter().map(text).collect(), (_, one) => vec![text(one)] };
    for one in wanted.iter().map(|one| one.trim()).filter(|one| !one.is_empty()) {
        match one.split_once('=') {
            Some(("key", key)) => with["key"] = json!(key),
            Some(("partition", n)) => with["partitions"] = json!(n),
            Some((header, value)) if header.starts_with("header.") => headers.push(format!("{}={value}", &header[7..])),
            _ if compares(one) => fields.push(one.to_string()),
            _ => with["text"] = json!(one),
        }
    }
    let looks_for = wanted.iter().any(|one| !one.trim().is_empty());
    with["header"] = json!(headers);
    with["field"] = json!(fields);
    let said = call("messages", "list", json!([cluster, with]))?;
    let looked = &said["looked"];
    let facts = if looks_for {
        json!([{ "label": "looked through", "is": looked["records"], "as": "many", "adds": true, "before": true }, { "label": "of", "is": looked["all"], "as": "many", "stays": true, "before": true }, { "label": "back to", "is": looked["at"], "as": "when", "before": true }])
    } else {
        json!([{ "label": "messages", "is": looked["all"], "as": "many", "stays": true }])
    };
    let messages = list(&said["messages"]);
    // (Who cannot say it now leaves their column empty, and the messages are there all the same.)
    let words: Vec<Vec<Value>> = if messages.is_empty() { vec![] } else { readers.iter().map(|r| invoke_entry("messages.words", r, "read", json!([topic, messages])).map_or(vec![], |said| list(&said))).collect() };
    let mut rows: Vec<Value> = messages.iter().enumerate().map(|(i, m)| row(m, words.iter().map(|said| said.get(i).cloned().unwrap_or(Value::Null)))).collect();
    let newest = matches!(text(&asked["from"]).as_str(), "" | "newest");
    // What came since then comes in the order of its time, and the list has the newest first. One goes on from where this answer ended.
    if newest && text(&asked["after"]).starts_with("on ") {
        rows.reverse();
        return Ok(json!({ "rows": rows, "live": said["next"], "facts": [], "looks": looks_for }));
    }
    Ok(json!({ "rows": rows, "next": if said["more"] == true { said["next"].clone() } else { Value::Null }, "live": if newest { said["live"].clone() } else { Value::Null }, "facts": facts, "looks": looks_for, "notes": missing(&list(&said["missing"])) }))
}
/// Partitions nobody can look into now: people would take the rest for all there is.
fn missing(partitions: &[Value]) -> Vec<Value> {
    let Some(first) = partitions.first() else { return vec![] };
    let all = partitions.iter().map(|one| int(&one["partition"]).to_string()).collect::<Vec<_>>().join(", ");
    vec![json!({ "title": format!("The messages of partition{} {all} are not here", if partitions.len() == 1 { "" } else { "s" }), "text": first["why"], "sign": "warn" })]
}
/// `carrier=dhl`, `total>100`: the name of a field, and what is said of it.
fn compares(said: &str) -> bool {
    said.find(['=', '>', '<', '!']).is_some_and(|at| at > 0 && said[..at].chars().all(|c| c.is_alphanumeric() || "._-".contains(c)))
}

/// As much of a value as a line has room for, and as much as whoever reads it is given. The message itself has all of it.
const LINE: i64 = 260;
const READ: i64 = 4000;
fn row(m: &Value, words: impl Iterator<Item = Value>) -> Value {
    let mut cells = vec![m["time"].clone(), m["partition"].clone(), m["offset"].clone(), written(&m["key"], "no key"), kind(m)];
    cells.extend(words);
    cells.push(value(&m["value"]));
    json!({ "id": format!("{}/{}", int(&m["partition"]), int(&m["offset"])), "cells": cells })
}

/// A key, which leads to all messages that have it. (In what is looked for there, %, & and / are written as in a query.)
fn same_key(cluster: &str, key: &Value) -> Value {
    let is = written(key, "no key");
    let Some(key) = is.as_str() else { return is };
    json!({ "is": key, "says": "Every message with this key", "to": screens::to("cluster/where", &[("cluster", cluster), ("asked", &format!("key={}", key.replace('%', "%25").replace('&', "%26").replace('/', "%2F")))]) })
}

/// One of them, whole.
fn message(asked: &screens::Asked) -> Result<Vec<Value>> {
    let (cluster, topic) = (asked.param("cluster"), asked.param("topic"));
    let m = call("messages", "get", json!([cluster, { "topic": topic, "partition": asked.param("partition"), "offset": asked.param("offset") }]))?;
    let (key, value) = (&m["key"], &m["value"]);
    let mut about = vec![json!({ "label": "Timestamp", "is": m["time"], "as": "moment" }), json!({ "label": "Key", "is": same_key(&cluster, key), "as": "code" }), json!({ "label": "Size", "is": int(&key["bytes"]) + int(&value["bytes"]), "as": "size" })];
    if !m["packed"].is_null() { about.push(json!({ "label": "Compressed with", "is": m["packed"], "as": "text" })); }
    let mut pieces = vec![json!({ "beside": { "to": screens::to("cluster/topic", &[("cluster", &cluster), ("topic", &topic)]) } }), json!({ "pairs": { "pairs": about } })];
    pieces.push(match text(&value["as"]).as_str() {
        "none" => json!({ "code": { "title": "Value", "none": "This message has no value. In a compacted topic that says: forget this key." } }),
        kind => json!({ "code": { "title": "Value", "text": value["text"], "as": kind, "note": match kind { "bytes" => json!("Neither JSON nor text: these are its bytes, as base64."), "text" => json!("This is no JSON. It is shown as it was written."), _ => Value::Null } } }),
    });
    let headers: Vec<Value> = list(&m["headers"]).iter().map(|h| json!({ "label": h["name"], "is": { "is": h["value"], "none": "no value" }, "as": "code" })).collect();
    if !headers.is_empty() { pieces.push(json!({ "pairs": { "title": "Headers", "pairs": headers, "code": true } })); }
    Ok(pieces)
}
