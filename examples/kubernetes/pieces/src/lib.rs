//! What the controllers of the cluster share: how they ask it, and how each finds out what there is to do.
//!
//! A controller compares what somebody wants with what there is, and does the next thing. It is told that something changed
//! (`changed`), and notes for which of its own objects that may matter. The note is a change of a record, and after each change
//! appd runs the controller for that record (`"after": "Reconcile"` in its manifest): once for however many notes came before
//! it began, one run at a time for each object, and again until it succeeds. Elsewhere that is the work queue of a controller. Here it is on
//! disk, so that nothing is forgotten when whatever runs the controller dies.
use appd::*;

pub mod dates;
use dates::written;

pub const DEPLOYMENTS: &str = "deployments.apps";
pub const REPLICASETS: &str = "replicasets.apps";
pub const PODS: &str = "pods";
pub const NODES: &str = "nodes";
pub const SERVICES: &str = "services";
pub const SLICES: &str = "endpointslices.discovery.k8s.io";
pub const LEASES: &str = "leases.coordination.k8s.io";

// ---- what there may be something to do for

/// Notes that there may be something to do for an object. `due`: the kind of record that the controller has for that.
pub fn note(due: &str, id: &str) -> Result<()> {
    entity(due, id, "note", json!([])).map(|_| ())
}
pub fn note_each(due: &str, ids: impl IntoIterator<Item = String>) -> Result {
    for id in ids.into_iter().collect::<std::collections::BTreeSet<_>>() {
        note(due, &id)?;
    }
    Ok(Value::Null)
}
/// The record: how often it was noted.
pub fn noted() -> Result {
    let n = state::get("noted").map_or(0, |n| int(&n)) + 1;
    state::put("noted", &json!(n));
    Ok(json!(n))
}
/// What a controller is told of: all there is of the resources it named when it comes, and then every change of them, in order.
pub fn changes(r: &Request) -> Vec<Change> {
    list(r.arg(0)).into_iter().map(|one| Change { deleted: one["type"] == "DELETED", resource: text(&one["resource"]), namespace: text(&one["namespace"]), name: text(&one["name"]), meta: one["metadata"].clone() }).collect()
}
pub struct Change {
    pub deleted: bool,
    pub resource: String,
    pub namespace: String,
    pub name: String,
    pub meta: Value,
}
impl Change {
    pub fn id(&self) -> String {
        format!("{}/{}", self.namespace, self.name)
    }
    /// The object it belongs to, where that is one of these: "default/hello".
    pub fn owner(&self, kind: &str) -> Option<String> {
        controller(&self.meta).filter(|of| of["kind"] == kind).map(|of| format!("{}/{}", self.namespace, text(&of["name"])))
    }
}

// ---- the cluster

pub fn id(one: &Value) -> String {
    format!("{}/{}", text(&one["metadata"]["namespace"]), text(&one["metadata"]["name"]))
}
pub fn get(resource: &str, id: &str) -> Result<Option<Value>> {
    let (namespace, name) = id.split_once('/').unwrap_or(("", id));
    Ok(Some(call("cluster", "get", json!([resource, namespace, name]))?).filter(|one| !one.is_null()))
}
/// `only`: `{ "namespace", "labels": { .. }, "owner": <uid> }`, each if it matters.
pub fn all(resource: &str, only: Value) -> Result<Vec<Value>> {
    Ok(list(&call("cluster", "list", json!([resource, only]))?))
}
pub fn create(resource: &str, object: Value) -> Result {
    let namespace = object["metadata"]["namespace"].clone();
    call("cluster", "create", json!([resource, namespace, object]))
}
/// Changes this very object. None: it is not there any more.
pub fn patch(resource: &str, one: &Value, to: Value) -> Result<Option<Value>> {
    patched(resource, one, to, false)
}
/// Says how it is, and nothing else.
pub fn status(resource: &str, one: &Value, to: Value) -> Result<Option<Value>> {
    patched(resource, one, json!({ "status": to }), true)
}
fn patched(resource: &str, one: &Value, to: Value, status: bool) -> Result<Option<Value>> {
    let meta = &one["metadata"];
    Ok(Some(call("cluster", "patch", json!([resource, meta["namespace"], meta["name"], to, { "uid": meta["uid"], "status": status }]))?).filter(|one| !one.is_null()))
}
pub fn delete(resource: &str, one: &Value) -> Result<()> {
    let meta = &one["metadata"];
    call("cluster", "delete", json!([resource, meta["namespace"], meta["name"], { "uid": meta["uid"] }])).map(|_| ())
}
/// For people: `kubectl describe` lists what happened to an object.
pub fn event(one: &Value, reason: &str, message: impl Into<String>, by: &str) -> Result<()> {
    call("cluster", "event", json!([one, "Normal", reason, message.into(), by])).map(|_| ())
}
pub fn warning(one: &Value, reason: &str, message: impl Into<String>, by: &str) -> Result<()> {
    call("cluster", "event", json!([one, "Warning", reason, message.into(), by])).map(|_| ())
}

// ---- what belongs to what

/// What an object says of the one that looks after it.
pub fn controller(meta: &Value) -> Option<Value> {
    list(&meta["ownerReferences"]).into_iter().find(|one| one["controller"] == true)
}
/// How what `one` looks after says so.
pub fn owned(one: &Value) -> Value {
    json!([{ "apiVersion": one["apiVersion"], "kind": one["kind"], "name": one["metadata"]["name"], "uid": one["metadata"]["uid"], "controller": true, "blockOwnerDeletion": true }])
}
/// What `one` looks after: whatever has the labels it selects by, and no other owner. One that has them and belongs to nobody
/// it takes on; one of its own that has them no longer it lets go. (So a pod is taken out of service, to look at it in peace,
/// by changing its label, and another comes in its place.)
pub fn claim(resource: &str, one: &Value) -> Result<Vec<Value>> {
    let (mut has, uid, goes) = (Vec::new(), &one["metadata"]["uid"], going(one));
    for its in all(resource, json!({ "namespace": one["metadata"]["namespace"] }))? {
        let fits = selects(&one["spec"]["selector"], &its["metadata"]["labels"]);
        match controller(&its["metadata"]) {
            Some(of) if of["uid"] == *uid && (fits || goes) => has.push(its),
            Some(of) if of["uid"] == *uid => drop(patch(resource, &its, json!({ "metadata": { "ownerReferences": null } }))?),
            None if fits && !goes && !going(&its) => has.extend(patch(resource, &its, json!({ "metadata": { "ownerReferences": owned(one) } }))?),
            _ => {}
        }
    }
    Ok(has)
}
/// Whether it was told to go.
pub fn going(one: &Value) -> bool {
    !one["metadata"]["deletionTimestamp"].is_null()
}
/// Whether a selector (`matchLabels`, `matchExpressions`) finds these labels. One that says nothing finds none.
pub fn selects(selector: &Value, labels: &Value) -> bool {
    let (exact, rules) = (selector["matchLabels"].as_object().filter(|all| !all.is_empty()), list(&selector["matchExpressions"]));
    (exact.is_some() || !rules.is_empty()) && has_all(&selector["matchLabels"], labels) && rules.iter().all(|rule| {
        let is = &labels[text(&rule["key"])];
        match rule["operator"].as_str() {
            Some("In") => list(&rule["values"]).contains(is),
            Some("NotIn") => !list(&rule["values"]).contains(is),
            Some("Exists") => !is.is_null(),
            Some("DoesNotExist") => is.is_null(),
            _ => false,
        }
    })
}
/// Whether all of these are among the labels.
pub fn has_all(these: &Value, labels: &Value) -> bool {
    these.as_object().into_iter().flatten().all(|(name, is)| labels[name] == *is)
}

// ---- how something is

pub fn condition<'a>(status: &'a Value, which: &str) -> &'a Value {
    status["conditions"].as_array().into_iter().flatten().find(|one| one["type"] == which).unwrap_or(&Value::Null)
}
/// The conditions with this one as it is now. It keeps the time since when it has been so.
pub fn with(status: &Value, which: &str, is: &str, reason: &str, message: impl Into<String>, more: Value) -> Value {
    let (had, mut all, at) = (condition(status, which), list(&status["conditions"]), json!(written(now())));
    let since = if had["status"] == is { &had["lastTransitionTime"] } else { &at };
    let mut next = json!({ "type": which, "status": is, "reason": reason, "message": message.into(), "lastTransitionTime": since });
    for (name, value) in more.as_object().into_iter().flatten() {
        next[name] = value.clone();
    }
    match all.iter_mut().find(|one| one["type"] == which) {
        Some(one) => *one = next,
        None => all.push(next),
    }
    json!(all)
}
/// Whether a pod can answer now.
pub fn ready(pod: &Value) -> bool {
    condition(&pod["status"], "Ready")["status"] == "True"
}
/// Whether a pod is over for good.
pub fn over(pod: &Value) -> bool {
    ["Succeeded", "Failed"].contains(&pod["status"]["phase"].as_str().unwrap_or(""))
}
/// What a pod says that has it bear this taint of a machine.
pub fn tolerances(pod: &Value, taint: &Value) -> Vec<Value> {
    let bears = |one: &Value| {
        let (any, same) = (one["key"].is_null() && one["operator"] == "Exists", one["key"] == taint["key"]);
        (one["effect"].is_null() || one["effect"] == taint["effect"]) && (any || same && (one["operator"] == "Exists" || text(&one["value"]) == text(&taint["value"])))
    };
    list(&pod["spec"]["tolerations"]).into_iter().filter(bears).collect()
}
/// For how many seconds a pod has been able to answer, if it can.
pub fn ready_for(pod: &Value, now: u64) -> Option<i64> {
    ready(pod).then(|| (now as i64 - dates::read(&text(&condition(&pod["status"], "Ready")["lastTransitionTime"])) as i64) / 1000)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_selector_finds_by_labels_and_by_rules_and_one_that_says_nothing_finds_none() {
        let labels = json!({ "app": "hello", "tier": "web" });
        let finds = |selector: Value| selects(&selector, &labels);
        assert!(finds(json!({ "matchLabels": { "app": "hello" } })) && !finds(json!({ "matchLabels": { "app": "other" } })));
        assert!(finds(json!({ "matchExpressions": [{ "key": "tier", "operator": "In", "values": ["web", "api"] }, { "key": "gone", "operator": "DoesNotExist" }] })));
        assert!(!finds(json!({ "matchLabels": { "app": "hello" }, "matchExpressions": [{ "key": "tier", "operator": "NotIn", "values": ["web"] }] })));
        assert!(!finds(json!({})) && !finds(Value::Null));
    }
}
