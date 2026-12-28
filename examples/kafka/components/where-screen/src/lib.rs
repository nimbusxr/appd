//! Every message with one key, in whichever topic, in the order of their time: which way something went, and who has not read of it yet.
use appd::*;
use appd::screens::{Panel, Way};
use kafka_pieces::{column, kind, shown, value, FACE};

component!(handle);

fn handle(request: &Request) -> Result {
    match request.target() {
        ("activate", _) => {
            // (`asked`: what somebody looks for, so that a link says it too.)
            FACE.screen("cluster/:cluster/where/:asked", "Find by key")?;
            FACE.panel(Panel::new("where").screen("cluster/where").entrypoint("Where"))?;
            FACE.nav(Way::new("where").label("Find by key").to("cluster/where").icon("find").order(32))?;
            Ok(Value::Null)
        }
        ("Where", "render") => {
            let asked = screens::Asked::of(request.arg(0));
            shown(Ok(page(&asked.param("cluster"), filled(&asked.param("asked")))))
        }
        ("Rows", _) => {
            let http = request.http();
            ok(rows(&http.param("cluster"), &http.query)?)
        }
        _ => unknown(request),
    }
}

fn page(cluster: &str, filled: Value) -> Vec<Value> {
    let kept = |name: &str, label: &str, is: &str, rank: i64| screens::with(column(name, label, is, rank), "sorts", json!(false));
    vec![json!({ "head": { "title": "Find by key", "text": "Every message with one key, in all topics, in the order they were written." } }), json!({ "feed": {
        "label": "Messages with one key", "order": "time",
        "columns": [kept("time", "Timestamp", "moment", 2), kept("topic", "Topic", "name", 1), kept("partition", "Partition", "id", 7), kept("offset", "Offset", "id", 6), screens::with(kept("type", "Type", "text", 4), "some", json!(true)), kept("waits", "Read", "text", 3), kept("value", "Value", "data", 5)],
        "ask": { "method": "GET", "path": format!("/clusters/{cluster}/where/rows") },
        "to": screens::to("cluster/topic/message", &[("cluster", cluster), ("topic", "{cells.1}"), ("partition", "{cells.2}"), ("offset", "{cells.3}")]),
        "self": { "to": screens::to("cluster/where", &[("cluster", cluster), ("asked", "{asked}")]) },
        "filled": filled,
        "inputs": [
            { "name": "key", "label": "Key, such as order-088004" },
            { "name": "partitions", "label": "Where to look", "options": [{ "is": "", "label": "Where Kafka puts this key" }, { "is": "all", "label": "All partitions" }] },
        ],
        "says": { "live": "", "newer": "", "show": "", "found": "found", "stop": "Stop", "on": "Search further" },
        "none": { "title": "Which key?", "text": "The number of an order or a customer: whatever your programs use as the key of a message." },
        "missed": { "title": "No message has this key", "text": "A topic that was given more partitions later may have it in another one: look in all partitions." },
    } })]
}

/// What is looked for, as it is in the address of this screen: "key=order-088004&partitions=all".
fn filled(asked: &str) -> Value {
    let mut filled = json!({});
    for (name, is) in asked.split('&').filter_map(|one| one.split_once('=')) {
        if ["key", "partitions"].contains(&name) { filled[name] = json!(is.replace("%26", "&").replace("%2F", "/").replace("%25", "%")); }
    }
    filled
}

/// Some of them. Whoever asks goes on with `next` until there is none: the topics are looked through one after the other.
fn rows(cluster: &str, asked: &Value) -> Result {
    let key = text(&asked["key"]).trim().to_string();
    if key.is_empty() { return Ok(json!({ "rows": [] })); }
    let said = call("where", "find", json!([cluster, { "key": key, "after": asked["after"], "everywhere": asked["partitions"] == "all" }]))?;
    let looked = &said["looked"];
    Ok(json!({
        "rows": list(&said["messages"]).iter().map(row).collect::<Vec<_>>(), "next": said["next"], "looks": true,
        "facts": [{ "label": "messages looked at", "is": looked["records"], "as": "many", "adds": true }, { "label": format!("of {} topics", text(&looked["of"])), "is": looked["topics"], "as": "number" }],
        // (Who is told that nothing was found has to know where nobody could look.)
        "notes": list(&said["missing"]).iter().map(|one| json!({ "title": format!("Not looked into {}", text(&one["topic"])), "text": one["why"], "sign": "warn" })).collect::<Vec<_>>(),
    }))
}
fn row(m: &Value) -> Value {
    let groups = list(&m["groups"]);
    let waits: Vec<String> = groups.iter().filter(|g| g["read"] != true).map(|g| text(&g["group"])).collect();
    json!({ "id": format!("{}/{}/{}", text(&m["topic"]), int(&m["partition"]), int(&m["offset"])), "cells": [
        m["time"], m["topic"], m["partition"], m["offset"], kind(m),
        if waits.is_empty() { json!({ "is": null, "none": if groups.is_empty() { "no group reads it" } else { "all have read it" }, "tone": "quiet" }) } else { json!({ "is": format!("not yet by {}", waits.join(", ")), "tone": "wait" }) }, value(&m["value"]),
    ] })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn who_has_not_read_a_message_is_named() {
        let waits = |groups: Value| row(&json!({ "time": 1, "topic": "loans", "partition": 0, "offset": 7, "value": { "as": "none" }, "groups": groups }))["cells"][5].clone();
        assert_eq!(waits(json!([{ "group": "archive", "read": true }, { "group": "reminders", "read": false }]))["is"], "not yet by reminders");
        assert_eq!(waits(json!([{ "group": "archive", "read": true }]))["none"], "all have read it");
        assert_eq!(waits(json!([]))["none"], "no group reads it");
    }

    #[test]
    fn a_link_says_what_is_looked_for() {
        assert_eq!(filled("key=a%2Fb%26c&partitions=all&other=1"), json!({ "key": "a/b&c", "partitions": "all" }));
    }
}
