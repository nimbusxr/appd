//! What is changed about groups: from where they go on, and that they are forgotten. Each can be tried first (`"try": true`).
use crate::one;
use appd::*;
use kafka::{change, ends, ends_asked, look, question, refuse_fields, tries, Work};
use std::collections::BTreeMap;

/// The time that means "the first there is" to Kafka, and the one that means "whatever comes next".
const FIRST: i64 = -2;
const NEXT: i64 = -1;

/// Kafka lets nobody touch a group while somebody is in it: whoever is would go on from where they are, and say so later.
fn nobody_is_in(group: &Value) -> Result<()> {
    match list(&group["members"]).len() {
        0 => Ok(()),
        n => refuse(409, format!("{} has {n} member{}. Stop {} first: Kafka changes only groups that nobody is in", text(&group["group"]), if n == 1 { "" } else { "s" }, if n == 1 { "it" } else { "them" })),
    }
}

/// By topic and partition, from which offset a group is to go on. None: as if it had never said.
type Places = BTreeMap<String, BTreeMap<i64, Option<i64>>>;
/// From where it goes on now.
fn places(group: &Value) -> Places {
    let at = if group["kind"] == "share" { "start" } else { "offset" };
    list(&group["topics"]).iter().map(|t| (text(&t["topic"]), list(&t["partitions"]).iter().map(|p| (int(&p["partition"]), p[at].as_i64())).collect())).collect()
}
/// The same, as it is written down with a change, and read again to undo it.
fn written(places: &Places) -> Value { json!({ "offsets": places }) }

const NOT: &str = "The group was not moved";
/// One that is not there, or not any more: it is there as soon as it has a place to go on from.
fn none_yet(name: &str) -> Value { json!({ "group": name, "kind": "classic", "members": [], "topics": [] }) }

pub fn moves(cluster: &str, name: &str, with: &Value) -> Result { change(cluster, "groups.move", with, || moved(cluster, name, with)) }
fn moved(cluster: &str, name: &str, with: &Value) -> Result<Work> {
    // Where a group is to begin can be said before anybody is in it (`"new": true`). Without that word a name that nobody knows is more likely a slip.
    let group = match with["new"] == true {
        true if found(one(cluster, name))?.is_some() => return refuse_fields(409, NOT, [("group", "There is a group with this name")]),
        true => none_yet(name),
        false => one(cluster, name)?,
    };
    if let Some(whose) = match group["kind"].as_str() { Some("connect") => Some("Kafka Connect"), Some("schemas") => Some("the Schema Registry"), _ => None } { return refuse(409, format!("{name} is how the machines of {whose} agree who does what. It reads no topic, so there is nothing to move")); }
    let topic = text(&with["topic"]);
    let about = look(cluster, json!([topic]), vec![])?.metadata["topics"][0].take();
    if topic.is_empty() || int(&about["errorCode"]) != 0 { return refuse_fields(422, NOT, [("topic", "There is no such topic")]); }
    let wanted = with["partitions"].as_array().map(|all| all.iter().map(int).collect::<Vec<_>>());
    let mut led: Vec<(i64, i64)> = list(&about["partitions"]).iter().map(|p| (int(&p["partitionIndex"]), int(&p["leaderId"]))).filter(|(id, _)| wanted.as_ref().is_none_or(|w| w.contains(id))).collect();
    if led.is_empty() { return refuse_fields(422, NOT, [("partitions", "The topic has none of these")]); }

    // Where to: a time, as Kafka looks for it, or an offset for all, so many further or back, or for each partition its own.
    let to = &with["to"];
    let (time, offset, by) = (if to == "earliest" { Some(FIRST) } else if to == "latest" { Some(NEXT) } else { to["time"].as_i64() }, to["offset"].as_i64(), to["by"].as_i64());
    let each: Option<BTreeMap<i64, i64>> = match (to["group"].as_str(), to["offsets"].as_object()) {
        (Some(other), _) => match places(&one(cluster, other)?).remove(&topic) {
            Some(there) => Some(there.into_iter().filter_map(|(id, at)| Some((id, at?))).collect()),
            None => return refuse_fields(422, NOT, [("to", format!("\"{other}\" does not read this topic"))]),
        },
        (_, Some(offsets)) => Some(offsets.iter().filter_map(|(id, at)| Some((id.parse().ok()?, at.as_i64()?))).collect()),
        _ => None,
    };
    if let Some(each) = &each {
        if let Some(id) = each.keys().find(|id| !led.iter().any(|(known, _)| known == *id)) { return refuse_fields(422, NOT, [("to", format!("The topic has no partition {id}"))]); }
        led.retain(|(id, _)| each.contains_key(id));
    }
    if led.is_empty() || (time.is_none() && offset.is_none() && by.is_none() && each.is_none()) {
        return refuse_fields(422, NOT, [("to", "\"earliest\", \"latest\", or one of { \"time\" }, { \"offset\" }, { \"by\" }, { \"group\" }, { \"offsets\" }")]);
    }
    let mut at_time = BTreeMap::new();
    if let Some(time) = time {
        let mut said = look(cluster, json!([]), led.iter().map(|(id, leader)| question(*leader, "ListOffsets", json!({ "replicaId": -1, "topics": [{ "name": topic, "partitions": [{ "partitionIndex": id, "timestamp": time }] }] }))).collect())?;
        for (id, _) in &led { at_time.insert(*id, int(&said.next()?["topics"][0]["partitions"][0]["offset"])); }
    }
    let now = places(&group).remove(&topic).unwrap_or_default();
    // (Where there is no message since that time it goes on with the next that comes, and one that never said how far it is, is taken to be at the beginning.)
    let to = led.iter().map(|(id, _)| (*id, Some(match (&each, at_time.get(id)) {
        (Some(each), _) => each[id],
        (_, Some(at)) => if *at < 0 { i64::MAX } else { *at },
        _ => offset.unwrap_or_else(|| now.get(id).copied().flatten().unwrap_or(0) + by.unwrap_or(0)),
    }))).collect();
    let mut work = placed(cluster, name, &group, BTreeMap::from([(topic.clone(), to)]), with)?;
    work.did["topic"] = json!(topic);
    Ok(work)
}

/// It goes on again from where it did before one of the changes (`with["change"]`), be it that it was moved, forgotten or deleted.
pub fn back(cluster: &str, name: &str, with: &Value) -> Result {
    change(cluster, "groups.back", with, || {
        let line = found(call("changes", "get", json!([cluster, { "change": with["change"] }])))?.unwrap_or_default();
        let Some(before) = line["before"]["offsets"].as_object().filter(|_| line["on"] == name && line["outcome"] == "done") else { return refuse_fields(422, NOT, [("change", "This is no change after which the group went on from somewhere else")]) };
        let places = before.iter().map(|(topic, each)| (topic.clone(), each.as_object().into_iter().flatten().filter_map(|(id, at)| Some((id.parse().ok()?, at.as_i64()))).collect())).collect();
        // (It may be gone, and then this is how there is one again.)
        let group = found(one(cluster, name))?.unwrap_or_else(|| { let mut group = none_yet(name); group["kind"] = line["before"]["kind"].clone(); group });
        placed(cluster, name, &group, places, with)
    })
}

/// What it takes that a group goes on from these places.
fn placed(cluster: &str, name: &str, group: &Value, to: Places, with: &Value) -> Result<Work> {
    let (known, share) = (list(&look(cluster, to.keys().cloned().collect(), vec![])?.metadata["topics"]), group["kind"] == "share");
    let asks = ends_asked(&known);
    let asked = asks.len();
    let ends = ends(&mut look(cluster, json!([]), asks)?, asked);
    let (now, mut partitions) = (places(group), Vec::new());
    let (mut before, mut sets, mut forgets): (Places, Vec<Value>, Vec<Value>) = Default::default();
    for (topic, to) in &to {
        // (A topic that is gone meanwhile has nothing left to read.)
        if known.iter().any(|t| t["name"] == topic.as_str() && int(&t["errorCode"]) != 0) { continue; }
        let (mut set, mut forget) = (Vec::new(), Vec::new());
        for (id, to) in to {
            let Some((first, next)) = ends.get(topic).and_then(|t| t.get(id)).copied() else { return refuse(503, format!("Partition {id} of {topic} has no leader right now")) };
            let (from, to) = (now.get(topic).and_then(|t| t.get(id)).copied().flatten(), to.map(|to| to.clamp(first, next)));
            before.entry(topic.clone()).or_default().insert(*id, from);
            match to { Some(to) => set.push(json!({ "partitionIndex": id, if share { "startOffset" } else { "committedOffset" }: to })), None => forget.push(json!({ "partitionIndex": id })) }
            // (A group that never said how far it is has nothing to read again.)
            let (again, skipped) = from.zip(to).map_or((0, 0), |(from, to)| ((from.max(first) - to).max(0), (to - from.max(first)).max(0)));
            partitions.push(json!({ "topic": topic, "partition": id, "from": from, "to": to, "again": again, "skipped": skipped }));
        }
        if !set.is_empty() { sets.push(json!({ if share { "topicName" } else { "name" }: topic, "partitions": set })); }
        if !forget.is_empty() { forgets.push(json!({ "name": topic, "partitions": forget })); }
    }
    if !tries(with) { nobody_is_in(group)?; }
    let sum = |of: &str| partitions.iter().map(|p| int(&p[of])).sum::<i64>();
    let did = json!({ "again": sum("again"), "skipped": sum("skipped"), "partitions": partitions, "members": list(&group["members"]).len() });
    let ask = |message: &str, asked: Value| question(json!({ "group": name }), message, asked);
    let mut asks = Vec::new();
    if !sets.is_empty() { asks.push(if share { ask("AlterShareGroupOffsets", json!({ "groupId": name, "topics": sets })) } else { ask("OffsetCommit", json!({ "groupId": name, "generationIdOrMemberEpoch": -1, "memberId": "", "topics": sets })) }); }
    if !forgets.is_empty() && !share { asks.push(ask("OffsetDelete", json!({ "groupId": name, "topics": forgets }))); }
    Ok(Work::of(name, with, written(&before), did, asks))
}

/// Nothing is known any more of how far it is in one topic.
pub fn forget(cluster: &str, name: &str, with: &Value) -> Result {
    change(cluster, "groups.forget", with, || {
        let (group, topic) = (one(cluster, name)?, text(&with["topic"]));
        let Some(known) = list(&group["topics"]).into_iter().find(|t| t["topic"] == topic.as_str()) else { return refuse_fields(422, "Nothing was forgotten", [("topic", "The group does not read this topic")]) };
        if !tries(with) { nobody_is_in(&group)?; }
        let mut before = places(&group);
        before.retain(|name, _| *name == topic);
        let partitions: Vec<Value> = list(&known["partitions"]).iter().map(|p| json!({ "partitionIndex": p["partition"] })).collect();
        Ok(Work::of(name, with, written(&before), json!({ "topic": topic, "unread": known["lag"] }), vec![question(json!({ "group": name }), "OffsetDelete", json!({ "groupId": name, "topics": [{ "name": topic, "partitions": partitions }] }))]))
    })
}

pub fn delete(cluster: &str, name: &str, with: &Value) -> Result {
    change(cluster, "groups.delete", with, || {
        let group = one(cluster, name)?;
        if !tries(with) { nobody_is_in(&group)?; }
        let mut before = written(&places(&group));
        before["kind"] = group["kind"].clone();
        let did = json!({ "topics": list(&group["topics"]).iter().map(|t| t["topic"].clone()).collect::<Vec<_>>(), "unread": group["lag"], "members": list(&group["members"]).len() });
        Ok(Work::of(name, with, before, did, vec![question(json!({ "group": name }), "DeleteGroups", json!({ "groupsNames": [name] }))]))
    })
}
