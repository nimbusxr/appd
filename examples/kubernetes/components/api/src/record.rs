//! The record of all resources of a kind. A list has to say up to which change it goes, and whoever follows a kind has to hear of
//! every change after that, in one order: that order is what has to be decided, so whatever decides it is the record. Each change
//! has the next number, and that begins the `resourceVersion` of what it changed.
//!
//! A building that is cut off goes on counting by itself, and so does everybody else: after a while both have a 45th change, and
//! another one. Once the line is back there is one history again, and whoever had heard of 60 changes in the building must not
//! believe that they know the first 60 of these. So a version ends with some digits that come of all changes up to it. Who names one
//! that is not in this history is told that it has expired, and asks for the whole list again, as any client of a Kubernetes does.
use crate::dates::{read, written};
use crate::kinds::{self, Kind};
use crate::patches::{merge, steps, strategic};
use crate::refusals::{self, Cause, Refused};
use crate::selectors::{seen, Only};
use crate::shapes::{fill, strange, wrong, NODE_PORTS};
use crate::with;
use appd::*;

/// How many changes are kept for those who follow. Who is further behind than that asks for the whole list again.
const KEPT: u64 = 1_000;
/// How many the controllers are told of at once.
pub const TOLD: usize = 200;
/// For how long an event is news.
const NEWS_MS: u64 = 3_600_000;

/// The namespaces that there are from the beginning, and always.
pub const SPACES: [&str; 4] = ["default", "kube-node-lease", "kube-public", "kube-system"];

/// Asks the record of a kind. A refusal of the record's is an answer: it says what is to be printed.
pub fn ask(kind: &Kind, method: &str, said: Value) -> Result<Refused<Value>> {
    let mut came = entity(kind.record(), &kind.resource(), method, json!([said]))?;
    Ok(if came["refused"].is_object() { Err(came["refused"].take()) } else { Ok(came) })
}

pub fn does(resource: &str, method: &str, said: &Value) -> Result {
    let kind = kinds::named(resource)?;
    if kind.kind == "Namespace" && state::get("at").is_none() {
        for name in SPACES {
            let _ = change(kind, &json!({ "verb": "create", "name": name, "object": { "metadata": { "labels": { "kubernetes.io/metadata.name": name } } } }));
        }
    }
    let came = match method {
        "list" => listed(kind, said),
        "get" => Ok(state::get(&key(&text(&said["namespace"]), &text(&said["name"]))).unwrap_or(Value::Null)),
        "after" => after(kind, said),
        "change" => change(kind, said),
        "untold" => Ok(with(untold(), json!({ "known": if kind.kind == "Lease" { state::get("known") } else { None } }))),
        "told" => {
            state::put("told", said);
            Ok(Value::Null)
        }
        // Which controllers there are (`welcome` in cluster.rs).
        "known" => {
            state::put("known", said);
            Ok(Value::Null)
        }
        _ => return refuse(404, format!("the record of a kind knows no \"{method}\"")),
    };
    Ok(came.unwrap_or_else(|refusal| json!({ "refused": refusal })))
}

fn key(namespace: &str, name: &str) -> String {
    format!("object:{namespace}/{name}")
}
fn event(n: u64) -> String {
    format!("event:{n}")
}
/// The version that the last change made. (It begins with 1 to 9, and "0" means any: so nothing yet is 1, and the first change is the 2nd.)
fn at() -> u64 {
    state::get("at").and_then(|n| n.as_u64()).unwrap_or(1)
}
fn last() -> u64 {
    nth(at())
}
/// What a version has room for behind the number of the change.
const DIGITS: u64 = 1_000_000;
/// The how manieth change made this version.
fn nth(version: u64) -> u64 {
    if version < DIGITS { version } else { version / DIGITS }
}
/// The version after `was`, for a change that made this of an object.
fn version(was: u64, what: &str, next: &Value) -> u64 {
    let of = format!("{was} {what} {next}").bytes().fold(0xcbf2_9ce4_8422_2325_u64, |sum, b| (sum ^ u64::from(b)).wrapping_mul(0x100_0000_01b3));
    (nth(was) + 1) * DIGITS + of % DIGITS
}

fn listed(kind: &Kind, said: &Value) -> Refused<Value> {
    let (only, namespace) = (Only::of(kind, said)?, text(&said["namespace"]));
    let all = state::list(&if namespace.is_empty() { "object:".into() } else { key(&namespace, "") });
    Ok(json!({ "at": at(), "items": all.into_iter().map(|(_, one)| one).filter(|one| only.has(one)).collect::<Vec<_>>() }))
}

/// Every change after the one they saw (`seen`), or that it is too long ago to say, or none of these. To who asks only for some, one that is among
/// them now and was not before is a new one, and one that is no more is gone.
fn after(kind: &Kind, said: &Value) -> Refused<Value> {
    let (only, last, seen) = (Only::of(kind, said)?, last(), said["seen"].as_u64().unwrap_or(0));
    let saw = nth(seen);
    if saw > last || saw + KEPT < last || saw != 1 && state::get(&event(saw)).is_none_or(|one| one["object"]["metadata"]["resourceVersion"] != json!(seen.to_string())) {
        return Err(refusals::expired(format!("too old resource version: {seen} ({})", at())));
    }
    let events = (saw + 1..=last).filter_map(|n| state::get(&event(n))).filter_map(|mut one| {
        let (had, has) = (only.has(&one["was"]), only.has(&one["object"]));
        let what = match (one["type"].as_str()?, had, has) {
            ("DELETED", false, false) | ("ADDED", _, false) | ("MODIFIED", false, false) => return None,
            ("DELETED", ..) | ("MODIFIED", true, false) => "DELETED",
            ("ADDED", ..) | ("MODIFIED", false, true) => "ADDED",
            _ => "MODIFIED",
        };
        Some(json!({ "type": what, "object": one["object"].take() }))
    });
    Ok(json!({ "at": at(), "events": events.collect::<Vec<_>>() }))
}

/// What a controller is told of an object.
pub fn about(what: &Value, object: &Value) -> Value {
    json!({ "type": what, "namespace": object["metadata"]["namespace"], "name": object["metadata"]["name"], "metadata": object["metadata"] })
}

/// What the controllers have not been told of yet, as far as one can say at once.
fn untold() -> Value {
    let (told, last) = (state::get("told").and_then(|n| n.as_u64()).unwrap_or(1), last());
    if told + KEPT < last {
        // So far behind, what happened is not known any more: they are told of all there is.
        return json!({ "upto": last, "changes": state::list("object:").iter().map(|(_, one)| about(&json!("MODIFIED"), one)).collect::<Vec<_>>() });
    }
    let upto = last.min(told + TOLD as u64);
    json!({ "upto": upto, "changes": (told + 1..=upto).filter_map(|n| state::get(&event(n))).map(|one| about(&one["type"], &one["object"])).collect::<Vec<_>>() })
}

/// Keeps what an object has become, with the news of that.
fn keep(kind: &Kind, key: &str, what: &str, was: Option<&Value>, mut next: Value) -> Value {
    let version = version(at(), what, &next);
    let n = nth(version);
    next["metadata"]["resourceVersion"] = json!(version.to_string());
    if what == "DELETED" { state::delete(key) } else { state::put(key, &next) }
    state::put(&event(n), &json!({ "type": what, "object": next, "was": was.map(|was| seen(kind, was)) }));
    if n > KEPT {
        state::delete(&event(n - KEPT));
    }
    state::put("at", &json!(version));
    next
}

/// A number that is another each time. (Of what `uuid` says, the end is by chance: it begins with the time.)
fn chance() -> u64 {
    u64::from_str_radix(&uuid()[24..], 16).unwrap_or(0)
}
/// What is put after `generateName`. As in Kubernetes, no word comes of it by accident: it has no vowels.
fn any_five() -> String {
    const OF: &[u8] = b"bcdfghjklmnpqrstvwxz2456789";
    let n = chance();
    (0..5).map(|at| OF[(n / (OF.len() as u64).pow(at) % OF.len() as u64) as usize] as char).collect()
}

/// One change. What is there and what is to be there is compared here, so of two people who saw the same version and both change it,
/// one is told.
///
///   verb       "create", "replace", "patch" (`how`: merge, strategic or steps) or "delete" (`grace`: seconds)
///   part       "status": that and nothing else; otherwise everything but that
///   object     what is said; `seen` and `uid`: only if it is still that one
///   strict     a field that there is not is refused; `dry`: only what would come of it
fn change(kind: &Kind, said: &Value) -> Refused<Value> {
    let (verb, namespace, mut name, now) = (text(&said["verb"]), text(&said["namespace"]), text(&said["name"]), now());
    let new = verb == "create";
    if new && name.is_empty() {
        name = Some(text(&said["object"]["metadata"]["generateName"])).filter(|begins| !begins.is_empty()).map_or_else(String::new, |begins| begins + &any_five());
    }
    let key = key(&namespace, &name);
    let was = state::get(&key);
    let had = match &was {
        Some(_) if new => return Err(refusals::already_there(kind, &name)),
        None if !new => return Err(refusals::not_there(kind, &name)),
        had => had.clone().unwrap_or(Value::Null),
    };
    // Whoever says which one they mean (a machine that tells how a pod is) does not mean the next one of the same name.
    let meant = if new { &Value::Null } else { &said["object"]["metadata"]["uid"] };
    for (seen, what, field) in [(&said["uid"], "UID", "uid"), (meant, "UID", "uid"), (&said["seen"], "ResourceVersion", "resourceVersion")] {
        let is = &had["metadata"][field];
        if seen.as_str().is_some_and(|seen| !seen.is_empty() && *is != json!(seen)) {
            return Err(refusals::conflict(kind, &name, &format!("Precondition failed: {what} in precondition: {}, {what} in object meta: {}", text(seen), text(is))));
        }
    }
    if verb == "delete" {
        return end(kind, &key, had, said, now);
    }
    let says = &said["object"];
    let mut next = match text(&said["how"]).as_str() {
        _ if verb != "patch" => says.clone(),
        "steps" => steps(had.clone(), &list(says)).map_err(refusals::bad_request)?,
        "strategic" => strategic(had.clone(), says, ""),
        _ => merge(had.clone(), says),
    };
    let found = strange(kind, &mut next);
    let cannot = |why: String| refusals::bad_request(format!("{} in version \"{}\" cannot be handled as a {}: {why}", kind.kind, kind.version, kind.kind));
    if !next.is_object() || !found.mistaken.is_empty() {
        return Err(cannot(found.mistaken.join(", ")));
    }
    if said["strict"] == true && !found.unknown.is_empty() {
        return Err(cannot(format!("strict decoding error: {}", found.unknown.iter().map(|one| format!("unknown field \"{one}\"")).collect::<Vec<_>>().join(", "))));
    }
    let saw = text(&next["metadata"]["resourceVersion"]);
    if !new && !saw.is_empty() && had["metadata"]["resourceVersion"] != json!(saw) {
        return Err(refusals::changed_since(kind, &name));
    }
    // What is wanted and what it does are said by different people: neither says the other's part. (But a machine notes something
    // on its pods, and on itself.)
    if said["part"] == "status" {
        let (status, noted) = (next["status"].take(), next["metadata"]["annotations"].take());
        next = had.clone();
        next["status"] = status;
        if ["Pod", "Node"].contains(&kind.kind) {
            next["metadata"]["annotations"] = noted;
        }
    } else if !new || (kind.parts.contains(&"status") && kind.kind != "Node") {
        next["status"] = had["status"].clone();
    }
    next["apiVersion"] = json!(kind.api_version());
    next["kind"] = json!(kind.kind);
    let meta = &mut next["metadata"];
    for (own, is) in [("name", json!(name)), ("namespace", if kind.namespaced { json!(namespace) } else { Value::Null }), ("managedFields", Value::Null), ("selfLink", Value::Null)] {
        meta[own] = is;
    }
    for own in ["uid", "creationTimestamp", "generation", "resourceVersion", "deletionTimestamp", "deletionGracePeriodSeconds"] {
        meta[own] = had["metadata"][own].clone();
    }
    if new {
        meta["uid"] = json!(uuid());
        meta["creationTimestamp"] = json!(written(now));
        if ["Deployment", "ReplicaSet", "Pod"].contains(&kind.kind) {
            meta["generation"] = json!(1);
        }
        match kind.kind {
            "Pod" => next["status"] = json!({ "phase": "Pending" }),
            "Service" => next["status"] = json!({ "loadBalancer": {} }),
            "ReplicaSet" => next["status"] = json!({ "replicas": 0 }),
            _ => {}
        }
    }
    let mut next = without_nulls(next);
    fill(kind, &mut next);
    let mut causes = if kind.kind == "Service" { addresses(&mut next, &key) } else { Vec::new() };
    causes.extend(wrong(kind, &next, was.as_ref()));
    if !causes.is_empty() {
        return Err(refusals::invalid(kind, &name, causes));
    }
    // Asked what would come of it, or nothing would.
    if said["dry"] == true || was.as_ref() == Some(&next) {
        return Ok(next);
    }
    if !new && had["metadata"]["generation"].is_i64() && had["spec"] != next["spec"] {
        next["metadata"]["generation"] = json!(int(&had["metadata"]["generation"]) + 1);
    }
    if new && kind.kind == "Event" {
        old_news(kind, now);
    }
    // It was only waiting for whoever wanted to do something before it goes.
    if !next["metadata"]["deletionTimestamp"].is_null() && held(kind, &had) && !held(kind, &next) && grace(kind, &next, None) == 0 {
        return Ok(keep(kind, &key, "DELETED", Some(&had), next));
    }
    Ok(keep(kind, &key, if new { "ADDED" } else { "MODIFIED" }, was.as_ref(), next))
}

/// For how long what is to go stays: a pod that runs somewhere, until the machine it is on has ended it.
fn grace(kind: &Kind, one: &Value, asked: Option<i64>) -> i64 {
    let runs = kind.kind == "Pod" && one["spec"]["nodeName"].is_string() && !["Succeeded", "Failed"].contains(&one["status"]["phase"].as_str().unwrap_or(""));
    if runs { asked.unwrap_or_else(|| int(&one["spec"]["terminationGracePeriodSeconds"])).max(0) } else { 0 }
}
/// Whether somebody wants to do something before it goes. (A namespace goes when nothing is left in it.)
fn held(kind: &Kind, one: &Value) -> bool {
    !list(&one["metadata"]["finalizers"]).is_empty() || (kind.kind == "Namespace" && !list(&one["spec"]["finalizers"]).is_empty())
}
/// It goes, or is told to: `{ "object", "gone" }`.
fn end(kind: &Kind, key: &str, had: Value, said: &Value, now: u64) -> Refused<Value> {
    let grace = grace(kind, &had, said["grace"].as_i64());
    if grace == 0 && !held(kind, &had) {
        let object = if said["dry"] == true { had } else { keep(kind, key, "DELETED", Some(&had), had.clone()) };
        return Ok(json!({ "object": object, "gone": true }));
    }
    let (ends, already) = (now + grace as u64 * 1000, read(&text(&had["metadata"]["deletionTimestamp"])));
    // (Told once more, it goes no later.)
    if already != 0 && already <= ends || said["dry"] == true {
        return Ok(json!({ "object": had, "gone": false }));
    }
    let mut next = had.clone();
    next["metadata"]["deletionTimestamp"] = json!(written(ends));
    next["metadata"]["deletionGracePeriodSeconds"] = json!(grace);
    if kind.kind == "Namespace" {
        next["status"]["phase"] = json!("Terminating");
    }
    Ok(json!({ "object": keep(kind, key, "MODIFIED", Some(&had), next), "gone": false }))
}

/// A service's own address, and a port of every machine for each of its ports where it is to be reached from outside: ones that no
/// other has.
fn addresses(next: &mut Value, key: &str) -> Vec<Cause> {
    let others: Vec<Value> = state::list("object:").into_iter().filter(|(other, _)| other != key).map(|(_, one)| one["spec"].clone()).collect();
    let (mut wrong, spec, outside) = (Vec::new(), &mut next["spec"], ["NodePort", "LoadBalancer"]);
    let from = chance();
    let ip = text(&spec["clusterIP"]);
    if spec["type"] == "ExternalName" {
        spec["clusterIP"] = Value::Null;
    } else if ip.is_empty() {
        // 10.96.0.0/12, as a cluster made by kubeadm has.
        let free = (0..).map(|n| (from + n) % 0xffffe + 2).map(|n| format!("10.{}.{}.{}", 96 + (n >> 16), n >> 8 & 255, n & 255)).find(|ip| others.iter().all(|one| one["clusterIP"] != json!(ip)));
        spec["clusterIP"] = json!(free);
    } else if ip != "None" && others.iter().any(|one| one["clusterIP"] == json!(ip)) {
        wrong.push(Cause::invalid("spec.clusterIPs", &json!([ip]), "failed to allocate IP: provided IP is already allocated"));
    }
    spec["clusterIPs"] = if spec["clusterIP"].is_null() { Value::Null } else { json!([spec["clusterIP"]]) };
    let reached = outside.contains(&spec["type"].as_str().unwrap_or(""));
    if !reached {
        spec["externalTrafficPolicy"] = Value::Null;
    }
    let mut taken: Vec<i64> = others.iter().flat_map(|one| list(&one["ports"])).map(|port| int(&port["nodePort"])).filter(|n| *n != 0).collect();
    for (n, port) in spec["ports"].as_array_mut().into_iter().flatten().enumerate() {
        let has = int(&port["nodePort"]);
        if !reached {
            port["nodePort"] = Value::Null;
        } else if has == 0 {
            let many = (NODE_PORTS.end() - NODE_PORTS.start() + 1) as u64;
            let free = (0..many).map(|n| NODE_PORTS.start() + ((from + n) % many) as i64).find(|n| !taken.contains(n));
            port["nodePort"] = json!(free);
            taken.extend(free);
        } else if taken.contains(&has) {
            wrong.push(Cause::invalid(format!("spec.ports[{n}].nodePort"), &json!(has), "provided port is already allocated"));
        }
    }
    let done = without_nulls(next.take());
    *next = done;
    wrong
}

/// An event is news for an hour. (Now and then the old ones go, with one that comes.)
fn old_news(kind: &Kind, now: u64) {
    if last().is_multiple_of(16) {
        for (key, one) in state::list("object:").into_iter().filter(|(_, one)| read(&text(&one["lastTimestamp"])).max(read(&text(&one["metadata"]["creationTimestamp"]))) + NEWS_MS < now) {
            keep(kind, &key, "DELETED", Some(&one), one.clone());
        }
    }
}

fn without_nulls(value: Value) -> Value {
    match value {
        Value::Object(all) => Value::Object(all.into_iter().filter(|(_, one)| !one.is_null()).map(|(name, one)| (name, without_nulls(one))).collect()),
        Value::Array(all) => Value::Array(all.into_iter().map(without_nulls).collect()),
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_version_says_how_many_changes_there_were_and_which() {
        let history = |of: &[&str]| of.iter().fold(1, |was, name| version(was, "ADDED", &json!({ "metadata": { "name": name } })));
        assert_eq!(nth(history(&[])), 1);
        assert_eq!(nth(history(&["a", "b"])), 3);
        assert_eq!(history(&["a", "b"]), history(&["a", "b"]));
        // The same last change, after another one: whoever knows the one history has not heard of all of the other.
        assert_eq!(nth(history(&["a", "b"])), nth(history(&["x", "b"])));
        assert_ne!(history(&["a", "b"]), history(&["x", "b"]));
        assert!(history(&["a", "b"]) < history(&["x", "b", "a"]));
    }
}
