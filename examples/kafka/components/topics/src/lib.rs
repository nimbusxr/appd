//! The topics of a cluster: what there is, how much is in it, who has it, and how it is set up.
use appd::*;
use kafka::{ends, ends_asked, error, look, question, Ends};
use std::collections::BTreeMap;

mod changes;

component!(handle);

fn handle(request: &Request) -> Result {
    if request.target().0 == "activate" { return kafka::does("topics"); }
    kafka::answers(request, |what, cluster, with| match what {
        "get" => get(cluster, &text(&with["topic"])),
        "settings" => Ok(json!({ "settings": settings(cluster, &text(&with["topic"]))? })),
        "create" => changes::create(cluster, with),
        "set" => changes::set(cluster, &text(&with["topic"]), with),
        "grow" => changes::grow(cluster, &text(&with["topic"]), with),
        "empty" => changes::empty(cluster, &text(&with["topic"]), with),
        "delete" => changes::delete(cluster, &text(&with["topic"]), with),
        _ => all(cluster, with),
    })
}

const TOPIC: i64 = 2;
/// What the list says of how each is set up.
const SHOWN: [&str; 3] = ["cleanup.policy", "retention.ms", "retention.bytes"];

/// How many bytes each partition takes on all brokers, by topic.
type Sizes = BTreeMap<String, BTreeMap<i64, i64>>;
fn sizes(told: Vec<(i64, Result<Value>)>) -> Sizes {
    let mut all = Sizes::new();
    for folder in told.into_iter().filter_map(|(_, told)| told.ok()).flat_map(|told| list(&told["results"])) {
        for topic in list(&folder["topics"]) {
            let partitions = all.entry(text(&topic["name"])).or_default();
            for p in list(&topic["partitions"]) { *partitions.entry(int(&p["partitionIndex"])).or_default() += int(&p["partitionSize"]); }
        }
    }
    all
}

/// What is said of a topic in the list, and first on its own page.
fn about(topic: &Value, ends: &Ends, sizes: &Sizes, set: &Value) -> Value {
    let (name, partitions) = (text(&topic["name"]), list(&topic["partitions"]));
    let number = |of: &str| set[of].as_str().and_then(|n| n.parse::<i64>().ok()).filter(|n| *n >= 0);
    let known = ends.get(&name).filter(|known| known.len() == partitions.len());
    json!({
        "name": name, "internal": topic["isInternal"], "partitions": partitions.len(),
        "copies": partitions.iter().map(|p| list(&p["replicaNodes"]).len()).max(),
        "outOfSync": partitions.iter().filter(|p| list(&p["isrNodes"]).len() < list(&p["replicaNodes"]).len()).count(),
        "offline": partitions.iter().filter(|p| int(&p["leaderId"]) < 0).count(),
        "records": known.map(|known| known.values().map(|(first, next)| next - first).sum::<i64>()),
        "bytes": sizes.get(&name).map(|sizes| sizes.values().sum::<i64>()), "owner": owner(&name),
        "cleanup": set["cleanup.policy"], "keepMs": number("retention.ms"), "keepBytes": number("retention.bytes"),
    })
}

fn describe(names: &[String], keys: Option<&[&str]>) -> Value {
    let resources: Vec<Value> = names.iter().map(|name| json!({ "resourceType": TOPIC, "resourceName": name, "configurationKeys": keys })).collect();
    question(Value::Null, "DescribeConfigs", json!({ "resources": resources, "includeSynonyms": keys.is_none(), "includeDocumentation": keys.is_none() }))
}

fn all(cluster: &str, with: &Value) -> Result {
    let mut said = look(cluster, Value::Null, vec![question("all", "DescribeLogDirs", json!({ "topics": null }))])?;
    let (sizes, search, internal) = (sizes(said.all()), text(&with["search"]).to_lowercase(), text(&with["internal"]) == "true");
    let topics = list(&said.metadata["topics"]);
    let hidden = topics.iter().filter(|t| t["isInternal"] == true).count();
    let shown: Vec<Value> = topics.into_iter().filter(|t| (internal || t["isInternal"] != true) && text(&t["name"]).to_lowercase().contains(&search)).collect();
    let names: Vec<String> = shown.iter().map(|t| text(&t["name"])).collect();
    let mut asks = ends_asked(&shown);
    let asked = asks.len();
    asks.push(describe(&names, Some(&SHOWN)));
    let mut said = look(cluster, json!([]), asks)?;
    let ends = ends(&mut said, asked);
    let set: BTreeMap<String, Value> = said.next().map(|told| list(&told["results"])).unwrap_or_default().iter()
        .map(|one| (text(&one["resourceName"]), Value::Object(list(&one["configs"]).into_iter().map(|c| (text(&c["name"]), c["value"].clone())).collect()))).collect();
    let seen = seen(cluster)?;
    let mut topics: Vec<Value> = shown.iter().map(|t| { let name = text(&t["name"]); with_seen(about(t, &ends, &sizes, set.get(&name).unwrap_or(&Value::Null)), &seen["topics"][&name]) }).collect();
    topics.sort_by_key(|t| text(&t["name"]));
    Ok(json!({ "total": topics.len(), "internal": hidden, "topics": topics, "watched": watched(&seen) }))
}

fn get(cluster: &str, name: &str) -> Result {
    let topic = one(cluster, name)?;
    let partitions = list(&topic["partitions"]);
    let mut asks = ends_asked(std::slice::from_ref(&topic));
    let asked = asks.len();
    asks.push(question("all", "DescribeLogDirs", json!({ "topics": [{ "topic": name, "partitions": partitions.iter().map(|p| &p["partitionIndex"]).collect::<Vec<_>>() }] })));
    asks.push(describe(&[name.to_string()], Some(&SHOWN)));
    let mut said = look(cluster, json!([]), asks)?;
    let (ends, sizes) = (ends(&mut said, asked), sizes(said.all()));
    let set = said.next().map(|told| Value::Object(list(&told["results"][0]["configs"]).into_iter().map(|c| (text(&c["name"]), c["value"].clone())).collect())).unwrap_or(Value::Null);
    let seen = seen(cluster)?;
    let mut about = with_seen(about(&topic, &ends, &sizes, &set), &seen["topics"][name]);
    let mut parts: Vec<Value> = partitions.iter().map(|p| {
        let at = int(&p["partitionIndex"]);
        let known = ends.get(name).and_then(|known| known.get(&at));
        json!({ "partition": at, "leader": p["leaderId"].as_i64().filter(|n| *n >= 0), "copies": p["replicaNodes"], "inSync": p["isrNodes"], "first": known.map(|k| k.0), "next": known.map(|k| k.1), "records": known.map(|k| k.1 - k.0),
            "bytes": sizes.get(name).and_then(|sizes| sizes.get(&at)) })
    }).collect();
    parts.sort_by_key(|p| int(&p["partition"]));
    about["id"] = topic["topicId"].clone();
    about["watched"] = watched(&seen);
    about["partitions"] = json!(parts);
    // (Where nobody looks after groups, a topic has none to show.)
    about["groups"] = found(call("groups", "list", json!([cluster, { "topic": name }])))?.map_or(Value::Null, |mut said| said["groups"].take());
    Ok(about)
}

/// What only somebody knows who looked before (`watch`): how many messages come in a second, when the last did, who reads it and how much they have yet to read, and what
/// somebody should look at.
fn seen(cluster: &str) -> Result { Ok(found(call("watch", "topics", json!([cluster, {}])))?.unwrap_or_default()) }
fn with_seen(mut topic: Value, seen: &Value) -> Value {
    for of in ["rate", "last", "lag", "groups"] { topic[of] = seen[of].clone(); }
    topic["attention"] = if seen.is_null() { json!([]) } else { seen["attention"].clone() };
    topic
}
/// When they last looked, and since when they do. Null: nobody does.
fn watched(seen: &Value) -> Value { if int(&seen["at"]) == 0 { Value::Null } else { json!({ "at": seen["at"], "since": seen["since"] }) } }

/// Whose topic it is, as the composition says it by how names begin (`"payments.*": payments`): the longest that fits.
fn owner(name: &str) -> Value {
    config()["owners"].as_object().into_iter().flatten().filter(|(of, _)| of.strip_suffix('*').map_or(name == of.as_str(), |begins| name.starts_with(begins))).max_by_key(|(of, _)| of.len()).map_or(Value::Null, |(_, who)| who.clone())
}

fn one(cluster: &str, name: &str) -> Result {
    let topic = look(cluster, json!([name]), vec![])?.metadata["topics"][0].take();
    if int(&topic["errorCode"]) == 3 { return refuse(404, format!("There is no topic \"{name}\"")); }
    error(&topic["errorCode"], &Value::Null).map_or(Ok(topic), Err)
}

fn settings(cluster: &str, name: &str) -> Result<Vec<Value>> {
    let told = look(cluster, json!([]), vec![describe(&[name.to_string()], None)])?.next()?["results"][0].take();
    if let Some(e) = error(&told["errorCode"], &told["errorMessage"]) { return Err(e); }
    Ok(kafka::settings(&told["configs"]))
}
