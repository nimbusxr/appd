//! Which clusters there are, where the console begins; and on every screen, which of them one is in.
use appd::*;
use appd::screens::Panel;
use kafka_pieces::{again, column, shown, FACE};

component!(handle);

fn handle(request: &Request) -> Result {
    match request.target() {
        ("activate", _) => {
            FACE.screen("clusters", "Clusters")?;
            FACE.panel(Panel::new("clusters").screen("clusters").entrypoint("Clusters"))?;
            FACE.panel(Panel::new("which").screen("*").entrypoint("Which").slot("announce"))?;
            Ok(Value::Null)
        }
        ("Clusters", "render") => shown(clusters()),
        ("Which", "render") => screens::show(which(&screens::Asked::of(request.arg(0)))?),
        _ => unknown(request),
    }
}

/// The cluster a screen is of, and the others. A list of one is there in another as well; what is of one topic or group may not be, and there one begins with the topics.
fn which(asked: &screens::Asked) -> Result<Vec<Value>> {
    let (here, all) = (asked.param("cluster"), list(&call("kafka", "known", json!([]))?));
    let Some(one) = all.iter().find(|c| c["name"] == here.as_str()) else { return Ok(vec![]) };
    let screen = if asked.params.as_object().is_some_and(|all| all.len() == 1) { asked.screen.as_str() } else { "cluster/topics" };
    let of: Vec<Value> = all.iter().map(|c| json!({ "label": c["title"], "tag": c["stage"], "here": c["name"] == here.as_str(), "to": screens::to(screen, &[("cluster", &text(&c["name"]))]) })).collect();
    Ok(vec![json!({ "which": { "label": "Cluster", "is": one["title"], "tag": one["stage"], "loud": one["stage"] == "production", "of": of } })])
}

fn clusters() -> Result<Vec<Value>> {
    let rows: Vec<Value> = list(&call("kafka", "list", json!([]))?["clusters"]).iter().map(|c| {
        let (there, late, gone) = (c["reachable"] == true, int(&c["outOfSync"]), int(&c["offline"]));
        let (sign, state) = if !there { ("broken", "does not answer".to_string()) } else if gone > 0 { ("broken", format!("{gone} partitions without a leader")) } else if late > 0 { ("warn", format!("{late} partitions out of sync")) } else { ("ok", "all replicas in sync".to_string()) };
        let known = |of: &str| if there { c[of].clone() } else { Value::Null };
        json!({ "id": c["name"], "to": screens::to("cluster/topics", &[("cluster", &text(&c["name"]))]), "cells": [
            c["title"], c["stage"], { "is": state, "sign": sign, "says": c["why"] }, known("topics"), known("partitions"), known("groups"), known("bytes"), known("brokers"),
        ] })
    }).collect();
    Ok(vec![again(10), json!({ "head": { "title": "Clusters" } }), json!({ "table": {
        "label": "Clusters", "sorted": { "by": "name", "down": false },
        "columns": [
            column("name", "Cluster", "name", 1), column("stage", "Stage", "text", 4), column("state", "State", "text", 2), column("topics", "Topics", "number", 3), column("partitions", "Partitions", "number", 7),
            column("groups", "Consumer groups", "number", 5), column("bytes", "Size", "size", 6), column("brokers", "Brokers", "number", 8),
        ],
        "rows": rows, "none": { "title": "No cluster yet", "text": "Which clusters there are is said in the composition." },
    } })])
}
