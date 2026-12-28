//! What is changed about connectors. Each can be tried first (`"try": true`).
use crate::{secret, short, One};
use appd::*;
use kafka::{change, in_path, look, refuse_fields, Work};

impl One<'_> {
    /// What a line calls it.
    fn on(&self) -> String { format!("{}/{}", self.connect, self.name) }
    fn now(&self) -> Result { self.status(self.about(&["/status"])?.next()) }

    /// Connect itself says what is wrong with settings, for each by itself, and which of them are not for everybody.
    fn takes(&self, not: &str, settings: &Map<String, Value>) -> Result<Vec<Value>> {
        let class = settings.get("connector.class").map(text).unwrap_or_default();
        // (It says 500 to a class that it does not have, as if it were broken.)
        let known: Vec<String> = list(&self.ask(&["/connector-plugins"])?.next()?).iter().map(|p| text(&p["class"])).collect();
        if !known.iter().any(|k| *k == class || short(k) == class || short(k) == format!("{class}Connector")) {
            return refuse_fields(422, not, [("connector.class", format!("One of those that Kafka Connect \"{}\" has: {}", self.connect, known.iter().map(|k| short(k)).collect::<Vec<_>>().join(", ")))]);
        }
        let said = look(self.cluster, json!([]), vec![self.http("PUT", &format!("/connector-plugins/{}/config/validate", in_path(&class)), json!(settings))])?.next()?;
        let configs = list(&said["configs"]);
        let wrong: Vec<(String, String)> = configs.iter().map(|c| (text(&c["value"]["name"]), list(&c["value"]["errors"]).iter().map(text).collect::<Vec<_>>().join("; "))).filter(|(_, why)| !why.is_empty()).collect();
        if wrong.is_empty() { Ok(configs.into_iter().map(|mut c| c["definition"].take()).collect()) } else { refuse_fields(422, not, wrong) }
    }
}

/// These settings as they are written down and shown: whoever reads that is not told a password.
fn told(settings: &Map<String, Value>, known: &[Value], names: impl IntoIterator<Item = String>) -> Value {
    Value::Object(names.into_iter().map(|name| {
        let (value, about) = (settings.get(&name).cloned().unwrap_or_default(), known.iter().find(|k| k["name"] == name.as_str()).unwrap_or(&Value::Null));
        let value = if secret(&name, about, &value) { json!("(secret)") } else { value };
        (name, value)
    }).collect())
}
fn names(settings: &Map<String, Value>) -> Vec<String> { settings.keys().cloned().collect() }

/// What is wanted, as it is written down. (What Connect is asked has every password in it, and is kept only until it is done.)
fn hidden(with: &Value, known: &[Value]) -> Value {
    let mut with = with.as_object().cloned().unwrap_or_default();
    with.retain(|name, _| name != "connect" && name != "name");
    if let Some(Value::Object(set)) = with.get_mut("set") { *set = told(set, known, names(set)).as_object().cloned().unwrap_or_default(); }
    Value::Object(with)
}

pub fn create(of: &One, with: &Value) -> Result {
    change(of.cluster, "connectors.create", with, || {
        const NOT: &str = "This connector was not made";
        if of.name.trim().is_empty() { return refuse_fields(422, NOT, [("name", "This is missing")]); }
        if found(of.settings().map(Value::Object))?.is_some() { return refuse_fields(409, NOT, [("name", format!("There is a connector with this name in \"{}\"", of.connect))]); }
        let mut settings: Map<String, Value> = with["set"].as_object().into_iter().flatten().map(|(name, value)| (name.clone(), json!(text(value)))).collect();
        settings.insert("name".into(), json!(of.name));
        let known = of.takes(NOT, &settings)?;
        let about = json!({ "connect": of.connect, "name": of.name, "settings": told(&settings, &known, names(&settings)) });
        Ok(Work::of(&of.on(), &hidden(with, &known), Value::Null, json!({ "connector": about }), vec![of.http("POST", "/connectors", json!({ "name": of.name, "config": settings }))]))
    })
}

/// Some settings are changed (`set`), or are as if nobody had said anything of them (`unset`). The others stay, also those that nobody is shown.
pub fn set(of: &One, with: &Value) -> Result {
    change(of.cluster, "connectors.set", with, || {
        const NOT: &str = "These settings were not changed";
        let before = of.settings()?;
        let mut settings = before.clone();
        let mut changed: Vec<String> = Vec::new();
        for (name, value) in with["set"].as_object().into_iter().flatten() { changed.push(name.clone()); settings.insert(name.clone(), json!(text(value))); }
        for name in list(&with["unset"]).iter().map(text) { settings.remove(&name); changed.push(name); }
        if changed.is_empty() { return refuse_fields(422, NOT, [("set", "Nothing was said that is to change")]); }
        if changed.iter().any(|name| name == "name") { return refuse_fields(422, NOT, [("name", "A connector keeps its name: make another one")]); }
        let known = of.takes(NOT, &settings)?;
        let (before, after) = (told(&before, &known, changed.clone()), told(&settings, &known, changed));
        // (Its tasks begin anew with them.)
        Ok(Work::of(&of.on(), &hidden(with, &known), before.clone(), json!({ "before": before, "after": after }), vec![of.http("PUT", &of.at("/config"), json!(settings))]))
    })
}

/// It copies nothing for a while (`pause`), and gives back what it holds as well (`stop`), or goes on (`resume`).
pub fn turn(of: &One, what: &str, with: &Value) -> Result {
    change(of.cluster, &format!("connectors.{what}"), with, || {
        let now = text(&of.now()?["connector"]["state"]).to_lowercase();
        let to = match what { "pause" => "paused", "stop" => "stopped", _ => "running" };
        Ok(Work::of(&of.on(), &hidden(with, &[]), json!({ "state": now }), json!({ "from": now, "to": to }), vec![of.http("PUT", &of.at(&format!("/{what}")), Value::Null)]))
    })
}

/// What has failed begins anew, or all of it (`"only": "all"`), or one task (`"task": 1`).
pub fn restart(of: &One, with: &Value) -> Result {
    change(of.cluster, "connectors.restart", with, || {
        let status = of.now()?;
        let tasks = list(&status["tasks"]);
        let (all, one) = (with["only"] == "all", with["task"].as_i64());
        let which: Vec<i64> = tasks.iter().filter(|t| match one { Some(one) => int(&t["id"]) == one, None => all || t["state"] == "FAILED" }).map(|t| int(&t["id"])).collect();
        let itself = one.is_none() && (all || status["connector"]["state"] == "FAILED");
        if which.is_empty() && !itself { return match one { Some(one) => refuse(404, format!("It has no task {one}")), None => refuse(409, "Nothing of it has failed") }; }
        let path = match one { Some(one) => format!("/tasks/{one}/restart"), None => format!("/restart?includeTasks=true&onlyFailed={}", !all) };
        let failed = tasks.iter().filter(|t| t["state"] == "FAILED").count();
        Ok(Work::of(&of.on(), &hidden(with, &[]), json!({ "failed": failed }), json!({ "tasks": which, "itself": itself }), vec![of.http("POST", &of.at(&path), Value::Null)]))
    })
}

/// How far it has come stays in Kafka: one that is made anew under the same name goes on from there.
pub fn delete(of: &One, with: &Value) -> Result {
    change(of.cluster, "connectors.delete", with, || {
        let (settings, status) = (of.settings()?, of.now()?);
        let known = of.known(&settings.get("connector.class").map(text).unwrap_or_default()).unwrap_or_default();
        let about = crate::shown(&json!(of.connect), &of.name, &json!(settings), &status);
        Ok(Work::of(&of.on(), &hidden(with, &[]), json!({ "settings": told(&settings, &known, names(&settings)) }), json!({ "connector": of.on(), "tasks": about["tasks"], "topics": about["topics"], "group": about["group"] }), vec![of.http("DELETE", &of.at(""), Value::Null)]))
    })
}
