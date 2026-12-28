//! What messages have to look like, as the cluster's Schema Registry has it: every schema, its versions, and what each of them changed.
use appd::*;
use appd::screens::{Panel, Way};
use kafka_pieces::{again, column, fact, named, shown, FACE};

mod changes;

component!(handle);

fn handle(request: &Request) -> Result {
    match request.target() {
        ("activate", _) => {
            FACE.screen("cluster/:cluster/schemas", "Schemas")?;
            FACE.panel(Panel::new("schemas").screen("cluster/schemas").entrypoint("Schemas"))?;
            FACE.screen("cluster/:cluster/schema/:subject", "Schema")?;
            FACE.panel(Panel::new("schema").screen("cluster/schema").entrypoint("Schema"))?;
            FACE.screen("cluster/:cluster/schema/:subject/versions", "Versions")?;
            FACE.panel(Panel::new("versions").screen("cluster/schema/versions").entrypoint("Versions"))?;
            for (id, screen) in [("head", "cluster/schema"), ("versions-head", "cluster/schema/versions")] { FACE.panel(Panel::new(id).screen(screen).entrypoint("Head").slot("hero"))?; }
            FACE.screen("cluster/:cluster/schema/:subject/version/:version", "Version")?;
            FACE.panel(Panel::new("version").screen("cluster/schema/version").entrypoint("Version"))?;
            for (screen, under) in [("cluster/schemas/add", "cluster/:cluster/schemas/add"), ("cluster/schemas/compatibility", "cluster/:cluster/schemas/compatibility"),
                ("cluster/schema/add", "cluster/:cluster/schema/:subject/add"), ("cluster/schema/compatibility", "cluster/:cluster/schema/:subject/compatibility"), ("cluster/schema/delete", "cluster/:cluster/schema/:subject/delete")] {
                FACE.screen(under, "Change")?;
                FACE.panel(Panel::new(&screen.replace('/', "-")).screen(screen).entrypoint("Change"))?;
            }
            FACE.nav(Way::new("schemas").label("Schemas").to("cluster/schemas").icon("schemas").order(33))?;
            Ok(Value::Null)
        }
        ("Schemas", "render") => shown(schemas(&screens::Asked::of(request.arg(0)).param("cluster"))),
        ("Would", _) => {
            let http = request.http();
            ok(changes::comes_to(&http.param("cluster"), &http.param("change"), &http.body)?)
        }
        ("Do", _) => {
            let http = request.http();
            let said = changes::made(&http.param("cluster"), &http.param("change"), &http.body, false)?;
            Ok(json!({ "status": if said["change"]["outcome"] == "waits" { 202 } else { 200 }, "body": said }))
        }
        (panel @ ("Head" | "Schema" | "Versions" | "Version" | "Change"), "render") => {
            let asked = screens::Asked::of(request.arg(0));
            let (cluster, subject) = (asked.param("cluster"), asked.param("subject"));
            let (list, own) = (screens::to("cluster/schemas", &[("cluster", &cluster)]), |screen: &str| screens::to(screen, &[("cluster", &cluster), ("subject", &subject)]));
            let one = || call("schemas", "get", json!([cluster, { "subject": subject }]));
            let (title, said, beside) = match panel {
                "Head" => (subject.clone(), one().map(|s| head(&cluster, &s, &asked.screen)), None),
                "Schema" => (subject.clone(), one().map(|s| schema(&cluster, &s)), None),
                "Versions" => (subject.clone(), one().map(|s| versions(&cluster, &s)), None),
                "Version" => (format!("Version {} of {subject}", asked.param("version")), one().and_then(|s| version(&s, &asked.param("version"))), Some(own("cluster/schema/versions"))),
                _ => {
                    let what = asked.screen.rsplit('/').next().unwrap_or("");
                    (changes::title(what, &subject), changes::form(&cluster, &subject, what), Some(if subject.is_empty() { list.clone() } else { own("cluster/schema") }))
                }
            };
            let mut pieces = named(said, "All schemas", list);
            pieces.extend(beside.map(|to| json!({ "beside": { "to": to } })));
            screens::show_titled(title, pieces)
        }
        _ => unknown(request),
    }
}

pub fn kind(of: &Value) -> &'static str { match text(of).as_str() { "protobuf" => "Protobuf", "json-schema" => "JSON Schema", "avro" => "Avro", _ => "" } }
/// How a schema of this kind is laid out.
pub fn laid(of: &Value) -> &'static str { if *of == "protobuf" { "text" } else { "json" } }
/// When a new version is let in, by what the registry calls it.
pub fn lets_in(level: &str) -> &'static str {
    match level {
        "NONE" => "Every new version is let in, whether it fits or not.",
        "BACKWARD" => "A new version is let in if whoever reads with it can read the messages of the last one.",
        "BACKWARD_TRANSITIVE" => "A new version is let in if whoever reads with it can read the messages of all before.",
        "FORWARD" => "A new version is let in if whoever still reads with the last one can read its messages.",
        "FORWARD_TRANSITIVE" => "A new version is let in if whoever still reads with any of those before can read its messages.",
        "FULL" => "A new version is let in if it and the last one can each read the messages of the other.",
        "FULL_TRANSITIVE" => "A new version is let in if it and all before can each read the messages of the other.",
        _ => "",
    }
}
/// The level that holds for one, whether it is its own or everybody's.
pub fn level(schema: &Value) -> String { text(if schema["compatibility"].is_null() { &schema["usual"] } else { &schema["compatibility"] }) }

fn schemas(cluster: &str) -> Result<Vec<Value>> {
    let said = call("schemas", "list", json!([cluster]))?;
    let rows: Vec<Value> = list(&said["subjects"]).iter().map(|s| {
        let topics = list(&s["topics"]).iter().map(text).collect::<Vec<_>>().join(", ");
        json!({ "id": s["subject"], "to": screens::to("cluster/schema", &[("cluster", cluster), ("subject", &text(&s["subject"]))]), "kinds": ["all", s["kind"]], "cells": [
            s["subject"], kind(&s["kind"]), s["version"], s["id"], { "is": Some(topics).filter(|all| !all.is_empty()), "none": "no topic is called like it", "tone": "quiet" },
        ] })
    }).collect();
    let mut kinds = vec![json!({ "is": "all", "label": "All" })];
    for of in ["avro", "protobuf", "json-schema"] { if rows.iter().any(|row| list(&row["kinds"]).contains(&json!(of))) { kinds.push(json!({ "is": of, "label": kind(&json!(of)) })); } }
    let way = |label: &str, screen: &str| json!({ "label": label, "beside": true, "to": screens::to(screen, &[("cluster", cluster)]) });
    Ok(vec![again(30), json!({ "head": { "title": "Schemas", "text": lets_in(&text(&said["compatibility"])), "more": { "label": "Change", "ways": [way("Add a schema", "cluster/schemas/add"), way("Compatibility for all", "cluster/schemas/compatibility")] } } }), json!({ "table": {
        "label": "Schemas", "find": "Find by name or topic", "kinds": kinds, "sorted": { "by": "subject", "down": false }, "rows": rows,
        "columns": [column("subject", "Subject", "name", 1), column("kind", "Type", "text", 2), column("version", "Version", "id", 3), column("id", "Id", "id", 5), column("topics", "Topics", "text", 4)],
        "none": { "title": "No schemas yet", "text": "A schema appears here when it is added, or when an application registers one." },
    } })])
}

/// What both screens of a schema begin with.
fn head(cluster: &str, s: &Value, screen: &str) -> Vec<Value> {
    let subject = text(&s["subject"]);
    let to = |screen: &str| screens::to(screen, &[("cluster", cluster), ("subject", &subject)]);
    let way = |label: &str, screen: &str, loses: bool| json!({ "label": label, "loses": loses, "beside": true, "to": to(screen) });
    let tab = |label: &str, on: &str, count: Option<usize>| json!({ "label": label, "count": count, "here": on == screen, "to": to(on) });
    vec![again(30), json!({ "head": { "title": subject, "text": lets_in(&level(s)), "trail": [{ "label": "Schemas", "to": screens::to("cluster/schemas", &[("cluster", cluster)]) }],
        "facts": [fact("type", &json!(kind(&s["kind"])), "text"), fact("version", &s["version"], "id"), fact("id", &s["id"], "id"), fact("compatibility", &json!(level(s)), "text")],
        "more": { "label": "Change", "ways": [way("Add a version", "cluster/schema/add", false), way("Compatibility", "cluster/schema/compatibility", false), way("Delete", "cluster/schema/delete", true)] },
    } }), json!({ "tabs": [tab("Schema", "cluster/schema", None), tab("Versions", "cluster/schema/versions", Some(list(&s["versions"]).len()))] })]
}

/// The latest version, and what it belongs to.
fn schema(cluster: &str, s: &Value) -> Vec<Value> {
    let other = |label: &str, of: &Value| { let (subject, version) = (text(&of["subject"]), text(&of["version"])); json!({ "label": label, "as": "text", "is": { "is": format!("{subject}, version {version}"), "to": screens::to("cluster/schema", &[("cluster", cluster), ("subject", &subject)]) } }) };
    let mut pairs: Vec<Value> = list(&s["topics"]).iter().map(|topic| json!({ "label": "Topic", "as": "text", "is": { "is": topic, "to": screens::to("cluster/topic", &[("cluster", cluster), ("topic", &text(topic))]) } })).collect();
    pairs.extend(list(&s["references"]).iter().map(|of| other("Made of", of)));
    pairs.extend(list(&s["usedBy"]).iter().map(|of| other("Part of", of)));
    let mut pieces = vec![json!({ "code": { "title": "Schema", "text": s["text"], "as": laid(&s["kind"]) } })];
    if !pairs.is_empty() { pieces.insert(0, json!({ "pairs": { "pairs": pairs } })); }
    pieces
}

fn versions(cluster: &str, s: &Value) -> Vec<Value> {
    let rows: Vec<Value> = list(&s["versions"]).iter().map(|v| {
        let n = text(&v["version"]);
        json!({ "id": n, "to": screens::to("cluster/schema/version", &[("cluster", cluster), ("subject", &text(&s["subject"])), ("version", &n)]), "cells": [format!("Version {n}"), v["at"], v["id"], kind(&v["kind"])] })
    }).rev().collect();
    vec![json!({ "table": { "label": "Versions", "beside": true, "rows": rows, "columns": [column("version", "Version", "name", 1), column("at", "Added", "when", 2), column("id", "Id", "id", 3), column("kind", "Type", "text", 4)] } })]
}

/// One version, and what is another way in it than in the one before.
fn version(s: &Value, n: &str) -> Result<Vec<Value>> {
    let all = list(&s["versions"]);
    let Some(i) = all.iter().position(|v| text(&v["version"]) == n) else { return refuse(404, format!("{} has no version {n}", text(&s["subject"]))) };
    let (v, before) = (&all[i], i.checked_sub(1).map(|i| &all[i]));
    Ok(vec![
        json!({ "pairs": { "pairs": [fact("Added", &v["at"], "moment"), fact("Id", &v["id"], "id"), fact("Type", &json!(kind(&v["kind"])), "text")] } }),
        json!({ "code": { "title": before.map_or("Schema".into(), |before| format!("Changed since version {}", text(&before["version"]))), "text": v["text"], "as": laid(&v["kind"]), "was": before.map(|before| before["text"].clone()) } }),
    ])
}
