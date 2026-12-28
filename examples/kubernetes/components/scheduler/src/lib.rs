//! Chooses the machine a pod is to run on: one that is up, has room for what the pod asks for, and is one where it may be. Of
//! these it takes the one with the fewest pods of the same kind, and of those the one with the fewest pods. It writes the name of the
//! machine into the pod, and that machine sees that it has one more.
//!
//! All pods go through one record, one run at a time. So each choice knows of all that were made before it, and two pods never
//! get the last place.
use appd::*;
use kubernetes::*;
use kubernetes::event; // (and not appd's)

component!(handle);

/// What there may be something to do for.
const DUE: &str = "due-pods";

const ME: &str = "default-scheduler";

fn handle(r: &Request) -> Result {
    match r.target() {
        ("activate", _) => register("cluster", "controller", "scheduler", json!({ "resources": [PODS, NODES] }), Some("Changed")).map(|_| Value::Null),
        // (A pod that goes makes room, and so does a machine that comes.)
        ("Changed", _) => note(DUE, "pods").map(|_| Value::Null),
        ("Reconcile", _) => reconcile(),
        (_, "note") => noted(),
        _ => unknown(r),
    }
}

fn reconcile() -> Result {
    let mut pods = all(PODS, json!({}))?;
    let mut waiting: Vec<usize> = (0..pods.len()).filter(|n| pods[*n]["spec"]["nodeName"].is_null() && pods[*n]["spec"]["schedulerName"] == ME && !going(&pods[*n])).collect();
    if waiting.is_empty() {
        return Ok(Value::Null);
    }
    waiting.sort_by_key(|n| text(&pods[*n]["metadata"]["creationTimestamp"]));
    let nodes = all(NODES, json!({}))?;
    for n in waiting {
        let pod = pods[n].clone();
        match choose(&pod, &nodes, &pods) {
            Ok(node) => {
                let conditions = with(&pod["status"], "PodScheduled", "True", "", "", json!({ "reason": null, "message": null }));
                status(PODS, &pod, json!({ "conditions": conditions }))?;
                patch(PODS, &pod, json!({ "spec": { "nodeName": node } }))?;
                event(&pod, "Scheduled", format!("Successfully assigned {} to {node}", id(&pod)), ME)?;
                pods[n]["spec"]["nodeName"] = json!(node);
            }
            Err(why) if condition(&pod["status"], "PodScheduled")["message"] != why.as_str() => {
                status(PODS, &pod, json!({ "conditions": with(&pod["status"], "PodScheduled", "False", "Unschedulable", why.as_str(), json!({})) }))?;
                warning(&pod, "FailedScheduling", why, ME)?;
            }
            Err(_) => {}
        }
    }
    Ok(Value::Null)
}

/// The name of the machine, or why there is none.
fn choose(pod: &Value, nodes: &[Value], pods: &[Value]) -> core::result::Result<String, String> {
    let (mut fits, mut not): (Vec<(usize, usize, String)>, Vec<&str>) = (Vec::new(), Vec::new());
    let of = controller(&pod["metadata"]).map(|of| of["uid"].clone());
    for node in nodes {
        let (name, has) = (text(&node["metadata"]["name"]), &node["status"]["allocatable"]);
        let on: Vec<&Value> = pods.iter().filter(|other| other["spec"]["nodeName"] == name.as_str() && !over(other)).collect();
        let short_of = |what: &str| on.iter().map(|other| asks(other, what)).sum::<i64>() + asks(pod, what) > amount(&has[what], what);
        not.push(if condition(&node["status"], "Ready")["status"] != "True" {
            "node(s) had untolerated taint {node.kubernetes.io/not-ready: }"
        } else if node["spec"]["unschedulable"] == true {
            "node(s) were unschedulable"
        } else if !has_all(&pod["spec"]["nodeSelector"], &node["metadata"]["labels"]) {
            "node(s) didn't match Pod's node affinity/selector"
        } else if list(&node["spec"]["taints"]).iter().any(|taint| taint["effect"] != "PreferNoSchedule" && tolerances(pod, taint).is_empty()) {
            "node(s) had untolerated taint(s)"
        } else if on.len() as i64 >= amount(&has["pods"], "pods") {
            "Too many pods"
        } else if short_of("cpu") {
            "Insufficient cpu"
        } else if short_of("memory") {
            "Insufficient memory"
        } else {
            let alike = on.iter().filter(|other| of.is_some() && controller(&other["metadata"]).map(|its| its["uid"].clone()) == of).count();
            fits.push((alike, on.len(), name));
            continue;
        });
    }
    if let Some((_, _, name)) = fits.into_iter().min() {
        return Ok(name);
    }
    if nodes.is_empty() {
        return Err("no nodes available to schedule pods".into());
    }
    not.sort_unstable();
    let said: Vec<String> = not.chunk_by(|a, b| a == b).map(|alike| format!("{} {}", alike.len(), alike[0])).collect();
    Err(format!("0/{} nodes are available: {}.", nodes.len(), said.join(", ")))
}

/// What all of a pod's containers ask for.
fn asks(pod: &Value, what: &str) -> i64 {
    list(&pod["spec"]["containers"]).iter().map(|one| amount(&one["resources"]["requests"][what], what)).sum()
}
/// "250m", "2", "64Mi", as Kubernetes writes amounts: in thousandths of a processor, in bytes, or how many.
fn amount(said: &Value, of: &str) -> i64 {
    let said = text(said);
    let digits = said.find(|c: char| !c.is_ascii_digit() && c != '.').unwrap_or(said.len());
    let (n, unit) = (said[..digits].parse::<f64>().unwrap_or(0.0), &said[digits..]);
    let size = "KMGT".find(unit.get(..1).unwrap_or("-").to_uppercase().as_str()).map_or(0, |n| n as i32 + 1);
    let times = if unit == "m" { 0.001 } else if unit.ends_with('i') { 1024f64.powi(size) } else { 1000f64.powi(size) };
    (n * times * if of == "cpu" { 1000.0 } else { 1.0 }).round() as i64
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node(name: &str, more: Value) -> Value {
        let mut node = json!({ "metadata": { "name": name, "labels": { "disk": name } }, "spec": {}, "status": { "allocatable": { "cpu": "2", "memory": "1Gi", "pods": "3" }, "conditions": [{ "type": "Ready", "status": "True" }] } });
        for (part, is) in more.as_object().into_iter().flatten() {
            node[part] = is.clone();
        }
        node
    }
    fn pod(on: Option<&str>, asks: &str, of: &str) -> Value {
        json!({ "metadata": { "ownerReferences": [{ "controller": true, "uid": of }] }, "spec": { "nodeName": on, "containers": [{ "resources": { "requests": { "cpu": asks } } }] } })
    }

    #[test]
    fn pods_of_a_kind_are_spread_and_none_goes_where_there_is_no_room() {
        let nodes = [node("a", json!({})), node("b", json!({}))];
        let there = [pod(Some("a"), "100m", "hello"), pod(Some("b"), "100m", "other"), pod(Some("b"), "100m", "other")];
        assert_eq!(choose(&pod(None, "100m", "hello"), &nodes, &there).unwrap(), "b");
        assert_eq!(choose(&pod(None, "100m", "new"), &nodes, &there).unwrap(), "a");
        assert_eq!(choose(&pod(None, "1950m", "hello"), &nodes, &there[..1]).unwrap(), "b");
        assert_eq!(choose(&pod(None, "3", "hello"), &nodes, &there).unwrap_err(), "0/2 nodes are available: 2 Insufficient cpu.");
    }

    #[test]
    fn why_a_pod_can_run_nowhere_is_said_as_kubernetes_says_it() {
        let away = node("a", json!({ "status": { "conditions": [{ "type": "Ready", "status": "Unknown" }] } }));
        let shut = node("b", json!({ "spec": { "unschedulable": true } }));
        assert_eq!(choose(&pod(None, "1", "x"), &[shut.clone(), away, shut], &[]).unwrap_err(), "0/3 nodes are available: 1 node(s) had untolerated taint {node.kubernetes.io/not-ready: }, 2 node(s) were unschedulable.");
        assert_eq!(choose(&pod(None, "1", "x"), &[], &[]).unwrap_err(), "no nodes available to schedule pods");
        let tainted = [node("a", json!({ "spec": { "taints": [{ "key": "for", "value": "films", "effect": "NoSchedule" }] } }))];
        let mut one = pod(None, "1", "x");
        assert!(choose(&one, &tainted, &[]).is_err());
        one["spec"]["tolerations"] = json!([{ "key": "for", "operator": "Equal", "value": "films" }]);
        assert_eq!(choose(&one, &tainted, &[]).unwrap(), "a");
    }

    #[test]
    fn amounts() {
        assert_eq!([amount(&json!("250m"), "cpu"), amount(&json!("2"), "cpu"), amount(&json!(1), "cpu"), amount(&json!("64Mi"), "memory"), amount(&json!("2k"), "memory"), amount(&Value::Null, "cpu")], [250, 2000, 1000, 67_108_864, 2000, 0]);
    }
}
