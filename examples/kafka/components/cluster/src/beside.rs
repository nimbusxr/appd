//! What is beside a cluster and is asked over HTTP: its Schema Registry, and Kafka Connect. The composition says which systems these are: `"schemas": "local-schemas"`, `"connect": { "main": "local-connect" }`.
use appd::*;
use kafka::{no, Cluster};

/// Asks one after the other. One that was refused is an answer like the others.
pub fn ask(cluster: &str, said: &Value, questions: &[Value]) -> Vec<Value> {
    questions.iter().map(|q| match one(cluster, said, &text(&q["to"]), &text(&q["message"]), &q["asked"]) {
        Ok(is) => json!({ "is": is }),
        Err(e) => no(&e),
    }).collect()
}

fn one(cluster: &str, said: &Value, to: &str, message: &str, asked: &Value) -> Result {
    let (what, system) = match to.split_once(':') {
        Some((_, name)) => (format!("Kafka Connect \"{name}\""), &said["connect"][name]),
        None => ("The Schema Registry".into(), &said["schemas"]),
    };
    let Some(system) = system.as_str() else { return refuse(404, if to == "schemas" { format!("{cluster} has no Schema Registry: \"schemas\" in the composition says where one is") } else { format!("{cluster} has no {what}") }) };
    // (What only asks is told whatever they answer, and that nobody does. What changes something is asked again until it is known what came of it.)
    let ask = if Cluster::changes(message, asked) { outside_http } else { outside_http_look };
    let mut told = ask(message.strip_prefix("HTTP ").unwrap_or(""), system, &text(&asked["path"]), asked["body"].clone()).map_err(|e| match e.status {
        Some(504) => Error::status(504, format!("{what} does not answer")),
        // (Some systems read a path twice, so appd lets none through with a "%" in a name.)
        _ if e.message.contains(" is not a path of ") => Error::status(422, "A name with a \"%\" in it, or that is only dots, cannot be asked for from here"),
        _ => e,
    })?;
    let status = int(&told["status"]);
    let why = told["body"]["message"].as_str().map_or_else(|| format!("it answered {status}, without a reason"), String::from);
    match status {
        200..=299 => Ok(told["body"].take()),
        401 | 403 => refuse(403, format!("{what} does not let this application do that: {why}")),
        // Connect says so while its workers share out the connectors anew: it is over in a moment. The registry says it where something does not fit.
        409 if to != "schemas" && !why.ends_with("already exists") => refuse(503, format!("{what} is busy: {why}")),
        400 => refuse(422, why),
        404..=499 => refuse(status as u16, why),
        _ => refuse(502, format!("{what} could not do that: {why}")),
    }
}
