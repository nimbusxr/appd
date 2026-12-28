//! Messages somebody sends.
use appd::*;
use kafka::{bytes, change, error, partition_of, question, refuse_fields, tries, Cluster, Work, ANY};
use std::collections::BTreeMap;

/// So much may be sent at once, as a producer of Kafka's own has it.
const MOST: usize = 1 << 20;

pub fn send(cluster: &str, topic: &str, with: &Value) -> Result {
    change(cluster, "messages.send", with, || {
        let Made { sent, asks } = made(cluster, topic, with)?;
        // What is in them is nobody's business who reads who did what.
        let about: Vec<Value> = list(&with["messages"]).iter().zip(&sent).map(|(m, to)| json!({ "partition": to["partition"], "key": m["key"], "bytes": bytes(&m["value"]).map(|v| v.len()) })).collect();
        Ok(Work::of(topic, &json!({ "messages": about }), Value::Null, json!({ "sent": sent }), asks))
    })
}

/// A number for whoever sends. A broker that was just started has none to give and only then fetches some: it says so with the error that is otherwise about groups. Kafka's own producers ask again too.
fn producer(cluster: &mut Cluster) -> Result {
    for wait in [0, 50, 100, 200, 400, 1_250] {
        if wait > 0 { sleep(wait); }
        let told = cluster.one(ANY, "InitProducerId", json!({ "transactionTimeoutMs": 60_000 }))?;
        match error(&told["errorCode"], &Value::Null) { None => return Ok(told), Some(e) if e.status == Some(503) => {} Some(e) => return Err(e) }
    }
    refuse(503, "Nothing was sent: the broker has no number yet for whoever sends, by which it knows what comes twice. Try again in a moment")
}

/// Where each message goes (which offset it has there, Kafka says when it takes it), and what Kafka is to be asked.
pub struct Made { pub sent: Vec<Value>, pub asks: Vec<Value> }
pub fn made(name: &str, topic: &str, with: &Value) -> Result<Made> {
    let messages = list(&with["messages"]);
    if messages.is_empty() { return refuse_fields(422, "Nothing was sent", [("messages", "At least one")]); }
    if messages.iter().map(|m| [&m["key"], &m["value"]].into_iter().filter_map(bytes).map(|b| b.len()).sum::<usize>()).sum::<usize>() > MOST { return refuse_fields(422, "Nothing was sent", [("messages", "Together at most 1 MB")]); }
    let mut cluster = Cluster::of(name);
    let told = cluster.metadata(Some(&[topic.to_string()]))?["topics"][0].take();
    if let Some(e) = error(&told["errorCode"], &Value::Null) { return Err(e); }
    let mut leaders: Vec<(i64, i64)> = list(&told["partitions"]).iter().map(|p| (int(&p["partitionIndex"]), int(&p["leaderId"]))).collect();
    leaders.sort();
    let (now, many) = (now(), leaders.len() as i64);
    let (mut wrong, mut parts): (Vec<(String, String)>, BTreeMap<i64, Vec<(usize, Value)>>) = (Vec::new(), BTreeMap::new());
    for (n, message) in messages.iter().enumerate() {
        let partition = match (&message["partition"], bytes(&message["key"])) {
            // As every producer does it: the same key goes to the same partition.
            (Value::Null, Some(key)) => partition_of(&key, many),
            (Value::Null, None) => (now as i64 + n as i64) % many,
            (wanted, _) => wanted.as_i64().filter(|p| (0..many).contains(p)).unwrap_or_else(|| { wrong.push((format!("messages.{n}.partition"), format!("The topic has partitions 0 to {}", many - 1))); 0 }),
        };
        for (h, header) in list(&message["headers"]).iter().enumerate() { if text(&header["name"]).is_empty() { wrong.push((format!("messages.{n}.headers.{h}.name"), "This is missing".into())); } }
        parts.entry(partition).or_default().push((n, json!({ "time": now, "key": message["key"], "value": message["value"], "headers": message["headers"] })));
    }
    if !wrong.is_empty() { return refuse_fields(422, "Nothing was sent", wrong); }
    let mut sent: Vec<Value> = vec![Value::Null; messages.len()];
    for (partition, some) in &parts { for (n, _) in some { sent[*n] = json!({ "partition": partition, "offset": null, "time": now }); } }
    // Kafka knows a batch it has already by who sent it. So whoever sends this is given a number of its own, and if it is sent again, then under the same one.
    let by = if tries(with) { Value::Null } else { producer(&mut cluster)? };
    // It is asked once for each partition, at the broker that leads it.
    let asks = parts.iter().map(|(partition, some)| question(leaders[*partition as usize].1, "Produce", json!({ "acks": -1, "timeoutMs": 7_000,
        "topicData": [{ "name": topic, "partitionData": [{ "index": partition, "records": { "by": by, "all": some.iter().map(|(_, record)| record).collect::<Vec<_>>() } }] }] }))).collect();
    Ok(Made { sent, asks })
}
