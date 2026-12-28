//! What the containers say. No component can ask a machine for it, and nobody has to: the machine brings the lines here, and they
//! are kept for whoever wants to read them. One record for each container of a pod.
use crate::dates::{read, written};
use crate::kinds;
use crate::record::ask;
use crate::refusals::{self, told};
use appd::*;

/// How many lines are kept of a container, and of the one that was there before it.
const KEPT: usize = 1_000;

/// `POST /logs/<namespace>/<pod>/<container>`: `{ "uid", "restart", "lines": [{ "at": <ms>, "text" }] }`. (No address of Kubernetes'.)
pub fn take(http: &Http) -> Result {
    let body = &http.body;
    let id = format!("{}/{}", http.text("uid")?, http.param("container"));
    ok(entity("log", &id, "add", json!([{ "restart": body["restart"], "lines": body["lines"] }]))?)
}

/// What each part holds is known by one list: `[{ "n", "restart", "many" }]`.
pub fn does(method: &str, said: &Value) -> Result {
    let mut parts = list(&state::get("parts").unwrap_or_default());
    let part = |n: &Value| format!("part:{n}");
    let after = |last: &Value| int(last) + 1;
    match method {
        "add" => {
            let (restart, lines) = (int(&said["restart"]), list(&said["lines"]));
            if lines.is_empty() {
                return Ok(Value::Null);
            }
            let n = after(&parts.last().map_or(Value::Null, |one| one["n"].clone()));
            parts.push(json!({ "n": n, "restart": restart, "many": lines.len() }));
            state::put(&part(&json!(n)), &json!(lines));
            // Of each container the last so many, and nothing of those before the last two.
            let mut many: std::collections::BTreeMap<i64, usize> = Default::default();
            let mut stay = Vec::new();
            for one in parts.into_iter().rev() {
                let of = int(&one["restart"]);
                let before = *many.entry(of).or_default();
                let newer = many.keys().filter(|other| **other > of).count();
                if before < KEPT && newer < 2 { stay.push(one.clone()) } else { state::delete(&part(&one["n"])) }
                *many.entry(of).or_default() += int(&one["many"]) as usize;
            }
            stay.reverse();
            state::put("parts", &json!(stay));
            Ok(json!(n))
        }
        // `restart`: of which one; `after`: only what came after that part.
        _ => {
            let seen = int(&said["after"]);
            let of: Vec<Value> = parts.iter().filter(|one| one["restart"] == said["restart"] && int(&one["n"]) > seen).filter_map(|one| state::get(&part(&one["n"]))).flat_map(|lines| list(&lines)).collect();
            Ok(json!({ "last": parts.last().map_or(0, |one| int(&one["n"])), "lines": of }))
        }
    }
}

/// `GET .../pods/<pod>/log`
pub fn answer(http: &Http, namespace: &str, name: &str) -> Result {
    let (pods, asked) = (kinds::named("pods")?, |what: &str| text(&http.query[what]));
    let yes = |what: &str| ["true", "1"].contains(&asked(what).as_str());
    let pod = match ask(pods, "get", json!({ "namespace": namespace, "name": name }))? {
        Ok(pod) if !pod.is_null() => pod,
        // (Whoever followed it hears no more.)
        _ if !http.follows.is_empty() => return page("text/plain", "", "no-store"),
        _ => return told(refusals::not_there(pods, name)),
    };
    let names: Vec<String> = list(&pod["spec"]["containers"]).iter().map(|one| text(&one["name"])).collect();
    let container = match asked("container") {
        said if said.is_empty() && names.len() == 1 => names[0].clone(),
        said if said.is_empty() => return told(refusals::bad_request(format!("a container name must be specified for pod {name}, choose one of: [{}]", names.join(" ")))),
        said if names.contains(&said) => said,
        said => return told(refusals::bad_request(format!("container {said} is not valid for pod {name}"))),
    };
    let status = list(&pod["status"]["containerStatuses"]).into_iter().find(|one| one["name"] == json!(container)).unwrap_or_default();
    let restart = int(&status["restartCount"]);
    let said = |restart: i64, after: i64| entity("log", &format!("{}/{container}", text(&pod["metadata"]["uid"])), "read", json!([{ "restart": restart, "after": after }]));
    if yes("previous") {
        if restart == 0 {
            return told(refusals::bad_request(format!("previous terminated container \"{container}\" in pod \"{name}\" not found")));
        }
        return page("text/plain; charset=utf-8", lines(http, &said(restart - 1, 0)?["lines"]), "no-store");
    }
    // Where they are is said with which container that was: of the next one they hear nothing.
    let (of, after) = match http.follows.split_once('/') {
        Some((of, after)) => (of.parse().unwrap_or(0), after.parse().unwrap_or(0)),
        None => (restart, 0),
    };
    let waits = status["state"]["running"].is_null() && status["state"]["terminated"].is_null() && status["lastState"]["terminated"].is_null();
    if http.follows.is_empty() && waits {
        let why = status["state"]["waiting"]["reason"].as_str().unwrap_or("ContainerCreating");
        return told(refusals::bad_request(format!("container \"{container}\" in pod \"{name}\" is waiting to start: {why}")));
    }
    let came = said(of, after)?;
    let text = lines(http, &came["lines"]);
    let over = of != restart || !status["state"]["terminated"].is_null() || ["Succeeded", "Failed"].contains(&pod["status"]["phase"].as_str().unwrap_or(""));
    if !yes("follow") || over {
        return page("text/plain; charset=utf-8", text, "no-store");
    }
    going_on("text/plain; charset=utf-8", text, format!("{of}/{}", came["last"]))
}

/// As much of them as was asked for, each on its own line.
fn lines(http: &Http, all: &Value) -> String {
    let asked = |what: &str| text(&http.query[what]);
    let (first, times) = (http.follows.is_empty(), asked("timestamps") == "true");
    let since = match (asked("sinceSeconds").parse::<u64>(), asked("sinceTime")) {
        (Ok(s), _) if first => now().saturating_sub(s * 1000),
        (_, at) if first => read(&at),
        _ => 0,
    };
    let mut all: Vec<Value> = list(all).into_iter().filter(|one| int(&one["at"]) as u64 >= since).collect();
    if let Some(most) = asked("tailLines").parse::<usize>().ok().filter(|_| first) {
        all.drain(..all.len().saturating_sub(most));
    }
    let mut out = String::new();
    for one in &all {
        if times {
            let at = int(&one["at"]) as u64;
            out.push_str(&format!("{}.{:03}000000Z ", written(at).trim_end_matches('Z'), at % 1000));
        }
        out.push_str(&text(&one["text"]));
        out.push('\n');
    }
    if let Some(most) = asked("limitBytes").parse::<usize>().ok().filter(|most| *most < out.len()) {
        out.truncate((0..=most).rev().find(|at| out.is_char_boundary(*at)).unwrap_or(0));
    }
    out
}
