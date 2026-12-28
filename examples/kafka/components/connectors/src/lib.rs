//! What is copied into Kafka and out of it: the connectors of each Kafka Connect beside a cluster, and what became of their tasks.
use appd::*;
use kafka::{http, in_path, look, plain, Said};
use std::collections::BTreeSet;

mod changes;

component!(handle);

fn handle(request: &Request) -> Result {
    if request.target().0 == "activate" { return kafka::does("connectors"); }
    kafka::answers(request, |what, cluster, with| {
        let of = One { cluster, connect: text(&with["connect"]), name: text(&with["name"]) };
        match what {
            "plugins" => plugins(&of, with),
            "get" => get(&of),
            "create" => changes::create(&of, with),
            "set" => changes::set(&of, with),
            "delete" => changes::delete(&of, with),
            "restart" => changes::restart(&of, with),
            "pause" | "resume" | "stop" => changes::turn(&of, what, with),
            _ => all(cluster),
        }
    })
}

/// A connector: in which Connect, by the name the composition gives that, and its own name.
struct One<'a> { cluster: &'a str, connect: String, name: String }
impl One<'_> {
    fn http(&self, method: &str, path: &str, body: Value) -> Value { http(format!("connect:{}", self.connect), method, path, body) }
    fn at(&self, more: &str) -> String { format!("/connectors/{}{more}", in_path(&self.name)) }
    fn ask(&self, paths: &[&str]) -> Result<Said> { look(self.cluster, json!([]), paths.iter().map(|path| self.http("GET", path, Value::Null)).collect()) }
    /// What is said of this one, at these paths of it. There is none, if the first is not there.
    fn about(&self, paths: &[&str]) -> Result<Said> { self.ask(&paths.iter().map(|path| self.at(path)).collect::<Vec<_>>().iter().map(String::as_str).collect::<Vec<_>>()) }
    fn there(&self, said: Result) -> Result { said.map_err(|e| if e.status == Some(404) && e.message.starts_with("Connector ") { Error::status(404, format!("There is no connector \"{}\" in \"{}\"", self.name, self.connect)) } else { e }) }
    /// How it is. One that was made this moment has settings already, and Connect cannot say yet how it is.
    fn status(&self, said: Result) -> Result { match self.there(said) { Err(e) if e.status == Some(404) && e.message.starts_with("No status found") => Ok(json!({ "connector": { "state": "STARTING" } })), said => said } }
    /// Its settings as they are, with what is not for everybody.
    fn settings(&self) -> Result<Map<String, Value>> { Ok(self.there(self.about(&["/config"])?.next())?.as_object().cloned().unwrap_or_default()) }
    /// The settings that can be made for a plugin, and what each is for.
    fn known(&self, plugin: &str) -> Result<Vec<Value>> { Ok(list(&self.ask(&[&format!("/connector-plugins/{}/config", in_path(plugin))])?.next()?)) }
}

fn all(cluster: &str) -> Result {
    let connects = list(&call("kafka", "beside", json!([cluster]))?["connect"]);
    if connects.is_empty() { return Ok(json!({ "connects": [], "connectors": [], "missing": [] })); }
    let asks = connects.iter().map(|connect| http(format!("connect:{}", text(connect)), "GET", "/connectors?expand=status&expand=info", Value::Null)).collect();
    let mut said = look(cluster, json!([]), asks)?;
    let (mut connectors, mut missing) = (vec![], vec![]);
    for connect in &connects {
        match said.next() {
            Ok(all) => connectors.extend(all.as_object().into_iter().flatten().map(|(name, one)| shown(connect, name, &one["info"]["config"], &one["status"]))),
            Err(e) => missing.push(json!({ "connect": connect, "why": e.message })),
        }
    }
    connectors.sort_by_key(|c| (text(&c["connect"]), text(&c["name"])));
    Ok(json!({ "connects": connects, "connectors": connectors, "missing": missing }))
}

fn shown(connect: &Value, name: &str, config: &Value, status: &Value) -> Value {
    let (own, tasks) = (&status["connector"], list(&status["tasks"]));
    let failed: Vec<&Value> = std::iter::once(own).chain(&tasks).filter(|one| one["state"] == "FAILED").collect();
    let sink = status["type"] == "sink";
    let topics: Vec<String> = ["topics", "topic"].iter().flat_map(|of| text(&config[*of]).split(',').map(|name| name.trim().to_string()).collect::<Vec<_>>()).filter(|name| !name.is_empty()).collect();
    json!({
        "connect": connect, "name": name, "kind": status["type"], "plugin": config["connector.class"].as_str().map(short),
        // Connect calls a connector running also when all its tasks have failed, and nothing is copied.
        "state": if failed.is_empty() { text(&own["state"]).to_lowercase() } else { "failed".into() },
        "tasks": tasks.len(), "failed": tasks.iter().filter(|t| t["state"] == "FAILED").count(), "why": failed.iter().find_map(|one| why(&one["trace"])),
        "topics": topics, "pattern": config["topics.regex"],
        "group": sink.then(|| config["consumer.override.group.id"].as_str().map_or_else(|| format!("connect-{name}"), String::from)),
    })
}
fn short(class: &str) -> String { class.rsplit('.').next().unwrap_or(class).to_string() }

/// A trace names what went wrong last, and what that came of after it: the first cause is what helps, and the rest is where in the program that was.
fn why(trace: &Value) -> Option<String> {
    let said = trace.as_str()?.lines().filter(|line| !line.starts_with(['\t', ' '])).last()?;
    let said = said.strip_prefix("Caused by: ").unwrap_or(said);
    Some(match said.split_once(": ") { Some((class, what)) if !class.contains(' ') => format!("{what} ({})", short(class)), _ => said.to_string() })
}

fn get(of: &One) -> Result {
    let mut said = of.about(&["/config", "/status", "/topics"])?;
    let (config, status, topics) = (of.there(said.next())?, of.status(said.next())?, said.next().unwrap_or_default());
    let mut one = shown(&json!(of.connect), &of.name, &config, &status);
    let known = of.known(&text(&config["connector.class"])).unwrap_or_default();
    one["settings"] = config.as_object().into_iter().flatten().map(|(name, value)| {
        let about = known.iter().find(|k| k["name"] == name.as_str()).unwrap_or(&Value::Null);
        let secret = secret(name, about, value);
        json!({ "name": name, "value": if secret { Value::Null } else { value.clone() }, "secret": secret, "kind": about["type"].as_str().map(str::to_lowercase), "default": about["default_value"], "says": about["documentation"].as_str().map(plain) })
    }).collect();
    // (Which topics it has read or written since it began: one that goes by a pattern, or writes, says it nowhere else.)
    let used: BTreeSet<String> = list(&topics[&of.name]["topics"]).iter().chain(&list(&one["topics"])).map(text).collect();
    one["topics"] = json!(used);
    one["at"] = json!(list(&status["tasks"]).iter().map(|t| json!({ "task": t["id"], "state": text(&t["state"]).to_lowercase(), "worker": t["worker_id"], "why": why(&t["trace"]), "trace": t["trace"] })).collect::<Vec<_>>());
    if status["connector"]["state"] == "FAILED" { one["trace"] = status["connector"]["trace"].clone(); }
    Ok(one)
}

/// Is this not for everybody to read? A plugin says it of its own settings. Of those it does not know (what is handed on to a converter, or to Kafka's clients) the name has to do. A value that only says
/// where the secret is (`${file:/etc/keys:password}`) is none.
fn secret(name: &str, about: &Value, value: &Value) -> bool {
    let (name, value) = (name.to_lowercase(), value.as_str().unwrap_or(""));
    let sounds = ["password", "secret", "token", "credential", "passphrase", "jaas.config", "user.info", "private.key", "access.key", "api.key"].iter().any(|word| name.contains(word));
    (about["type"] == "PASSWORD" || sounds) && !(value.starts_with("${") && value.ends_with('}')) && !value.is_empty()
}

/// What can be made here. With `plugin`: the settings that one takes.
fn plugins(of: &One, with: &Value) -> Result {
    if let Some(plugin) = with["plugin"].as_str() {
        return Ok(json!({ "plugin": plugin, "settings": of.known(plugin)?.iter().map(|k| json!({ "name": k["name"], "kind": text(&k["type"]).to_lowercase(), "required": k["required"], "default": k["default_value"],
            "group": k["group"], "importance": text(&k["importance"]).to_lowercase(), "says": k["documentation"].as_str().map(plain) })).collect::<Vec<_>>() }));
    }
    Ok(json!({ "connect": of.connect, "plugins": list(&of.ask(&["/connector-plugins"])?.next()?).iter().map(|p| json!({ "plugin": short(&text(&p["class"])), "class": p["class"], "kind": p["type"], "version": p["version"] })).collect::<Vec<_>>() }))
}
