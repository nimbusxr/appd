//! What can be changed of schemas: another version, which versions are let in, and that one is there at all.
use crate::{kind, laid, level, lets_in};
use appd::*;
use kafka_pieces::{because, checks, does, would};

const LEVELS: [&str; 7] = ["BACKWARD", "BACKWARD_TRANSITIVE", "FORWARD", "FORWARD_TRANSITIVE", "FULL", "FULL_TRANSITIVE", "NONE"];

pub fn title(what: &str, subject: &str) -> String {
    match (what, subject) { ("add", "") => "Add a schema".into(), ("add", _) => format!("Add a version of {subject}"), ("compatibility", "") => "Compatibility for all".into(), ("compatibility", _) => format!("Compatibility of {subject}"), _ => format!("Delete {subject}") }
}

/// What there is to fill in for one of them. `subject`: empty where it is about all, or a new one.
pub fn form(cluster: &str, subject: &str, what: &str) -> Result<Vec<Value>> {
    let chosen = screens::chosen;
    let there = if subject.is_empty() { Value::Null } else { call("schemas", "get", json!([cluster, { "subject": subject }]))? };
    // (A subject may be called "shop/v1/money.proto": its name is in the body, not in the address.)
    let mut body = json!({ "subject": subject });
    let (mut inputs, would) = match what {
        "add" => {
            let mut inputs = vec![];
            if subject.is_empty() {
                inputs.push(json!({ "name": "subject", "label": "Subject", "as": "code", "says": "Most are called like a topic, with -value or -key at the end" }));
                inputs.push(json!({ "name": "kind", "label": "Type", "is": "avro", "options": (["avro", "protobuf", "json-schema"].map(|is| json!({ "is": is, "label": kind(&json!(is)) }))) }));
                (body["subject"], body["kind"]) = (chosen("subject"), chosen("kind"));
            }
            inputs.push(json!({ "name": "text", "label": "Schema", "is": there["text"], "as": "data", "long": true }));
            body["text"] = chosen("text");
            (inputs, json!({ "pieces": [], "button": "Add", "idle": true }))
        }
        "compatibility" => {
            let usual = if subject.is_empty() { text(&call("schemas", "list", json!([cluster]))?["compatibility"]) } else { text(&there["usual"]) };
            let mut options: Vec<Value> = LEVELS.iter().map(|is| json!({ "is": is, "label": is })).collect();
            if !subject.is_empty() { options.insert(0, json!({ "is": "", "label": format!("As for all: {usual}") })); }
            body["compatibility"] = chosen("compatibility");
            let is = if subject.is_empty() { usual } else { text(&there["compatibility"]) };
            (vec![json!({ "name": "compatibility", "label": "Compatibility", "is": is, "options": options })], json!({ "pieces": [lets(&if subject.is_empty() { is.clone() } else { level(&there) })], "button": "Set", "idle": true }))
        }
        _ => {
            let mut which: Vec<Value> = list(&there["versions"]).iter().rev().map(|v| json!({ "is": text(&v["version"]), "label": format!("Version {}", text(&v["version"])) })).collect();
            which.insert(0, json!({ "is": "", "label": "All of it" }));
            (body["version"], body["how"]) = (chosen("version"), chosen("how"));
            (vec![
                json!({ "name": "version", "label": "What", "is": "", "options": which }),
                json!({ "name": "how", "label": "How", "is": "hide", "options": [{ "is": "hide", "label": "Hide it" }, { "is": "forever", "label": "For good" }] }),
            ], comes_to(cluster, what, &json!({ "subject": subject, "how": "hide" }))?)
        }
    };
    let at = format!("/clusters/{cluster}/schema/would/{what}");
    let tries = checks(at, body.clone());
    inputs.push(because());
    if what == "delete" { inputs.push(json!({ "name": "sure", "label": "Write the subject's name to go on", "match": subject, "as": "code" })); }
    body["because"] = chosen("because");
    Ok(vec![json!({ "form": { "name": what, "inputs": inputs, "would": would, "tries": tries, "does": [does("", "POST", format!("/clusters/{cluster}/schema/changed/{what}"), body, cluster)] } })])
}

fn lets(level: &str) -> Value { json!({ "note": { "title": level, "text": lets_in(level) } }) }

/// One of them, made or only tried. `with`: what was filled in.
pub fn made(cluster: &str, what: &str, with: &Value, only_tried: bool) -> Result {
    let subject = text(&with["subject"]).trim().to_string();
    let mut asked = json!({ "subject": subject, "because": with["because"] });
    if only_tried { asked["try"] = json!(true); }
    match what {
        "add" => {
            // Another version is of the same kind as the last, and made of the same others.
            let there = if with["kind"].is_null() { call("schemas", "get", json!([cluster, { "subject": subject }]))? } else { json!({ "kind": with["kind"], "references": [] }) };
            (asked["kind"], asked["references"], asked["text"]) = (there["kind"].clone(), there["references"].clone(), with["text"].clone());
        }
        "compatibility" => asked["compatibility"] = if text(&with["compatibility"]).is_empty() { Value::Null } else { with["compatibility"].clone() },
        "delete" => {
            if !text(&with["version"]).is_empty() { asked["version"] = with["version"].clone(); }
            if with["how"] == "forever" { asked["forever"] = json!("true"); }
        }
        _ => return refuse(404, "There is no such change"),
    }
    call("schemas", what, json!([cluster, asked]))
}

/// What one of them would come to by now.
pub fn comes_to(cluster: &str, what: &str, with: &Value) -> Result {
    let subject = text(&with["subject"]).trim().to_string();
    let waits = |button: &str| Ok(json!({ "pieces": [], "button": button, "idle": true }));
    match what {
        "add" => {
            if subject.is_empty() || text(&with["text"]).trim().is_empty() { return waits("Add"); }
            let there = call("schemas", "get", json!([cluster, { "subject": subject }])).ok();
            let said = made(cluster, what, with, true).map_err(|e| Error { fields: vec![("text".into(), e.message.clone())], ..e })?;
            if said["fits"] == false {
                let why = list(&said["why"]).iter().map(text).collect::<Vec<_>>().join("\n");
                return Ok(json!({ "pieces": [{ "note": { "title": format!("It does not fit {subject} as it is"), "text": why, "sign": "broken", "tone": "bad" } }], "button": null }));
            }
            let mut pieces = vec![json!({ "note": { "title": format!("This is let in as version {}", text(&said["version"])), "sign": "ok" } })];
            if let Some(there) = there { pieces.push(json!({ "code": { "title": format!("Changed since version {}", text(&there["version"])), "text": with["text"], "was": there["text"], "as": laid(&there["kind"]) } })); }
            Ok(would(&said, "Add", false, pieces))
        }
        "compatibility" => {
            let is = text(&with["compatibility"]);
            let (now, holds) = if subject.is_empty() { (text(&call("schemas", "list", json!([cluster]))?["compatibility"]), is.clone()) } else {
                let there = call("schemas", "get", json!([cluster, { "subject": subject }]))?;
                (text(&there["compatibility"]), if is.is_empty() { text(&there["usual"]) } else { is.clone() })
            };
            if is == now { return Ok(json!({ "pieces": [lets(&holds)], "button": "Set", "idle": true })); }
            Ok(would(&made(cluster, what, with, true)?, "Set", false, vec![lets(&holds)]))
        }
        "delete" => {
            let said = made(cluster, what, with, true)?;
            let forever = said["forever"] == true;
            let of: Vec<String> = list(&said["versions"]).iter().map(text).collect();
            let note = if forever { json!({ "title": "This cannot be taken back", "text": "Messages that were written with it are still there, and nobody can read them by their schema any more.", "sign": "warn" }) }
                else { json!({ "title": "Messages that were written with it can still be read", "text": "The registry keeps it for whoever asks by its id. Nobody writes with it any more, unless it is added again.", "sign": "ok" }) };
            Ok(would(&said, "Delete", forever, vec![json!({ "pairs": { "pairs": [{ "label": if of.len() == 1 { "Version" } else { "Versions" }, "as": "text", "is": of.join(", ") }] } }), json!({ "note": note })]))
        }
        _ => refuse(404, "There is no such change"),
    }
}
