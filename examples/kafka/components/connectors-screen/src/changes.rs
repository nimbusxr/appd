//! What can be changed of a connector: whether it copies, how it is set, and that it is there at all.
use crate::{all_settings, At};
use appd::*;
use kafka_pieces::{because, checks, count, does, would};

pub fn title(what: &str, name: &str) -> String { format!("{} {name}", button(what)) }
fn button(what: &str) -> &'static str { match what { "pause" => "Pause", "resume" => "Resume", "stop" => "Stop", "restart" => "Restart", "delete" => "Delete", _ => "Set" } }

/// (A connector may be called anything, so its name is in the body and not in the address.)
fn path(cluster: &str, how: &str, what: &str) -> String { format!("/clusters/{cluster}/connector/{how}/{what}") }

pub fn form(at: &At, what: &str) -> Result<Vec<Value>> {
    let (chosen, mut inputs, mut body) = (screens::chosen, vec![], json!({ "connect": at.connect, "name": at.name }));
    if what == "restart" {
        let c = at.get()?;
        let mut options = vec![json!({ "is": "all", "label": "All of it" })];
        if int(&c["failed"]) > 0 || c["state"] == "failed" { options.insert(0, json!({ "is": "", "label": "What has failed" })); }
        options.extend(list(&c["at"]).iter().map(|t| { let n = text(&t["task"]); json!({ "is": n, "label": format!("Task {n}") }) }));
        inputs.push(json!({ "name": "only", "label": "What", "is": options[0]["is"], "options": options }));
        body["only"] = chosen("only");
    }
    let mut first = body.clone();
    let tries = if inputs.is_empty() { Value::Null } else { first["only"] = inputs[0]["is"].clone(); checks(path(&at.cluster, "would", what), body.clone()) };
    inputs.push(because());
    if what == "delete" { inputs.push(json!({ "name": "sure", "label": "Write the connector's name to go on", "match": at.name, "as": "code" })); }
    body["because"] = chosen("because");
    Ok(vec![json!({ "form": { "name": what, "inputs": inputs, "would": comes_to(&at.cluster, what, &first)?, "tries": tries, "does": [does("", "POST", path(&at.cluster, "changed", what), body, &at.cluster)] } })])
}

/// One of its settings. (What is secret is sent when it is set, and not each time a letter is typed.)
pub fn setting(at: &At, name: &str) -> Result<Vec<Value>> {
    let Some(s) = all_settings(at, &at.get()?).into_iter().find(|s| s["name"] == name) else { return refuse(404, format!("There is no setting {name}")) };
    let (chosen, secret) = (screens::chosen, s["secret"] == true);
    let body = |more: Value| { let mut body = json!({ "connect": at.connect, "name": at.name, "setting": name }); for (name, is) in more.as_object().into_iter().flatten() { body[name] = is.clone(); } body };
    let tries = if secret { Value::Null } else { checks(path(&at.cluster, "would", "set"), body(json!({ "is": chosen("is") }))) };
    let mut buttons = vec![does("Set", "POST", path(&at.cluster, "changed", "set"), body(json!({ "is": chosen("is"), "because": chosen("because") })), &at.cluster)];
    if s["here"] == true && name != "connector.class" { buttons.push(does("Remove the setting", "POST", path(&at.cluster, "changed", "unset"), body(json!({ "because": chosen("because") })), &at.cluster)); }
    Ok(vec![json!({ "form": { "name": format!("setting {name}"), "tries": tries, "does": buttons, "would": { "pieces": [], "button": "Set", "idle": !secret },
        "inputs": [{ "name": "is", "label": "Value", "is": if s["here"] == true { &s["value"] } else { &s["default"] }, "as": "code", "secret": secret, "says": s["says"] }, because()] } })])
}

/// So many settings of a plugin have an input of their own, those that matter most. The others are written one on each line.
const OWN: usize = 8;
fn own(cluster: &str, connect: &str, plugin: &str) -> Result<Vec<Value>> {
    let all = list(&call("connectors", "plugins", json!([cluster, { "connect": connect, "plugin": plugin }]))?["settings"]);
    let (needed, others): (Vec<Value>, Vec<Value>) = all.into_iter().filter(|s| s["name"] != "name" && s["name"] != "connector.class" && (s["required"] == true || s["importance"] == "high")).partition(|s| s["required"] == true);
    Ok(needed.into_iter().chain(others.into_iter().filter(|s| s["kind"] != "password")).take(OWN).collect())
}
pub fn create(cluster: &str, connect: &str, plugin: &str) -> Result<Vec<Value>> {
    let chosen = screens::chosen;
    let mut inputs = vec![json!({ "name": "name", "label": "Name", "as": "code", "says": "It cannot be changed later" })];
    let mut body = json!({ "connect": connect, "plugin": plugin, "name": chosen("name"), "more": chosen("more"), "because": chosen("because") });
    for (i, s) in own(cluster, connect, plugin)?.iter().enumerate() {
        let (input, says) = (format!("set{i}"), text(&s["says"]));
        inputs.push(json!({ "name": input, "label": s["name"], "is": s["default"], "as": "code", "secret": s["kind"] == "password", "says": says.split(". ").next() }));
        body[&input] = chosen(&input);
    }
    inputs.push(json!({ "name": "more", "label": "Other settings", "long": true, "says": "One on each line: name=value" }));
    inputs.push(because());
    Ok(vec![json!({ "form": { "name": format!("create {connect} {plugin}"), "inputs": inputs, "would": { "pieces": [], "button": "Create" }, "does": [does("Create", "POST", path(cluster, "changed", "create"), body, cluster)] } })])
}

/// What `connectors` is asked for one of them.
fn wanted(cluster: &str, what: &str, with: &Value) -> Result {
    let mut asked = json!({ "connect": with["connect"], "name": text(&with["name"]).trim(), "because": with["because"] });
    match what {
        "pause" | "resume" | "stop" | "delete" => {}
        "restart" => match text(&with["only"]).as_str() { "" => {} "all" => asked["only"] = json!("all"), task => asked["task"] = json!(task.parse::<i64>().unwrap_or(-1)) },
        "set" => asked["set"] = json!({ text(&with["setting"]): with["is"] }),
        "unset" => asked["unset"] = json!([with["setting"]]),
        "create" => {
            let (connect, plugin) = (text(&with["connect"]), text(&with["plugin"]));
            let mut set = Map::from_iter([("connector.class".to_string(), json!(plugin))]);
            for (i, s) in own(cluster, &connect, &plugin)?.iter().enumerate() {
                let is = text(&with[format!("set{i}")]);
                if !is.is_empty() && json!(is) != s["default"] { set.insert(text(&s["name"]), json!(is)); }
            }
            set.extend(lines(&text(&with["more"]))?);
            asked["set"] = Value::Object(set);
        }
        _ => return refuse(404, "There is no such change"),
    }
    Ok(asked)
}
/// Settings as they are in a file: `name=value`, one on each line. What begins with # is none.
fn lines(said: &str) -> Result<Map<String, Value>> {
    said.lines().map(str::trim).filter(|line| !line.is_empty() && !line.starts_with('#')).map(|line| match line.split_once('=') {
        Some((name, value)) => Ok((name.trim().to_string(), json!(value.trim()))),
        None => refuse(422, "This is no setting").at("more", format!("Write it as name=value: {line}")),
    }).collect()
}
fn ask(cluster: &str, what: &str, asked: &Value) -> Result { call("connectors", if what == "unset" { "set" } else { what }, json!([cluster, asked])) }
fn tried(cluster: &str, what: &str, asked: &Value) -> Result { let mut asked = asked.clone(); asked["try"] = json!(true); ask(cluster, what, &asked) }

/// (Tried first: then Connect says what is wrong with each setting, and not only that something is.)
pub fn made(cluster: &str, what: &str, with: &Value) -> Result {
    let asked = wanted(cluster, what, with)?;
    tried(cluster, what, &asked)?;
    ask(cluster, what, &asked)
}

/// What one of them would come to by now.
pub fn comes_to(cluster: &str, what: &str, with: &Value) -> Result {
    let said = tried(cluster, what, &wanted(cluster, what, with)?).map_err(|e| if what == "set" { Error { fields: vec![("is".into(), e.message.clone())], ..e } } else { e })?;
    let note = |title: &str, text: &str, sign: &str| json!({ "note": { "title": title, "text": text, "sign": sign } });
    let pieces = match what {
        "pause" => vec![note("It copies nothing until it is resumed", "It keeps its tasks and what they hold, and goes on where it was.", "empty")],
        "stop" => vec![note("It copies nothing until it is resumed", "Its tasks end and give back what they hold. Its settings stay, and it goes on where it was.", "empty")],
        "resume" => vec![note("It goes on where it was", "", "ok")],
        "restart" => {
            let tasks: Vec<String> = list(&said["tasks"]).iter().map(text).collect();
            let who = match (said["itself"] == true, tasks.len()) { (true, 0) => "The connector itself begins anew".to_string(), (true, n) => format!("The connector and {} begin anew", count(n as i64, "task")), (_, 1) => format!("Task {} begins anew", tasks[0]), _ => format!("Tasks {} begin anew", tasks.join(" and ")) };
            vec![note(&who, "They go on where they were. If what made them fail is still there, they fail again.", "moving")]
        }
        "delete" => vec![note("Nothing is copied any more", "What it copied stays, and so does how far it was: one with the same name goes on from there.", "warn")],
        _ => {
            let name = text(&with["setting"]);
            let (was, is) = (&said["before"][&name], &said["after"][&name]);
            if was == is { return Ok(json!({ "pieces": [], "button": "Set", "idle": true })); }
            vec![json!({ "turns": { "label": "Setting", "was": "Now", "is": "Then", "of": [kafka_pieces::setting(&name, was, is)] } }), note("Its tasks begin anew", "They go on where they were, with this setting.", "moving")]
        }
    };
    Ok(would(&said, button(what), what == "delete", pieces))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_are_written_as_in_a_file() {
        let said = lines("tasks.max=2\n# not this\n\n topics = a,b \nquery=x=1").unwrap();
        assert_eq!(Value::Object(said), json!({ "tasks.max": "2", "topics": "a,b", "query": "x=1" }));
        assert_eq!(lines("tasks.max 2").unwrap_err().fields[0].0, "more");
    }
}
