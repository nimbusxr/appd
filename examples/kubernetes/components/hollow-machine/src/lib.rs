//! A machine that only says that it runs something. It says of each of its pods what a machine says: that it runs, a second later that
//! it can answer, and when it was told to end, that it has. But no program is started, and nobody answers. Everything else in
//! the cluster cannot tell the difference: so it can be tested, and tried, where there is no Docker. (Kubernetes tests itself in this way,
//! with the hollow nodes of kubemark and with KWOK.)
//!
//! Installed once for each machine, which has the name it is installed under. What becomes of a container is in the tag of its image:
//! `hello:crashes` ends with an error before it can answer, `hello:ends` ends as one does that is done, and any other stays.
//!
//! Configuration: `cpu` ("4"), `memory` ("8Gi") and `pods` (110) are what it has room for, `lease` (40) for how many seconds it counts as
//! there after it was heard. To have it fall silent, take it out of the composition.
use appd::*;
use kubernetes::*;
use kubernetes::event; // (and not appd's)

component!(handle);

const ME: &str = "kubelet";
/// How long a container takes until it can answer, or ends.
const MOMENT_MS: u64 = 1000;
/// One that ended is started again at once, the next time after so many seconds, then after twice as many, up to the most.
const FIRST_S: u64 = 10;
const MOST_S: u64 = 300;

/// What there may be something to do for: its own, for each machine. That is a pod, or the machine itself, by its name.
fn due() -> String {
    format!("due-{}", installed_as())
}

fn handle(r: &Request) -> Result {
    match r.target() {
        ("activate", _) => register("cluster", "controller", &installed_as(), json!({ "resources": [PODS] }), Some("Changed")).map(|_| Value::Null),
        ("Changed", _) => note_each(&due(), changes(r).iter().filter(|one| !one.deleted).map(Change::id)),
        ("Here", _) => here(),
        ("Reconcile", _) => reconcile(&text(&r.arg(0)["id"])),
        (_, "note") => noted(),
        _ => unknown(r),
    }
}

/// Says that it is there. Nothing has to change for that, so it is run every so often (`every`).
fn here() -> Result {
    let (me, config) = (installed_as(), config());
    let or = |what: &str, usual: &str| if config[what].is_null() { usual.to_string() } else { text(&config[what]) };
    let has = json!({ "cpu": or("cpu", "4"), "memory": or("memory", "8Gi"), "pods": or("pods", "110") });
    let well = |was: &Value| {
        let mut is = json!({
            "capacity": has, "allocatable": has, "addresses": [{ "type": "Hostname", "address": me }], "conditions": was["conditions"],
            "nodeInfo": { "kubeletVersion": "v1.36-hollow", "containerRuntimeVersion": "none://", "osImage": "none", "kernelVersion": "none", "operatingSystem": "linux", "architecture": "wasm" },
        });
        for (which, so, reason) in [("MemoryPressure", "False", "KubeletHasSufficientMemory"), ("DiskPressure", "False", "KubeletHasNoDiskPressure"), ("PIDPressure", "False", "KubeletHasSufficientPID"), ("Ready", "True", "KubeletReady")] {
            is["conditions"] = with(&is, which, so, reason, "it only says that it runs something", json!({ "lastHeartbeatTime": dates::written(now()) }));
        }
        is
    };
    match get(NODES, &me)? {
        None => drop(create(NODES, json!({ "apiVersion": "v1", "kind": "Node", "metadata": { "name": me, "labels": { "kubernetes.io/hostname": me } }, "spec": {}, "status": well(&Value::Null) }))?),
        Some(node) if condition(&node["status"], "Ready")["status"] != "True" || node["status"]["allocatable"] != has => drop(status(NODES, &node, well(&node["status"]))?),
        Some(_) => {}
    }
    let spec = json!({ "holderIdentity": me, "leaseDurationSeconds": config["lease"].as_i64().unwrap_or(40), "renewTime": dates::written(now()).replace('Z', ".000000Z") });
    match get(LEASES, &format!("kube-node-lease/{me}"))? {
        None => drop(create(LEASES, json!({ "apiVersion": "coordination.k8s.io/v1", "kind": "Lease", "metadata": { "name": me, "namespace": "kube-node-lease" }, "spec": spec }))?),
        Some(lease) => drop(patch(LEASES, &lease, json!({ "spec": spec }))?),
    }
    // While it was not there, somebody may have said of its pods that they cannot answer, or have told one to end.
    let at = now();
    note_each(&due(), all(PODS, json!({}))?.iter().filter(|pod| pod["spec"]["nodeName"] == me.as_str() && (going(pod) || !over(pod) && says(pod, at).0.is_some())).map(id))
}

fn reconcile(which: &str) -> Result {
    let me = installed_as();
    let unknown = || get(NODES, &me).map(|node| node.is_none());
    if which == me {
        return if unknown()? { here() } else { Ok(Value::Null) };
    }
    let Some(pod) = get(PODS, which)? else { return Ok(Value::Null) };
    if pod["spec"]["nodeName"] != me {
        // There is no place for it, and maybe nobody knows of this machine yet: it says so now, and not when its turn comes.
        // (Once, however many pods wait.)
        if pod["spec"]["nodeName"].is_null() && condition(&pod["status"], "PodScheduled")["status"] == "False" && unknown()? {
            note(&due(), &me)?;
        }
        return Ok(Value::Null);
    }
    let at = now();
    if going(&pod) {
        if !over(&pod) {
            for one in list(&pod["spec"]["containers"]) {
                event(&pod, "Killing", format!("Stopping container {}", text(&one["name"])), ME)?;
            }
            status(PODS, &pod, ended(&pod, at))?;
        }
        // One that is over is gone as soon as it is deleted.
        return delete(PODS, &pod).map(|_| Value::Null);
    }
    if over(&pod) {
        return Ok(Value::Null);
    }
    let (next, more) = says(&pod, at);
    if let Some(next) = next {
        for one in list(&next["containerStatuses"]) {
            let (name, was) = (text(&one["name"]), of(&pod, &one["name"]));
            if one["state"]["running"].is_object() && one["state"] != was["state"] {
                event(&pod, "Started", format!("Started container {name}"), ME)?;
            } else if one["state"]["waiting"].is_object() && one["state"] != was["state"] {
                let meta = &pod["metadata"];
                warning(&pod, "BackOff", format!("Back-off restarting failed container {name} in pod {}_{}({})", text(&meta["name"]), text(&meta["namespace"]), text(&meta["uid"])), ME)?;
            }
        }
        status(PODS, &pod, next)?;
    }
    if let Some(ms) = more {
        again(ms.div_ceil(1000).max(1) as u32)?;
    }
    Ok(Value::Null)
}

/// What was said last of a container.
fn of<'a>(pod: &'a Value, name: &Value) -> &'a Value {
    pod["status"]["containerStatuses"].as_array().into_iter().flatten().find(|one| one["name"] == *name).unwrap_or(&Value::Null)
}

/// What is to be said of a pod now, if that is something else than what is said of it; and in how many milliseconds it is to be looked at again.
fn says(pod: &Value, at: u64) -> (Option<Value>, Option<u64>) {
    let (spec, was) = (&pod["spec"], &pod["status"]);
    let (all, more): (Vec<Value>, Vec<Option<u64>>) = list(&spec["containers"]).iter().map(|one| container(one, of(pod, &one["name"]), &text(&spec["restartPolicy"]), at)).unzip();
    let ends: Vec<&Value> = all.iter().map(|one| &one["state"]["terminated"]).filter(|end| !end.is_null()).collect();
    let phase = if ends.len() < all.len() { "Running" } else if ends.iter().all(|end| end["exitCode"] == 0) { "Succeeded" } else { "Failed" };
    let next = json!({ "phase": phase, "startTime": if was["startTime"].is_null() { json!(dates::written(at)) } else { was["startTime"].clone() }, "podIP": address(pod), "podIPs": [{ "ip": address(pod) }], "conditions": conditions(was, &all, at), "containerStatuses": all });
    let same = next.as_object().into_iter().flatten().all(|(name, is)| was[name] == *is);
    (Some(next).filter(|_| !same), more.into_iter().flatten().min())
}
/// What is said last of one that was told to end.
fn ended(pod: &Value, at: u64) -> Value {
    let all: Vec<Value> = list(&pod["status"]["containerStatuses"]).into_iter().map(|mut one| {
        if one["state"]["running"].is_object() {
            one["state"] = json!({ "terminated": { "exitCode": 0, "reason": "Completed", "startedAt": one["state"]["running"]["startedAt"], "finishedAt": dates::written(at) } });
        }
        one["ready"] = json!(false);
        one["started"] = json!(false);
        one
    }).collect();
    json!({ "phase": "Succeeded", "conditions": conditions(&pod["status"], &all, at), "containerStatuses": all })
}
fn conditions(was: &Value, all: &[Value], at: u64) -> Value {
    let unready: Vec<String> = all.iter().filter(|one| one["ready"] != true).map(|one| text(&one["name"])).collect();
    let can = !all.is_empty() && unready.is_empty();
    let mut next: Vec<Value> = list(&was["conditions"]).into_iter().filter(|one| one["type"] == "PodScheduled").collect();
    for (which, is) in [("Initialized", true), ("ContainersReady", can), ("Ready", can)] {
        let (had, is) = (condition(was, which), if is { "True" } else { "False" });
        let since = if had["status"] == is { had["lastTransitionTime"].clone() } else { json!(dates::written(at)) };
        next.push(if is == "True" { json!({ "type": which, "status": is, "lastTransitionTime": since }) } else {
            json!({ "type": which, "status": is, "lastTransitionTime": since, "reason": "ContainersNotReady", "message": format!("containers with unready status: [{}]", unready.join(" ")) })
        });
    }
    json!(next)
}
/// An address that nobody listens at, and that no other pod is likely to have.
fn address(pod: &Value) -> String {
    let n = text(&pod["metadata"]["uid"]).bytes().fold(0x811c_9dc5_u32, |h, b| (h ^ u32::from(b)).wrapping_mul(0x0100_0193));
    format!("10.{}.{}.{}", 128 + (n >> 16 & 127), n >> 8 & 255, n & 255)
}

/// With what a container ends, if it does.
fn exit(image: &str) -> Option<i64> {
    match image.rsplit_once(':') {
        Some((_, "ends")) => Some(0),
        Some((_, "crashes")) => Some(1),
        _ => None,
    }
}
/// How long one waits that ended after it was started again so many times.
fn wait_ms(restarts: i64) -> u64 {
    if restarts == 0 { 0 } else { (FIRST_S << (restarts - 1).min(8)).min(MOST_S) * 1000 }
}
/// What is to be said of a container that was so (`was`), and in how many milliseconds it is another thing.
fn container(one: &Value, was: &Value, policy: &str, at: u64) -> (Value, Option<u64>) {
    let (image, restarts, written) = (text(&one["image"]), int(&was["restartCount"]), dates::written(at));
    let is = |restarts: i64, ready: bool, state: Value, last: &Value| json!({ "name": one["name"], "image": image, "imageID": "", "restartCount": restarts, "ready": ready, "started": state["running"].is_object(), "state": state, "lastState": if last.is_null() { json!({}) } else { json!({ "terminated": last }) } });
    let runs = |restarts: i64, last: &Value| (is(restarts, false, json!({ "running": { "startedAt": written } }), last), Some(MOMENT_MS));
    let (state, last) = (&was["state"], &was["lastState"]["terminated"]);
    if state["terminated"].is_object() {
        return (was.clone(), None);
    }
    if state["waiting"].is_object() && last.is_object() {
        let until = dates::read(&text(&last["finishedAt"])) + wait_ms(restarts);
        return if at < until { (was.clone(), Some(until - at)) } else { runs(restarts + 1, last) };
    }
    let Some(since) = state["running"]["startedAt"].as_str() else { return runs(0, &Value::Null) };
    let until = dates::read(since) + MOMENT_MS;
    if at < until {
        return (was.clone(), Some(until - at));
    }
    let Some(code) = exit(&image) else { return (is(restarts, true, state.clone(), last), None) };
    let end = json!({ "exitCode": code, "reason": if code == 0 { "Completed" } else { "Error" }, "startedAt": since, "finishedAt": written });
    match (policy, wait_ms(restarts)) {
        ("Never", _) => (is(restarts, false, json!({ "terminated": end }), last), None),
        ("OnFailure", _) if code == 0 => (is(restarts, false, json!({ "terminated": end }), last), None),
        (_, 0) => runs(restarts + 1, &end),
        (_, wait) => (is(restarts, false, json!({ "waiting": { "reason": "CrashLoopBackOff", "message": format!("back-off {}s restarting failed container={}", wait / 1000, text(&one["name"])) } }), &end), Some(wait)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 2026-12-26T09:00:00Z
    const NINE: u64 = 1_798_275_600_000;

    /// What is said of a pod as time goes by: at each of these milliseconds after nine.
    fn seen(image: &str, policy: &str, at: &[u64]) -> Vec<(String, String, i64, Option<u64>)> {
        let mut pod = json!({ "metadata": { "uid": "1" }, "spec": { "restartPolicy": policy, "containers": [{ "name": "hello", "image": image }] }, "status": { "phase": "Pending", "conditions": [{ "type": "PodScheduled", "status": "True" }] } });
        at.iter().map(|ms| {
            let (next, more) = says(&pod, NINE + ms);
            for (name, is) in next.iter().flat_map(|next| next.as_object()).flatten() {
                pod["status"][name] = is.clone();
            }
            let one = of(&pod, &json!("hello"));
            let how = one["state"].as_object().and_then(|state| state.iter().next()).map(|(name, is)| if name == "running" { if ready(&pod) { "ready".into() } else { name.clone() } } else { text(&is["reason"]) }).unwrap_or_default();
            (text(&pod["status"]["phase"]), how, int(&one["restartCount"]), more)
        }).collect()
    }
    fn said(phase: &str, how: &str, restarts: i64, more: Option<u64>) -> (String, String, i64, Option<u64>) {
        (phase.into(), how.into(), restarts, more)
    }

    #[test]
    fn a_pod_runs_and_can_answer_a_moment_later_and_then_nothing_is_said_any_more() {
        assert_eq!(seen("hello:1", "Always", &[0, 400, 1000, 60_000]), [said("Running", "running", 0, Some(1000)), said("Running", "running", 0, Some(600)), said("Running", "ready", 0, None), said("Running", "ready", 0, None)]);
    }

    #[test]
    fn one_that_crashes_is_started_again_at_once_and_then_later_and_later() {
        assert_eq!(seen("hello:crashes", "Always", &[0, 1000, 2000, 5000, 12_000, 13_000, 33_000]), [
            said("Running", "running", 0, Some(1000)), said("Running", "running", 1, Some(1000)), said("Running", "CrashLoopBackOff", 1, Some(10_000)), said("Running", "CrashLoopBackOff", 1, Some(7000)),
            said("Running", "running", 2, Some(1000)), said("Running", "CrashLoopBackOff", 2, Some(20_000)), said("Running", "running", 3, Some(1000)),
        ]);
        assert_eq!([0, 1, 2, 5, 6, 60].map(wait_ms), [0, 10_000, 20_000, 160_000, 300_000, 300_000]);
    }

    #[test]
    fn one_that_is_not_to_be_started_again_is_over() {
        assert_eq!(seen("hello:ends", "Never", &[0, 1000, 9000])[1..], [said("Succeeded", "Completed", 0, None), said("Succeeded", "Completed", 0, None)]);
        assert_eq!(seen("hello:ends", "OnFailure", &[0, 1000])[1], said("Succeeded", "Completed", 0, None));
        assert_eq!(seen("hello:crashes", "Never", &[0, 1000])[1], said("Failed", "Error", 0, None));
        assert_eq!(seen("hello:crashes", "OnFailure", &[0, 1000])[1], said("Running", "running", 1, Some(1000)));
    }

    #[test]
    fn that_it_can_answer_is_said_again_where_somebody_said_otherwise() {
        let mut pod = json!({ "metadata": { "uid": "1" }, "spec": { "restartPolicy": "Always", "containers": [{ "name": "hello", "image": "hello:1" }] }, "status": {} });
        for ms in [0, 1000] {
            pod["status"] = says(&pod, NINE + ms).0.unwrap();
        }
        assert!(says(&pod, NINE + 60_000).0.is_none());
        pod["status"]["conditions"][2] = json!({ "type": "Ready", "status": "False", "reason": "NodeNotReady" });
        let next = says(&pod, NINE + 60_000).0.unwrap();
        assert_eq!((condition(&next, "Ready")["status"].as_str(), condition(&next, "Ready")["lastTransitionTime"].as_str()), (Some("True"), Some("2026-12-26T09:01:00Z")));
        assert_eq!(condition(&ended(&pod, NINE), "Ready")["status"], "False");
    }
}
