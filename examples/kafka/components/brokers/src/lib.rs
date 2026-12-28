//! The brokers of a cluster: which there are, what each holds, and how each is set up.
use appd::*;
use kafka::{error, look, question, Said};

component!(handle);

const BROKER: i64 = 4;

fn handle(request: &Request) -> Result {
    if request.target().0 == "activate" { return kafka::does("brokers"); }
    kafka::answers(request, |what, cluster, with| match what {
        "get" => get(cluster, &text(&with["broker"])),
        "set" => set(cluster, &text(&with["broker"]), with),
        _ => {
            let (controller, brokers) = all(cluster)?;
            Ok(json!({ "controller": controller, "brokers": brokers.into_iter().map(|mut b| { b["folders"] = json!(list(&b["folders"]).len()); b }).collect::<Vec<_>>() }))
        }
    })
}

/// Each with the folders it keeps things in, and which of them leads the others.
fn all(cluster: &str) -> Result<(Value, Vec<Value>)> {
    let quorum = question(Value::Null, "DescribeQuorum", json!({ "topics": [{ "topicName": "__cluster_metadata", "partitions": [{ "partitionIndex": 0 }] }] }));
    let mut said = look(cluster, Value::Null, vec![question("all", "DescribeLogDirs", json!({ "topics": null })), quorum])?;
    let folders = said.all();
    // (The metadata names any broker, which hands on what is for the controller.)
    let controller = said.next().map(|q| q["topics"][0]["partitions"][0]["leaderId"].clone()).unwrap_or_default();
    let partitions: Vec<Value> = list(&said.metadata["topics"]).iter().flat_map(|t| list(&t["partitions"])).collect();
    let brokers = list(&said.metadata["brokers"]).iter().map(|b| {
        let id = &b["nodeId"];
        let count = |which: &dyn Fn(&Value) -> bool| partitions.iter().filter(|p| which(p)).count();
        let has = |p: &Value, of: &str| list(&p[of]).contains(id);
        let folders = folders.iter().find(|(broker, _)| *broker == int(id)).map(|(_, told)| told.as_ref().map(folders_of).unwrap_or_default()).unwrap_or_default();
        let sum = |of: &str| folders.iter().map(|f| f[of].as_i64()).sum::<Option<i64>>();
        json!({ "id": id, "host": b["host"], "port": b["port"], "rack": b["rack"], "controller": *id == controller, "leads": count(&|p| p["leaderId"] == *id), "partitions": count(&|p| has(p, "replicaNodes")),
            "outOfSync": count(&|p| has(p, "replicaNodes") && !has(p, "isrNodes")), "bytes": sum("bytes"), "disk": { "total": sum("total"), "free": sum("free") }, "folders": folders })
    }).collect();
    Ok((controller, brokers))
}

fn folders_of(told: &Value) -> Vec<Value> {
    list(&told["results"]).iter().map(|f| {
        let mut topics: Vec<Value> = list(&f["topics"]).iter().map(|t| { let parts = list(&t["partitions"]); json!({ "topic": t["name"], "partitions": parts.len(), "bytes": parts.iter().map(|p| int(&p["partitionSize"])).sum::<i64>() }) }).collect();
        topics.sort_by_key(|t| -int(&t["bytes"]));
        let known = |of: &str| f[of].as_i64().filter(|n| *n >= 0);
        json!({ "path": f["logDir"], "error": error(&f["errorCode"], &Value::Null).map(|e| e.message), "total": known("totalBytes"), "free": known("usableBytes"), "bytes": topics.iter().map(|t| int(&t["bytes"])).sum::<i64>(), "topics": topics })
    }).collect()
}

fn described(broker: &str) -> Value { question(Value::Null, "DescribeConfigs", json!({ "resources": [{ "resourceType": BROKER, "resourceName": broker, "configurationKeys": null }], "includeSynonyms": true, "includeDocumentation": true })) }
fn settings(broker: &str, said: &mut Said) -> Result<Vec<Value>> {
    let told = said.next()?["results"][0].take();
    error(&told["errorCode"], &told["errorMessage"]).map_or_else(|| Ok(kafka::settings(&told["configs"])), |e| if text(&told["errorMessage"]).contains("not") && e.status == Some(422) { refuse(404, format!("There is no broker {broker}")) } else { Err(e) })
}

fn get(cluster: &str, broker: &str) -> Result {
    let Some(mut about) = all(cluster)?.1.into_iter().find(|b| text(&b["id"]) == broker) else { return refuse(404, format!("There is no broker {broker}")) };
    // A broker tells of its own settings only.
    let mut asked = described(broker);
    asked["to"] = about["id"].clone();
    about["settings"] = json!(settings(broker, &mut look(cluster, json!([]), vec![asked])?)?);
    Ok(about)
}

/// Each broker is asked itself, about itself.
fn set(cluster: &str, broker: &str, with: &Value) -> Result {
    kafka::change(cluster, "brokers.set", with, || { let about = get(cluster, broker)?; kafka::set(cluster, (BROKER, broker), about["id"].clone(), &list(&about["settings"]), with) })
}
