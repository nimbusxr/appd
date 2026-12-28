//! The consumer groups of a cluster on one screen, and those that read one topic on another; and one of them on two: how far it is in each partition, and who is in it.
//! What can be changed of a group is a screen each, beside the group (`changes.rs`).
use appd::*;
use appd::screens::{Panel, Way};
use kafka_pieces::{again, away, column, count, fact, last_seen, named, note, shown, sign, FACE};

mod changes;

component!(handle);

fn handle(request: &Request) -> Result {
    match request.target() {
        ("activate", _) => {
            FACE.screen("cluster/:cluster/groups", "Consumer groups")?;
            FACE.panel(Panel::new("groups").screen("cluster/groups").entrypoint("Groups"))?;
            FACE.screen("cluster/:cluster/topic/:topic/groups", "Consumer groups")?;
            FACE.panel(Panel::new("readers").screen("cluster/topic/groups").entrypoint("Readers"))?;
            FACE.screen("cluster/:cluster/group/:group", "Consumer group")?;
            FACE.panel(Panel::new("partitions").screen("cluster/group").entrypoint("Partitions"))?;
            FACE.screen("cluster/:cluster/group/:group/members", "Members")?;
            FACE.panel(Panel::new("members").screen("cluster/group/members").entrypoint("Members"))?;
            for (at, title) in [("move", "Move its offsets"), ("forget", "Forget a topic"), ("back/:of", "Put its offsets back"), ("delete", "Delete")] {
                let name = at.split('/').next().unwrap_or(at);
                FACE.screen(&format!("cluster/:cluster/group/:group/{at}"), title)?;
                FACE.panel(Panel::new(name).screen(&format!("cluster/group/{name}")).entrypoint("Change"))?;
            }
            FACE.nav(Way::new("groups").label("Consumer groups").to("cluster/groups").icon("groups").order(30))?;
            Ok(Value::Null)
        }
        ("Change", "render") => {
            let asked = screens::Asked::of(request.arg(0));
            let (cluster, group, what) = (asked.param("cluster"), asked.param("group"), asked.screen.rsplit('/').next().unwrap_or("").to_string());
            let mut pieces = named(changes::form(&cluster, &group, &what, &asked.param("of")), "All consumer groups", screens::to("cluster/groups", &[("cluster", &cluster)]));
            // (A group that was deleted has no screen beside which it could be put back.)
            pieces.push(json!({ "beside": { "to": if what == "back" { screens::to("cluster/changes", &[("cluster", &cluster)]) } else { screens::to("cluster/group", &[("cluster", &cluster), ("group", &group)]) } } }));
            screens::show_titled(changes::title(&what, &group), pieces)
        }
        ("Would", _) => {
            let http = request.http();
            ok(changes::comes_to(&http.param("cluster"), &text(&http.body["group"]), &http.param("change"), &http.body)?)
        }
        ("Do", _) => {
            let http = request.http();
            let said = changes::made(&http.param("cluster"), &text(&http.body["group"]), &http.param("change"), &http.body, false)?;
            // (What somebody else has to agree to first has not been done yet.)
            respond(if said["change"]["outcome"] == "waits" { 202 } else { 200 }, said)
        }
        ("Groups", "render") => shown(groups(&screens::Asked::of(request.arg(0)).param("cluster"))),
        ("Readers", "render") => {
            let asked = screens::Asked::of(request.arg(0));
            shown(readers(&asked.param("cluster"), &asked.param("topic")))
        }
        ("Partitions" | "Members", "render") => {
            let asked = screens::Asked::of(request.arg(0));
            let (cluster, group) = (asked.param("cluster"), asked.param("group"));
            screens::show_titled(group.clone(), named(one(&cluster, &group, request.target().0 == "Members"), "All consumer groups", screens::to("cluster/groups", &[("cluster", &cluster)])))
        }
        _ => unknown(request),
    }
}

/// How a group is: what somebody should look at, or else as Kafka's own tools say it.
fn state(group: &Value) -> (Option<&'static str>, &'static str) {
    if let Some(first) = list(&group["attention"]).first() { let (sign, says) = sign(&first["how"]); return (Some(sign), says); }
    match text(&group["state"]).as_str() { "rebalancing" => (Some("moving"), "Rebalancing"), "empty" => (Some("empty"), "No members"), "dead" => (Some("broken"), "Dead"), _ => (None, "Stable") }
}
/// Its lag, in blue once it has been more than a minute behind.
fn lag(of: &Value) -> Value { json!({ "is": of["lag"], "none": "not known", "tone": if of["since"].is_null() { "quiet" } else { "wait" } }) }
fn behind(of: &Value) -> Value { if of["since"].is_null() { Value::Null } else { of["behind"].clone() } }
/// Five minutes from one number to the next: that is how `watch` keeps them.
const STEP: i64 = 300_000;

fn own_use(group: &Value) -> bool { group["kind"] == "connect" || group["kind"] == "schemas" }

/// Some groups, a row for each.
fn table(cluster: &str, all: &[Value], with: Value) -> Value {
    let rows: Vec<Value> = all.iter().map(|g| {
        let (name, (sign, state), needs) = (text(&g["group"]), state(g), list(&g["attention"]));
        // (The machines of a Kafka Connect or of a Schema Registry use a group only to agree who does what. They read nothing, and stand apart.)
        let mut kinds = vec![if own_use(g) { "inner" } else { "all" }];
        if !needs.is_empty() { kinds.push("needs"); }
        if int(&g["members"]) == 0 && !own_use(g) { kinds.push("empty"); }
        json!({ "id": name, "to": screens::to("cluster/group", &[("cluster", cluster), ("group", &name)]), "kinds": kinds, "cells": [
            name, { "is": state, "sign": sign, "says": needs.first().map(|one| one["says"].clone()), "tone": if sign.is_none() { json!("quiet") } else { Value::Null } },
            lag(g), behind(g), { "past": g["past"] }, g["members"], g["kind"], { "is": list(&g["topics"]).iter().map(text).collect::<Vec<_>>().join(", "), "tone": "quiet" },
        ] })
    }).collect();
    let mut columns = vec![
        column("name", "Group", "name", 1), column("state", "State", "text", 3), column("lag", "Lag", "many", 2), column("behind", "Behind by", "span", 4), screens::with(column("past", "Last 6 hours", "past", 5), "step", json!(STEP)),
        column("members", "Members", "number", 6), column("kind", "Type", "text", 7),
    ];
    if all.iter().any(|g| !g["topics"].is_null()) { columns.push(column("topics", "Topics", "text", 8)); }
    let mut table = json!({ "label": "Consumer groups", "one": "consumer group", "sorted": { "by": "lag", "down": true }, "columns": columns, "rows": rows });
    for (name, is) in with.as_object().into_iter().flatten() { table[name] = is.clone(); }
    json!({ "table": table })
}
/// Who reads one topic, and how far each of them is in it.
fn readers(cluster: &str, topic: &str) -> Result<Vec<Value>> {
    let all = list(&call("topics", "get", json!([cluster, { "topic": topic }]))?["groups"]);
    Ok(vec![again(5), table(cluster, &all, json!({ "none": { "title": "Nobody reads this topic", "text": "A group is there as soon as a consumer connects with a group id." } }))])
}

fn groups(cluster: &str) -> Result<Vec<Value>> {
    let said = match call("groups", "list", json!([cluster, {}])) {
        Err(e) if away(&e) => return seen(cluster, e),
        said => said?,
    };
    let all = list(&said["groups"]);
    let waits: i64 = all.iter().map(|g| int(&g["lag"])).sum();
    let mut pieces = vec![again(5), json!({ "head": { "title": "Consumer groups" } })];
    let missing: Vec<String> = list(&said["missing"]).iter().map(|id| format!("broker {}", int(id))).collect();
    if !missing.is_empty() { pieces.push(json!({ "note": { "title": format!("The groups of {} are not here: it does not answer", missing.join(" and ")), "sign": "warn" } })); }
    let mut kinds = vec![json!({ "is": "all", "label": "All" }), json!({ "is": "needs", "label": "Need attention" }), json!({ "is": "empty", "label": "No members" })];
    if all.iter().any(own_use) { kinds.push(json!({ "is": "inner", "label": "Read no topic" })); }
    pieces.push(table(cluster, &all, json!({
        "find": "Find by group or topic", "kinds": kinds,
        "foot": [{ "label": "lag in all", "is": waits, "as": "many" }], "none": { "title": "Nobody reads here yet", "text": "A group is there as soon as a consumer connects with a group id." },
    })));
    Ok(pieces)
}

/// While Kafka cannot be asked: what somebody saw of its groups who looked before (`watch`), and when that was. Where nobody did, only why it cannot be asked.
fn seen(cluster: &str, e: Error) -> Result<Vec<Value>> {
    let last = found(call("watch", "groups", json!([cluster, {}])))?.unwrap_or_default();
    let all: Vec<Value> = last["groups"].as_object().into_iter().flatten().map(|(name, seen)| { let mut g = seen.clone(); g["group"] = json!(name); g }).collect();
    if all.is_empty() { return Err(e); }
    let mut table = table(cluster, &all, json!({ "find": "Find by group" }));
    // (Nothing more can be said of any of them now, so none of them leads anywhere.)
    for row in table["table"]["rows"].as_array_mut().into_iter().flatten() { row["to"] = Value::Null; }
    Ok(vec![again(5), json!({ "head": { "title": "Consumer groups" } }), last_seen(&e, &last["at"]), table])
}

/// One of them: its partitions, or its members.
fn one(cluster: &str, name: &str, by_member: bool) -> Result<Vec<Value>> {
    let g = call("groups", "get", json!([cluster, { "group": name }]))?;
    let (topics, members, (sign, state)) = (list(&g["topics"]), list(&g["members"]), state(&g));
    let partitions: usize = topics.iter().map(|t| list(&t["partitions"]).len()).sum();
    let mut facts = vec![json!({ "label": "lag", "is": { "is": g["lag"], "none": "not known", "tone": if g["since"].is_null() { Value::Null } else { json!("wait") } }, "as": "many" })];
    if !g["since"].is_null() { facts.push(fact("behind", &g["behind"], "span")); }
    if !g["rate"].is_null() { facts.push(fact("read a second", &g["rate"], "rate")); }
    facts.extend([fact("type", &g["kind"], "text"), fact("coordinator", &json!(format!("broker {}", int(&g["coordinator"]))), "text")]);
    if !text(&g["assignor"]).is_empty() { facts.push(fact("assignor", &g["assignor"], "text")); }
    let tab = |label: &str, screen: &str, count: usize, here: bool| json!({ "label": label, "count": count, "here": here, "to": screens::to(screen, &[("cluster", cluster), ("group", name)]) });
    let way = |label: &str, screen: &str, loses: bool| json!({ "label": label, "loses": loses, "beside": true, "to": screens::to(screen, &[("cluster", cluster), ("group", name)]) });
    let mut ways = vec![];
    if !topics.is_empty() { ways.extend([way("Move its offsets", "cluster/group/move", false), way("Forget a topic", "cluster/group/forget", true)]); }
    ways.push(way("Delete the group", "cluster/group/delete", true));
    let mut pieces = vec![again(5), json!({ "head": { "title": name, "more": { "label": "Change", "ways": ways }, "facts": facts, "trail": [{ "label": "Consumer groups", "to": screens::to("cluster/groups", &[("cluster", cluster)]) }],
        "state": { "text": state, "sign": sign } } })];
    for one in list(&g["attention"]) {
        let ways = if one["how"] == "stuck" { vec![json!({ "label": "Look at the message", "to": message(cluster, &text(&g["stuck"]["topic"]), &text(&g["stuck"]["partition"]), int(&g["stuck"]["offset"])), "beside": true })] } else { vec![] };
        let mut note = note(&one, &g["watched"], ways);
        note["note"]["text"] = json!(why(&g, &one));
        // (How many wait is above, as it is now, and not as it was when somebody last looked.)
        if one["how"] == "stopped" { note["note"]["title"] = json!("Nobody is in it, so nothing is read"); }
        // (Whoever reads too late does not get them any more. Within a day, that is a note of its own.)
        if one["at"].is_null() && !g["losesAt"].is_null() { if let Some(facts) = note["note"]["facts"].as_array_mut() { facts.push(json!({ "label": "Kafka deletes the first unread message on", "is": g["losesAt"], "as": "when", "before": true })); } }
        pieces.push(note);
    }
    pieces.push(json!({ "tabs": [tab("Partitions", "cluster/group", partitions, !by_member), tab("Members", "cluster/group/members", members.len(), by_member)] }));
    pieces.push(if by_member { who(&topics, &members) } else { positions(cluster, &g, &topics, &members) });
    Ok(pieces)
}
/// What more there is to know of what somebody should look at: who does not read, and how much of the group it holds up.
fn why(g: &Value, one: &Value) -> Option<String> {
    let partitions: Vec<(String, Value)> = list(&g["topics"]).iter().flat_map(|t| { let topic = text(&t["topic"]); list(&t["partitions"]).into_iter().map(move |p| (topic.clone(), p)) }).collect();
    match text(&one["how"]).as_str() {
        "stuck" => {
            let at = &g["stuck"];
            let reads = partitions.iter().find(|(topic, p)| *topic == text(&at["topic"]) && p["partition"] == at["partition"]).and_then(|(_, p)| list(&g["members"]).into_iter().find(|m| m["id"] == p["member"]));
            let who = reads.map_or("Nobody reads this partition.".into(), |m| format!("{} at {} reads this partition{}.", text(&m["client"]), text(&m["host"]), if int(&at["restarts"]) > 0 { format!(", and has begun again {}", count(int(&at["restarts"]), "time")) } else { String::new() }));
            let (still, all) = (partitions.iter().filter(|(_, p)| int(&p["lag"]) > 0 && !p["stands"].is_null()).count(), partitions.len());
            Some(if still > 1 { format!("{who} {still} of {all} partitions stand still.") } else if all > 1 { format!("{who} The other {} go on.", count(all as i64 - 1, "partition")) } else { who })
        }
        "stopped" => Some("What comes in waits until a consumer with this group id connects.".into()),
        "late" => g["rate"].as_f64().map(|rate| format!("It reads {rate} a second.")),
        _ => None,
    }
}
fn message(cluster: &str, topic: &str, partition: &str, offset: i64) -> Value { screens::to("cluster/topic/message", &[("cluster", cluster), ("topic", topic), ("partition", partition), ("offset", &offset.to_string())]) }

/// How far it is in each partition, topic by topic, and how far behind it was there in the last six hours. What it reads next opens beside it.
fn positions(cluster: &str, group: &Value, topics: &[Value], members: &[Value]) -> Value {
    let past = |of: &Value| -> Vec<Option<i64>> { list(&of["past"]).iter().map(Value::as_i64).collect() };
    let most = |all: &mut dyn Iterator<Item = &Value>| all.flat_map(|of| past(of).into_iter().flatten().chain(of["lag"].as_i64())).max().unwrap_or(0).max(1);
    // Of a topic: all its partitions together. What nobody saw of one of them is not known of it either.
    let whole: Vec<Value> = topics.iter().map(|t| {
        let each: Vec<Vec<Option<i64>>> = list(&t["partitions"]).iter().map(past).collect();
        let many = each.iter().map(Vec::len).max().unwrap_or(0);
        json!({ "lag": t["lag"], "past": (0..many).map(|i| each.iter().map(|p| p.get(i).copied().flatten()).sum::<Option<i64>>()).collect::<Vec<_>>() })
    }).collect();
    let parts: Vec<Value> = topics.iter().flat_map(|t| list(&t["partitions"])).collect();
    let (of_topics, of_parts) = (most(&mut whole.iter()), most(&mut parts.iter()));
    let first = topics.iter().max_by_key(|t| int(&t["lag"])).map(|t| text(&t["topic"]));
    // (A share group has no offset of its own for a partition: it says where what is still open begins.)
    let (at, called) = if group["kind"] == "share" { ("start", "Start offset") } else { ("offset", "Current offset") };
    let mut rows = vec![];
    for (t, whole) in topics.iter().zip(&whole) {
        let (topic, partitions) = (text(&t["topic"]), list(&t["partitions"]));
        let since = partitions.iter().filter_map(|p| p["since"].as_i64()).min();
        rows.push(json!({ "id": topic, "open": Some(&topic) == first.as_ref(), "to": screens::to("cluster/topic", &[("cluster", cluster), ("topic", &topic)]), "cells": [
            topic, { "past": whole["past"], "most": of_topics }, lag(&json!({ "lag": t["lag"], "since": since })), null, null, null, { "is": count(partitions.len() as i64, "partition"), "tone": "quiet" }, null,
        ] }));
        for p in partitions {
            let (n, next) = (text(&p["partition"]), int(&p["next"]));
            let member = members.iter().find(|m| m["id"] == p["member"]);
            let reads = p[at].as_i64().unwrap_or(next).min(next - 1);
            rows.push(json!({ "id": format!("{topic}/{n}"), "in": topic, "to": if reads < 0 { Value::Null } else { message(cluster, &topic, &n, reads) }, "cells": [
                n, { "past": p["past"], "most": of_parts }, lag(&p), behind(&p), { "is": p[at], "none": "none" }, p["next"],
                { "is": member.map(|m| m["client"].clone()), "none": "nobody", "tone": "quiet" }, { "is": member.map(|m| m["host"].clone()), "tone": "quiet" },
            ] }));
        }
    }
    let kept = |name, label, is, rank| screens::with(column(name, label, is, rank), "sorts", json!(name == "lag" || name == "name"));
    json!({ "table": {
        "label": "Partitions", "beside": true, "rows": rows,
        "columns": [
            kept("name", "Topic, partition", "name", 1), json!({ "name": "past", "label": "Lag over the last 6 hours", "as": "past", "rank": 3, "step": STEP, "wide": true }), kept("lag", "Lag", "many", 2), kept("behind", "Behind by", "span", 4),
            kept("at", called, "id", 5), kept("next", "End offset", "id", 6), kept("member", "Member", "text", 7), kept("host", "Host", "code", 8),
        ],
        "none": { "title": "It has read nothing yet", "text": "Kafka knows of no topic that this group reads." },
    } })
}

/// Who is in it, and what each of them reads.
fn who(topics: &[Value], members: &[Value]) -> Value {
    let rows: Vec<Value> = members.iter().map(|m| {
        let reads = list(&m["reads"]);
        let lag: i64 = topics.iter().flat_map(|t| list(&t["partitions"])).filter(|p| p["member"] == m["id"]).map(|p| int(&p["lag"])).sum();
        let partitions: usize = reads.iter().map(|r| list(&r["partitions"]).len()).sum();
        json!({ "id": m["id"], "cells": [
            m["client"], m["host"], { "is": partitions, "tone": if partitions == 0 { json!("quiet") } else { Value::Null } }, { "is": lag, "tone": "quiet" }, reads.iter().map(|r| text(&r["topic"])).collect::<Vec<_>>().join(", "),
            { "is": m["fixed"], "none": "none", "tone": "quiet" }, { "is": m["id"], "tone": "quiet" },
        ] })
    }).collect();
    json!({ "table": {
        "label": "Members", "find": "Find by client, host or id", "sorted": { "by": "client", "down": false }, "rows": rows,
        "columns": [
            column("client", "Client id", "name", 1), column("host", "Host", "code", 2), column("partitions", "Partitions", "number", 3), column("lag", "Lag", "many", 4), column("topics", "Topics", "text", 5),
            column("fixed", "Instance id", "code", 7), column("id", "Member id", "code", 6),
        ],
        "none": { "title": "Nobody is in it now", "text": "Kafka keeps how far it was, so whoever comes back goes on from there." },
    } })
}
