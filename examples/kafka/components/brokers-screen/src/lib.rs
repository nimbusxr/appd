//! The machines of a cluster: what each holds and leads, how much room it has, and how it is set up.
use appd::*;
use appd::screens::{Panel, Way};
use kafka_pieces::{again, because, checks, column, does, fact, named, said_at, shown, would, FACE};

component!(handle);

fn handle(request: &Request) -> Result {
    match request.target() {
        ("activate", _) => {
            FACE.screen("cluster/:cluster/brokers", "Brokers")?;
            FACE.panel(Panel::new("brokers").screen("cluster/brokers").entrypoint("Brokers"))?;
            FACE.screen("cluster/:cluster/broker/:broker", "Broker")?;
            FACE.panel(Panel::new("broker").screen("cluster/broker").entrypoint("Broker"))?;
            FACE.screen("cluster/:cluster/broker/:broker/settings", "Settings")?;
            FACE.panel(Panel::new("settings").screen("cluster/broker/settings").entrypoint("Broker"))?;
            FACE.screen("cluster/:cluster/broker/:broker/setting/:setting", "Setting")?;
            FACE.panel(Panel::new("setting").screen("cluster/broker/setting").entrypoint("Setting"))?;
            FACE.nav(Way::new("brokers").label("Brokers").to("cluster/brokers").icon("brokers").order(36))?;
            Ok(Value::Null)
        }
        ("Brokers", "render") => shown(brokers(&screens::Asked::of(request.arg(0)).param("cluster"))),
        ("Broker", "render") => {
            let asked = screens::Asked::of(request.arg(0));
            let (cluster, id) = (asked.param("cluster"), asked.param("broker"));
            screens::show_titled(format!("Broker {id}"), named(broker(&cluster, &id, &asked.screen), "All brokers", screens::to("cluster/brokers", &[("cluster", &cluster)])))
        }
        ("Setting", "render") => {
            let asked = screens::Asked::of(request.arg(0));
            let (cluster, id, name) = (asked.param("cluster"), asked.param("broker"), asked.param("setting"));
            let mut pieces = named(setting(&cluster, &id, &name), "All brokers", screens::to("cluster/brokers", &[("cluster", &cluster)]));
            pieces.push(json!({ "beside": { "to": screens::to("cluster/broker/settings", &[("cluster", &cluster), ("broker", &id)]) } }));
            screens::show_titled(name, pieces)
        }
        ("Would", _) => {
            let http = request.http();
            ok(comes_to(&http.param("cluster"), &http.param("broker"), &text(&http.body["setting"]), &text(&http.body["is"]))?)
        }
        _ => unknown(request),
    }
}

fn brokers(cluster: &str) -> Result<Vec<Value>> {
    let all = list(&call("brokers", "list", json!([cluster]))?["brokers"]);
    let late: i64 = all.iter().map(|b| int(&b["outOfSync"])).sum();
    let rows: Vec<Value> = all.iter().map(|b| {
        let out = int(&b["outOfSync"]);
        json!({ "id": text(&b["id"]), "to": screens::to("cluster/broker", &[("cluster", cluster), ("broker", &text(&b["id"]))]), "cells": [
            format!("Broker {}{}", text(&b["id"]), if b["controller"] == true { ", controller" } else { "" }), format!("{}:{}", text(&b["host"]), text(&b["port"])), { "is": b["rack"], "none": "none" }, b["leads"], b["partitions"],
            { "is": out, "tone": if out > 0 { "bad" } else { "quiet" } }, b["bytes"], { "is": b["disk"]["free"], "none": "not known" },
        ] })
    }).collect();
    let mut pieces = vec![again(10), json!({ "head": { "title": "Brokers" } })];
    if late > 0 { pieces.push(json!({ "note": { "title": "Not every replica has all messages", "text": "A broker is away, or does not keep up. If the leader of such a partition is lost now, messages may be lost with it.", "sign": "warn" } })); }
    pieces.push(json!({ "table": { "label": "Brokers", "rows": rows, "columns": [
        column("id", "Broker", "name", 1), column("host", "Address", "code", 5), column("rack", "Rack", "text", 7), column("leads", "Leads", "number", 4), column("partitions", "Replicas", "number", 6),
        column("late", "Out of sync", "number", 3), column("bytes", "Size", "size", 2), column("free", "Free on disk", "size", 8),
    ] } }));
    Ok(pieces)
}

fn broker(cluster: &str, id: &str, screen: &str) -> Result<Vec<Value>> {
    let b = call("brokers", "get", json!([cluster, { "broker": id }]))?;
    let to = |screen: &str| screens::to(screen, &[("cluster", cluster), ("broker", id)]);
    let folders = list(&b["folders"]);
    let topics: usize = folders.iter().map(|f| list(&f["topics"]).len()).sum();
    let mut facts = vec![fact("partitions it leads", &b["leads"], "number"), fact("replicas", &b["partitions"], "number"), fact("on disk", &b["bytes"], "size")];
    if !b["disk"]["free"].is_null() { facts.push(fact("free", &b["disk"]["free"], "size")); }
    if !b["rack"].is_null() { facts.push(fact("rack", &b["rack"], "text")); }
    let tab = |label: &str, on: &str, count: Option<usize>| json!({ "label": label, "count": count, "here": on == screen, "to": to(on) });
    let mut pieces = vec![json!({ "head": { "title": format!("Broker {id}"), "text": format!("{}:{}{}", text(&b["host"]), text(&b["port"]), if b["controller"] == true { ". It is the controller: it decides who leads what" } else { "" }), "facts": facts,
        "trail": [{ "label": "Brokers", "to": screens::to("cluster/brokers", &[("cluster", cluster)]) }] } }), json!({ "tabs": [tab("Topics", "cluster/broker", Some(topics)), tab("Settings", "cluster/broker/settings", None)] })];
    if screen == "cluster/broker/settings" {
        pieces.push(kafka_pieces::settings(&list(&b["settings"]), "broker", |setting| screens::to("cluster/broker/setting", &[("cluster", cluster), ("broker", id), ("setting", setting)])));
        return Ok(pieces);
    }
    pieces.insert(0, again(15));
    for f in folders.iter().filter(|f| !f["error"].is_null()) { pieces.push(json!({ "note": { "title": format!("The folder {} cannot be used", text(&f["path"])), "text": f["error"], "sign": "broken", "tone": "bad" } })); }
    let several = folders.len() > 1;
    let rows: Vec<Value> = folders.iter().flat_map(|f| list(&f["topics"]).into_iter().map(move |t| (text(&f["path"]), t))).map(|(path, t)| {
        let mut cells = vec![t["topic"].clone(), t["partitions"].clone(), t["bytes"].clone()];
        if several { cells.push(json!(path)); }
        json!({ "id": format!("{path} {}", text(&t["topic"])), "to": screens::to("cluster/topic", &[("cluster", cluster), ("topic", &text(&t["topic"]))]), "cells": cells })
    }).collect();
    let mut columns = vec![column("topic", "Topic", "name", 1), column("partitions", "Replicas here", "number", 3), column("bytes", "Size here", "size", 2)];
    if several { columns.push(column("path", "Folder", "code", 4)); }
    pieces.push(json!({ "table": { "label": "Topics on this broker", "find": "Find a topic", "sorted": { "by": "bytes", "down": true }, "rows": rows, "columns": columns, "none": { "title": "It holds nothing", "text": "A new broker has no partitions until somebody moves some there, or makes a topic." } } }));
    Ok(pieces)
}

fn one(cluster: &str, id: &str, name: &str) -> Result {
    list(&call("brokers", "get", json!([cluster, { "broker": id }]))?["settings"]).into_iter().find(|s| s["name"] == name).map_or_else(|| refuse(404, format!("There is no setting {name}")), Ok)
}
fn setting(cluster: &str, id: &str, name: &str) -> Result<Vec<Value>> {
    let s = one(cluster, id, name)?;
    // (What a broker reads only when it starts nobody can change from here.)
    if s["readOnly"] == true {
        return Ok(vec![
            json!({ "pairs": { "pairs": [json!({ "label": "Value", "as": "code", "is": { "is": s["value"], "none": if s["secret"] == true { "not shown" } else { "none" } } }), json!({ "label": "Kafka's default", "as": "code", "is": { "is": s["default"], "none": "none" } })] } }),
            json!({ "note": { "title": "It is read when the broker starts", "text": "It is changed where the broker is installed, and the broker is started again.", "sign": "warn" } }), json!({ "code": { "title": "What it does", "text": s["says"], "as": "text" } }),
        ]);
    }
    let (chosen, at) = (screens::chosen, format!("/clusters/{cluster}/brokers/{id}"));
    let mut buttons = vec![does("Set", "PUT", format!("{at}/settings"), json!({ "set": { name: chosen("is") }, "because": chosen("because") }), cluster)];
    if s["from"] == "broker" { buttons.push(does("Remove the setting", "PUT", format!("{at}/settings"), json!({ "unset": [name], "because": chosen("because") }), cluster)); }
    let tries = if s["secret"] == true { Value::Null } else { checks(format!("{at}/would/set"), json!({ "setting": name, "is": chosen("is") })) };
    Ok(vec![json!({ "form": { "name": format!("broker setting {name}"), "tries": tries, "does": buttons, "would": { "pieces": [], "button": "Set", "idle": s["secret"] != true },
        "inputs": [{ "name": "is", "label": "Value", "is": s["value"], "as": "code", "secret": s["secret"], "says": s["says"] }, because()] } })])
}
fn comes_to(cluster: &str, id: &str, name: &str, is: &str) -> Result {
    let said = call("brokers", "set", json!([cluster, { "broker": id, "set": { name: is }, "try": true }])).map_err(said_at("is"))?;
    let (before, after) = (&said["before"][name], &said["after"][name]);
    if before == after { return Ok(json!({ "pieces": [], "button": "Set", "idle": true })); }
    Ok(would(&said, "Set", false, vec![json!({ "turns": { "label": "Setting", "was": "Now", "is": "Then", "of": [kafka_pieces::setting(name, before, after)] } }), json!({ "note": { "title": format!("It holds for broker {id} only"), "text": "The others stay as they are.", "sign": "warn" } })]))
}
