//! All topics of a cluster on one screen; and one of them on several: its partitions and its settings are here, and what is in it and who reads it others put there.
//! What can be changed of a topic is a screen each, beside the topic: it says what the change would come to, and what others say to it, before anybody makes it.
use appd::*;
use appd::screens::{Panel, Way};
use kafka_pieces::{again, away, because, checks, column, count, does, fact, last_seen, late, many, named, note, said_at, shown, sign, would, FACE};

component!(handle);

fn handle(request: &Request) -> Result {
    match request.target() {
        ("activate", _) => {
            FACE.screen("cluster/:cluster/topics", "Topics")?;
            FACE.panel(Panel::new("topics").screen("cluster/topics").entrypoint("Topics"))?;
            // (`asked`: what somebody looks for in it, for whoever shows what is in it.)
            FACE.screen("cluster/:cluster/topic/:topic/:asked", "Topic")?;
            FACE.screen("cluster/:cluster/topic/:topic/partitions", "Partitions")?;
            FACE.panel(Panel::new("partitions").screen("cluster/topic/partitions").entrypoint("Partitions"))?;
            FACE.screen("cluster/:cluster/topic/:topic/settings", "Settings")?;
            FACE.panel(Panel::new("settings").screen("cluster/topic/settings").entrypoint("Settings"))?;
            for (at, title) in [("setting/:setting", "Setting"), ("grow", "More partitions"), ("empty", "Delete its messages"), ("delete", "Delete")] {
                let name = at.split('/').next().unwrap_or(at);
                FACE.screen(&format!("cluster/:cluster/topic/:topic/{at}"), title)?;
                FACE.panel(Panel::new(name).screen(&format!("cluster/topic/{name}")).entrypoint("Change"))?;
            }
            FACE.screen("cluster/:cluster/topics/create", "Create a topic")?;
            FACE.panel(Panel::new("create").screen("cluster/topics/create").entrypoint("Create"))?;
            // What all screens of a topic begin with, also those that others have.
            for (id, screen) in [("topic", "cluster/topic"), ("topic-partitions", "cluster/topic/partitions"), ("topic-groups", "cluster/topic/groups"), ("topic-settings", "cluster/topic/settings")] { FACE.panel(Panel::new(id).screen(screen).entrypoint("Topic").slot("hero"))?; }
            FACE.nav(Way::new("topics").label("Topics").to("cluster/topics").icon("topics").order(20))?;
            Ok(Value::Null)
        }
        ("Topic", "render") => {
            let asked = screens::Asked::of(request.arg(0));
            let (cluster, name) = (asked.param("cluster"), asked.param("topic"));
            screens::show_titled(name.clone(), named(topic(&cluster, &name, &asked.screen), "All topics", screens::to("cluster/topics", &[("cluster", &cluster)])))
        }
        ("Partitions" | "Settings", "render") => {
            let asked = screens::Asked::of(request.arg(0));
            let (cluster, topic) = (asked.param("cluster"), asked.param("topic"));
            shown(if request.target().0 == "Settings" { settings(&cluster, &topic) } else { partitions(&cluster, &topic) })
        }
        ("Change", "render") => {
            let asked = screens::Asked::of(request.arg(0));
            let (cluster, topic, what) = (asked.param("cluster"), asked.param("topic"), asked.screen.rsplit('/').next().unwrap_or("").to_string());
            let at = screens::to(if what == "setting" { "cluster/topic/settings" } else { "cluster/topic" }, &[("cluster", &cluster), ("topic", &topic)]);
            let (title, form) = change(&cluster, &topic, &what, &asked.param("setting"));
            let mut pieces = named(form, "All topics", screens::to("cluster/topics", &[("cluster", &cluster)]));
            pieces.push(json!({ "beside": { "to": at } }));
            screens::show_titled(title, pieces)
        }
        ("Create", "render") => {
            let cluster = screens::Asked::of(request.arg(0)).param("cluster");
            screens::show(vec![create(&cluster), json!({ "beside": { "to": screens::to("cluster/topics", &[("cluster", &cluster)]) } })])
        }
        ("Create", _) => {
            let (cluster, asked) = (request.http().param("cluster"), &request.http().body);
            let number = |name: &str| match text(&asked[name]) { said if said.is_empty() => Value::Null, said => said.parse::<i64>().map_or(json!(said), |n| json!(n)) };
            let said = call("topics", "create", json!([cluster, { "name": asked["name"], "partitions": number("partitions"), "copies": number("copies"), "try": true }]))?;
            let of = &said["topic"];
            ok(would(&said, "Create", false, vec![json!({ "figures": [many(&of["partitions"], "partition"), many(&of["copies"], "replica")] })]))
        }
        ("Would", _) => {
            let http = request.http();
            ok(comes_to(&http.param("cluster"), &http.param("topic"), &http.param("change"), &text(&http.body["setting"]), &text(&http.body["is"]))?)
        }
        ("Topics", "render") => shown(topics(&screens::Asked::of(request.arg(0)).param("cluster"))),
        _ => unknown(request),
    }
}

/// What is to be known of a topic before one looks into it.
fn topic(cluster: &str, name: &str, screen: &str) -> Result<Vec<Value>> {
    let t = call("topics", "get", json!([cluster, { "topic": name }]))?;
    let mut facts = vec![many(&json!(list(&t["partitions"]).len()), "partition"), many(&t["copies"], "replica"), fact("on disk", &t["bytes"], "size")];
    if !t["rate"].is_null() { facts.push(fact("messages a second", &t["rate"], "rate")); }
    facts.push(json!({ "label": "retention", "is": { "is": t["keepMs"], "none": if text(&t["cleanup"]).contains("compact") { "the last of each key" } else { "for ever" } }, "as": "span" }));
    let way = |label: &str, screen: &str, loses: bool| json!({ "label": label, "loses": loses, "beside": true, "to": screens::to(screen, &[("cluster", cluster), ("topic", name)]) });
    let more = json!({ "label": "Change", "ways": [way("More partitions", "cluster/topic/grow", false), way("Delete its messages", "cluster/topic/empty", true), way("Delete the topic", "cluster/topic/delete", true)] });
    let mut pieces = vec![again(10), json!({ "head": { "title": name, "more": more, "facts": facts, "trail": [{ "label": "Topics", "to": screens::to("cluster/topics", &[("cluster", cluster)]) }] } })];
    for one in list(&t["attention"]) {
        let group = text(&one["group"]);
        let ways = if group.is_empty() { vec![] } else { vec![json!({ "label": group, "to": screens::to("cluster/group", &[("cluster", cluster), ("group", &group)]) })] };
        pieces.push(note(&one, &t["watched"], ways));
    }
    let tab = |label: &str, on: &str, count: Option<usize>| json!({ "label": label, "count": count, "here": on == screen, "to": screens::to(on, &[("cluster", cluster), ("topic", name)]) });
    pieces.push(json!({ "tabs": [
        tab("Messages", "cluster/topic", None), tab("Partitions", "cluster/topic/partitions", Some(list(&t["partitions"]).len())), tab("Consumer groups", "cluster/topic/groups", Some(list(&t["groups"]).len())), tab("Settings", "cluster/topic/settings", None),
    ] }));
    Ok(pieces)
}

/// Where each part of it is, and how much is in it. Its newest message opens beside it.
fn partitions(cluster: &str, topic: &str) -> Result<Vec<Value>> {
    let t = call("topics", "get", json!([cluster, { "topic": topic }]))?;
    let brokers = |all: &Value| list(all).iter().map(text).collect::<Vec<_>>().join(", ");
    let rows: Vec<Value> = list(&t["partitions"]).iter().map(|p| {
        let (n, next, copies, sync) = (text(&p["partition"]), int(&p["next"]), list(&p["copies"]).len(), list(&p["inSync"]).len());
        let newest = screens::to("cluster/topic/message", &[("cluster", cluster), ("topic", topic), ("partition", &n), ("offset", &(next - 1).to_string())]);
        json!({ "id": n, "to": if next > int(&p["first"]) { newest } else { Value::Null }, "cells": [
            p["partition"], p["records"], p["bytes"], p["first"], p["next"], { "is": p["leader"].as_i64().filter(|id| *id >= 0).map(|id| format!("broker {id}")), "none": "none", "sign": if int(&p["leader"]) < 0 { json!("broken") } else { Value::Null } },
            { "is": format!("{sync} of {copies}"), "sign": if sync < copies { json!("warn") } else { Value::Null } }, brokers(&p["copies"]),
        ] })
    }).collect();
    Ok(vec![again(5), json!({ "table": { "label": "Partitions", "beside": true, "sorted": { "by": "partition", "down": false }, "rows": rows, "columns": [
        column("partition", "Partition", "id", 1), column("records", "Messages", "many", 2), column("bytes", "Size", "size", 3), column("first", "First offset", "id", 6), column("next", "End offset", "id", 5),
        column("leader", "Leader", "text", 4), column("sync", "In sync", "text", 7), column("copies", "Replicas on", "text", 8),
    ] } })])
}

/// Everything that is set for it, and where each value comes from.
fn settings(cluster: &str, topic: &str) -> Result<Vec<Value>> {
    let all = list(&call("topics", "settings", json!([cluster, { "topic": topic }]))?["settings"]);
    Ok(vec![kafka_pieces::settings(&all, "topic", |setting| screens::to("cluster/topic/setting", &[("cluster", cluster), ("topic", topic), ("setting", setting)]))])
}

/// One change of a topic, as somebody would make it: its title, and what there is to fill in.
fn change(cluster: &str, topic: &str, what: &str, setting: &str) -> (String, Result<Vec<Value>>) {
    let at = format!("/clusters/{cluster}/topics/{topic}");
    let tries = |body: Value| checks(format!("{at}/would/{what}"), body);
    // Whoever loses something for good writes down of what.
    let sure = json!({ "name": "sure", "label": "Write the topic's name to go on", "match": topic, "as": "code" });
    let form = |inputs: Vec<Value>, would: Value, tries: Value, does: Vec<Value>| vec![json!({ "form": { "name": format!("{what} {setting}"), "inputs": inputs, "would": would, "tries": tries, "does": does } })];
    let why = screens::chosen("because");
    match what {
        "delete" => (format!("Delete {topic}"), comes_to(cluster, topic, what, "", "").map(|would| form(vec![because(), sure], would, Value::Null, vec![does("Delete", "DELETE", at.clone(), json!({ "because": why }), cluster)]))),
        "empty" => (format!("Delete the messages of {topic}"), comes_to(cluster, topic, what, "", "").map(|would| form(vec![because(), sure], would, Value::Null, vec![does("Delete", "POST", format!("{at}/empty"), json!({ "because": why }), cluster)]))),
        "grow" => (format!("More partitions for {topic}"), call("topics", "get", json!([cluster, { "topic": topic }])).and_then(|t| {
            let to = (2 * list(&t["partitions"]).len()).to_string();
            let is = json!({ "name": "to", "label": "Partitions", "is": to, "as": "number", "says": "There can never be fewer again" });
            Ok(form(vec![is, because()], comes_to(cluster, topic, what, "", &to)?, tries(json!({ "is": screens::chosen("to") })), vec![does("Add partitions", "POST", format!("{at}/partitions"), json!({ "to": screens::chosen("to"), "because": why }), cluster)]))
        })),
        _ => (setting.to_string(), one(cluster, topic, setting).and_then(|s| {
            let is = json!({ "name": "is", "label": "Value", "is": s["value"], "as": "code", "says": s["says"] });
            let mut buttons = vec![does("Set", "PUT", format!("{at}/settings"), json!({ "set": { setting: screens::chosen("is") }, "because": why }), cluster)];
            if s["from"] == "topic" { buttons.push(does("Back to what the brokers say", "PUT", format!("{at}/settings"), json!({ "unset": [setting], "because": why }), cluster)); }
            Ok(form(vec![is, because()], json!({ "pieces": [], "button": "Set", "idle": true }), tries(json!({ "setting": setting, "is": screens::chosen("is") })), buttons))
        })),
    }
}
/// What a new one is called, and how many partitions and replicas it has. (Its settings are the cluster's own until somebody sets another.)
fn create(cluster: &str) -> Value {
    let (input, chosen) = (|name: &str, label: &str, is: &str, says: &str| json!({ "name": name, "label": label, "as": is, "says": says }), screens::chosen);
    let mut body = json!({ "name": chosen("name"), "partitions": chosen("partitions"), "copies": chosen("copies") });
    let tries = checks(format!("/clusters/{cluster}/would/create"), body.clone());
    body["because"] = chosen("because");
    json!({ "form": { "name": "create", "tries": tries, "would": { "pieces": [], "button": "Create", "idle": true }, "does": [does("Create", "POST", format!("/clusters/{cluster}/topics"), body, cluster)], "inputs": [
        input("name", "Name", "code", "It cannot be changed later"), input("partitions", "Partitions", "number", "Left empty: as many as the brokers say. There can be more later, and never fewer"),
        input("copies", "Replicas", "number", "Left empty: as many as the brokers say"), because(),
    ] } })
}
/// One of a topic's settings.
fn one(cluster: &str, topic: &str, setting: &str) -> Result {
    let all = list(&call("topics", "settings", json!([cluster, { "topic": topic }]))?["settings"]);
    all.into_iter().find(|s| s["name"] == setting).map_or_else(|| refuse(404, format!("There is no setting {setting}")), Ok)
}
/// What a change would come to by now, asked of whoever makes it, which only tries it.
fn comes_to(cluster: &str, topic: &str, what: &str, setting: &str, is: &str) -> Result {
    match what {
        "delete" | "empty" => {
            let said = call("topics", what, json!([cluster, { "topic": topic, "try": true }]))?;
            let readers = list(&said["readBy"]);
            let mut pieces = vec![json!({ "figures": [fact("messages go", &said["records"], "many"), fact("free on disk", &said["bytes"], "size"), fact(if readers.len() == 1 { "consumer group reads it" } else { "consumer groups read it" }, &json!(readers.len()), "number")] })];
            if !readers.is_empty() {
                pieces.push(json!({ "pairs": { "title": "What they have not read yet", "pairs": readers.iter().map(|r| {
                    let unread = int(&r["unread"]);
                    json!({ "label": r["group"], "as": "text", "is": { "is": if unread > 0 { count(unread, "message") } else { "nothing".to_string() }, "tone": if unread > 0 { "wait" } else { "quiet" } } })
                }).collect::<Vec<_>>() } }));
            }
            pieces.push(json!({ "note": { "title": "This cannot be taken back", "text": if what == "delete" { "Whoever writes to it after that gets an error, or a new topic with the brokers' own settings." } else { "The topic stays, with its settings. What comes in after that is kept." }, "sign": "warn" } }));
            Ok(would(&said, "Delete", true, pieces))
        }
        "grow" => {
            let Ok(to) = is.trim().parse::<i64>() else { return refuse(422, "How many partitions?").at("is", "This has to be a number") };
            let was = list(&call("topics", "get", json!([cluster, { "topic": topic }]))?["partitions"]).len();
            let said = call("topics", "grow", json!([cluster, { "topic": topic, "to": to, "try": true }])).map_err(said_at("is"))?;
            Ok(would(&said, "Add partitions", false, vec![
                json!({ "turns": { "label": "What", "was": "Now", "is": "Then", "of": [{ "label": "partitions", "was": was, "is": to, "as": "number" }] } }),
                json!({ "note": { "title": "Keys come to other partitions", "text": "Messages with the same key are in order only within one partition. Those from before stay where they are, new ones may go to another.", "sign": "warn" } }),
            ]))
        }
        "setting" => {
            let said = call("topics", "set", json!([cluster, { "topic": topic, "set": { setting: is }, "try": true }])).map_err(said_at("is"))?;
            let (before, after) = (&said["before"][setting], &said["after"][setting]);
            if before == after { return Ok(json!({ "pieces": [], "button": "Set", "idle": true })); }
            Ok(would(&said, "Set", false, vec![json!({ "turns": { "label": "Setting", "was": "Now", "is": "Then", "of": [kafka_pieces::setting(setting, before, after)] } })]))
        }
        _ => refuse(404, "There is no such change"),
    }
}

fn topics(cluster: &str) -> Result<Vec<Value>> {
    let all = match call("topics", "list", json!([cluster, { "internal": "true" }])) {
        Err(e) if away(&e) => return seen(cluster, e),
        said => list(&said?["topics"]),
    };
    let sum = |of: &str| all.iter().filter_map(|t| t[of].as_f64()).sum::<f64>();
    let create = json!({ "label": "Create a topic", "ways": [{ "label": "Create a topic", "beside": true, "to": screens::to("cluster/topics/create", &[("cluster", cluster)]) }] });
    let mut table = table(cluster, &all);
    table["foot"] = json!([{ "label": "on disk", "is": sum("bytes"), "as": "size" }, { "label": "messages a second", "is": sum("rate"), "as": "rate" }]);
    Ok(vec![again(5), json!({ "head": { "title": "Topics", "more": create } }), json!({ "table": table })])
}
/// While Kafka cannot be asked: what somebody saw of its topics who looked before (`watch`), and when that was. Where nobody did, only why it cannot be asked.
fn seen(cluster: &str, e: Error) -> Result<Vec<Value>> {
    let last = found(call("watch", "topics", json!([cluster, {}])))?.unwrap_or_default();
    // (Whose name begins with "__" are Kafka's own.)
    let all: Vec<Value> = last["topics"].as_object().into_iter().flatten().map(|(name, seen)| { let mut t = seen.clone(); (t["name"], t["internal"]) = (json!(name), json!(name.starts_with("__"))); t }).collect();
    if all.is_empty() { return Err(e); }
    let mut table = table(cluster, &all);
    let known: Vec<bool> = list(&table["columns"]).iter().map(|c| ["name", "rate", "lag", "groups", "last"].contains(&text(&c["name"]).as_str())).collect();
    let only = |of: &Value| list(of).into_iter().zip(&known).filter_map(|(one, known)| known.then_some(one)).collect::<Vec<_>>();
    table["columns"] = json!(only(&table["columns"]));
    // (Nothing more can be said of any of them now, so none of them leads anywhere.)
    for row in table["rows"].as_array_mut().into_iter().flatten() { (row["cells"], row["to"]) = (json!(only(&row["cells"])), Value::Null); }
    Ok(vec![again(5), json!({ "head": { "title": "Topics" } }), last_seen(&e, &last["at"]), json!({ "table": table })])
}
fn table(cluster: &str, all: &[Value]) -> Value {
    let rows: Vec<Value> = all.iter().map(|t| {
        let (name, internal) = (text(&t["name"]), t["internal"] == true);
        let (groups, trouble) = (list(&t["groups"]).len(), list(&t["attention"]).into_iter().next());
        let mut kinds = vec![if internal { "internal" } else { "all" }];
        if trouble.is_some() && !internal { kinds.push("needs"); }
        if groups == 0 && !internal { kinds.push("unread"); }
        json!({ "id": name, "to": screens::to("cluster/topic", &[("cluster", cluster), ("topic", &name)]), "kinds": kinds, "cells": [
            { "is": name, "sign": trouble.as_ref().map(|one| sign(&one["how"]).0), "says": trouble.map(|one| one["says"].clone()) },
            { "is": t["rate"], "none": "not yet", "tone": if t["rate"] == 0.0 { "quiet".into() } else { Value::Null } },
            t["records"], t["bytes"],
            if groups == 0 { Value::Null } else { json!({ "is": t["lag"], "none": "not known", "tone": if late(&t["lag"], &t["rate"]) { "wait" } else { "quiet" } }) },
            { "is": if groups == 0 { Value::Null } else { json!(groups) }, "none": "none", "tone": if groups == 0 { "quiet".into() } else { Value::Null } },
            t["partitions"], t["copies"],
            { "is": t["keepMs"], "none": if text(&t["cleanup"]).contains("compact") { "compacted" } else { "for ever" } }, { "is": t["owner"], "tone": "quiet" }, { "is": t["last"], "tone": "quiet" },
        ] })
    }).collect();
    json!({
        "label": "Topics", "one": "topic", "find": "Find by name", "sorted": { "by": "rate", "down": true },
        "kinds": [{ "is": "all", "label": "All" }, { "is": "needs", "label": "Need attention" }, { "is": "unread", "label": "No consumers" }, { "is": "internal", "label": "Internal" }],
        "columns": [
            column("name", "Topic", "name", 1), column("rate", "Per second", "rate", 2), column("records", "Messages", "many", 3), column("bytes", "Size", "size", 5), column("lag", "Lag", "many", 4),
            column("groups", "Consumer groups", "number", 6), column("partitions", "Partitions", "number", 7), column("copies", "Replicas", "number", 9), column("keep", "Retention", "span", 8), column("owner", "Owner", "text", 10), column("last", "Last message", "when", 11),
        ],
        "rows": rows,
        "none": { "title": "No topics yet", "text": "A topic appears here when it is created, or when an application first writes to one." },
    })
}
