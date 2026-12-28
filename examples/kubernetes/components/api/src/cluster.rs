//! What the controllers beside this component ask (the capability `cluster`), and that they hear of every change.
use crate::dates::written;
use crate::kinds::{self, Kind, KINDS};
use crate::record::{self, ask};
use crate::refusals::raised;
use crate::selectors::OWNER;
use crate::with;
use appd::*;

pub fn asked(method: &str, r: &Request) -> Result {
    if method == "event" {
        return event(r);
    }
    let (kind, namespace, name) = (kinds::named(&text(r.arg(0)))?, text(r.arg(1)), text(r.arg(2)));
    let one = |more: Value| with(json!({ "namespace": namespace, "name": name }), more);
    match method {
        "get" => ask(kind, "get", one(json!({})))?.map_err(raised),
        "list" => {
            let only = r.arg(1);
            let labels: Vec<String> = only["labels"].as_object().into_iter().flatten().map(|(name, is)| format!("{name}={}", text(is))).collect();
            let fields = only["owner"].as_str().map(|uid| format!("{OWNER}={uid}"));
            ask(kind, "list", json!({ "namespace": only["namespace"], "labels": labels.join(","), "fields": fields }))?.map(|mut said| said["items"].take()).map_err(raised)
        }
        "create" => {
            let object = r.arg(2);
            ask(kind, "change", json!({ "verb": "create", "namespace": namespace, "name": object["metadata"]["name"], "object": object }))?.map_err(raised)
        }
        "patch" => there(ask(kind, "change", one(json!({ "verb": "patch", "how": "merge", "object": r.arg(3), "part": if r.arg(4)["status"] == true { "status" } else { "" }, "uid": r.arg(4)["uid"] })))?),
        "delete" => there(ask(kind, "change", one(json!({ "verb": "delete", "uid": r.arg(3)["uid"] })))?.map(|mut said| said["object"].take())),
        _ => unknown(r),
    }
}
/// What is not there, or is another by now, is nothing to whoever wanted to change it.
fn there(came: core::result::Result<Value, Value>) -> Result {
    match came {
        Err(refusal) if refusal["code"] == 404 || text(&refusal["message"]).contains("UID in precondition") => Ok(Value::Null),
        came => came.map_err(raised),
    }
}

/// What belonged to it stays when it goes: it is told that it belongs to nobody.
pub fn orphan(kind: &Kind, namespace: &str, name: &str) -> Result<()> {
    let one = ask(kind, "get", json!({ "namespace": namespace, "name": name }))?.unwrap_or_default();
    let of = match kind.kind { "Deployment" => "replicasets.apps", "ReplicaSet" => "pods", _ => return Ok(()) };
    let (of, uid) = (kinds::named(of)?, &one["metadata"]["uid"]);
    let all = ask(of, "list", json!({ "namespace": namespace, "fields": format!("{OWNER}={}", text(uid)) }))?.map_err(raised)?;
    for one in list(&all["items"]) {
        let left: Vec<Value> = list(&one["metadata"]["ownerReferences"]).into_iter().filter(|of| of["uid"] != *uid).collect();
        ask(of, "change", json!({ "verb": "patch", "how": "merge", "namespace": namespace, "name": one["metadata"]["name"], "uid": one["metadata"]["uid"], "object": { "metadata": { "ownerReferences": left } } }))?.map_err(raised)?;
    }
    Ok(())
}

/// Something happened to an object, for people to read: `kubectl describe` lists it. The same again only counts up.
fn event(r: &Request) -> Result {
    let [object, kind, reason, message, component] = [r.arg(0), r.arg(1), r.arg(2), r.arg(3), r.arg(4)];
    let (events, meta, at) = (kinds::named("events")?, &object["metadata"], written(now()));
    let namespace = meta["namespace"].as_str().unwrap_or("default");
    // (FNV: the same for the same words.)
    let print = [&meta["uid"], kind, reason, message, component].iter().flat_map(|one| text(one).into_bytes()).fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3));
    let name = format!("{}.{print:016x}", text(&meta["name"]));
    let had = ask(events, "get", json!({ "namespace": namespace, "name": name }))?.map_err(raised)?;
    let said = if had.is_null() {
        json!({ "verb": "create", "namespace": namespace, "name": name, "object": {
            "involvedObject": { "apiVersion": object["apiVersion"], "kind": object["kind"], "namespace": meta["namespace"], "name": meta["name"], "uid": meta["uid"], "resourceVersion": meta["resourceVersion"] },
            "type": kind, "reason": reason, "message": message, "source": { "component": component }, "reportingComponent": component, "count": 1, "firstTimestamp": at, "lastTimestamp": at } })
    } else {
        json!({ "verb": "patch", "how": "merge", "namespace": namespace, "name": name, "object": { "count": int(&had["count"]) + 1, "lastTimestamp": at } })
    };
    ask(events, "change", said)?.map_err(raised)
}

/// Tells whoever registered for this kind of resource what has changed. It is run after every change of the record, by nobody, and
/// again until it has succeeded: so each change is told in order, and at least once.
pub fn tell(resource: &str) -> Result {
    let kind: &Kind = kinds::named(resource)?;
    let all = entries("cluster", "controller")?;
    let hear: Vec<&Entry> = all.iter().filter(|one| list(&one.data["resources"]).contains(&json!(resource))).collect();
    loop {
        let mut said = ask(kind, "untold", json!({}))?.map_err(raised)?;
        let mut changes = list(&said["changes"].take());
        if changes.is_empty() {
            return ok(json!(null));
        }
        // (Every machine says every few seconds that it is there, in its lease: this is run as often, whatever else happens.)
        if kind.kind == "Lease" {
            welcome(kind, &said["known"], &all)?;
        }
        for one in &mut changes {
            one["resource"] = json!(resource);
        }
        for one in &hear {
            invoke_entry("cluster", one, "changed", json!([changes]))?;
        }
        emptied(kind, &changes)?;
        ask(kind, "told", said["upto"].take())?.map_err(raised)?;
    }
}

/// A controller that has come, or another version of one, is told of all there is: what happened before was told to others, or to nobody.
/// `known`: those there were. (None: the cluster is new, and whoever is there was told of everything.)
fn welcome(leases: &Kind, known: &Value, all: &[Entry]) -> Result<()> {
    let here: Value = all.iter().map(|one| json!(format!("{} {}@{}", one.id, one.release.name, one.release.version))).collect();
    if *known == here {
        return Ok(());
    }
    let come = |name: &Value| known.as_array().is_some_and(|known| !known.contains(name));
    for (one, _) in all.iter().zip(list(&here)).filter(|(_, name)| come(name)) {
        for resource in list(&one.data["resources"]) {
            let there = ask(kinds::named(&text(&resource))?, "list", json!({}))?.map_err(raised)?;
            for some in list(&there["items"]).chunks(record::TOLD) {
                let changes: Vec<Value> = some.iter().map(|object| with(record::about(&json!("ADDED"), object), json!({ "resource": resource }))).collect();
                invoke_entry("cluster", one, "changed", json!([changes]))?;
            }
        }
    }
    ask(leases, "known", here)?.map(|_| ()).map_err(raised)
}

/// A namespace that is to go takes with it what is in it, and goes when nothing is left there.
fn emptied(kind: &Kind, changes: &[Value]) -> Result<()> {
    let (spaces, is_space) = (kinds::named("namespaces")?, kind.kind == "Namespace");
    // (Those that make others go before what they make.)
    let mut inside: Vec<&Kind> = KINDS.iter().filter(|kind| kind.namespaced).collect();
    inside.sort_by_key(|kind| ["Deployment", "ReplicaSet"].iter().position(|first| *first == kind.kind).unwrap_or(2));
    let mut names: Vec<Value> = changes.iter().filter(|one| (one["type"] == "DELETED") != is_space).map(|one| one[if is_space { "name" } else { "namespace" }].clone()).collect();
    names.sort_by_key(text);
    names.dedup();
    for name in names {
        let space = ask(spaces, "get", json!({ "name": name }))?.map_err(raised)?;
        if space["metadata"]["deletionTimestamp"].is_null() {
            continue;
        }
        let mut left = false;
        for kind in &inside {
            for one in list(&ask(kind, "list", json!({ "namespace": name }))?.map_err(raised)?["items"]) {
                let gone = one["metadata"]["deletionTimestamp"].is_null() && ask(kind, "change", json!({ "verb": "delete", "namespace": name, "name": one["metadata"]["name"], "uid": one["metadata"]["uid"] }))?.is_ok_and(|came| came["gone"] == true);
                left |= !gone;
            }
        }
        if !left {
            there(ask(spaces, "change", json!({ "verb": "patch", "how": "merge", "name": name, "uid": space["metadata"]["uid"], "object": { "spec": { "finalizers": [] } } }))?)?;
        }
    }
    Ok(())
}
