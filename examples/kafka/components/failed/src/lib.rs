//! Messages that somebody could not handle and put aside, in a topic for that (a dead letter topic): by what was wrong with them, and sent back once that is repaired.
//!
//! Configuration: `topics`, how such topics are called (`["*.dlt"]`), and `headers`, where a team of this company writes down why (`"why": ["error"]`), which topic a message was in (`"topic"`) and which group could
//! not handle it (`"group"`). What Kafka itself, Kafka Connect and Spring call these is known here.
//!
//! **Each goes back once.** Which messages were sent back, or are dealt with otherwise, is written down for each topic before they are sent (`dealt`), and nobody else takes them then. They stay in their topic: nothing can be
//! taken out of the middle of one.
use appd::*;
use kafka::look;
use std::collections::{BTreeMap, BTreeSet};

mod back;

component!(handle);

/// It answers after so long, whatever it has seen by then: the newest first.
const WORKS_MS: u64 = 1_500;
/// So many messages of a topic are looked at for one answer, or a few more: about half of what the steps are enough for that a component has if its composition says nothing.
const RECORDS: i64 = 4_000;

const WHY: [&str; 4] = ["__dlq.errors.message", "__connect.errors.exception.message", "kafka_dlt-exception-message", "kafka_exception-message"];
const TOPIC: [&str; 4] = ["__dlq.errors.topic", "__connect.errors.topic", "kafka_dlt-original-topic", "kafka_original-topic"];
const GROUP: [&str; 2] = ["__dlq.errors.group", "kafka_dlt-original-consumer-group"];
/// Its group is called `connect-` and this.
const CONNECTOR: &str = "__connect.errors.connector.name";

fn handle(request: &Request) -> Result {
    match request.target() {
        ("activate", _) => kafka::does("failed"),
        ("entity:dealt", _) => back::dealt(request),
        _ => kafka::answers(request, |what, cluster, with| match what {
            "send" => back::send(cluster, with),
            "leave" => back::leave(cluster, with),
            _ => all(cluster, with),
        }),
    }
}

/// A message, and what is known of how it failed.
struct Failed { partition: i64, offset: i64, time: i64, is: Value, why: Option<String>, from: Option<String>, group: Option<String> }
impl Failed {
    fn of(is: Value) -> Failed {
        let headers = list(&is["headers"]);
        let said = |usual: &[&str], own: &str| names(usual, own).iter().find_map(|name| headers.iter().find(|h| h["name"] == name.as_str())).map(|h| text(&h["value"]));
        let connector = said(&[CONNECTOR], "").map(|name| format!("connect-{name}"));
        Failed { partition: int(&is["partition"]), offset: int(&is["offset"]), time: int(&is["time"]), why: said(&WHY, "why").filter(|why| !why.is_empty()), from: said(&TOPIC, "topic"), group: said(&GROUP, "group").or(connector), is }
    }
    /// The reason as others have it too: the first line, without the class of the program that says it, and without what is another each time (`order-0815`).
    fn reason(&self) -> Option<String> {
        let (_, why) = parts(self.why.as_deref()?);
        Some(why.split(' ').map(|word| if word.contains(|c: char| c.is_ascii_digit()) { "…" } else { word }).collect::<Vec<_>>().join(" "))
    }
    /// Only for one that nobody says a reason of. (What was written with a schema is bytes here, whether somebody could read it or not.)
    fn looks(&self) -> Option<&str> { if self.why.is_some() { None } else { Some(match self.is["value"]["as"].as_str()? { "avro" | "protobuf" | "json-schema" => "bytes", other => other }) } }
    /// What puts it together with others. Where nobody says why it failed, what its value looks like is all there is to go by.
    fn id(&self) -> String {
        let alike = json!([self.reason(), self.from, self.group, self.looks()]).to_string();
        // (FNV-1a: the same each time, which is all that is asked of it.)
        format!("{:016x}", alike.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)))
    }
    fn at(&self) -> (i64, i64) { (self.partition, self.offset) }
}
/// Java puts the class before what it says: `java.net.http.HttpTimeoutException: request timed out`.
fn parts(why: &str) -> (Option<&str>, &str) {
    let line = why.lines().next().unwrap_or("");
    match line.split_once(": ") { Some((class, says)) if class.contains('.') && !class.contains(' ') => (class.rsplit('.').next(), says), _ => (None, line) }
}
fn names(usual: &[&str], own: &str) -> Vec<String> { list(&config()["headers"][own]).iter().map(text).chain(usual.iter().map(|name| name.to_string())).collect() }
/// What was written beside a message when it failed, and does not go back with it.
fn beside(name: &str) -> bool { name.starts_with("__dlq.") || name.starts_with("__connect.errors.") || name.starts_with("kafka_dlt-") || name.starts_with("kafka_exception-") || name.starts_with("kafka_original-") || ["why", "topic", "group"].iter().any(|of| list(&config()["headers"][*of]).iter().any(|own| own == name)) }

/// How many were looked at, how many there are, and the partitions nobody could look into.
#[derive(Default)]
struct Looked { records: i64, all: i64, missing: Vec<Value> }
/// Goes through a topic, the newest first, until the time is over. `whole`: with all of each message as it is, to send it on, and not as it is shown.
fn through(cluster: &str, topic: &str, until: u64, whole: bool, mut each: impl FnMut(Failed)) -> Result<Looked> {
    let mut asked = json!({ "topic": topic, "from": "newest", "limit": 500, "letters": 20_000, "whole": whole, "raw": whole });
    let mut looked = Looked::default();
    loop {
        let mut said = call("messages", "list", json!([cluster, asked]))?;
        looked = Looked { records: looked.records + int(&said["looked"]["records"]), all: int(&said["looked"]["all"]), missing: list(&said["missing"]) };
        for one in list(&said["messages"].take()) { each(Failed::of(one)); }
        if said["more"] != true || now() > until || looked.records >= RECORDS { return Ok(looked); }
        asked["after"] = said["next"].take();
    }
}

fn topics(cluster: &str) -> Result<Vec<String>> {
    let called: Vec<String> = list(&config()["topics"]).iter().map(text).collect();
    let is = |name: &str, called: &str| match called.split_once('*') { Some((before, after)) => name.len() >= before.len() + after.len() && name.starts_with(before) && name.ends_with(after), None => name == called };
    let mut all: Vec<String> = list(&look(cluster, Value::Null, vec![])?.metadata["topics"]).iter().map(|t| text(&t["name"])).filter(|name| called.iter().any(|called| is(name, called))).collect();
    all.sort();
    Ok(all)
}

/// Those that failed for the same reason.
struct Reason { first: Failed, count: i64, open: i64, sent: i64, left: i64, again: i64, from: i64, to: i64, alike: Option<BTreeMap<String, Value>> }

fn all(cluster: &str, with: &Value) -> Result {
    let until = now() + WORKS_MS;
    let topics = match with["topic"].as_str() { Some(one) => vec![one.to_string()], None => topics(cluster)? };
    let (mut reasons, mut looked) = (Vec::new(), Vec::new());
    for topic in &topics {
        let dealt = back::known(cluster, topic)?;
        let (mut by, mut gone): (BTreeMap<String, Reason>, BTreeMap<String, i64>) = Default::default();
        // Those that came after one with the same key was sent back: it did not help. (The newest come first, so which were sent back is known only at the end.)
        let mut keys: BTreeMap<String, Vec<(i64, String)>> = BTreeMap::new();
        let seen = through(cluster, topic, until, false, |one| {
            let (id, key, how) = (one.id(), text(&one.is["key"]["text"]), dealt.get(&one.at()));
            if let (Some((_, at)), false) = (how.filter(|(how, _)| how == "sent"), key.is_empty()) { gone.entry(key.clone()).or_insert(*at); }
            if how.is_none() && !key.is_empty() { keys.entry(key).or_default().push((one.time, id.clone())); }
            let fields = fields(&one.is["value"]);
            let time = one.time;
            let reason = by.entry(id).or_insert_with(|| Reason { count: 0, open: 0, sent: 0, left: 0, again: 0, from: time, to: time, alike: Some(fields.clone()), first: one });
            (reason.count, reason.from, reason.to) = (reason.count + 1, reason.from.min(time), reason.to.max(time));
            match how.map(|(how, _)| how.as_str()) { None => reason.open += 1, Some("sent") => reason.sent += 1, _ => reason.left += 1 }
            if let Some(alike) = &mut reason.alike { alike.retain(|name, value| fields.get(name) == Some(value)); }
        });
        // (All of this topic is away. The others may not be.)
        let seen = match seen { Err(e) if matches!(e.status, Some(502..=504)) => { looked.push(json!({ "topic": topic, "records": 0, "all": null, "missing": [{ "partition": null, "why": e.message }] })); continue } seen => seen? };
        for (key, at) in &gone { for (_, id) in keys.get(key).into_iter().flatten().filter(|(time, _)| time > at) { if let Some(reason) = by.get_mut(id) { reason.again += 1; } } }
        looked.push(json!({ "topic": topic, "records": seen.records, "all": seen.all, "missing": seen.missing }));
        reasons.extend(by.into_iter().map(|(id, r)| {
            let said = r.first.why.as_deref().map(parts);
            json!({ "id": id, "in": topic, "why": r.first.reason(), "class": said.and_then(|(class, _)| class), "example": r.first.why, "looks": r.first.looks(),
                "topic": r.first.from, "group": r.first.group, "count": r.count, "open": r.open, "sent": r.sent, "left": r.left, "again": r.again, "first": r.from, "last": r.to,
                "alike": if r.count > 1 { json!(r.alike) } else { json!({}) }, "message": { "partition": r.first.partition, "offset": r.first.offset } })
        }));
    }
    reasons.sort_by_key(|r| (-int(&r["open"]), -int(&r["last"])));
    Ok(json!({ "topics": topics, "reasons": reasons, "looked": looked }))
}

/// What is in a value that is JSON, by the way to it (`lines.sku`, whichever line).
fn fields(value: &Value) -> BTreeMap<String, Value> {
    fn into(at: &str, value: &Value, all: &mut BTreeMap<String, Value>, not: &mut BTreeSet<String>) {
        match value {
            Value::Object(fields) => for (name, value) in fields { into(&if at.is_empty() { name.clone() } else { format!("{at}.{name}") }, value, all, not); },
            Value::Array(items) => for item in items { into(at, item, all, not); },
            _ => if all.insert(at.to_string(), value.clone()).is_some_and(|before| before != *value) { not.insert(at.to_string()); },
        }
    }
    let (mut all, mut not) = Default::default();
    if matches!(value["as"].as_str(), Some("json" | "avro" | "protobuf" | "json-schema")) && value["cut"] != true { into("", &parse(&text(&value["text"])), &mut all, &mut not); }
    all.retain(|name, _| !name.is_empty() && !not.contains(name));
    all
}
