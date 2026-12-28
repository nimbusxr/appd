//! What messages look like: the subjects of a cluster's Schema Registry, and each version of them.
use appd::*;
use kafka::{http, in_path, look};
use std::collections::{BTreeMap, BTreeSet};

mod changes;

component!(handle);

/// So many of the latest versions are asked for at once.
const PAGE: usize = 200;

fn handle(request: &Request) -> Result {
    if request.target().0 == "activate" { return kafka::does("schemas"); }
    kafka::answers(request, |what, cluster, with| {
        let subject = text(&with["subject"]);
        match what {
            "get" => get(cluster, &subject),
            "add" => changes::add(cluster, &subject, with),
            "compatibility" => changes::compatibility(cluster, &subject, with),
            "delete" => changes::delete(cluster, &subject, with),
            // For whoever has a message that names one by its number.
            "schema" => schema(cluster, int(&with["id"])),
            _ => all(cluster, with),
        }
    })
}

fn ask(cluster: &str, paths: &[String]) -> Result<Vec<Result<Value>>> {
    let mut said = look(cluster, json!([]), paths.iter().map(|path| http("schemas", "GET", path, Value::Null)).collect())?;
    Ok(paths.iter().map(|_| said.next()).collect())
}
fn at(subject: &str) -> String { format!("/subjects/{}", in_path(subject)) }

/// The registry leaves the kind out where it is Avro.
fn kind(schema: &Value) -> &'static str { match schema["schemaType"].as_str() { Some("PROTOBUF") => "protobuf", Some("JSON") => "json-schema", _ => "avro" } }
/// Null: nobody said one of its own.
fn level(said: Result) -> Result { Ok(found(said)?.map_or(Value::Null, |mut said| said["compatibilityLevel"].take())) }

/// The names of all topics. (That Kafka does not answer is no reason not to show what the registry has.)
fn topics(cluster: &str) -> BTreeSet<String> { look(cluster, Value::Null, vec![]).map(|said| list(&said.metadata["topics"]).iter().map(|t| text(&t["name"])).collect()).unwrap_or_default() }
/// Whose messages a subject describes. Most name it after the topic, `orders.placed-value` or `-key`: of others the registry does not say it.
fn of(subject: &str, topics: &BTreeSet<String>) -> Vec<String> { ["-value", "-key"].iter().filter_map(|end| subject.strip_suffix(end)).filter(|topic| topics.contains(*topic)).map(String::from).collect() }

fn all(cluster: &str, with: &Value) -> Result {
    let search = text(&with["search"]).to_lowercase();
    let mut said = ask(cluster, &["/subjects".into(), "/config".into()])?;
    let (usual, subjects) = (level(said.remove(1))?, list(&said.remove(0)?));
    let (mut latest, mut from) = (BTreeMap::new(), 0);
    // (Where a page of them is too large to be taken in, the names are shown without the rest.)
    while let Ok(page) = ask(cluster, &[format!("/schemas?latestOnly=true&offset={from}&limit={PAGE}")])?.remove(0) {
        let page = list(&page);
        let last = page.len() < PAGE;
        latest.extend(page.into_iter().map(|s| (text(&s["subject"]), json!({ "kind": kind(&s), "id": s["id"], "version": s["version"] }))));
        if last { break; }
        from += PAGE;
    }
    let topics = topics(cluster);
    Ok(json!({ "compatibility": usual, "subjects": subjects.iter().map(text).filter(|name| name.to_lowercase().contains(&search)).map(|name| {
        let known = latest.get(&name).unwrap_or(&Value::Null);
        json!({ "subject": name, "kind": known["kind"], "id": known["id"], "version": known["version"], "topics": of(&name, &topics) })
    }).collect::<Vec<_>>() }))
}

fn get(cluster: &str, subject: &str) -> Result {
    let mut said = ask(cluster, &[format!("/schemas?subjectPrefix={}", in_path(subject)), format!("/config/{}", in_path(subject)), "/config".into(), format!("{}/versions/latest/referencedby", at(subject))])?.into_iter();
    let mut next = || said.next().unwrap_or(Ok(Value::Null));
    let versions: Vec<Value> = list(&next()?).into_iter().filter(|s| s["subject"] == subject)
        .map(|s| json!({ "version": s["version"], "id": s["id"], "kind": kind(&s), "text": s["schema"], "references": list(&s["references"]), "at": s["ts"] })).collect();
    let Some(latest) = versions.last().cloned() else { return refuse(404, format!("There is no subject \"{subject}\"")) };
    let (own, usual, ids) = (level(next())?, level(next())?, list(&next()?));
    let mut used_by = Vec::new();
    for all in ask(cluster, &ids.iter().map(|id| format!("/schemas/ids/{id}/versions")).collect::<Vec<_>>())? { used_by.extend(list(&all?)); }
    Ok(json!({ "subject": subject, "kind": latest["kind"], "id": latest["id"], "version": latest["version"], "text": latest["text"], "references": latest["references"],
        "compatibility": own, "usual": usual, "topics": of(subject, &topics(cluster)), "usedBy": used_by, "versions": versions }))
}

/// One by its number, with all that it is made of: the text of those it refers to (`others`), or for Protobuf the files as its own compiler describes them (`files`, itself last).
fn schema(cluster: &str, id: i64) -> Result {
    let is = ask(cluster, &[format!("/schemas/ids/{id}")])?.remove(0)?;
    let (kind, mut made_of, mut seen) = (kind(&is), Vec::new(), BTreeSet::new());
    let as_file = kind == "protobuf";
    others(cluster, &is["references"], as_file, &mut made_of, &mut seen)?;
    if as_file { made_of.push(ask(cluster, &[format!("/schemas/ids/{id}?format=serialized")])?.remove(0)?["schema"].take()); }
    Ok(json!({ "id": id, "kind": kind, "subject": is["subject"], "version": is["version"], "text": is["schema"], if as_file { "files" } else { "others" }: made_of }))
}
fn others(cluster: &str, references: &Value, as_file: bool, all: &mut Vec<Value>, seen: &mut BTreeSet<String>) -> Result<()> {
    for one in list(references) {
        let path = format!("{}/versions/{}{}", at(&text(&one["subject"])), one["version"], if as_file { "?format=serialized" } else { "" });
        if !seen.insert(path.clone()) { continue; }
        let mut is = ask(cluster, &[path])?.remove(0)?;
        others(cluster, &is["references"], as_file, all, seen)?;
        all.push(is["schema"].take());
    }
    Ok(())
}
