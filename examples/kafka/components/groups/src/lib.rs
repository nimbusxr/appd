//! Who reads: the groups of a cluster, who is in them, and how far each has come.
use appd::*;
use kafka::{ends, ends_asked, look, Ends};
use std::collections::{BTreeMap, BTreeSet};

mod changes;

component!(handle);

fn handle(request: &Request) -> Result {
    if request.target().0 == "activate" { return kafka::does("groups"); }
    kafka::answers(request, |what, cluster, with| match what {
        "get" => get(cluster, &text(&with["group"])),
        "move" => changes::moves(cluster, &text(&with["group"]), with),
        "back" => changes::back(cluster, &text(&with["group"]), with),
        "forget" => changes::forget(cluster, &text(&with["group"]), with),
        "delete" => changes::delete(cluster, &text(&with["group"]), with),
        _ => {
            let (search, state, topic) = (text(&with["search"]).to_lowercase(), text(&with["state"]), with["topic"].as_str());
            let (mut groups, missing) = all(cluster, |group| group.to_lowercase().contains(&search))?;
            groups.retain(|g| (state.is_empty() || g["state"] == state.as_str()) && topic.is_none_or(|topic| list(&g["topics"]).iter().any(|t| t["topic"] == topic)));
            let seen = found(call("watch", "groups", json!([cluster, {}])))?.unwrap_or_default();
            Ok(json!({ "groups": groups.into_iter().map(|g| { let name = text(&g["group"]); with_seen(short(g, topic), &seen["groups"][&name]) }).collect::<Vec<_>>(), "missing": missing, "watched": watched(&seen) }))
        }
    })
}

/// When somebody last looked at how it all moves, and since when somebody does. Null: nobody does.
fn watched(seen: &Value) -> Value { if int(&seen["at"]) == 0 { Value::Null } else { json!({ "at": seen["at"], "since": seen["since"] }) } }
/// What only somebody knows who looked before (`watch`).
fn with_seen(mut group: Value, seen: &Value) -> Value {
    for of in ["behind", "since", "rate", "past", "stuck", "losesAt"] { group[of] = seen[of].clone(); }
    group["attention"] = json!(list(&seen["attention"]));
    group
}

/// One of them as Kafka tells of it now. (That there is none is known only if every broker was asked.)
fn one(cluster: &str, name: &str) -> Result {
    let (mut groups, missing) = all(cluster, |group| group == name)?;
    match (groups.pop(), missing.as_slice()) {
        (Some(group), _) => Ok(group),
        (None, []) => refuse(404, format!("There is no group \"{name}\"")),
        (None, away) => refuse(504, format!("Nobody can say anything about \"{name}\" now, not even whether it is there: {} {} not answer", if away.len() == 1 { "broker" } else { "brokers" }, format_args!("{} {}", away.iter().map(i64::to_string).collect::<Vec<_>>().join(" and "), if away.len() == 1 { "does" } else { "do" }))),
    }
}
/// The same, with what was seen of it in the last hours.
fn get(cluster: &str, name: &str) -> Result {
    let group = one(cluster, name)?;
    let mut seen = found(call("watch", "group", json!([cluster, { "group": name }])))?.unwrap_or_default();
    let (parts, mut group) = (seen["topics"].take(), with_seen(group, &seen));
    for topic in group["topics"].as_array_mut().into_iter().flatten() {
        let known = &parts[text(&topic["topic"])];
        for p in topic["partitions"].as_array_mut().into_iter().flatten() {
            let seen = &known[int(&p["partition"]) as usize];
            for of in ["behind", "since", "stands", "rate", "past"] { p[of] = seen[of].clone(); }
        }
    }
    group["watched"] = watched(&json!({ "at": seen["at"], "since": seen["watched"] }));
    Ok(group)
}

/// As the list has it. `topic`: only what it has to do with that one.
fn short(mut group: Value, topic: Option<&str>) -> Value {
    let topics = list(&group["topics"]);
    if let Some(one) = topic.and_then(|topic| topics.iter().find(|t| t["topic"] == topic)) { group["lag"] = one["lag"].clone(); }
    group["members"] = json!(list(&group["members"]).len());
    group["topics"] = topics.iter().map(|t| t["topic"].clone()).collect();
    if let Value::Object(group) = &mut group { group.remove("assignor"); }
    group
}

/// Everything about those groups whose name `which` says yes to, and which brokers did not answer: the groups they look after are missing.
fn all(cluster: &str, which: impl Fn(&str) -> bool) -> Result<(Vec<Value>, Vec<i64>)> {
    let (groups, missing) = kafka::groups(cluster, which)?;
    let mut topics: BTreeSet<String> = groups.iter().flat_map(|g| g.reads.keys().map(|(topic, _)| topic.clone())).collect();
    topics.extend(groups.iter().flat_map(|g| &g.members).flat_map(|m| list(&m["reads"])).map(|r| text(&r["topic"])));
    let known = if topics.is_empty() { vec![] } else { list(&look(cluster, topics.into_iter().collect(), vec![])?.metadata["topics"]) };
    let asks = ends_asked(&known);
    let count = asks.len();
    let ends = ends(&mut look(cluster, json!([]), asks)?, count);
    Ok((groups.into_iter().map(|g| {
        let topics = by_topic(g.reads, &g.members, &ends, g.kind == "share");
        let lags: Vec<i64> = topics.iter().filter_map(|t| t["lag"].as_i64()).collect();
        json!({ "group": g.name, "kind": g.kind, "state": g.state, "coordinator": g.coordinator, "assignor": g.assignor, "members": g.members, "topics": topics, "lag": if lags.is_empty() { Value::Null } else { json!(lags.iter().sum::<i64>()) } })
    }).collect(), missing))
}

fn by_topic(mut reads: BTreeMap<(String, i64), (Option<i64>, String)>, members: &[Value], ends: &Ends, share: bool) -> Vec<Value> {
    let mut by_whom: BTreeMap<(String, i64), Value> = BTreeMap::new();
    for m in members { for r in list(&m["reads"]) { for p in list(&r["partitions"]) {
        let at = (text(&r["topic"]), int(&p));
        reads.entry(at.clone()).or_default();
        by_whom.insert(at, m["id"].clone());
    } } }
    let mut topics: BTreeMap<String, Vec<Value>> = BTreeMap::new();
    for ((topic, partition), (offset, note)) in reads {
        let next = ends.get(&topic).and_then(|known| known.get(&partition)).map(|known| known.1);
        let lag = offset.zip(next).map(|(offset, next)| (next - offset).max(0));
        let member = by_whom.get(&(topic.clone(), partition));
        topics.entry(topic).or_default().push(json!({ "partition": partition, if share { "start" } else { "offset" }: offset, "next": next, "lag": lag, "note": note, "member": member }));
    }
    topics.into_iter().map(|(topic, partitions)| {
        let lags: Vec<i64> = partitions.iter().filter_map(|p| p["lag"].as_i64()).collect();
        json!({ "topic": topic, "lag": if lags.is_empty() { Value::Null } else { json!(lags.iter().sum::<i64>()) }, "partitions": partitions })
    }).collect()
}
