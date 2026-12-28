//! Keeps as many pods as a replica set says: makes one where one is missing, and ends one where there is one too many. It neither
//! chooses the machine (the scheduler does) nor starts anything (the machine does).
use appd::*;
use kubernetes::*;
use kubernetes::event; // (and not appd's)
use std::cmp::Reverse;

component!(handle);

/// What there may be something to do for.
const DUE: &str = "due-replicasets";

const ME: &str = "replicaset-controller";
/// How many it makes or ends in one run. (The next comes of itself: each of them is a change.)
const AT_ONCE: usize = 50;

fn handle(r: &Request) -> Result {
    match r.target() {
        ("activate", _) => register("cluster", "controller", "replicasets", json!({ "resources": [REPLICASETS, PODS] }), Some("Changed")).map(|_| Value::Null),
        ("Changed", _) => {
            let mut concerns = Vec::new();
            for one in changes(r) {
                if one.resource == REPLICASETS {
                    concerns.push(one.id());
                } else if let Some(owner) = one.owner("ReplicaSet") {
                    concerns.push(owner);
                } else if !one.deleted && controller(&one.meta).is_none() {
                    // It belongs to nobody. Somebody may be looking for one like it.
                    let sets = all(REPLICASETS, json!({ "namespace": one.namespace }))?;
                    concerns.extend(sets.iter().filter(|set| selects(&set["spec"]["selector"], &one.meta["labels"])).map(id));
                }
            }
            note_each(DUE, concerns)
        }
        ("Resync", _) => note_each(DUE, all(REPLICASETS, json!({}))?.iter().map(id)),
        ("Reconcile", _) => reconcile(&text(&r.arg(0)["id"])),
        (_, "note") => noted(),
        _ => unknown(r),
    }
}

fn reconcile(which: &str) -> Result {
    let Some(set) = get(REPLICASETS, which)? else { return Ok(Value::Null) };
    let mut pods: Vec<Value> = claim(PODS, &set)?.into_iter().filter(|pod| !going(pod) && !over(pod)).collect();
    let (wants, has) = (int(&set["spec"]["replicas"]).max(0) as usize, pods.len());
    if !going(&set) && has < wants {
        for _ in 0..(wants - has).min(AT_ONCE) {
            let pod = create(PODS, pod(&set)).or_else(|e| warning(&set, "FailedCreate", format!("Error creating: {}", e.message), ME).and(Err(e)))?;
            event(&set, "SuccessfulCreate", format!("Created pod: {}", text(&pod["metadata"]["name"])), ME)?;
            pods.push(pod);
        }
    } else if !going(&set) && has > wants {
        least_missed_first(&mut pods, now());
        for pod in pods.drain(..(has - wants).min(AT_ONCE)) {
            delete(PODS, &pod)?;
            event(&set, "SuccessfulDelete", format!("Deleted pod: {}", text(&pod["metadata"]["name"])), ME)?;
        }
    }
    let (labels, least, at) = (&set["spec"]["template"]["metadata"]["labels"], int(&set["spec"]["minReadySeconds"]), now());
    let many = |which: &dyn Fn(&Value) -> bool| pods.iter().filter(|pod| which(pod)).count();
    status(REPLICASETS, &set, json!({
        "replicas": pods.len(),
        "fullyLabeledReplicas": many(&|pod| has_all(labels, &pod["metadata"]["labels"])),
        "readyReplicas": many(&ready),
        "availableReplicas": many(&|pod| ready_for(pod, at).is_some_and(|s| s >= least)),
        "observedGeneration": set["metadata"]["generation"],
    }))?;
    // One that is ready counts only once it has been for so long (`minReadySeconds`).
    if let Some(s) = pods.iter().filter_map(|pod| ready_for(pod, at)).filter(|s| *s < least).map(|s| least - s).min() {
        again(s.max(1) as u32)?;
    }
    Ok(Value::Null)
}

/// A pod as the set's template says.
fn pod(set: &Value) -> Value {
    let (meta, template) = (&set["metadata"], &set["spec"]["template"]);
    json!({
        "apiVersion": "v1", "kind": "Pod",
        "metadata": { "generateName": format!("{}-", text(&meta["name"])), "namespace": meta["namespace"], "labels": template["metadata"]["labels"], "annotations": template["metadata"]["annotations"], "ownerReferences": owned(set) },
        "spec": template["spec"],
    })
}

/// Which of them is missed least, as Kubernetes has it: one that runs nowhere yet, one that cannot answer, one whose annotation
/// says that it costs little, one of several on the same machine, the one that has been ready for the shortest time, the newest.
fn least_missed_first(pods: &mut [Value], now: u64) {
    let on: Vec<Value> = pods.iter().map(|pod| pod["spec"]["nodeName"].clone()).collect();
    pods.sort_by_cached_key(|pod| {
        let (node, restarts) = (&pod["spec"]["nodeName"], list(&pod["status"]["containerStatuses"]).iter().map(|one| int(&one["restartCount"])).max().unwrap_or(0));
        let phase = match pod["status"]["phase"].as_str() { Some("Running") => 2, Some("Unknown") => 1, _ => 0 };
        let cost = pod["metadata"]["annotations"]["controller.kubernetes.io/pod-deletion-cost"].as_str().and_then(|n| n.parse::<i64>().ok()).unwrap_or(0);
        (!node.is_null(), phase, ready(pod), cost, Reverse(on.iter().filter(|other| *other == node).count()), ready_for(pod, now).unwrap_or(0), Reverse(restarts), Reverse(text(&pod["metadata"]["creationTimestamp"])))
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whoever_is_missed_least_goes_first() {
        let pod = |name: &str, node: &str, phase: &str, up: Option<&str>, cost: &str| json!({ "metadata": { "name": name, "creationTimestamp": "2026-12-26T09:00:00Z", "annotations": { "controller.kubernetes.io/pod-deletion-cost": cost } },
            "spec": { "nodeName": Some(node).filter(|node| !node.is_empty()) }, "status": { "phase": phase, "conditions": [{ "type": "Ready", "status": if up.is_some() { "True" } else { "False" }, "lastTransitionTime": up }] } });
        let mut pods = vec![
            pod("alone", "b", "Running", Some("2026-12-26T09:05:00Z"), "0"), pod("dear", "a", "Running", Some("2026-12-26T09:05:00Z"), "10"), pod("one of two", "a", "Running", Some("2026-12-26T09:05:00Z"), "0"),
            pod("cannot answer", "b", "Running", None, "0"), pod("starting", "a", "Pending", None, "0"), pod("nowhere", "", "Pending", None, "0"),
        ];
        least_missed_first(&mut pods, 0);
        assert_eq!(pods.iter().map(|pod| text(&pod["metadata"]["name"])).collect::<Vec<_>>(), ["nowhere", "starting", "cannot answer", "one of two", "alone", "dear"]);
    }
}
