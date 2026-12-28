//! Messages that somebody could not handle and put aside: by what was wrong with them, what those of one reason have in common, and what is done with them.
use appd::*;
use appd::screens::{Panel, Way};
use kafka_pieces::{again, column, count, fact, named, shown, FACE};

mod changes;

component!(handle);

fn handle(request: &Request) -> Result {
    match request.target() {
        ("activate", _) => {
            FACE.screen("cluster/:cluster/failed", "Failed messages")?;
            FACE.panel(Panel::new("failed").screen("cluster/failed").entrypoint("Failed"))?;
            FACE.screen("cluster/:cluster/failed/:topic/reason/:reason", "Reason")?;
            FACE.panel(Panel::new("reason").screen("cluster/failed/reason").entrypoint("Reason"))?;
            for what in ["send", "leave"] {
                FACE.screen(&format!("cluster/:cluster/failed/:topic/reason/:reason/{what}"), "Change")?;
                FACE.panel(Panel::new(what).screen(&format!("cluster/failed/reason/{what}")).entrypoint("Change"))?;
            }
            FACE.nav(Way::new("failed").label("Failed messages").to("cluster/failed").icon("failed").order(31))?;
            Ok(Value::Null)
        }
        ("Failed", "render") => shown(failed(&screens::Asked::of(request.arg(0)).param("cluster"))),
        ("Would", _) => {
            let http = request.http();
            ok(changes::comes_to(&http.param("cluster"), &http.param("change"), &http.body)?)
        }
        ("Do", _) => {
            let http = request.http();
            let said = changes::made(&http.param("cluster"), &http.param("change"), &http.body, false)?;
            Ok(json!({ "status": if said["change"]["outcome"] == "waits" { 202 } else { 200 }, "body": said }))
        }
        (panel @ ("Reason" | "Change"), "render") => {
            let asked = screens::Asked::of(request.arg(0));
            let at = At { cluster: asked.param("cluster"), topic: asked.param("topic"), reason: asked.param("reason") };
            let what = asked.screen.rsplit('/').next().unwrap_or("");
            let found = at.get();
            let title = found.as_ref().map_or("Failed messages".into(), why);
            let (title, said) = if panel == "Reason" { (title, found.map(|r| reason(&at, &r))) } else { (changes::title(what).to_string(), found.and_then(|r| changes::form(&at, &r, what))) };
            let list = screens::to("cluster/failed", &[("cluster", &at.cluster)]);
            let mut pieces = named(said, "All failed messages", list.clone());
            pieces.push(json!({ "beside": { "to": list } }));
            screens::show_titled(title, pieces)
        }
        _ => unknown(request),
    }
}

/// Where the messages are that failed for one reason: in which topic, and which reason.
pub struct At { pub cluster: String, pub topic: String, pub reason: String }
impl At {
    pub fn to(&self, screen: &str) -> Value { screens::to(screen, &[("cluster", &self.cluster), ("topic", &self.topic), ("reason", &self.reason)]) }
    pub fn get(&self) -> Result {
        let said = call("failed", "list", json!([self.cluster, { "topic": self.topic }]))?;
        list(&said["reasons"]).into_iter().find(|r| r["id"] == self.reason.as_str()).map_or_else(|| refuse(404, "Nothing failed for this reason any more"), Ok)
    }
}

/// What was wrong, as whoever put them aside wrote it down. Where nobody did, what can be seen of them.
pub fn why(r: &Value) -> String {
    match (r["why"].as_str(), text(&r["looks"]).as_str()) {
        (Some(why), _) => why.into(),
        (_, "none") => "No reason given: no value".into(), (_, "text") => "No reason given: value is no JSON".into(), (_, "bytes") => "No reason given: value unreadable".into(),
        _ => "No reason given".into(),
    }
}
/// What is not shown, and why: people would take the rest for all there is.
fn missing(looked: &[Value]) -> Vec<Value> {
    looked.iter().filter_map(|one| {
        let (topic, seen, all) = (text(&one["topic"]), int(&one["records"]), int(&one["all"]));
        if let Some(gone) = list(&one["missing"]).first() { return Some(json!({ "note": { "title": format!("Not all of {topic} is shown"), "text": gone["why"], "sign": "warn" } })); }
        (seen < all).then(|| json!({ "note": { "title": format!("Not all of {topic} was looked at"), "text": format!("It has {}. These are the reasons of the newest {}.", count(all, "message"), count(seen, "message")), "sign": "warn" } }))
    }).collect()
}

fn failed(cluster: &str) -> Result<Vec<Value>> {
    let said = call("failed", "list", json!([cluster]))?;
    let rows: Vec<Value> = list(&said["reasons"]).iter().map(|r| {
        let (topic, id, open) = (text(&r["in"]), text(&r["id"]), int(&r["open"]));
        json!({ "id": format!("{topic} {id}"), "kinds": ["all", if open > 0 { "open" } else { "dealt" }], "to": screens::to("cluster/failed/reason", &[("cluster", cluster), ("topic", &topic), ("reason", &id)]), "find": r["example"], "cells": [
            why(r), { "is": open, "tone": if open > 0 { Value::Null } else { json!("quiet") } }, topic, r["last"], { "is": r["group"], "none": "not written down", "tone": "quiet" }, r["first"], { "is": r["class"], "none": "none" },
        ] })
    }).collect();
    let topics: Vec<String> = list(&said["topics"]).iter().map(text).collect();
    let mut pieces = vec![again(15), json!({ "head": { "title": "Failed messages", "text": "What somebody could not handle and put aside, by what was wrong with it." } })];
    pieces.extend(missing(&list(&said["looked"])));
    pieces.push(json!({ "table": {
        "label": "Reasons", "find": "Find by reason, topic or group", "beside": true, "rows": rows,
        "kinds": [{ "is": "all", "label": "All" }, { "is": "open", "label": "Not dealt with" }, { "is": "dealt", "label": "Dealt with" }],
        "columns": [column("why", "Reason", "name", 1), column("open", "Not dealt with", "many", 2), column("in", "Put aside in", "text", 3), column("last", "Last", "when", 4), column("group", "Group", "text", 6), column("first", "First", "when", 7), column("class", "Exception", "code", 5)],
        "none": { "title": "Nothing failed", "text": if topics.is_empty() { "This cluster has no topic for messages that failed. How such topics are called is said in the composition.".to_string() } else { format!("Nothing is in {}.", topics.join(", ")) } },
    } }));
    Ok(pieces)
}

fn reason(at: &At, r: &Value) -> Vec<Value> {
    let (open, sent, left, failed_again) = (int(&r["open"]), int(&r["sent"]), int(&r["left"]), int(&r["again"]));
    let way = |label: &str, screen: &str| json!({ "label": label, "beside": true, "to": at.to(screen) });
    let one = json!({ "label": "Look at one", "to": screens::to("cluster/topic/message", &[("cluster", &at.cluster), ("topic", &at.topic), ("partition", &text(&r["message"]["partition"])), ("offset", &text(&r["message"]["offset"]))]) });
    let mut pieces = vec![again(15)];
    pieces.push(if open > 0 { json!({ "note": { "title": format!("{} not dealt with", count(open, "message")), "sign": "warn", "ways": [way("Send back", "cluster/failed/reason/send"), way("Leave them", "cluster/failed/reason/leave"), one] } }) }
        else { json!({ "note": { "title": "All of them are dealt with", "sign": "ok", "ways": [one] } }) });
    if failed_again > 0 {
        pieces.push(json!({ "note": { "title": format!("{} failed again after {} sent back", count(failed_again, "message"), if failed_again == 1 { "it was" } else { "they were" }), "text": "What was wrong is still wrong, or it is the message itself.", "sign": "broken", "tone": "bad" } }));
    }
    if sent + left > 0 { pieces.push(json!({ "figures": [fact("sent back", &json!(sent), "many"), fact("left alone", &json!(left), "many")] })); }
    let to_topic = |name: &Value| json!({ "is": name, "to": if name.is_null() { Value::Null } else { screens::to("cluster/topic", &[("cluster", &at.cluster), ("topic", &text(name))]) }, "none": "not written down" });
    let group = json!({ "is": r["group"], "none": "not written down", "to": if r["group"].is_null() { Value::Null } else { screens::to("cluster/group", &[("cluster", &at.cluster), ("group", &text(&r["group"]))]) } });
    pieces.push(json!({ "pairs": { "pairs": [
        json!({ "label": "Was in", "as": "text", "is": to_topic(&r["topic"]) }), json!({ "label": "Put aside in", "as": "text", "is": to_topic(&r["in"]) }), json!({ "label": "Failed in group", "as": "text", "is": group }),
        fact("First", &r["first"], "moment"), fact("Last", &r["last"], "moment"),
    ] } }));
    let alike: Vec<Value> = r["alike"].as_object().into_iter().flatten().map(|(name, is)| fact(name, &if is.is_string() || is.is_number() { is.clone() } else { json!(is.to_string()) }, "data")).collect();
    if !alike.is_empty() { pieces.push(json!({ "pairs": { "title": "The same in all of them", "pairs": alike, "code": true } })); }
    if !r["example"].is_null() { pieces.push(json!({ "code": { "title": "As it was written down", "text": r["example"], "as": "trace" } })); }
    pieces
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reason_nobody_wrote_down_says_what_can_be_seen() {
        assert_eq!(why(&json!({ "why": "request timed out", "looks": null })), "request timed out");
        assert_eq!(why(&json!({ "why": null, "looks": "none" })), "No reason given: no value");
        assert_eq!(why(&json!({ "why": null, "looks": "json" })), "No reason given");
    }

    #[test]
    fn what_was_not_looked_at_is_said() {
        assert!(missing(&[json!({ "topic": "loans.dlt", "records": 5, "all": 5, "missing": [] })]).is_empty());
        let part = missing(&[json!({ "topic": "loans.dlt", "records": 5000, "all": 90_000, "missing": [] })]);
        assert_eq!(part[0]["note"]["text"], "It has 90,000 messages. These are the reasons of the newest 5,000 messages.");
        let away = missing(&[json!({ "topic": "loans.dlt", "records": 0, "all": null, "missing": [{ "partition": null, "why": "Broker 2 does not answer" }] })]);
        assert_eq!(away[0]["note"]["text"], "Broker 2 does not answer");
    }
}
