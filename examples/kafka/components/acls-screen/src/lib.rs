//! Who may do what in a cluster: its access rules, each as a sentence.
use appd::*;
use appd::screens::{Panel, Way};
use kafka_pieces::{acl::{may, on}, again, because, checks, column, count, does, named, shown, would, FACE};

component!(handle);

fn handle(request: &Request) -> Result {
    match request.target() {
        ("activate", _) => {
            FACE.screen("cluster/:cluster/acls", "Access rules")?;
            FACE.panel(Panel::new("acls").screen("cluster/acls").entrypoint("Acls"))?;
            FACE.screen("cluster/:cluster/acls/add", "Add a rule")?;
            FACE.panel(Panel::new("add").screen("cluster/acls/add").entrypoint("Add"))?;
            FACE.screen("cluster/:cluster/acl/:acl", "Rule")?;
            FACE.panel(Panel::new("acl").screen("cluster/acl").entrypoint("Acl"))?;
            FACE.nav(Way::new("acls").label("Access rules").to("cluster/acls").icon("acls").order(38))?;
            Ok(Value::Null)
        }
        ("Acls", "render") => shown(acls(&screens::Asked::of(request.arg(0)).param("cluster"))),
        ("Add" | "Acl", "render") => {
            let asked = screens::Asked::of(request.arg(0));
            let cluster = asked.param("cluster");
            let all = screens::to("cluster/acls", &[("cluster", &cluster)]);
            let (title, said) = if request.target().0 == "Add" { ("Add a rule".to_string(), Ok(vec![add(&cluster)])) } else {
                let rule = found(&cluster, &asked.param("acl"));
                (rule.as_ref().map_or("Rule".into(), who), rule.and_then(|rule| one(&cluster, &rule)))
            };
            let mut pieces = named(said, "All access rules", all.clone());
            pieces.push(json!({ "beside": { "to": all } }));
            screens::show_titled(title, pieces)
        }
        ("Would", _) => {
            let http = request.http();
            ok(comes_to(&http.param("cluster"), &http.body)?)
        }
        ("Do", _) => {
            let http = request.http();
            let cluster = http.param("cluster");
            let said = match http.param("change").as_str() {
                "add" => made(&cluster, "add", &rule(&http.body), &http.body["because"], false)?,
                "remove" => made(&cluster, "remove", &found(&cluster, &text(&http.body["acl"]))?, &http.body["because"], false)?,
                _ => return refuse(404, "There is no such change"),
            };
            Ok(json!({ "status": if said["change"]["outcome"] == "waits" { 202 } else { 200 }, "body": said }))
        }
        _ => unknown(request),
    }
}

/// Kafka gives a rule no name. This is made of all that is in it: another rule has another.
fn id(rule: &Value) -> String {
    let all = ["who", "from", "may", "what", "kind", "name", "match"].map(|of| text(&rule[of])).join("\n");
    format!("{:016x}", all.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)))
}
fn found(cluster: &str, wanted: &str) -> Result { list(&call("acls", "list", json!([cluster]))?["acls"]).into_iter().find(|rule| id(rule) == wanted).map_or_else(|| refuse(404, "There is no such rule any more"), Ok) }

fn who(rule: &Value) -> String { match text(&rule["who"]).as_str() { "User:*" => "Everybody".into(), who => who.strip_prefix("User:").unwrap_or(who).into() } }
fn from(rule: &Value) -> Value { if rule["from"] == "*" || rule["from"].is_null() { json!({ "is": "any address", "tone": "quiet" }) } else { json!({ "is": rule["from"] }) } }

fn acls(cluster: &str) -> Result<Vec<Value>> {
    let said = call("acls", "list", json!([cluster]))?;
    let head = |ways: Vec<Value>| json!({ "head": { "title": "Access rules", "text": "Who may do what in this cluster.", "more": { "label": "Add a rule", "ways": ways } } });
    if said["on"] == false { return Ok(vec![again(60), head(vec![]), json!({ "note": { "title": "Nobody is asked who they are", "text": said["why"], "sign": "warn" } })]); }
    let rows: Vec<Value> = list(&said["acls"]).iter().map(|rule| {
        let denies = rule["may"] == false;
        json!({ "id": id(rule), "to": screens::to("cluster/acl", &[("cluster", cluster), ("acl", &id(rule))]), "kinds": ["all", if denies { "denies" } else { "allows" }], "find": format!("{} {}", text(&rule["who"]), text(&rule["name"])),
            "cells": [who(rule), if denies { json!({ "is": may(rule), "sign": "broken" }) } else { json!(may(rule)) }, on(rule), from(rule)] })
    }).collect();
    Ok(vec![again(30), head(vec![json!({ "label": "Add a rule", "beside": true, "to": screens::to("cluster/acls/add", &[("cluster", cluster)]) })]), json!({ "table": {
        "label": "Access rules", "find": "Find by who or what", "beside": true, "sorted": { "by": "who", "down": false }, "rows": rows,
        "kinds": [{ "is": "all", "label": "All" }, { "is": "allows", "label": "Allow" }, { "is": "denies", "label": "Forbid" }],
        "columns": [column("who", "Who", "name", 1), column("may", "May", "text", 2), column("on", "What", "text", 3), column("from", "From", "text", 4)],
        "none": { "title": "No rules yet", "text": "What nobody made a rule for is decided by how the brokers are set up." },
    } })])
}

fn one(cluster: &str, rule: &Value) -> Result<Vec<Value>> {
    let said = made(cluster, "remove", rule, &Value::Null, true)?;
    let note = if rule["may"] == false { "What it forbids is allowed then, if another rule allows it." } else { "Whoever is connected and has only this rule is refused from the next request on." };
    let body = json!({ "acl": id(rule), "because": screens::chosen("because") });
    Ok(vec![
        json!({ "pairs": { "pairs": [{ "label": "Who", "as": "text", "is": who(rule) }, { "label": "What", "as": "text", "is": format!("{} {}", may(rule), on(rule)) }, { "label": "From", "as": "text", "is": from(rule) }] } }),
        json!({ "form": { "name": format!("acl {}", id(rule)), "inputs": [because()], "would": would(&said, "Remove the rule", true, vec![json!({ "note": { "title": "If it is removed", "text": note, "sign": "warn" } })]), "does": [does("", "POST", format!("/clusters/{cluster}/acl/changed/remove"), body, cluster)] } }),
    ])
}

const DOES: [(&str, &str); 9] = [("read", "Read"), ("write", "Write"), ("create", "Create"), ("delete", "Delete"), ("describe", "See"), ("alter", "Alter"), ("describe-configs", "Read its settings"), ("alter-configs", "Change its settings"), ("all", "Everything")];
const KINDS: [(&str, &str); 4] = [("topic", "Topics"), ("group", "Consumer groups"), ("transaction", "Transactions"), ("cluster", "The cluster itself")];
fn options(of: &[(&str, &str)]) -> Vec<Value> { of.iter().map(|(is, label)| json!({ "is": is, "label": label })).collect() }

fn add(cluster: &str) -> Value {
    let chosen = screens::chosen;
    let mut body = json!({});
    for name in ["who", "may", "what", "kind", "match", "name", "from"] { body[name] = chosen(name); }
    let tries = checks(format!("/clusters/{cluster}/acl/would/add"), body.clone());
    body["because"] = chosen("because");
    json!({ "form": { "name": "add a rule", "tries": tries, "would": { "pieces": [], "button": "Add the rule", "idle": true }, "does": [does("", "POST", format!("/clusters/{cluster}/acl/changed/add"), body, cluster)], "inputs": [
        { "name": "who", "label": "Who", "as": "code", "says": "The name a program signs in with. * is everybody" },
        { "name": "may", "label": "May they?", "is": "yes", "options": [{ "is": "yes", "label": "They may" }, { "is": "no", "label": "They may not" }] },
        { "name": "what", "label": "What", "is": "read", "options": options(&DOES) },
        { "name": "kind", "label": "On", "is": "topic", "options": options(&KINDS) },
        { "name": "match", "label": "Which", "is": "exact", "options": [{ "is": "exact", "label": "One" }, { "is": "prefix", "label": "All that begin with" }, { "is": "any", "label": "All" }], "when": { "input": "kind", "is": ["topic", "group", "transaction"] } },
        { "name": "name", "label": "Name", "as": "code", "when": { "input": "match", "is": ["exact", "prefix"] } },
        { "name": "from", "label": "From", "as": "code", "says": "An IP address. Left empty: from anywhere" }, because(),
    ] } })
}
/// What was filled in, as Kafka has it.
fn rule(with: &Value) -> Value {
    let said = |name: &str| text(&with[name]).trim().to_string();
    let (who, cluster, every, from) = (said("who"), said("kind") == "cluster", said("match") == "any", said("from"));
    json!({ "who": if who.is_empty() || who.contains(':') { who } else { format!("User:{who}") }, "may": said("may") != "no", "what": with["what"], "kind": with["kind"], "from": if from.is_empty() { "*".into() } else { from },
        "name": if cluster { "kafka-cluster".into() } else if every { "*".into() } else { said("name") }, "match": if cluster || every { "exact" } else { with["match"].as_str().unwrap_or("exact") } })
}
fn made(cluster: &str, what: &str, rule: &Value, why: &Value, only_tried: bool) -> Result {
    let mut asked = json!({ "acls": [rule], "because": why });
    if only_tried { asked["try"] = json!(true); }
    // (It is asked about one rule: "acls.0.who" is what is called "who" here.)
    call("acls", what, json!([cluster, asked])).map_err(|e| Error { fields: e.fields.into_iter().map(|(field, says)| (field.trim_start_matches("acls.0").trim_start_matches('.').to_string(), says)).map(|(field, says)| (if field.is_empty() { "who".into() } else { field }, says)).collect(), ..e })
}
fn comes_to(cluster: &str, with: &Value) -> Result {
    let rule = rule(with);
    if text(&rule["who"]).is_empty() || text(&rule["name"]).is_empty() { return Ok(json!({ "pieces": [], "button": "Add the rule", "idle": true })); }
    let said = made(cluster, "add", &rule, &Value::Null, true)?;
    let read = json!({ "who": rule["who"], "may": rule["may"], "what": rule["what"], "kind": rule["kind"], "name": rule["name"], "match": if rule["name"] == "*" { json!("any") } else { rule["match"].clone() } });
    let mut note = json!({ "title": format!("{} {} {}", who(&read), may(&read), on(&read)), "sign": if rule["may"] == false { "warn" } else { "ok" } });
    if rule["kind"] == "topic" {
        if let Ok(all) = call("topics", "list", json!([cluster, {}])) { note["text"] = json!(fits(&read, &list(&all["topics"]).iter().map(|t| text(&t["name"])).collect::<Vec<_>>())); }
    }
    Ok(would(&said, "Add the rule", false, vec![json!({ "note": note })]))
}
/// Which topics a rule is about now.
fn fits(rule: &Value, topics: &[String]) -> String {
    let name = text(&rule["name"]);
    let those: Vec<&str> = topics.iter().map(String::as_str).filter(|topic| match text(&rule["match"]).as_str() { "any" => true, "prefix" => topic.starts_with(&name), _ => *topic == name }).collect();
    match those.len() { 0 => "No topic is called so yet.".into(), n if n > 4 => format!("That is {} now: {}, and others.", count(n as i64, "topic"), those[..4].join(", ")), n => format!("That is {} now: {}.", count(n as i64, "topic"), those.join(", ")) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rule_is_read_as_a_sentence() {
        let says = |rule: Value| format!("{} {} {}", who(&rule), may(&rule), on(&rule));
        assert_eq!(says(json!({ "who": "User:loans", "may": true, "what": "write", "kind": "topic", "name": "books.", "match": "prefix" })), "loans may write to topics that begin with books.");
        assert_eq!(says(json!({ "who": "User:*", "may": false, "what": "describe-configs", "kind": "group", "name": "*", "match": "any" })), "Everybody may not read the settings of all groups");
        assert_eq!(says(json!({ "who": "User:loans", "may": true, "what": "all", "kind": "cluster", "name": "kafka-cluster", "match": "exact" })), "loans may do everything with the cluster");
    }

    #[test]
    fn what_is_filled_in_is_written_as_kafka_has_it() {
        let made = rule(&json!({ "who": " loans ", "may": "no", "what": "read", "kind": "topic", "match": "any", "name": "left over", "from": "" }));
        assert_eq!(made, json!({ "who": "User:loans", "may": false, "what": "read", "kind": "topic", "name": "*", "match": "exact", "from": "*" }));
        assert_eq!(rule(&json!({ "who": "User:a", "kind": "cluster" }))["name"], "kafka-cluster");
    }

    #[test]
    fn it_says_which_topics_a_rule_is_about() {
        let topics = ["books.lent", "books.new", "loans"].map(String::from);
        assert_eq!(fits(&json!({ "name": "books.", "match": "prefix" }), &topics), "That is 2 topics now: books.lent, books.new.");
        assert_eq!(fits(&json!({ "name": "film", "match": "exact" }), &topics), "No topic is called so yet.");
    }
}
