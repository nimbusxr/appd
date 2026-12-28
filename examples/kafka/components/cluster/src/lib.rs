//! The clusters, and the one component that can change something in them.
//!
//! The others ask it in Kafka's own messages, and are answered in JSON. It offers two things: `kafka`, which only looks, and `kafka.changes`.
//! A component can use neither unless its manifest names it, so `appd wiring kafka` shows who can change something in Kafka.
use appd::*;
use kafka::{error, no, Cluster, ANY, UNASKED};

mod beside;

component!(handle);

fn handle(request: &Request) -> Result {
    match request.target() {
        ("Changes", "ask") => ask(request, true),
        (_, "look") => ask(request, false),
        // What there is beside it.
        (_, "beside") => { let said = known(&text(request.arg(0)))?; Ok(json!({ "schemas": said["schemas"].is_string(), "connect": connects(said) })) }
        (_, "names") => Ok(config()["clusters"].as_object().into_iter().flatten().map(|(name, _)| json!(name)).collect()),
        // What the composition says of each. Nobody is asked for it.
        (_, "known") => Ok(config()["clusters"].as_object().into_iter().flatten().map(|(name, said)| json!({ "name": name, "title": said["title"].as_str().unwrap_or(name), "stage": said["stage"] })).collect()),
        _ => kafka::answers(request, |what, cluster, _| match what {
            "get" => Ok(summary(cluster, known(cluster)?)),
            _ => Ok(json!({ "clusters": config()["clusters"].as_object().into_iter().flatten().map(|(name, said)| summary(name, said)).collect::<Vec<_>>() })),
        }),
    }
}

/// What the composition says of a cluster.
fn known(name: &str) -> Result<&'static Value> {
    match &config()["clusters"][name] { Value::Null => refuse(404, format!("There is no cluster \"{name}\"")), said => Ok(said) }
}

fn connects(said: &Value) -> Vec<&String> { said["connect"].as_object().into_iter().flatten().map(|(name, _)| name).collect() }

/// Which topics to tell of, and what to ask whom (`kafka::question`).
fn ask(request: &Request, changes: bool) -> Result {
    let name = text(request.arg(0));
    if known(&name)?["readOnly"] == true && changes { return refuse(403, format!("Nothing is changed in {name} from here: it is set up to be looked at only")); }
    let questions = list(request.arg(2));
    if let Some(q) = questions.iter().find(|q| Cluster::changes(&text(&q["message"]), &q["asked"]) != changes) { return refuse(400, format!("\"{}\" is asked for by \"{}\"", text(&q["message"]), if changes { "kafka" } else { "kafka.changes" })); }
    if questions.iter().any(|q| text(&q["message"]).starts_with("HTTP ")) { return Ok(json!({ "answers": beside::ask(&name, known(&name)?, &questions) })); }
    let mut cluster = Cluster::of(&name);
    let topics = request.arg(1).as_array().map(|names| names.iter().map(text).collect::<Vec<_>>());
    // (Whoever wants something changed has to know that nothing was.)
    let unasked = |e: Error| Ok(json!({ "answers": vec![no(&Error { why: Some(UNASKED.into()), ..e }); questions.len()] }));
    let metadata = match cluster.metadata(topics.as_deref()) { Err(e) if changes => return unasked(e), said => said? };
    let groups: Vec<String> = questions.iter().filter_map(|q| q["to"]["group"].as_str().map(String::from)).collect();
    let coordinators = if groups.is_empty() { Default::default() } else { match cluster.coordinators(&groups) { Err(e) if changes => return unasked(e), said => said? } };
    let to: Vec<Vec<i64>> = questions.iter().map(|q| match &q["to"] {
        Value::Null => vec![ANY],
        Value::String(to) if to == "all" => cluster.brokers(),
        Value::String(_) => vec![cluster.controller],
        Value::Object(to) => vec![coordinators.get(&text(&to["group"])).copied().unwrap_or(ANY)],
        broker => vec![int(broker)],
    }).collect();
    let messages: Vec<String> = questions.iter().map(|q| text(&q["message"])).collect();
    let all: Vec<(i64, &str, Value)> = questions.iter().zip(&messages).zip(&to).flat_map(|((q, message), to)| to.iter().map(move |broker| (*broker, message.as_str(), q["asked"].clone()))).collect();
    let mut told = cluster.ask(&all).into_iter();
    let answers: Vec<Value> = questions.iter().zip(&to).map(|(q, to)| {
        let mut one = |broker: i64| match told.next() {
            Some(Ok(told)) => json!({ "broker": broker, "is": told.is }),
            Some(Err(e)) => { let mut one = no(&e); one["broker"] = json!(broker); one }
            None => Value::Null,
        };
        if q["to"] == "all" { to.iter().map(|broker| one(*broker)).collect() } else { one(to[0]) }
    }).collect();
    Ok(json!({ "metadata": metadata, "answers": answers }))
}

fn summary(name: &str, said: &Value) -> Value {
    let mut all = json!({ "name": name, "title": said["title"].as_str().unwrap_or(name), "stage": said["stage"], "readOnly": said["readOnly"] == true, "schemas": said["schemas"].is_string(), "connect": connects(said), "reachable": false, "why": null, "asked": now(),
        "id": null, "brokers": null, "controller": null, "topics": null, "partitions": null, "outOfSync": null, "offline": null, "bytes": null, "groups": null });
    match numbers(name) {
        Ok(numbers) => { all["reachable"] = json!(true); if let Value::Object(numbers) = numbers { all.as_object_mut().unwrap().extend(numbers); } }
        Err(e) => all["why"] = json!(e.message),
    }
    all
}

fn numbers(name: &str) -> Result {
    let mut cluster = Cluster::of(name);
    let metadata = cluster.metadata(None)?;
    let brokers = cluster.brokers();
    let mut asks: Vec<(i64, &str, Value)> = vec![(ANY, "DescribeQuorum", json!({ "topics": [{ "topicName": "__cluster_metadata", "partitions": [{ "partitionIndex": 0 }] }] }))];
    asks.extend(brokers.iter().map(|b| (*b, "DescribeLogDirs", json!({ "topics": null }))));
    asks.extend(brokers.iter().map(|b| (*b, "ListGroups", json!({}))));
    let mut told = cluster.ask(&asks).into_iter();
    // (The metadata names any broker, which hands on what is for the controller.)
    let controller = told.next().and_then(|told| told.ok()).map(|told| told.is["topics"][0]["partitions"][0]["leaderId"].clone());
    let bytes: Option<i64> = told.by_ref().take(brokers.len()).map(|told| told.ok().map(|told| list(&told.is["results"]).iter().flat_map(|dir| list(&dir["topics"])).flat_map(|t| list(&t["partitions"])).map(|p| int(&p["partitionSize"])).sum::<i64>())).sum();
    let groups: Option<usize> = told.map(|told| told.ok().map(|told| list(&told.is["groups"]).len())).sum();
    let partitions: Vec<Value> = list(&metadata["topics"]).iter().filter(|t| error(&t["errorCode"], &Value::Null).is_none()).flat_map(|t| list(&t["partitions"])).collect();
    let count = |which: fn(&Value) -> bool| partitions.iter().filter(|p| which(p)).count();
    Ok(json!({ "id": metadata["clusterId"], "brokers": brokers.len(), "controller": controller, "topics": list(&metadata["topics"]).len(), "partitions": partitions.len(),
        "outOfSync": count(|p| list(&p["isrNodes"]).len() < list(&p["replicaNodes"]).len()), "offline": count(|p| int(&p["leaderId"]) < 0), "bytes": bytes, "groups": groups }))
}
