//! What `kubectl get` prints: the server says the columns and the cells, and `kubectl` lines them up. The words are those that a
//! real cluster prints (`printPod` and its neighbours in Kubernetes).
use crate::at;
use crate::dates::ago;
use crate::kinds::Kind;
use crate::selectors::written;
use appd::*;

/// The columns of a kind. One with a `+` before its name is only shown with `-o wide`.
fn columns(kind: &Kind) -> &'static [&'static str] {
    match kind.kind {
        "Pod" => &["Name", "Ready", "Status", "Restarts", "Age", "+IP", "+Node", "+Nominated Node", "+Readiness Gates"],
        "Deployment" => &["Name", "Ready", "Up-to-date", "Available", "Age", "+Containers", "+Images", "+Selector"],
        "ReplicaSet" => &["Name", "Desired", "Current", "Ready", "Age", "+Containers", "+Images", "+Selector"],
        "Service" => &["Name", "Type", "Cluster-IP", "External-IP", "Port(s)", "Age", "+Selector"],
        "Node" => &["Name", "Status", "Roles", "Age", "Version", "+Internal-IP", "+External-IP", "+OS-Image", "+Kernel-Version", "+Container-Runtime"],
        "Event" => &["Last Seen", "Type", "Reason", "Object", "+Subobject", "+Source", "Message", "+First Seen", "+Count", "+Name"],
        "EndpointSlice" => &["Name", "AddressType", "Ports", "Endpoints", "Age"],
        "Lease" => &["Name", "Holder", "Age"],
        _ => &["Name", "Status", "Age"],
    }
}

pub fn table(kind: &Kind, all: Vec<Value>, at: Option<&Value>, whole: bool) -> Value {
    let now = now();
    let columns: Vec<Value> = columns(kind).iter().map(|name| {
        let (name, wide) = name.strip_prefix('+').map_or((*name, false), |name| (name, true));
        json!({ "name": name, "type": "string", "format": if name == "Name" { "name" } else { "" }, "description": "", "priority": i32::from(wide) })
    }).collect();
    let rows: Vec<Value> = all.into_iter().map(|one| {
        let cells = cells(kind, &one, now);
        json!({ "cells": cells, "object": if whole { one } else { json!({ "kind": "PartialObjectMetadata", "apiVersion": "meta.k8s.io/v1", "metadata": one["metadata"] }) } })
    }).collect();
    json!({ "kind": "Table", "apiVersion": "meta.k8s.io/v1", "metadata": { "resourceVersion": at.map(text).unwrap_or_default() }, "columnDefinitions": columns, "rows": rows })
}

fn or(said: String, none: &str) -> String {
    if said.is_empty() { none.into() } else { said }
}
fn names(all: impl IntoIterator<Item = String>) -> String {
    all.into_iter().collect::<Vec<_>>().join(",")
}

fn cells(kind: &Kind, one: &Value, now: u64) -> Vec<String> {
    let (spec, status) = (&one["spec"], &one["status"]);
    let (name, age) = (text(&one["metadata"]["name"]), ago(now, &text(&one["metadata"]["creationTimestamp"])));
    let n = |v: &Value| int(v).to_string();
    let of = |spec: &Value, what: &str| names(list(&spec["containers"]).iter().map(|c| text(&c[what])));
    match kind.kind {
        "Pod" => {
            let (ready, status, restarts) = pod(one, now);
            vec![name, ready, status, restarts, age, or(text(at(one, "status.podIP")), "<none>"), or(text(&spec["nodeName"]), "<none>"), or(text(at(one, "status.nominatedNodeName")), "<none>"), "<none>".into()]
        }
        "Deployment" | "ReplicaSet" => {
            let of = [of(&spec["template"]["spec"], "name"), of(&spec["template"]["spec"], "image"), written(&spec["selector"])];
            let mut all = if kind.kind == "Deployment" {
                vec![name, format!("{}/{}", n(&status["readyReplicas"]), n(&spec["replicas"])), n(&status["updatedReplicas"]), n(&status["availableReplicas"]), age]
            } else {
                vec![name, n(&spec["replicas"]), n(&status["replicas"]), n(&status["readyReplicas"]), age]
            };
            all.extend(of);
            all
        }
        "Service" => {
            let outside: Vec<String> = list(at(one, "status.loadBalancer.ingress")).iter().map(|one| or(text(&one["ip"]), &text(&one["hostname"]))).chain(list(&spec["externalIPs"]).iter().map(text)).collect();
            let outside = match (text(&spec["type"]).as_str(), outside.is_empty()) {
                ("ExternalName", _) => text(&spec["externalName"]),
                (_, false) => names(outside),
                ("LoadBalancer", _) => "<pending>".into(),
                _ => "<none>".into(),
            };
            let ports = names(list(&spec["ports"]).iter().map(|port| {
                let node = if port["nodePort"].is_null() { String::new() } else { format!(":{}", port["nodePort"]) };
                format!("{}{node}/{}", port["port"], text(&port["protocol"]))
            }));
            let selector = names(spec["selector"].as_object().into_iter().flatten().map(|(name, is)| format!("{name}={}", text(is))));
            vec![name, text(&spec["type"]), or(text(&spec["clusterIP"]), "<none>"), outside, or(ports, "<none>"), age, or(selector, "<none>")]
        }
        "Node" => {
            let ready = list(&status["conditions"]).iter().find(|one| one["type"] == "Ready").map_or("Unknown", |one| if one["status"] == "True" { "Ready" } else { "NotReady" });
            let state = format!("{ready}{}", if spec["unschedulable"] == true { ",SchedulingDisabled" } else { "" });
            let roles = names(one["metadata"]["labels"].as_object().into_iter().flatten().filter_map(|(name, _)| name.strip_prefix("node-role.kubernetes.io/")).map(str::to_string));
            let address = |kind: &str| list(&status["addresses"]).iter().find(|one| one["type"] == kind).map_or("<none>".into(), |one| text(&one["address"]));
            let info = |what: &str| or(text(&status["nodeInfo"][what]), "<unknown>");
            vec![name, state, or(roles, "<none>"), age, info("kubeletVersion"), address("InternalIP"), address("ExternalIP"), info("osImage"), info("kernelVersion"), info("containerRuntimeVersion")]
        }
        "Event" => {
            let (about, source) = (&one["involvedObject"], or(text(at(one, "source.component")), &text(&one["reportingComponent"])));
            let made = text(&one["metadata"]["creationTimestamp"]);
            let time = |what: &str| ago(now, &or(text(&one[what]), &or(text(&one["eventTime"]), &made)));
            let host = text(at(one, "source.host"));
            let source = if host.is_empty() { source } else { format!("{source}, {host}") };
            let object = format!("{}/{}", text(&about["kind"]).to_lowercase(), text(&about["name"]));
            vec![time("lastTimestamp"), text(&one["type"]), text(&one["reason"]), object, text(&about["fieldPath"]), source, text(&one["message"]).trim().into(), time("firstTimestamp"), int(&one["count"]).max(1).to_string(), name]
        }
        "EndpointSlice" => {
            let ports = names(list(&one["ports"]).iter().map(|port| text(&port["port"])));
            let ends: Vec<String> = list(&one["endpoints"]).iter().flat_map(|one| list(&one["addresses"])).map(|one| text(&one)).collect();
            let more = if ends.len() > 3 { format!(" + {} more...", ends.len() - 3) } else { String::new() };
            vec![name, text(&one["addressType"]), or(ports, "<unset>"), or(names(ends.into_iter().take(3)), "<unset>") + &more, age]
        }
        "Lease" => vec![name, text(&spec["holderIdentity"]), age],
        _ => vec![name, text(&status["phase"]), age],
    }
}

/// How many of its containers are ready, how it is, and how often they were started again.
fn pod(one: &Value, now: u64) -> (String, String, String) {
    let (status, all, gone) = (&one["status"], list(&one["spec"]["containers"]).len(), !one["metadata"]["deletionTimestamp"].is_null());
    let mut reason = or(text(&status["reason"]), &or(text(&status["phase"]), "Unknown"));
    if list(&status["conditions"]).iter().any(|one| one["type"] == "PodScheduled" && one["reason"] == "SchedulingGated") {
        reason = "SchedulingGated".into();
    }
    let ended = |ended: &Value| match (text(&ended["reason"]), int(&ended["signal"])) {
        (reason, _) if !reason.is_empty() => reason,
        (_, 0) => format!("ExitCode:{}", int(&ended["exitCode"])),
        (_, signal) => format!("Signal:{signal}"),
    };
    let (mut starting, mut restarts, mut last) = (false, 0, String::new());
    let mut again = |one: &Value| {
        restarts += int(&one["restartCount"]);
        last = text(at(one, "lastState.terminated.finishedAt")).max(last.clone());
    };
    // Those that have to be over before the others begin.
    let first = list(&status["initContainerStatuses"]);
    for (n, one) in first.iter().enumerate() {
        again(one);
        let (waiting, over) = (text(at(one, "state.waiting.reason")), &one["state"]["terminated"]);
        if over.is_object() && int(&over["exitCode"]) == 0 {
            continue;
        }
        reason = if over.is_object() { format!("Init:{}", ended(over)) } else if !waiting.is_empty() && waiting != "PodInitializing" { format!("Init:{waiting}") } else { format!("Init:{n}/{}", list(&one["spec"]["initContainers"]).len().max(first.len())) };
        starting = true;
        break;
    }
    let mut ready = 0;
    if !starting {
        let mut runs = false;
        for one in list(&status["containerStatuses"]).iter().rev() {
            again(one);
            let (waiting, over) = (text(at(one, "state.waiting.reason")), &one["state"]["terminated"]);
            if !waiting.is_empty() {
                reason = waiting;
            } else if over.is_object() {
                reason = ended(over);
            } else if one["ready"] == true && one["state"]["running"].is_object() {
                runs = true;
                ready += 1;
            }
        }
        if reason == "Completed" && runs {
            reason = if list(&status["conditions"]).iter().any(|one| one["type"] == "Ready" && one["status"] == "True") { "Running" } else { "NotReady" }.into();
        }
    }
    if gone && status["reason"] == "NodeLost" {
        reason = "Unknown".into();
    } else if gone && !["Succeeded", "Failed"].contains(&status["phase"].as_str().unwrap_or("")) {
        reason = "Terminating".into();
    }
    let restarts = if restarts != 0 && !last.is_empty() { format!("{restarts} ({} ago)", ago(now, &last)) } else { restarts.to_string() };
    (format!("{ready}/{all}"), reason, restarts)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pod_is_as_its_containers_are() {
        let now = crate::dates::read("2026-12-26T10:00:00Z");
        let of = |phase: &str, containers: Value, gone: bool| pod(&json!({ "metadata": { "deletionTimestamp": if gone { json!("2026-12-26T10:00:30Z") } else { Value::Null } }, "spec": { "containers": [{}, {}] }, "status": { "phase": phase, "containerStatuses": containers } }), now);
        let is = |ready: &str, status: &str, restarts: &str| (ready.to_string(), status.to_string(), restarts.to_string());
        let runs = json!({ "ready": true, "restartCount": 0, "state": { "running": {} } });
        assert_eq!(of("Pending", Value::Null, false), is("0/2", "Pending", "0"));
        assert_eq!(of("Pending", json!([{ "state": { "waiting": { "reason": "ContainerCreating" } } }]), false), is("0/2", "ContainerCreating", "0"));
        assert_eq!(of("Running", json!([runs, { "ready": false, "restartCount": 3, "state": { "waiting": { "reason": "CrashLoopBackOff" } }, "lastState": { "terminated": { "finishedAt": "2026-12-26T09:59:55Z" } } }]), false), is("1/2", "CrashLoopBackOff", "3 (5s ago)"));
        assert_eq!(of("Failed", json!([{ "state": { "terminated": { "exitCode": 3 } } }]), false), is("0/2", "ExitCode:3", "0"));
        assert_eq!(of("Running", json!([{ "state": { "terminated": { "reason": "Completed" } } }, runs]), false), is("1/2", "NotReady", "0"));
        assert_eq!(of("Running", json!([runs, runs]), true), is("2/2", "Terminating", "0"));
    }
}
