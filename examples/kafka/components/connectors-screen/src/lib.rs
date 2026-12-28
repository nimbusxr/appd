//! What Kafka Connect copies into topics and out of them: whether it does, what it does not get past, and how it is set.
use appd::*;
use appd::screens::{Panel, Way};
use kafka_pieces::{again, column, count, fact, many, named, shown, FACE};

mod changes;

component!(handle);

const CHANGES: [&str; 5] = ["pause", "resume", "stop", "restart", "delete"];

fn handle(request: &Request) -> Result {
    match request.target() {
        ("activate", _) => {
            FACE.screen("cluster/:cluster/connectors", "Connectors")?;
            FACE.panel(Panel::new("connectors").screen("cluster/connectors").entrypoint("Connectors"))?;
            FACE.screen("cluster/:cluster/connectors/create", "Create a connector")?;
            FACE.panel(Panel::new("create").screen("cluster/connectors/create").entrypoint("Plugins"))?;
            FACE.screen("cluster/:cluster/connectors/new/:connect/:plugin", "Create a connector")?;
            FACE.panel(Panel::new("new").screen("cluster/connectors/new").entrypoint("New"))?;
            FACE.screen("cluster/:cluster/connector/:connect/:connector", "Connector")?;
            FACE.panel(Panel::new("tasks").screen("cluster/connector").entrypoint("Tasks"))?;
            FACE.screen("cluster/:cluster/connector/:connect/:connector/settings", "Settings")?;
            FACE.panel(Panel::new("settings").screen("cluster/connector/settings").entrypoint("Settings"))?;
            for (id, screen) in [("head", "cluster/connector"), ("settings-head", "cluster/connector/settings")] { FACE.panel(Panel::new(id).screen(screen).entrypoint("Head").slot("hero"))?; }
            FACE.screen("cluster/:cluster/connector/:connect/:connector/task/:task", "Task")?;
            FACE.panel(Panel::new("task").screen("cluster/connector/task").entrypoint("Task"))?;
            FACE.screen("cluster/:cluster/connector/:connect/:connector/setting/:setting", "Setting")?;
            FACE.panel(Panel::new("setting").screen("cluster/connector/setting").entrypoint("Setting"))?;
            for what in CHANGES {
                FACE.screen(&format!("cluster/:cluster/connector/:connect/:connector/{what}"), "Change")?;
                FACE.panel(Panel::new(what).screen(&format!("cluster/connector/{what}")).entrypoint("Change"))?;
            }
            FACE.nav(Way::new("connectors").label("Connectors").to("cluster/connectors").icon("connectors").order(34))?;
            Ok(Value::Null)
        }
        ("Connectors", "render") => shown(connectors(&screens::Asked::of(request.arg(0)).param("cluster"))),
        ("Would", _) => {
            let http = request.http();
            ok(changes::comes_to(&http.param("cluster"), &http.param("change"), &http.body)?)
        }
        ("Do", _) => {
            let http = request.http();
            let said = changes::made(&http.param("cluster"), &http.param("change"), &http.body)?;
            Ok(json!({ "status": if said["change"]["outcome"] == "waits" { 202 } else { 200 }, "body": said }))
        }
        (panel @ ("Plugins" | "New"), "render") => {
            let asked = screens::Asked::of(request.arg(0));
            let (cluster, plugin) = (asked.param("cluster"), asked.param("plugin"));
            let list = screens::to("cluster/connectors", &[("cluster", &cluster)]);
            let said = if panel == "New" { changes::create(&cluster, &asked.param("connect"), &plugin) } else { plugins(&cluster) };
            let mut pieces = named(said, "All connectors", list.clone());
            pieces.push(json!({ "beside": { "to": list } }));
            screens::show_titled(if panel == "New" { format!("Create a connector: {plugin}") } else { "Create a connector".into() }, pieces)
        }
        (panel @ ("Head" | "Tasks" | "Settings" | "Task" | "Setting" | "Change"), "render") => {
            let asked = screens::Asked::of(request.arg(0));
            let at = At { cluster: asked.param("cluster"), connect: asked.param("connect"), name: asked.param("connector") };
            let (what, setting, task) = (asked.screen.rsplit('/').next().unwrap_or(""), asked.param("setting"), asked.param("task"));
            let (title, said, beside) = match panel {
                "Head" => (at.name.clone(), at.get().map(|c| head(&at, &c, &asked.screen)), None),
                "Tasks" => (at.name.clone(), at.get().map(|c| tasks(&at, &c)), None),
                "Settings" => (at.name.clone(), at.get().map(|c| settings(&at, &c)), None),
                "Task" => (format!("Task {task} of {}", at.name), at.get().and_then(|c| one(&at, &c, &task)), Some("cluster/connector")),
                "Setting" => (setting.clone(), changes::setting(&at, &setting), Some("cluster/connector/settings")),
                _ => (changes::title(what, &at.name), changes::form(&at, what), Some("cluster/connector")),
            };
            let mut pieces = named(said, "All connectors", screens::to("cluster/connectors", &[("cluster", &at.cluster)]));
            pieces.extend(beside.map(|screen| json!({ "beside": { "to": at.to(screen) } })));
            screens::show_titled(title, pieces)
        }
        _ => unknown(request),
    }
}

/// A connector: in which cluster and which Connect, and its name.
pub struct At { pub cluster: String, pub connect: String, pub name: String }
impl At {
    pub fn get(&self) -> Result { call("connectors", "get", json!([self.cluster, { "connect": self.connect, "name": self.name }])) }
    pub fn to(&self, screen: &str) -> Value { self.with(screen, &[]) }
    pub fn with(&self, screen: &str, more: &[(&str, &str)]) -> Value { screens::to(screen, &[&[("cluster", self.cluster.as_str()), ("connect", &self.connect), ("connector", &self.name)], more].concat()) }
}

/// How it is with a connector or a task, with its sign.
fn state(of: &Value) -> (&'static str, &'static str) {
    match text(of).as_str() {
        "running" => ("ok", "Running"), "paused" => ("empty", "Paused"), "stopped" => ("empty", "Stopped"), "failed" => ("broken", "Failed"), "unassigned" => ("warn", "On no worker"),
        "restarting" => ("moving", "Restarting"), "starting" => ("moving", "Starting"), _ => ("warn", "Not known"),
    }
}
fn kind(of: &Value) -> Value { match text(of).as_str() { "sink" => json!("Sink"), "source" => json!("Source"), _ => Value::Null } }

fn connectors(cluster: &str) -> Result<Vec<Value>> {
    let said = call("connectors", "list", json!([cluster]))?;
    if list(&said["connects"]).is_empty() { return refuse(404, format!("{cluster} has no Kafka Connect: \"connect\" in the composition says where one is")); }
    // What a sink has yet to copy is what its group has yet to read.
    let groups = call("groups", "list", json!([cluster])).map(|said| list(&said["groups"])).unwrap_or_default();
    let (several, missing) = (list(&said["connects"]).len() > 1, list(&said["missing"]));
    let rows: Vec<Value> = list(&said["connectors"]).iter().map(|c| {
        let ((sign, says), name, connect, failed) = (state(&c["state"]), text(&c["name"]), text(&c["connect"]), int(&c["failed"]));
        let group = groups.iter().find(|g| !c["group"].is_null() && g["group"] == c["group"]);
        let mut kinds = vec![json!("all"), c["kind"].clone()];
        if sign != "ok" { kinds.push(json!("not")); }
        let mut cells = vec![
            c["name"].clone(), json!({ "is": says, "sign": sign, "says": c["why"] }), kind(&c["kind"]), json!({ "is": if failed > 0 { format!("{failed} of {} failed", c["tasks"]) } else { text(&c["tasks"]) } }),
            json!({ "is": group.map(|g| g["lag"].clone()), "none": if c["kind"] == "source" { Value::Null } else { json!("not known") }, "tone": if group.is_some_and(|g| kafka_pieces::late(&g["lag"], &Value::Null)) { "wait" } else { "quiet" } }),
            json!({ "is": if c["pattern"].is_null() { json!(list(&c["topics"]).iter().map(text).collect::<Vec<_>>().join(", ")) } else { c["pattern"].clone() } }), json!({ "is": c["plugin"], "tone": "quiet" }),
        ];
        if several { cells.push(json!({ "is": connect, "tone": "quiet" })); }
        json!({ "id": format!("{connect}/{name}"), "to": screens::to("cluster/connector", &[("cluster", cluster), ("connect", &connect), ("connector", &name)]), "kinds": kinds, "cells": cells })
    }).collect();
    let mut columns = vec![column("name", "Connector", "name", 1), column("state", "State", "text", 2), column("kind", "Type", "text", 5), column("tasks", "Tasks", "text", 3), column("lag", "Lag", "many", 4), column("topics", "Topics", "text", 6), column("plugin", "Plugin", "text", 7)];
    if several { columns.push(column("connect", "Kafka Connect", "text", 8)); }
    let mut pieces = vec![again(5), json!({ "head": { "title": "Connectors", "more": { "label": "Create a connector", "ways": [{ "label": "Create a connector", "beside": true, "to": screens::to("cluster/connectors/create", &[("cluster", cluster)]) }] } } })];
    for one in &missing { pieces.push(json!({ "note": { "title": format!("Kafka Connect \"{}\" does not answer", text(&one["connect"])), "text": one["why"], "sign": "broken", "tone": "bad" } })); }
    pieces.push(json!({ "table": {
        "label": "Connectors", "find": "Find by name, topic or plugin", "sorted": { "by": "name", "down": false }, "rows": rows, "columns": columns,
        "kinds": [{ "is": "all", "label": "All" }, { "is": "not", "label": "Not running" }, { "is": "sink", "label": "Sinks" }, { "is": "source", "label": "Sources" }],
        "none": if !missing.is_empty() { json!({ "title": "None can be seen now" }) } else { json!({ "title": "No connectors yet", "text": "A connector copies what is in a database, a file or another system into topics, or out of them." }) },
    } }));
    Ok(pieces)
}

/// What both screens of a connector begin with.
fn head(at: &At, c: &Value, screen: &str) -> Vec<Value> {
    let ((sign, says), failed) = (state(&c["state"]), int(&c["failed"]));
    let on = |what: &str, label: &str| json!({ "label": label, "loses": what == "delete", "beside": true, "to": at.to(&format!("cluster/connector/{what}")) });
    // (What stands still can go on, and what goes on can stand still.)
    let mut ways = if sign == "empty" { vec![on("resume", "Resume")] } else { vec![on("pause", "Pause")] };
    if c["state"] != "stopped" { ways.push(on("stop", "Stop")); }
    ways.extend([on("restart", "Restart"), on("delete", "Delete")]);
    let mut facts = vec![fact("type", &kind(&c["kind"]), "text"), many(&c["tasks"], "task"), fact("plugin", &c["plugin"], "text")];
    if let Some(group) = c["group"].as_str() {
        if let Ok(group) = call("groups", "get", json!([at.cluster, { "group": group }])) { facts.insert(0, json!({ "label": "lag", "as": "many", "is": { "is": group["lag"], "none": "not known", "tone": if kafka_pieces::late(&group["lag"], &Value::Null) { json!("wait") } else { Value::Null } } })); }
    }
    let tab = |label: &str, on: &str, count: Option<i64>| json!({ "label": label, "count": count, "here": on == screen, "to": at.to(on) });
    let mut pieces = vec![again(5), json!({ "head": { "title": at.name, "state": { "text": says, "sign": sign }, "facts": facts, "more": { "label": "Change", "ways": ways }, "trail": [{ "label": "Connectors", "to": screens::to("cluster/connectors", &[("cluster", &at.cluster)]) }] } })];
    if sign == "broken" {
        let title = match (failed, int(&c["tasks"])) { (0, _) => "It has failed".to_string(), (1, 1) => "Its task has failed, so nothing is copied".into(), (2, 2) => "Both tasks have failed, so nothing is copied".into(), (n, all) if n == all => format!("All {n} tasks have failed, so nothing is copied"), (n, all) => format!("{n} of {all} tasks failed") };
        pieces.push(json!({ "note": { "title": title, "text": c["why"], "sign": sign, "tone": "bad", "ways": [{ "label": "Restart", "beside": true, "to": at.to("cluster/connector/restart") }] } }));
    }
    pieces.push(json!({ "tabs": [tab("Tasks", "cluster/connector", Some(int(&c["tasks"]))), tab("Settings", "cluster/connector/settings", None)] }));
    pieces
}

fn tasks(at: &At, c: &Value) -> Vec<Value> {
    let rows: Vec<Value> = list(&c["at"]).iter().map(|t| {
        let ((sign, says), n) = (state(&t["state"]), text(&t["task"]));
        json!({ "id": n, "to": at.with("cluster/connector/task", &[("task", &n)]), "cells": [format!("Task {n}"), { "is": says, "sign": sign }, t["worker"], { "is": t["why"], "tone": "quiet" }] })
    }).collect();
    let mut pairs: Vec<Value> = list(&c["topics"]).iter().map(|topic| json!({ "label": if c["kind"] == "source" { "Writes to" } else { "Reads" }, "as": "text", "is": { "is": topic, "to": screens::to("cluster/topic", &[("cluster", &at.cluster), ("topic", &text(topic))]) } })).collect();
    if !c["pattern"].is_null() { pairs.push(fact("All topics like", &c["pattern"], "code")); }
    if let Some(group) = c["group"].as_str() { pairs.push(json!({ "label": "Consumer group", "as": "text", "is": { "is": group, "to": screens::to("cluster/group", &[("cluster", &at.cluster), ("group", group)]) } })); }
    vec![json!({ "pairs": { "pairs": pairs } }), json!({ "table": { "label": "Tasks", "beside": true, "rows": rows,
        "columns": [column("task", "Task", "name", 1), column("state", "State", "text", 2), column("worker", "Worker", "code", 4), column("why", "Why", "text", 3)],
        "none": { "title": "It has no tasks", "text": if c["state"] == "stopped" { "A connector that is stopped has none. They are there again when it goes on." } else { "Its connector has not made any yet." } } } })]
}

/// One task, with all that is known of why it failed.
fn one(at: &At, c: &Value, task: &str) -> Result<Vec<Value>> {
    let Some(t) = list(&c["at"]).into_iter().find(|t| text(&t["task"]) == task) else { return refuse(404, format!("{} has no task {task}", at.name)) };
    let (sign, says) = state(&t["state"]);
    let failed = sign == "broken";
    let ways = if failed { vec![json!({ "label": "Restart", "beside": true, "to": at.to("cluster/connector/restart") })] } else { vec![] };
    let mut pieces = vec![again(5), json!({ "note": { "title": says, "text": t["why"], "sign": sign, "tone": if failed { json!("bad") } else { Value::Null }, "ways": ways } }), json!({ "pairs": { "pairs": [fact("Worker", &t["worker"], "code")] } })];
    if !t["trace"].is_null() { pieces.push(json!({ "code": { "title": "All that it said", "text": text(&t["trace"]).replace("\n\t", "\n  "), "as": "trace" } })); }
    Ok(pieces)
}

/// All that can be set for it: what somebody has set, and then what its plugin knows besides.
pub fn all_settings(at: &At, c: &Value) -> Vec<Value> {
    let mut all: Vec<Value> = list(&c["settings"]).into_iter().map(|mut s| { s["here"] = json!(true); s }).collect();
    let known = call("connectors", "plugins", json!([at.cluster, { "connect": at.connect, "plugin": c["plugin"] }])).map(|said| list(&said["settings"])).unwrap_or_default();
    for mut s in known { if !all.iter().any(|one| one["name"] == s["name"]) { s["secret"] = json!(s["kind"] == "password"); all.push(s); } }
    all
}

fn settings(at: &At, c: &Value) -> Vec<Value> {
    let rows: Vec<Value> = all_settings(at, c).iter().map(|s| {
        let (here, usual) = (s["here"] == true, text(&s["default"]));
        let to = if s["name"] == "name" { Value::Null } else { at.with("cluster/connector/setting", &[("setting", &text(&s["name"]))]) };
        json!({ "id": s["name"], "to": to, "kinds": if here { vec!["all", "here"] } else { vec!["all"] }, "cells": [
            s["name"], { "is": if here { s["value"].clone() } else { json!(Some(usual).filter(|usual| !usual.is_empty())) }, "none": if here && s["secret"] == true { "not shown" } else { "none" } },
            { "is": if here { "this connector" } else { "its default" }, "tone": if here { Value::Null } else { json!("quiet") } }, { "is": s["says"], "tone": "quiet" },
        ] })
    }).collect();
    vec![json!({ "table": { "label": "Settings", "beside": true, "find": "Find a setting", "rows": rows, "kinds": [{ "is": "all", "label": "All" }, { "is": "here", "label": "Set for this connector" }],
        "columns": [column("name", "Setting", "code", 1), column("value", "Value", "code", 2), column("from", "Comes from", "text", 4), column("says", "What it does", "text", 3)] } })]
}

/// What a new one can be, in each Kafka Connect.
fn plugins(cluster: &str) -> Result<Vec<Value>> {
    let connects = list(&call("connectors", "list", json!([cluster]))?["connects"]);
    let mut rows = vec![];
    for connect in connects.iter().map(text) {
        for p in list(&call("connectors", "plugins", json!([cluster, { "connect": connect }]))?["plugins"]) {
            let plugin = text(&p["plugin"]);
            rows.push(json!({ "id": format!("{connect}/{plugin}"), "to": screens::to("cluster/connectors/new", &[("cluster", cluster), ("connect", &connect), ("plugin", &plugin)]), "kinds": ["all", p["kind"]], "cells": [plugin, kind(&p["kind"]), p["version"], connect] }));
        }
    }
    let there = if rows.len() == 1 { "1 plugin is".to_string() } else { format!("{} are", count(rows.len() as i64, "plugin")) };
    Ok(vec![json!({ "note": { "title": "Choose what it is made with", "text": format!("{there} there. Another one has to be installed where Kafka Connect runs.") } }), json!({ "table": { "label": "Plugins", "beside": true, "rows": rows, "kinds": [{ "is": "all", "label": "All" }, { "is": "sink", "label": "Sinks" }, { "is": "source", "label": "Sources" }],
        "columns": [column("plugin", "Plugin", "name", 1), column("kind", "Type", "text", 2), column("version", "Version", "code", 3), column("connect", "Kafka Connect", "text", 4)], "none": { "title": "No plugins" } } })])
}
