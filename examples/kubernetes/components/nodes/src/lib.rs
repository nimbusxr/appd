//! Watches whether the machines are there. Each says so every ten seconds (its lease). One that has not for forty is taken for cut
//! off or dead, and nobody can tell which: nothing new is put on it, its pods get nothing more to answer, and if it stays away for five
//! minutes others are started elsewhere, or after as long as the pod says itself. What runs on it goes on. When it is heard again, all of this is taken back.
//!
//! That something did not happen is no change, so nobody would tell: each run asks to be run again when the time would be over
//! (`again`).
use appd::*;
use kubernetes::*;
use kubernetes::event; // (and not appd's)

component!(handle);

/// What there may be something to do for.
const DUE: &str = "due-nodes";

const ME: &str = "node-controller";
/// For how many seconds a lease holds that says nothing itself.
const HOLDS: i64 = 40;
/// After how many more seconds the pods of a machine that is away are started elsewhere, if they say nothing of it.
const EVICT: i64 = 300;
const UNREACHABLE: &str = "node.kubernetes.io/unreachable";

fn handle(r: &Request) -> Result {
    match r.target() {
        ("activate", _) => register("cluster", "controller", "nodes", json!({ "resources": [NODES] }), Some("Changed")).map(|_| Value::Null),
        ("Changed", _) => note_each(DUE, changes(r).into_iter().map(|one| one.name)),
        ("Resync", _) => note_each(DUE, all(NODES, json!({}))?.iter().map(|node| text(&node["metadata"]["name"]))),
        ("Reconcile", _) => reconcile(&text(&r.arg(0)["id"])),
        (_, "note") => noted(),
        _ => unknown(r),
    }
}

fn reconcile(name: &str) -> Result {
    let Some(node) = get(NODES, name)? else {
        // Somebody took the machine out of the cluster: what was on it is started elsewhere.
        for pod in on(name)? {
            end(&pod)?;
        }
        return Ok(Value::Null);
    };
    let lease = get(LEASES, &format!("kube-node-lease/{name}"))?.unwrap_or_default();
    let (heard, holds) = (dates::read(&text(&lease["spec"]["renewTime"])).max(dates::read(&text(&node["metadata"]["creationTimestamp"]))) as i64, lease["spec"]["leaseDurationSeconds"].as_i64().unwrap_or(HOLDS));
    let silent = (now() as i64 - heard) / 1000;
    if silent < holds {
        // It is there. What it says of itself holds again as soon as it says it, which it does at once.
        if list(&node["spec"]["taints"]).iter().any(|taint| taint["key"] == UNREACHABLE) && condition(&node["status"], "Ready")["status"] == "True" {
            let others: Vec<Value> = list(&node["spec"]["taints"]).into_iter().filter(|taint| taint["key"] != UNREACHABLE).collect();
            patch(NODES, &node, json!({ "spec": { "taints": Some(others).filter(|others| !others.is_empty()) } }))?;
            event(&node, "NodeReady", format!("Node {name} status is now: NodeReady"), ME)?;
        }
        again((holds - silent) as u32)?;
        return Ok(Value::Null);
    }
    if condition(&node["status"], "Ready")["status"] != "Unknown" {
        let mut said = node["status"].clone();
        for which in ["MemoryPressure", "DiskPressure", "PIDPressure", "Ready"] {
            said["conditions"] = with(&said, which, "Unknown", "NodeStatusUnknown", "Kubelet stopped posting node status.", json!({}));
        }
        status(NODES, &node, json!({ "conditions": said["conditions"] }))?;
        let mut taints: Vec<Value> = list(&node["spec"]["taints"]).into_iter().filter(|taint| taint["key"] != UNREACHABLE).collect();
        taints.extend(["NoSchedule", "NoExecute"].map(|effect| json!({ "key": UNREACHABLE, "effect": effect, "timeAdded": dates::written(now()) })));
        patch(NODES, &node, json!({ "spec": { "taints": taints } }))?;
        event(&node, "NodeNotReady", format!("Node {name} status is now: NodeNotReady"), ME)?;
        for pod in on(name)?.iter().filter(|pod| ready(pod)) {
            status(PODS, pod, json!({ "conditions": with(&pod["status"], "Ready", "False", "NodeNotReady", "", json!({ "message": null })) }))?;
            warning(pod, "NodeNotReady", "Node is not ready", ME)?;
        }
    }
    let mut next = None;
    for pod in on(name)?.iter().filter(|pod| !going(pod)) {
        let Some(left) = stays(pod).map(|s| s - (silent - holds)) else { continue };
        if left > 0 {
            next = Some(next.unwrap_or(left).min(left));
            continue;
        }
        event(pod, "TaintManagerEviction", format!("Marking for deletion Pod {}", id(pod)), ME)?;
        delete(PODS, pod)?;
    }
    if let Some(s) = next {
        again(s as u32)?;
    }
    Ok(Value::Null)
}

/// For how many seconds a pod stays with a machine that is away: the least of what it says that applies. None: for good.
fn stays(pod: &Value) -> Option<i64> {
    let says = tolerances(pod, &json!({ "key": UNREACHABLE, "effect": "NoExecute" }));
    if says.is_empty() {
        return Some(EVICT);
    }
    says.iter().filter_map(|one| one["tolerationSeconds"].as_i64()).min()
}

fn on(name: &str) -> Result<Vec<Value>> {
    Ok(all(PODS, json!({}))?.into_iter().filter(|pod| pod["spec"]["nodeName"] == name && !over(pod)).collect())
}
/// Nobody will say that it has ended: it is gone now.
fn end(pod: &Value) -> Result<()> {
    status(PODS, pod, json!({ "phase": "Failed", "reason": "NodeLost" }))?;
    delete(PODS, pod)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pod_says_how_long_it_stays_with_a_machine_that_is_away() {
        let pod = |says: Value| json!({ "spec": { "tolerations": says } });
        assert_eq!(stays(&json!({ "spec": {} })), Some(300));
        assert_eq!(stays(&pod(json!([{ "key": "for", "operator": "Exists" }]))), Some(300));
        assert_eq!(stays(&pod(json!([{ "key": UNREACHABLE, "operator": "Exists", "effect": "NoExecute" }]))), None);
        assert_eq!(stays(&pod(json!([{ "operator": "Exists" }, { "key": UNREACHABLE, "operator": "Exists", "tolerationSeconds": 20 }]))), Some(20));
    }
}
