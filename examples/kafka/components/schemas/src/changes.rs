//! What is changed in the registry. Each can be tried first (`"try": true`).
use crate::{ask, at, get, level, of, topics};
use appd::*;
use kafka::{change, http, look, refuse_fields, tries, Work};

const KINDS: [(&str, &str); 3] = [("avro", "AVRO"), ("protobuf", "PROTOBUF"), ("json-schema", "JSON")];
const LEVELS: [&str; 7] = ["NONE", "BACKWARD", "BACKWARD_TRANSITIVE", "FORWARD", "FORWARD_TRANSITIVE", "FULL", "FULL_TRANSITIVE"];

/// Another version, or the first of a new subject. Whether it fits those that are there is the registry's to say.
pub fn add(cluster: &str, subject: &str, with: &Value) -> Result { change(cluster, "schemas.add", with, || added(cluster, subject, with)) }
fn added(cluster: &str, subject: &str, with: &Value) -> Result<Work> {
    const NOT: &str = "This version was not added";
    let written = text(&with["text"]);
    let Some((_, kind)) = KINDS.iter().find(|(kind, _)| with["kind"] == *kind) else { return refuse_fields(422, NOT, [("kind", "One of avro, protobuf and json-schema")]) };
    if written.trim().is_empty() { return refuse_fields(422, NOT, [("text", "This is missing")]); }
    if let (true, Err(e)) = (*kind != "PROTOBUF", serde_json::from_str::<Value>(&written)) { return refuse_fields(422, NOT, [("text", format!("This is no JSON: {e}"))]); }
    let body = json!({ "schemaType": kind, "schema": written, "references": list(&with["references"]) });
    let at = at(subject);
    let mut said = look(cluster, json!([]), vec![http("schemas", "GET", &format!("{at}/versions"), Value::Null), http("schemas", "GET", &format!("{at}/versions?deleted=true"), Value::Null),
        http("schemas", "POST", &at, body.clone()), http("schemas", "POST", &format!("/compatibility{at}/versions?verbose=true"), body.clone())])?;
    let (there, ever) = (found(said.next())?.unwrap_or_default(), found(said.next())?.unwrap_or_default());
    if let Ok(same) = said.next() { return refuse_fields(409, NOT, [("text", format!("It is the same as version {}", same["version"]))]); }
    let fits = said.next()?;
    let why = reasons(&fits["messages"]);
    if fits["is_compatible"] != true && !tries(with) { return refuse_fields(422, NOT, [("text", why.join("; "))]); }
    // (A number that was deleted is not given again.)
    let version = list(&ever).iter().map(int).max().unwrap_or(0) + 1;
    Ok(Work::of(subject, with, json!({ "version": list(&there).last() }), json!({ "subject": subject, "version": version, "fits": fits["is_compatible"], "why": why }), vec![http("schemas", "POST", &format!("{at}/versions"), body)]))
}

/// The registry's reasons are written for a log: `{errorType:"…", description:"…", additionalInfo:"…"}`, one that no schema can be read from with everything that was sent, and last what it was compared with.
fn reasons(messages: &Value) -> Vec<String> {
    let part = |said: &str, name: &str| Some(said.split_once(&format!("{name}:\""))?.1.split_once('"')?.0.to_string());
    list(messages).iter().map(text).filter(|said| !["{oldSchema", "{validateFields"].iter().any(|with| said.starts_with(with))).map(|said| match part(&said, "description") {
        Some(what) => match part(&said, "additionalInfo") { Some(more) if more.contains(' ') => format!("{what} ({more})"), _ => what },
        None => said.rsplit("details: ").next().unwrap_or(&said).to_string(),
    }).collect()
}

/// What a new version has to fit: of one subject, or without a name of all that say nothing of their own. `null`: as it is for all.
pub fn compatibility(cluster: &str, subject: &str, with: &Value) -> Result {
    change(cluster, "schemas.compatibility", with, || {
        let (wanted, all) = (&with["compatibility"], subject.is_empty());
        if !(LEVELS.iter().any(|level| wanted == level) || (wanted.is_null() && !all)) { return refuse_fields(422, "This was not changed", [("compatibility", format!("One of {}", LEVELS.join(", ")))]); }
        let path = if all { "/config".to_string() } else { format!("/config/{}", kafka::in_path(subject)) };
        let before = if all { level(ask(cluster, &[path.clone()])?.remove(0))? } else { get(cluster, subject)?["compatibility"].clone() };
        // (Nothing to take away where there is nothing.)
        let asks = match wanted { Value::Null if before.is_null() => vec![], Value::Null => vec![http("schemas", "DELETE", &path, Value::Null)], level => vec![http("schemas", "PUT", &path, json!({ "compatibility": level }))] };
        Ok(Work::of(if all { "*" } else { subject }, with, json!({ "compatibility": before }), json!({ "compatibility": wanted }), asks))
    })
}

/// A subject, or one version of it. Messages written by it can be read as before, until it goes for good (`forever`).
pub fn delete(cluster: &str, subject: &str, with: &Value) -> Result {
    change(cluster, "schemas.delete", with, || {
        let (at, forever, only) = (at(subject), with["forever"] == true || with["forever"] == "true", with["version"].as_str().and_then(|v| v.parse::<i64>().ok()).or(with["version"].as_i64()));
        let mut said = ask(cluster, &[format!("{at}/versions"), format!("{at}/versions?deleted=true")])?.into_iter().map(|said| Ok(found(said)?.map(|all| list(&all).iter().map(int).filter(|v| only.is_none_or(|only| *v == only)).collect::<Vec<_>>()).unwrap_or_default()));
        let mut next = || said.next().unwrap_or(Ok(vec![]));
        let (there, ever): (Vec<i64>, Vec<i64>) = (next()?, next()?);
        let goes = if forever { &ever } else { &there };
        if goes.is_empty() { return refuse(404, match only { Some(version) => format!("\"{subject}\" has no version {version}"), None => format!("There is no subject \"{subject}\"") }); }
        // What others are made of stays as long as they do: the registry says no as well, and not who.
        let used: Vec<String> = if there.is_empty() { vec![] } else { list(&get(cluster, subject)?["usedBy"]).iter().map(|by| format!("{} (version {})", text(&by["subject"]), by["version"])).collect() };
        if !used.is_empty() { return refuse(409, format!("This is part of {}: delete that first", used.join(", "))); }
        let path = only.map_or(at.clone(), |version| format!("{at}/versions/{version}"));
        let mut asks = if there.is_empty() { vec![] } else { vec![http("schemas", "DELETE", &path, Value::Null)] };
        if forever { asks.push(http("schemas", "DELETE", &format!("{path}?permanent=true"), Value::Null)); }
        Ok(Work::of(subject, with, json!({ "versions": there }), json!({ "subject": subject, "versions": goes, "forever": forever, "topics": of(subject, &topics(cluster)) }), asks))
    })
}
