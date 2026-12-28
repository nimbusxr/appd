//! What is changed about topics. Each can be tried first (`"try": true`): then it says what would happen, and nothing does.
use crate::{get, settings, TOPIC};
use appd::*;
use kafka::{change, fault, look, question, refuse_fields, Work};

/// How long Kafka may take over it.
const TAKES_MS: i64 = 7_000;

/// Kafka says what is wrong with a new topic by a number for each reason: here it is said beside the field it is about.
fn beside(name: &str, e: Error) -> Error {
    let field = match e.message.as_str() {
        m if m.contains("(TOPIC_ALREADY_EXISTS)") || m.contains("already exists") || m.contains("Topic name") || m.contains("a name") => "name",
        m if m.contains("eplication factor") || m.contains("copies") => "copies",
        m if m.contains("artitions") => "partitions",
        _ => "settings",
    };
    match refuse_fields::<Value>(e.status.filter(|s| (400..500).contains(s)).unwrap_or(422), format!("The topic \"{name}\" was not made"), [(field, e.message)]) { Err(e) => e, Ok(_) => unreachable!() }
}

/// The brokers hear of it one after the other, once it was done. It is done here when all of them know, so that nobody who asks next is told by one of them that there is no such topic, or that there still is one.
/// (Two seconds at most: one that cannot be reached hears of it when it is back.)
fn known(cluster: &str, topic: &str, there: bool, did: Value) -> Result {
    if did["change"]["outcome"] != "done" { return Ok(did); }
    for wait in [0, 50, 100, 200, 400, 1_250] {
        if wait > 0 { sleep(wait); }
        let said = look(cluster, json!([]), vec![question("all", "Metadata", json!({ "topics": [{ "name": topic }] }))]).map(|mut said| said.all()).unwrap_or_default();
        if said.into_iter().filter_map(|(_, one)| one.ok()).all(|one| fault(&one).is_none() == there) { break; }
    }
    Ok(did)
}

pub fn create(cluster: &str, with: &Value) -> Result {
    let name = text(&with["name"]);
    let did = change(cluster, "topics.create", with, || created(cluster, &name, with)).map_err(|e| if e.status == Some(422) && e.fields.is_empty() { beside(&name, e) } else { e })?;
    known(cluster, &name, true, did)
}
fn created(cluster: &str, name: &str, with: &Value) -> Result<Work> {
    let mut wrong: Vec<(&str, &str)> = Vec::new();
    if name.is_empty() { wrong.push(("name", "This is missing")); }
    else if name.len() > 249 || name == "." || name == ".." || !name.chars().all(|c| c.is_ascii_alphanumeric() || "._-".contains(c)) { wrong.push(("name", "Letters, digits, dots, dashes and underscores, 249 at most")); }
    let mut number = |field: &'static str| match &with[field] { Value::Null => -1, n => n.as_i64().filter(|n| *n > 0).unwrap_or_else(|| { wrong.push((field, "A whole number, at least 1")); 0 }) };
    let (partitions, copies) = (number("partitions"), number("copies"));
    if !wrong.is_empty() { return refuse_fields(422, "This topic cannot be made", wrong); }
    let set: Vec<Value> = with["settings"].as_object().into_iter().flatten().map(|(name, value)| json!({ "name": name, "value": text(value) })).collect();
    let asked = |only: bool| json!({ "topics": [{ "name": name, "numPartitions": partitions, "replicationFactor": copies, "configs": set }], "timeoutMs": TAKES_MS, "validateOnly": only });
    let tried = look(cluster, json!([]), vec![question("controller", "CreateTopics", asked(true))])?.next()?;
    if let Some(e) = fault(&tried) { return Err(if e.status == Some(503) { e } else { beside(name, e) }); }
    let made = &tried["topics"][0];
    let about = json!({ "name": name, "partitions": made["numPartitions"], "copies": made["replicationFactor"], "settings": kafka::settings(&made["configs"]).into_iter().filter(|s| s["from"] == "topic").collect::<Vec<_>>() });
    Ok(Work::of(name, with, Value::Null, json!({ "topic": about }), vec![question("controller", "CreateTopics", asked(false))]))
}

pub fn set(cluster: &str, topic: &str, with: &Value) -> Result { change(cluster, "topics.set", with, || kafka::set(cluster, (TOPIC, topic), Value::Null, &settings(cluster, topic)?, with)) }

pub fn grow(cluster: &str, topic: &str, with: &Value) -> Result { change(cluster, "topics.grow", with, || grown(cluster, topic, with)) }
fn grown(cluster: &str, topic: &str, with: &Value) -> Result<Work> {
    let now = list(&get(cluster, topic)?["partitions"]).len() as i64;
    let to = match with["to"].as_i64() { Some(to) if to > now => to, _ => return refuse_fields(422, "The number of partitions was not changed", [("to", format!("More than the {now} there are: Kafka cannot take partitions away"))]) };
    let asked = |only: bool| question("controller", "CreatePartitions", json!({ "topics": [{ "name": topic, "count": to, "assignments": null }], "timeoutMs": TAKES_MS, "validateOnly": only }));
    if let Some(e) = fault(&look(cluster, json!([]), vec![asked(true)])?.next()?) { return Err(e); }
    Ok(Work::of(topic, with, json!({ "partitions": now }), json!({ "from": now, "to": to }), vec![asked(false)]))
}

/// Who still has something to read in it.
fn read_by(about: &Value) -> Value { list(&about["groups"]).iter().map(|g| json!({ "group": g["group"], "state": g["state"], "unread": g["lag"] })).collect() }

pub fn empty(cluster: &str, topic: &str, with: &Value) -> Result { change(cluster, "topics.empty", with, || emptied(cluster, topic, with)) }
fn emptied(cluster: &str, topic: &str, with: &Value) -> Result<Work> {
    let about = get(cluster, topic)?;
    if about["cleanup"].as_str().is_some_and(|how| !how.contains("delete")) { return refuse(409, format!("\"{topic}\" keeps the last message of every key (it is compacted): Kafka empties only topics that let old messages go")); }
    let wanted = with["partitions"].as_array().map(|all| all.iter().map(int).collect::<Vec<_>>());
    let partitions: Vec<Value> = list(&about["partitions"]).into_iter().filter(|p| wanted.as_ref().is_none_or(|w| w.contains(&int(&p["partition"])))).collect();
    if partitions.is_empty() { return refuse_fields(422, "Nothing was emptied", [("partitions", "It has none of these")]); }
    // Until which offset: the end, or the first message of that time.
    let mut until: Vec<(i64, i64, i64, i64)> = partitions.iter().map(|p| (int(&p["leader"]), int(&p["partition"]), int(&p["first"]), int(&p["next"]))).collect();
    if let Some(time) = with["before"].as_i64() {
        let asks = until.iter().map(|(leader, partition, ..)| question(*leader, "ListOffsets", json!({ "replicaId": -1, "topics": [{ "name": topic, "partitions": [{ "partitionIndex": partition, "timestamp": time }] }] }))).collect();
        let mut said = look(cluster, json!([]), asks)?;
        for one in &mut until { let at = int(&said.next()?["topics"][0]["partitions"][0]["offset"]); if at >= 0 { one.3 = at; } }
    }
    let records: i64 = until.iter().map(|(_, _, first, to)| to - first).sum();
    let asks = until.iter().map(|(leader, partition, _, to)| question(*leader, "DeleteRecords", json!({ "timeoutMs": TAKES_MS, "topics": [{ "name": topic, "partitions": [{ "partitionIndex": partition, "offset": to }] }] }))).collect();
    let to: Map<String, Value> = until.iter().map(|(_, partition, _, to)| (partition.to_string(), json!(to))).collect();
    Ok(Work::of(topic, with, json!({ "records": records }), json!({ "records": records, "bytes": about["bytes"], "until": to, "readBy": read_by(&about) }), asks))
}

/// By its id: should somebody make one with the same name meanwhile, that one stays.
pub fn delete(cluster: &str, topic: &str, with: &Value) -> Result {
    let did = change(cluster, "topics.delete", with, || {
        let about = get(cluster, topic)?;
        let before = json!({ "partitions": list(&about["partitions"]).len(), "copies": about["copies"], "records": about["records"] });
        Ok(Work::of(topic, with, before, json!({ "records": about["records"], "bytes": about["bytes"], "readBy": read_by(&about) }), vec![question("controller", "DeleteTopics", json!({ "topics": [{ "name": null, "topicId": about["id"] }], "timeoutMs": TAKES_MS }))]))
    })?;
    known(cluster, topic, false, did)
}
