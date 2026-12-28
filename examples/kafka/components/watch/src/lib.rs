//! Looks at every cluster once a minute and writes down what Kafka does not keep: how far each topic went, how far each group had read, and since when something is as it is.
//!
//! That is where these come from: how many messages come in a second, how far behind a group is and since when, its lag of the last six hours, that it is stuck, and what
//! somebody should look at (`attention`). It is asked for together, once a minute, whoever looks at it and however many they are.
use appd::*;
use kafka::{ends, ends_asked, look, offsets_asked, question};
use seen::{GroupSeen, Kept, Look, Rows, Told, TopicSeen, Wanted, MINUTE, SLICES, SLICE_MS};
use serde::de::DeserializeOwned;
use shown::{Limits, Past};
use std::collections::{BTreeMap, BTreeSet};

mod seen;
mod shown;

component!(handle);

fn handle(request: &Request) -> Result {
    match request.target() {
        ("Look", _) => {
            // (A cluster that cannot be reached is shown as such already, and the others go on.)
            for cluster in list(&call("kafka", "names", json!([]))?) { let _ = looked(&text(&cluster)); }
            ok(Value::Null)
        }
        ("entity:seen", what) => kept(what, request.arg(0)),
        _ => kafka::answers(request, |what, cluster, with| entity("seen", cluster, what, json!([with["group"]]))),
    }
}

fn read<T: DeserializeOwned + Default>(said: Value) -> T { serde_json::from_value(said).unwrap_or_default() }

fn looked(cluster: &str) -> Result<()> {
    // First how far the groups are and then how far the topics go: the other way round a group could have read what is not there yet.
    let (groups, missing) = kafka::groups(cluster, |_| true)?;
    let topics = list(&look(cluster, Value::Null, vec![])?.metadata["topics"]);
    let asks = ends_asked(&topics);
    let asked = asks.len();
    let ends = ends(&mut look(cluster, json!([]), asks)?, asked);
    let end = |topic: &str, partition: i64| ends.get(topic).and_then(|known| known.get(&partition)).copied();
    let now = now() as i64;

    // Where somebody has something yet to read it matters how long it stays, and what of it was there a minute ago already.
    let unread: BTreeSet<&str> = groups.iter().flat_map(|g| &g.reads).filter(|((topic, p), (offset, _))| offset.zip(end(topic, *p)).is_some_and(|(offset, (_, next))| offset < next)).map(|((topic, _), _)| topic.as_str()).collect();
    let (mut keep, mut then): (BTreeMap<String, i64>, BTreeMap<(String, i64), i64>) = Default::default();
    if !unread.is_empty() {
        let mut asks = offsets_asked(&topics.iter().filter(|t| unread.contains(text(&t["name"]).as_str())).cloned().collect::<Vec<_>>(), now - MINUTE);
        let asked = asks.len();
        asks.push(question(Value::Null, "DescribeConfigs", json!({ "resources": unread.iter().map(|topic| json!({ "resourceType": 2, "resourceName": topic, "configurationKeys": ["cleanup.policy", "retention.ms"] })).collect::<Vec<_>>() })));
        let mut said = look(cluster, json!([]), asks)?;
        for topic in (0..asked).filter_map(|_| said.next().ok()).flat_map(|told| list(&told["topics"])) { for p in list(&topic["partitions"]) { then.insert((text(&topic["name"]), int(&p["partitionIndex"])), int(&p["offset"])); } }
        for topic in list(&said.next()?["results"]) {
            let set = |name: &str| list(&topic["configs"]).into_iter().find(|c| c["name"] == name).map(|c| text(&c["value"])).unwrap_or_default();
            if let Some(ms) = set("retention.ms").parse().ok().filter(|ms| *ms >= 0 && set("cleanup.policy").contains("delete")) { keep.insert(text(&topic["resourceName"]), ms); }
        }
    }

    let seen = Look {
        at: now, partly: !missing.is_empty(), connects: connects(cluster),
        topics: topics.iter().map(|t| {
            let (name, partitions) = (text(&t["name"]), list(&t["partitions"]));
            let known: Option<Vec<(i64, i64)>> = partitions.iter().map(|p| end(&name, int(&p["partitionIndex"]))).collect();
            let count = |which: fn(&Value) -> bool| partitions.iter().filter(|p| which(p)).count();
            (name.clone(), TopicSeen { sum: known.as_ref().map(|all| all.iter().map(|(_, next)| next).sum()), any: known.is_some_and(|all| all.iter().any(|(first, next)| next > first)), keep: keep.get(&name).copied(),
                of: partitions.len(), offline: count(|p| int(&p["leaderId"]) < 0), short: count(|p| list(&p["isrNodes"]).len() < list(&p["replicaNodes"]).len()) })
        }).collect(),
        groups: groups.into_iter().map(|g| {
            let mut all = GroupSeen { kind: g.kind, state: g.state.into(), members: g.members.len(), ..Default::default() };
            // Who they are matters only in that it was others before.
            let mut who: Vec<String> = g.members.iter().map(|m| text(&m["id"])).collect();
            who.sort();
            all.who = who.concat().bytes().fold(5381, |all: u64, byte| (all.wrapping_mul(33) ^ u64::from(byte)) & 0xffff_ffff);
            for ((topic, p), (offset, _)) in g.reads {
                let (Some(offset), Some((first, next)), unread) = (offset, end(&topic, p), all.topics.entry(topic.clone()).or_default()) else { continue };
                let lag = (next - offset).max(0);
                (all.sum, all.partitions) = (all.sum + offset, all.partitions + 1);
                unread.lag = Some(unread.lag.unwrap_or(0) + lag);
                unread.lost += (first - offset).max(0);
                if lag == 0 { continue; }
                // (There is none since then: all of it is older.)
                let old = then.get(&(topic, p)).copied().filter(|at| *at >= 0).unwrap_or(next);
                if offset < old { unread.late.insert(p, (offset.max(first), lag)); } else { unread.near = unread.near.max(lag * MINUTE / (next - old).max(1)); }
            }
            (g.name, all)
        }).collect(),
    };
    let wanted: Wanted = read(entity("seen", cluster, "add", json!([seen]))?);
    if wanted.last.is_empty() && wanted.first.is_empty() { return Ok(()); }

    let newest: Vec<Value> = topics.into_iter().filter(|t| wanted.last.iter().any(|name| t["name"] == name.as_str())).collect();
    let asks = offsets_asked(&newest, -3);
    let (asked, mut said) = (asks.len(), look(cluster, json!([]), asks)?);
    let mut told = Told::default();
    for topic in (0..asked).filter_map(|_| said.next().ok()).flat_map(|told| list(&told["topics"])) {
        if let Some(time) = list(&topic["partitions"]).iter().map(|p| int(&p["timestamp"])).filter(|time| *time >= 0).max() { let last = told.last.entry(text(&topic["name"])).or_insert(time); *last = time.max(*last); }
    }
    let times = found(call("messages", "times", json!([cluster, { "messages": wanted.first }])))?.unwrap_or_default();
    told.first = wanted.first.into_iter().zip(list(&times)).filter_map(|((topic, partition, offset), time)| Some((topic, partition, offset, time.as_i64()?))).collect();
    entity("seen", cluster, "told", json!([told]))?;
    Ok(())
}

/// Which connectors have failed, in each Kafka Connect that answers.
fn connects(cluster: &str) -> BTreeMap<String, BTreeMap<String, String>> {
    let said = call("connectors", "list", json!([cluster])).unwrap_or_default();
    let away: BTreeSet<String> = list(&said["missing"]).iter().map(|one| text(&one["connect"])).collect();
    let mut all: BTreeMap<String, BTreeMap<String, String>> = list(&said["connects"]).iter().map(text).filter(|name| !away.contains(name)).map(|name| (name, BTreeMap::new())).collect();
    for one in list(&said["connectors"]).into_iter().filter(|one| one["state"] == "failed") {
        let (failed, tasks) = (int(&one["failed"]), int(&one["tasks"]));
        let what = if failed > 0 && failed < tasks { format!("{failed} of its {tasks} tasks have failed") } else { "It has failed, and copies nothing".into() };
        if let Some(of) = all.get_mut(&text(&one["connect"])) { of.insert(text(&one["name"]), one["why"].as_str().map_or(what.clone(), |why| format!("{what}: {why}"))); }
    }
    all
}

// ---- The record of a cluster. How it is now is in the rows of seen.rs. The lag of the last six hours is in 72 places, each written again after six hours: `past <place>`
// has that of every group, `each <group> <place>` that of the partitions where one was more than a minute behind.

fn place(slice: i64) -> String { format!("{:02}", slice % SLICES) }
/// (How long the name is stands before it, or "a" and "a 1" would be taken for each other.)
fn each(group: &str) -> String { format!("each {} {group} ", group.len()) }
fn past<T: DeserializeOwned + Default>(of: &str, now: i64) -> Past<T> {
    state::list(of).into_iter().filter(|(_, row)| int(&row["slice"]) > now / SLICE_MS - SLICES).map(|(_, mut row)| (int(&row["slice"]), read(row["lag"].take()))).collect()
}

fn kept(what: &str, with: &Value) -> Result {
    let was: Rows = ["now", "numbers", "connects", "topic ", "group "].into_iter().flat_map(state::list).collect();
    let mut kept = Kept::of(&was);
    let answer = match what {
        "add" => {
            let seen: Look = read(with.clone());
            // The lag of every partition is kept of the groups that are more than a minute behind in one of them.
            let late: Vec<(String, BTreeMap<String, Vec<i64>>)> = seen.groups.iter().filter(|(_, g)| g.topics.values().any(|t| !t.late.is_empty())).map(|(name, g)| (name.clone(), g.topics.iter().filter(|(_, t)| !t.late.is_empty()).map(|(topic, t)| {
                let mut lags = vec![0; t.late.keys().max().map_or(0, |p| *p as usize + 1)];
                for (p, (_, lag)) in &t.late { lags[*p as usize] = *lag; }
                (topic.clone(), lags)
            }).collect())).collect();
            let wanted = kept.add(seen);
            let slice = kept.now.at / SLICE_MS;
            if kept.now.before / SLICE_MS != slice {
                // (Null: it never said how far it is. One that is not named has read everything.)
                let lags: BTreeMap<&String, Option<i64>> = kept.groups.iter().map(|(name, group)| (name, group.lag())).filter(|(_, lag)| *lag != Some(0)).collect();
                state::put(&format!("past {}", place(slice)), &json!({ "slice": slice, "lag": lags }));
                for (name, lag) in late { state::put(&format!("{}{}", each(&name), place(slice)), &json!({ "slice": slice, "lag": lag })); }
            }
            if wanted.last.is_empty() && wanted.first.is_empty() { Value::Null } else { json!(wanted) }
        }
        "told" => { kept.told(read(with.clone())); Value::Null }
        "topics" => return Ok(kept.topics(&limits())),
        "groups" => return Ok(kept.groups(&limits(), &past("past ", kept.now.at))),
        "group" => { let name = text(with); return Ok(kept.group(&name, &limits(), &past("past ", kept.now.at), &past(&each(&name), kept.now.at))); }
        "attention" => return Ok(kept.attention(&limits())),
        _ => return refuse(404, format!("Nobody here knows what \"{what}\" is")),
    };
    // Only what is another than before is written.
    let rows = kept.rows();
    for (at, row) in &rows { if was.get(at) != Some(row) { state::put(at, row); } }
    for at in was.keys().filter(|at| !rows.contains_key(*at)) {
        state::delete(at);
        if let Some(group) = at.strip_prefix("group ") { for (at, _) in state::list(&each(group)) { state::delete(&at); } }
    }
    Ok(answer)
}

/// From when on something is worth a look, in minutes, and which topics have what somebody could not handle.
fn limits() -> Limits {
    let said = &config()["attention"];
    let minutes = |name: &str, usual: i64| said[name].as_i64().unwrap_or(usual) * 60_000;
    let failed = said["failed"].as_array().map_or_else(|| ["*.dlt", "*-dlt", "*.dlq", "*-dlq", "*_dlq"].map(String::from).to_vec(), |all| all.iter().map(text).collect());
    Limits { stuck: minutes("stuck", 5), late: minutes("late", 10), loses: minutes("loses", 24 * 60), failed }
}
