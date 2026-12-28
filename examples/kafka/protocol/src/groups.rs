//! The groups that read: which there are, who is in them, and from where each goes on. All of them are asked for together, however many there are.
use crate::{error, look, question};
use appd::{int, json, list, text, Result, Value};
use std::collections::BTreeMap;

pub struct Group {
    pub name: String,
    /// `classic`, `consumer` (the newer way, KIP-848), `share` (KIP-932) or `streams` (KIP-1071). Two read nothing by offsets, and use a group only to agree who does what:
    /// `connect`, the machines of a Kafka Connect, and `schemas`, those of a Schema Registry.
    pub kind: String,
    /// `stable`, `rebalancing`, `empty` or `dead`.
    pub state: &'static str,
    /// The broker that looks after it.
    pub coordinator: i64,
    /// How the partitions are divided. Null while nobody has said.
    pub assignor: Value,
    pub members: Vec<Value>,
    /// By topic and partition: the offset it goes on from (none: it never said), and what it wrote beside it.
    pub reads: BTreeMap<(String, i64), (Option<i64>, String)>,
}

/// Those whose name `which` says yes to, by their names, and the brokers that did not answer: the groups they look after are missing here.
pub fn groups(cluster: &str, which: impl Fn(&str) -> bool) -> Result<(Vec<Group>, Vec<i64>)> {
    // Each broker tells of the groups it looks after itself: so it is known already whom to ask about them.
    let (mut listed, mut missing): (Vec<(i64, Value)>, Vec<i64>) = Default::default();
    for (broker, told) in look(cluster, json!([]), vec![question("all", "ListGroups", json!({}))])?.all() {
        match told { Ok(told) => listed.extend(list(&told["groups"]).into_iter().filter(|g| which(&text(&g["groupId"]))).map(|g| (broker, g))), Err(_) => missing.push(broker) }
    }
    let kind = |g: &Value| match (g["protocolType"].as_str(), text(&g["groupType"]).to_lowercase()) { (Some("connect"), _) => "connect".into(), (Some("sr"), _) => "schemas".into(), (_, none) if none.is_empty() => "classic".into(), (_, kind) => kind };
    let mut by: BTreeMap<(i64, &str), Vec<Value>> = BTreeMap::new();
    for (broker, group) in &listed {
        let (id, describes) = (&group["groupId"], match kind(group).as_str() { "consumer" => "ConsumerGroupDescribe", "share" => "ShareGroupDescribe", "streams" => "", _ => "DescribeGroups" });
        if !describes.is_empty() { by.entry((*broker, describes)).or_default().push(id.clone()); }
        by.entry((*broker, if describes == "ShareGroupDescribe" { "DescribeShareGroupOffsets" } else { "OffsetFetch" })).or_default().push(json!({ "groupId": id, "topics": null }));
    }
    let brokers: Vec<i64> = by.keys().map(|(broker, _)| *broker).collect();
    let asks = by.into_iter().map(|((broker, message), ids)| question(broker, message, match message { "DescribeGroups" | "OffsetFetch" | "DescribeShareGroupOffsets" => json!({ "groups": ids }), _ => json!({ "groupIds": ids }) })).collect::<Vec<_>>();
    let mut said = look(cluster, json!([]), asks)?;
    // What each was told of: who is in it, and how far it has come.
    let mut told: BTreeMap<String, Vec<Value>> = BTreeMap::new();
    for broker in brokers {
        match said.next() {
            Ok(one) => for group in list(&one["groups"]) { told.entry(text(&group["groupId"])).or_default().push(group); },
            Err(_) => missing.push(broker),
        }
    }
    listed.retain(|(broker, _)| !missing.contains(broker));
    missing.sort_unstable();
    missing.dedup();

    let mut groups: Vec<Group> = listed.into_iter().map(|(coordinator, group)| {
        let (name, kind) = (text(&group["groupId"]), kind(&group));
        let about = told.remove(&name).unwrap_or_default();
        let assignor = about.iter().flat_map(|a| [&a["protocolData"], &a["assignorName"]]).find(|name| name.is_string()).cloned().unwrap_or(Value::Null);
        Group { name, kind, state: state(&text(&group["groupState"])), coordinator, assignor, members: members(&about), reads: reads(&about) }
    }).collect();
    groups.sort_by(|a, b| a.name.cmp(&b.name));
    Ok((groups, missing))
}

fn state(kafkas: &str) -> &'static str {
    match kafkas { "Stable" => "stable", "Empty" => "empty", "Dead" => "dead", "PreparingRebalance" | "CompletingRebalance" | "Assigning" | "Reconciling" => "rebalancing", _ => "unknown" }
}

fn members(about: &[Value]) -> Vec<Value> {
    about.iter().flat_map(|a| list(&a["members"])).map(|m| {
        // The older way and the newer ones say the same with other names.
        let assigned = if m["memberAssignment"].is_null() { &m["assignment"]["topicPartitions"] } else { &m["memberAssignment"]["topics"] };
        let reads: Vec<Value> = list(assigned).iter().map(|t| json!({ "topic": if t["topic"].is_null() { &t["topicName"] } else { &t["topic"] }, "partitions": t["partitions"] })).collect();
        json!({ "id": m["memberId"], "client": m["clientId"], "host": text(&m["clientHost"]).trim_start_matches('/'), "fixed": if m["groupInstanceId"].is_null() { &m["instanceId"] } else { &m["groupInstanceId"] }, "reads": reads })
    }).collect()
}

fn reads(about: &[Value]) -> BTreeMap<(String, i64), (Option<i64>, String)> {
    let mut all = BTreeMap::new();
    for topic in about.iter().flat_map(|a| list(&a["topics"])) {
        let name = if topic["name"].is_null() { text(&topic["topicName"]) } else { text(&topic["name"]) };
        for p in list(&topic["partitions"]).iter().filter(|p| error(&p["errorCode"], &Value::Null).is_none()) {
            let offset = if p["committedOffset"].is_null() { int(&p["startOffset"]) } else { int(&p["committedOffset"]) };
            all.insert((name.clone(), int(&p["partitionIndex"])), (Some(offset).filter(|n| *n >= 0), text(&p["metadata"])));
        }
    }
    all
}
