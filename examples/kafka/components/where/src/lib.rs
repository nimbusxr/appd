//! Where is it? Every message with one key, in whichever topic, in the order of their time: which way an order went, and who has read it.
//!
//! The same key goes to the same partition, and which that is follows from the key: so of a topic with twelve partitions one is searched. `everywhere=true` searches all, for a topic that was given more partitions since, or
//! somebody who puts them where they like.
use appd::*;
use kafka::{groups, look, partition_of};

component!(handle);

/// It answers after so long, and says where to go on.
const WORKS_MS: u64 = 1_500;

fn handle(request: &Request) -> Result { kafka::answers(request, |_, cluster, with| find(cluster, with)) }

fn find(cluster: &str, with: &Value) -> Result {
    let started = now();
    let key = text(&with["key"]);
    if key.is_empty() { return kafka::refuse_fields(422, "Nothing was looked for", [("key", "Which key?")]); }
    let wanted: Vec<String> = text(&with["topics"]).split(',').filter(|name| !name.is_empty()).map(String::from).collect();
    let everywhere = with["everywhere"] == true || with["everywhere"] == "true";
    let mut topics: Vec<(String, usize)> = list(&look(cluster, Value::Null, vec![])?.metadata["topics"]).iter().filter(|t| t["isInternal"] != true).map(|t| (text(&t["name"]), list(&t["partitions"]).len()))
        .filter(|(name, many)| *many > 0 && (wanted.is_empty() || wanted.contains(name))).collect();
    topics.sort();
    // Where the last answer ended: in which topic, and where in that.
    let mut after = with["after"].as_str().and_then(|after| after.split_once('/')).map(|(topic, at)| (topic.to_string(), at.to_string()));
    let from = after.as_ref().map_or(0, |(topic, _)| topics.partition_point(|(name, _)| name < topic));
    let mut left = topics[from..].iter().peekable();
    let (mut messages, mut missing, mut records, mut next) = (Vec::new(), Vec::new(), 0, Value::Null);
    while let Some((topic, many)) = left.peek() {
        if now() - started > WORKS_MS { next = json!(after.take().filter(|(of, _)| of == topic).map_or(format!("{topic}/"), |(_, at)| format!("{topic}/{at}"))); break; }
        let at = after.take().filter(|(of, at)| of == topic && !at.is_empty()).map(|(_, at)| at);
        let said = call("messages", "list", json!([cluster, { "topic": topic, "key": key, "from": "oldest", "after": at, "limit": 500, "partitions": if everywhere { Value::Null } else { json!([partition_of(key.as_bytes(), *many as i64)]) } }]));
        // (Somebody who searches while a broker is away is shown what the others have, and where it may be as well.)
        let mut said = match said { Ok(said) => said, Err(e) if matches!(e.status, Some(502..=504)) => { missing.push(json!({ "topic": topic, "why": e.message })); left.next(); continue } Err(e) => return Err(e) };
        if let Some(one) = said["missing"].get(0) { missing.push(json!({ "topic": topic, "why": one["why"] })); }
        records += int(&said["looked"]["records"]);
        messages.extend(list(&said["messages"].take()).into_iter().filter(|m| m["key"]["text"] == key.as_str()).map(|mut m| { m["topic"] = json!(topic); m }));
        if said["more"] == true { after = Some((topic.clone(), text(&said["next"]))); } else { left.next(); }
    }
    messages.sort_by_key(|m| int(&m["time"]));
    let searched = topics.len() - left.count();
    // Who has read it: a group says from where it goes on. (When it did so, Kafka does not say.)
    if !messages.is_empty() {
        let (groups, _) = groups(cluster, |_| true)?;
        for m in &mut messages {
            let at = (text(&m["topic"]), int(&m["partition"]));
            m["groups"] = groups.iter().filter_map(|g| Some(json!({ "group": g.name, "read": g.reads.get(&at)?.0? > int(&m["offset"]) }))).collect();
        }
    }
    Ok(json!({ "key": key, "messages": messages, "missing": missing, "next": next, "looked": { "topics": searched, "of": topics.len(), "records": records, "ms": now() - started } }))
}
