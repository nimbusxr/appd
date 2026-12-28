//! What was changed in a cluster, by whom and why; and what waits until somebody agrees, who does that here.
use appd::*;
use appd::screens::{Panel, Way};
use kafka_pieces::{again, column, fact, many, named, offsets, rules, setting, shown, FACE};

mod asked;

component!(handle);

fn handle(request: &Request) -> Result {
    match request.target() {
        ("activate", _) => {
            FACE.screen("cluster/:cluster/changes", "Changes")?;
            FACE.panel(Panel::new("changes").screen("cluster/changes").entrypoint("Changes"))?;
            FACE.screen("cluster/:cluster/change/:change", "Change")?;
            FACE.panel(Panel::new("change").screen("cluster/change").entrypoint("Change"))?;
            FACE.nav(Way::new("changes").label("Changes").to("cluster/changes").icon("changes").order(40).entrypoint("Way"))?;
            Ok(Value::Null)
        }
        // How many wait for whoever looks. (Where nobody signs in, nobody can agree to anything.)
        ("Way", "badge") => {
            let cluster = screens::Asked::of(request.arg(0)).param("cluster");
            if cluster.is_empty() || subject().is_none() { return Ok(json!({})); }
            let waits = list(&call("changes", "list", json!([cluster, { "outcome": "waits" }]))?["changes"]).iter().filter(|c| may(c, "agree")).count();
            Ok(if waits > 0 { json!({ "badge": waits }) } else { json!({}) })
        }
        ("Changes", "render") => shown(changes(&screens::Asked::of(request.arg(0)).param("cluster"))),
        ("Change", "render") => {
            let asked = screens::Asked::of(request.arg(0));
            let (cluster, id) = (asked.param("cluster"), asked.param("change"));
            let all = screens::to("cluster/changes", &[("cluster", &cluster)]);
            let line = call("changes", "get", json!([cluster, { "change": id }]));
            let title = line.as_ref().map_or("Change".to_string(), |line| format!("{} {}", what(&line["what"]), on(line)));
            let mut pieces = named(line.and_then(|line| one(&cluster, &line)), "All changes", all.clone());
            pieces.push(json!({ "beside": { "to": all } }));
            screens::show_titled(title, pieces)
        }
        _ => unknown(request),
    }
}

fn may(line: &Value, what: &str) -> bool { list(&line["may"]).contains(&json!(what)) }

/// What was asked for, whatever has come of it.
fn what(of: &Value) -> &'static str {
    match text(of).as_str() {
        "topics.create" => "Create topic", "topics.set" => "Change the settings of", "topics.grow" => "Add partitions to", "topics.empty" => "Delete the messages of", "topics.delete" => "Delete topic", "messages.send" => "Send a message to",
        "groups.move" => "Move the offsets of", "groups.forget" => "Forget a topic of", "groups.delete" => "Delete group", "groups.back" => "Put back the offsets of",
        "brokers.set" => "Change the settings of broker", "acls.add" => "Add an access rule for", "acls.remove" => "Remove an access rule for",
        "schemas.add" => "Add a version of", "schemas.compatibility" => "Change the compatibility of", "schemas.delete" => "Delete schema",
        "connectors.create" => "Create connector", "connectors.set" => "Change the settings of", "connectors.pause" => "Pause", "connectors.resume" => "Resume", "connectors.stop" => "Stop", "connectors.restart" => "Restart", "connectors.delete" => "Delete connector",
        "failed.send" => "Send failed messages back to", "failed.leave" => "Leave failed messages of", _ => "Change",
    }
}
/// What it was asked of. (What holds for all schemas is written down as "*".)
fn on(line: &Value) -> String { match text(&line["on"]).as_str() { "*" => "all schemas".into(), on => on.into() } }
/// Whether it was refused by nobody else than whoever wanted it.
fn taken_back(line: &Value) -> bool { !line["by"].is_null() && line["by"] == line["refusedBy"] }
/// What has come of it, with its sign.
fn outcome(line: &Value) -> (&'static str, String) {
    match text(&line["outcome"]).as_str() {
        "done" => ("ok", "Done".into()), "failed" | "begun" if !line["part"].is_null() => ("warn", "Done only in part".into()), "waits" => ("moving", format!("Waits for {}", list(&line["agree"]).iter().map(text).collect::<Vec<_>>().join(" and "))),
        "refused" => ("empty", if taken_back(line) { "Taken back" } else { "Refused" }.into()), "failed" => ("broken", "Kafka did not take it".into()),
        _ if line["why"].is_null() => ("moving", "Is being done".into()), _ => ("warn", "Nobody knows whether it was done".into()),
    }
}

/// So many of them, the newest. (They stay for 400 days.)
const MANY: usize = 500;

fn changes(cluster: &str) -> Result<Vec<Value>> {
    let said = call("changes", "list", json!([cluster, { "limit": MANY.to_string() }]))?;
    let all = list(&said["changes"]);
    // (Where nobody signs in, a column for who it was would say nothing.)
    let known = all.iter().any(|line| !line["by"].is_null());
    let rows: Vec<Value> = all.iter().map(|line| {
        let (sign, says) = outcome(line);
        let mut kinds = vec!["all".to_string(), text(&line["outcome"])];
        if may(line, "agree") { kinds.push("yours".into()); }
        let mut cells = vec![json!(what(&line["what"])), json!(on(line)), json!({ "is": says, "sign": sign }), line["at"].clone(), json!({ "is": line["because"], "tone": "quiet" })];
        if known { cells.insert(3, json!({ "is": line["by"]["name"], "none": "nobody", "tone": "quiet" })); }
        json!({ "id": line["id"], "to": screens::to("cluster/change", &[("cluster", cluster), ("change", &text(&line["id"]))]), "kinds": kinds, "cells": cells })
    }).collect();
    let mut kinds = vec![json!({ "is": "all", "label": "All" })];
    if rows.iter().any(|row| list(&row["kinds"]).contains(&json!("yours"))) { kinds.push(json!({ "is": "yours", "label": "Wait for you" })); }
    kinds.extend([json!({ "is": "waits", "label": "Wait" }), json!({ "is": "refused", "label": "Refused" })]);
    let mut columns = vec![column("what", "Change", "name", 1), column("on", "Of", "code", 2), column("outcome", "What came of it", "text", 3), column("at", "When", "when", 4), column("because", "Why", "text", 6)];
    if known { columns.insert(3, column("by", "By", "text", 5)); }
    Ok(vec![again(5), json!({ "head": { "title": "Changes" } }), json!({ "table": {
        "label": "Changes", "one": "change", "beside": true, "find": if known { "Find by what, on what, by whom or why" } else { "Find by what, on what or why" }, "kinds": kinds, "sorted": { "by": "at", "down": true }, "rows": rows,
        "columns": columns,
        "foot": if said["next"].is_null() { json!([]) } else { json!([{ "label": "the newest ones, of more", "is": MANY, "as": "number" }]) },
        "none": { "title": "Nothing was changed here yet", "text": "Every change made with this console is written down here, with who made it and why." },
    } })])
}

/// One of them: what has come of it, what it changed, and what whoever looks may do about it.
fn one(cluster: &str, line: &Value) -> Result<Vec<Value>> {
    let ((sign, says), waits, id) = (outcome(line), line["outcome"] == "waits", text(&line["id"]));
    let mut ways = vec![];
    let (what, on) = (text(&line["what"]), text(&line["on"]));
    let done = line["outcome"] == "done";
    if what.starts_with("topics.") && what != "topics.delete" && (done || what != "topics.create") { ways.push(json!({ "label": "Look at the topic", "to": screens::to("cluster/topic", &[("cluster", cluster), ("topic", &on)]) })); }
    if what.starts_with("groups.") && what != "groups.delete" { ways.push(json!({ "label": "Look at the group", "to": screens::to("cluster/group", &[("cluster", cluster), ("group", &on)]) })); }
    if what.starts_with("schemas.") && what != "schemas.delete" && on != "*" { ways.push(json!({ "label": "Look at the schema", "to": screens::to("cluster/schema", &[("cluster", cluster), ("subject", &on)]) })); }
    if let (true, Some((connect, name))) = (what.starts_with("connectors.") && what != "connectors.delete" && (done || what != "connectors.create"), on.split_once('/')) {
        ways.push(json!({ "label": "Look at the connector", "to": screens::to("cluster/connector", &[("cluster", cluster), ("connect", connect), ("connector", name)]) }));
    }
    if what == "brokers.set" { ways.push(json!({ "label": "Look at the broker", "to": screens::to("cluster/broker/settings", &[("cluster", cluster), ("broker", &on)]) })); }
    if what.starts_with("acls.") { ways.push(json!({ "label": "Look at the rules", "to": screens::to("cluster/acls", &[("cluster", cluster)]) })); }
    if what.starts_with("failed.") {
        let (topic, reason) = (text(&line["did"]["in"]), text(&line["with"]["reason"]));
        let to = if topic.is_empty() || reason.is_empty() { screens::to("cluster/failed", &[("cluster", cluster)]) } else { screens::to("cluster/failed/reason", &[("cluster", cluster), ("topic", &topic), ("reason", &reason)]) };
        ways.push(json!({ "label": "Look at what failed", "to": to }));
    }
    if what.starts_with("groups.") && done { ways.push(json!({ "label": "Put its offsets back", "beside": true, "to": screens::to("cluster/group/back", &[("cluster", cluster), ("group", &on), ("of", &id)]) })); }
    let mut pieces = vec![json!({ "note": { "title": says, "text": if taken_back(line) { &Value::Null } else { &line["why"] }, "sign": sign, "ways": ways, "tone": if sign == "broken" { json!("bad") } else { Value::Null } } })];
    if waits { pieces.insert(0, again(10)); }
    let mut pairs = vec![json!({ "label": "By", "as": "text", "is": { "is": who(&line["by"]), "none": "nobody signs in here" } }), fact("When", &line["at"], "moment")];
    if !text(&line["because"]).is_empty() { pairs.push(fact("Why", &line["because"], "text")); }
    for one in list(&line["agreed"]) { pairs.push(fact("Agreed", &json!(who(&one)), "text")); }
    if !line["refusedBy"].is_null() && !taken_back(line) { pairs.push(fact("Refused by", &json!(who(&line["refusedBy"])), "text")); }
    pieces.push(json!({ "pairs": { "pairs": pairs } }));
    // Since it was asked for something may have changed: whoever agrees sees what it comes to now, and everybody else what it came to then.
    let now = may(line, "agree").then(|| call("changes", "agree", json!([cluster, { "change": id, "try": true }])));
    let comes_to = now.as_ref().and_then(|now| now.as_ref().ok()).unwrap_or(&line["did"]);
    pieces.extend(asked::asked(cluster, line, comes_to));
    pieces.extend(did(comes_to, &line["before"]));
    // (Once it is decided, what the rules said is only of interest if one of them refused it.)
    let said: Vec<Value> = list(&line["says"]).into_iter().filter(|rule| waits || rule["refuses"] == true).collect();
    pieces.extend(rules(&said));
    let does = |label: &str, what: &str, body: Value| json!({ "label": label, "method": "POST", "path": format!("/clusters/{cluster}/changes/{id}/{what}"), "body": body });
    if let Some(now) = now {
        let would = match now {
            Ok(_) => json!({ "pieces": [], "button": "Agree" }),
            Err(no) => json!({ "pieces": [{ "note": { "title": "It cannot be done any more", "text": no.message, "sign": "broken", "tone": "bad" } }], "button": null }),
        };
        pieces.push(json!({ "form": { "name": "agree", "inputs": [], "would": would, "does": [does("Agree", "agree", json!({}))] } }));
    }
    if may(line, "refuse") {
        let own = !may(line, "agree");
        let why = json!({ "name": "why", "label": "Why not", "long": true, "says": "Whoever wanted it reads this" });
        pieces.push(json!({ "form": { "name": "refuse", "inputs": if own { vec![] } else { vec![why] }, "would": { "pieces": [], "button": if own { "Take it back" } else { "Refuse" }, "quiet": true }, "does": [does("", "refuse", if own { json!({}) } else { json!({ "why": screens::chosen("why") }) })] } }));
    }
    Ok(pieces)
}
/// "Dana Whitfield, orders", or null where it was nobody.
fn who(person: &Value) -> Option<String> {
    Some(std::iter::once(person["name"].as_str()?.to_string()).chain(list(&person["groups"]).iter().map(text)).collect::<Vec<_>>().join(", "))
}

/// What a change came to, as far as numbers say it: what is another way since, and what went. (`was`: what is kept of how it was before.)
fn did(did: &Value, was: &Value) -> Vec<Value> {
    let (mut pieces, mut figures) = (vec![], vec![]);
    let turns = |label: &str, was: &Value, is: &Value| json!({ "turns": { "label": "What", "was": "Before", "is": "After", "of": [{ "label": label, "was": { "is": was, "none": "none" }, "is": { "is": is, "none": "as for all" }, "as": "text" }] } });
    if did.get("compatibility").is_some() { pieces.push(turns("compatibility", &was["compatibility"], &did["compatibility"])); }
    if did["version"].is_number() { pieces.push(turns("latest version", &was["version"], &did["version"])); }
    if did["versions"].is_array() { let of = list(&did["versions"]).iter().map(text).collect::<Vec<_>>().join(", "); pieces.push(json!({ "pairs": { "pairs": [fact("Versions", &json!(of), "text"), fact("Gone", &json!(if did["forever"] == true { "for good" } else { "hidden: messages that were written with it can still be read" }), "text")] } })); }
    // (Of a topic these are its partitions, and of a connector what it does.)
    if !did["from"].is_null() { pieces.push(json!({ "turns": { "label": "What", "was": "Before", "is": "After", "of": [{ "label": if did["from"].is_number() { "partitions" } else { "state" }, "was": did["from"], "is": did["to"], "as": if did["from"].is_number() { "number" } else { "text" } }] } })); }
    for (name, one) in [("partitions", "partition"), ("copies", "replica")] { if did["topic"][name].is_number() { figures.push(many(&did["topic"][name], one)); } }
    let messages = |of: &Value, how: &str| { let n = list(of).len(); fact(&format!("message{} {how}", if n == 1 { "" } else { "s" }), &json!(n), "number") };
    if did["sent"].is_null() && did["messages"].is_array() { figures.push(messages(&did["messages"], "left alone")); }
    if did["sent"].is_array() { figures.push(messages(&did["sent"], "sent")); }
    if let (Some(was), Some(is)) = (did["before"].as_object(), did["after"].as_object()) {
        let of: Vec<Value> = is.iter().map(|(name, is)| setting(name, was.get(name).unwrap_or(&Value::Null), is)).collect();
        if !of.is_empty() { pieces.push(json!({ "turns": { "label": "What", "was": "Before", "is": "After", "of": of } })); }
    }
    pieces.extend(offsets(did, "Before", "After"));
    for (name, label, how) in [("records", "messages went", "many"), ("bytes", "on disk", "size"), ("again", "messages read again", "many"), ("skipped", "messages never read", "many"), ("unread", "messages not read", "many")] {
        let label = if did[name] == 1 { label.replacen("messages", "message", 1) } else { label.to_string() };
        if did[name].is_number() { figures.push(fact(&label, &did[name], how)); }
    }
    if !figures.is_empty() { pieces.insert(0, json!({ "figures": figures })); }
    pieces
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_has_come_of_a_change_is_said_in_words() {
        let says = |line: Value| outcome(&line).1;
        assert_eq!(says(json!({ "outcome": "waits", "agree": ["payments", "platform"] })), "Waits for payments and platform");
        let dana = json!({ "id": "dana", "name": "Dana Whitfield" });
        assert_eq!(says(json!({ "outcome": "refused", "by": dana, "refusedBy": { "id": "priya" } })), "Refused");
        assert_eq!(says(json!({ "outcome": "refused", "by": dana, "refusedBy": dana })), "Taken back");
        assert_eq!(says(json!({ "outcome": "failed", "part": { "done": 1, "of": 2 } })), "Done only in part");
        assert_eq!(says(json!({ "outcome": "begun", "why": null })), "Is being done");
        assert_eq!(says(json!({ "outcome": "begun", "why": "Kafka did not answer" })), "Nobody knows whether it was done");
    }

    #[test]
    fn what_a_change_came_to_is_what_is_another_way_and_what_went() {
        let set = did(&json!({ "before": { "retention.ms": "604800000" }, "after": { "retention.ms": null } }), &Value::Null);
        assert_eq!(set[0]["turns"]["of"][0]["was"]["is"], 604_800_000);
        assert_eq!(set[0]["turns"]["of"][0]["is"]["none"], "none");
        let deleted = did(&json!({ "records": 0, "bytes": 0, "readBy": [] }), &Value::Null);
        assert_eq!(list(&deleted[0]["figures"]).len(), 2);
        for (n, says) in [(1, "message went"), (2, "messages went")] { assert_eq!(did(&json!({ "records": n }), &Value::Null)[0]["figures"][0]["label"], says); }
        assert!(did(&json!({ "topic": "books" }), &Value::Null).is_empty());
        let fits = did(&json!({ "compatibility": null }), &json!({ "compatibility": "FULL" }));
        assert_eq!((&fits[0]["turns"]["of"][0]["was"]["is"], &fits[0]["turns"]["of"][0]["is"]["none"]), (&json!("FULL"), &json!("as for all")));
    }
}
