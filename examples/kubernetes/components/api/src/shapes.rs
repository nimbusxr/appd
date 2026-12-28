//! What is in a resource: which fields there are and of what type, what is filled in where nothing is said, and what is refused.
//! All three as Kubernetes has them, for as much of it as is done here.
use crate::kinds::Kind;
use crate::patches::merge;
use crate::refusals::Cause;
use crate::selectors::{written, Only};
use appd::*;
use std::sync::OnceLock;

/// The fields of each kind. "any": it is kept as it is said, and nobody here looks into it. "micros": a time to the millionth of a
/// second. A name with a capital is another entry of this table; a list of one is a list of such.
const FIELDS: &str = r#"{
  "Namespace": { "metadata": "Meta", "spec": "any", "status": "any" },
  "Node": { "metadata": "Meta", "spec": { "unschedulable": "bool", "podCIDR": "text", "podCIDRs": ["text"], "providerID": "text", "taints": ["any"], "externalID": "text", "configSource": "any" }, "status": "any" },
  "Pod": { "metadata": "Meta", "spec": "PodSpec", "status": "any" },
  "Deployment": { "metadata": "Meta", "spec": {
    "replicas": "int", "selector": "Selector", "template": "Template", "minReadySeconds": "int", "revisionHistoryLimit": "int", "paused": "bool", "progressDeadlineSeconds": "int",
    "strategy": { "type": "text", "rollingUpdate": { "maxSurge": "either", "maxUnavailable": "either" } } }, "status": "any" },
  "ReplicaSet": { "metadata": "Meta", "spec": { "replicas": "int", "selector": "Selector", "template": "Template", "minReadySeconds": "int" }, "status": "any" },
  "Service": { "metadata": "Meta", "spec": {
    "type": "text", "selector": "words", "clusterIP": "text", "clusterIPs": ["text"], "externalIPs": ["text"], "externalName": "text", "loadBalancerIP": "text", "loadBalancerClass": "text", "loadBalancerSourceRanges": ["text"],
    "ports": [{ "name": "text", "port": "int", "targetPort": "either", "nodePort": "int", "protocol": "text", "appProtocol": "text" }],
    "sessionAffinity": "text", "sessionAffinityConfig": "any", "externalTrafficPolicy": "text", "internalTrafficPolicy": "text", "ipFamilies": ["text"], "ipFamilyPolicy": "text", "allocateLoadBalancerNodePorts": "bool",
    "publishNotReadyAddresses": "bool", "healthCheckNodePort": "int", "trafficDistribution": "text" }, "status": "any" },
  "Event": { "metadata": "Meta", "involvedObject": "map", "reason": "text", "message": "text", "type": "text", "count": "int", "source": "map", "firstTimestamp": "text", "lastTimestamp": "text", "eventTime": "micros", "action": "text", "related": "any", "series": "any", "reportingComponent": "text", "reportingInstance": "text" },
  "EndpointSlice": { "metadata": "Meta", "addressType": "text", "endpoints": ["any"], "ports": ["any"] },
  "Lease": { "metadata": "Meta", "spec": { "holderIdentity": "text", "leaseDurationSeconds": "int", "acquireTime": "micros", "renewTime": "micros", "leaseTransitions": "int", "preferredHolder": "text", "strategy": "text" } },
  "Meta": { "name": "text", "generateName": "text", "namespace": "text", "labels": "words", "annotations": "words", "ownerReferences": ["map"], "finalizers": ["text"], "uid": "text", "resourceVersion": "text", "generation": "int", "creationTimestamp": "text", "deletionTimestamp": "text", "deletionGracePeriodSeconds": "int", "managedFields": "any", "selfLink": "text" },
  "Selector": { "matchLabels": "words", "matchExpressions": [{ "key": "text", "operator": "text", "values": ["text"] }] },
  "Template": { "metadata": "Meta", "spec": "PodSpec" },
  "PodSpec": {
    "containers": ["Container"], "initContainers": ["Container"], "ephemeralContainers": ["any"], "volumes": ["map"], "nodeName": "text", "nodeSelector": "words", "restartPolicy": "text", "terminationGracePeriodSeconds": "int", "activeDeadlineSeconds": "int",
    "dnsPolicy": "text", "dnsConfig": "any", "serviceAccountName": "text", "serviceAccount": "text", "automountServiceAccountToken": "bool", "hostNetwork": "bool", "hostPID": "bool", "hostIPC": "bool", "hostUsers": "bool", "shareProcessNamespace": "bool",
    "securityContext": "any", "imagePullSecrets": ["any"], "hostname": "text", "subdomain": "text", "setHostnameAsFQDN": "bool", "hostAliases": ["any"], "affinity": "any", "schedulerName": "text", "tolerations": ["any"], "priorityClassName": "text", "priority": "int", "preemptionPolicy": "text",
    "readinessGates": ["any"], "runtimeClassName": "text", "enableServiceLinks": "bool", "overhead": "any", "topologySpreadConstraints": ["any"], "os": "any", "schedulingGates": ["any"], "resourceClaims": ["any"], "resources": "any" },
  "Container": {
    "name": "text", "image": "text", "command": ["text"], "args": ["text"], "workingDir": "text", "ports": [{ "name": "text", "containerPort": "int", "hostPort": "int", "hostIP": "text", "protocol": "text" }],
    "env": [{ "name": "text", "value": "text", "valueFrom": "any" }], "envFrom": ["any"], "resources": "any", "resizePolicy": "any", "restartPolicy": "text", "volumeMounts": ["any"], "volumeDevices": ["any"],
    "livenessProbe": "Probe", "readinessProbe": "Probe", "startupProbe": "Probe", "lifecycle": "any", "terminationMessagePath": "text", "terminationMessagePolicy": "text", "imagePullPolicy": "text", "securityContext": "any", "stdin": "bool", "stdinOnce": "bool", "tty": "bool" },
  "Probe": { "httpGet": { "path": "text", "port": "either", "host": "text", "scheme": "text", "httpHeaders": ["any"] }, "tcpSocket": { "port": "either", "host": "text" }, "exec": { "command": ["text"] }, "grpc": "any",
    "initialDelaySeconds": "int", "timeoutSeconds": "int", "periodSeconds": "int", "successThreshold": "int", "failureThreshold": "int", "terminationGracePeriodSeconds": "int" }
}"#;

fn table() -> &'static Value {
    static TABLE: OnceLock<Value> = OnceLock::new();
    TABLE.get_or_init(|| parse(FIELDS))
}

/// Which fields of an object there are not (they are taken out), and which are of another type than they have to be.
#[derive(Default)]
pub struct Strange {
    pub unknown: Vec<String>,
    pub mistaken: Vec<String>,
}
pub fn strange(kind: &Kind, object: &mut Value) -> Strange {
    let mut found = Strange::default();
    if let Value::Object(all) = object {
        all.retain(|name, one| ["apiVersion", "kind"].contains(&name.as_str()) || there_is(&table()[kind.kind][name], one, name, &mut found));
    }
    found
}
fn there_is(shape: &Value, value: &mut Value, path: &str, found: &mut Strange) -> bool {
    if shape.is_null() {
        found.unknown.push(path.into());
    } else {
        look(shape, value, path, found);
    }
    !shape.is_null()
}
fn look(shape: &Value, value: &mut Value, path: &str, found: &mut Strange) {
    let mut wrong = |a: &str| found.mistaken.push(format!("{path} has to be {a}, and is {value}"));
    match shape {
        _ if value.is_null() => {}
        Value::String(name) => match (name.as_str(), &*value) {
            ("any", _) | ("text", Value::String(_)) | ("bool", Value::Bool(_)) | ("map", Value::Object(_)) | ("either", Value::String(_)) => {}
            ("int" | "either", n) if n.is_i64() => {}
            ("words", Value::Object(all)) if all.values().all(Value::is_string) => {}
            ("micros", Value::String(said)) if said.split_once('.').is_some_and(|(_, end)| end.len() == 7 && end.ends_with('Z')) => {}
            ("text", _) => wrong("text"),
            ("bool", _) => wrong("true or false"),
            ("map", _) => wrong("a map"),
            ("words", _) => wrong("a map of texts"),
            ("int", _) => wrong("a whole number"),
            ("either", _) => wrong("a whole number or text"),
            ("micros", _) => wrong("a time like 2026-12-26T01:02:03.000000Z"),
            _ => look(&table()[name], value, path, found),
        },
        Value::Array(of) => match value {
            Value::Array(all) => all.iter_mut().enumerate().for_each(|(n, one)| look(&of[0], one, &format!("{path}[{n}]"), found)),
            _ => wrong("a list"),
        },
        shape => match value {
            Value::Object(all) => all.retain(|name, one| there_is(&shape[name], one, &format!("{path}.{name}"), found)),
            _ => wrong("a map"),
        },
    }
}

// ---- what is filled in

/// `into`, with what `usual` says where it says nothing.
fn usually(into: &mut Value, usual: Value) {
    let said = into.take();
    *into = if said.is_null() { usual } else { merge(usual, &said) };
}

/// Every element of a list in it, where there is one.
fn each<'a>(of: &'a mut Value, name: &str) -> impl Iterator<Item = &'a mut Value> {
    of.get_mut(name).and_then(Value::as_array_mut).into_iter().flatten()
}

/// Fills in what is not said. The object has the shape it has to have.
pub fn fill(kind: &Kind, one: &mut Value) {
    let empty = json!({});
    match kind.kind {
        "Pod" => pod(&mut one["spec"]),
        "Deployment" | "ReplicaSet" => {
            usually(&mut one["spec"], json!({ "replicas": 1, "template": { "spec": {} } }));
            pod(&mut one["spec"]["template"]["spec"]);
            if kind.kind == "Deployment" {
                usually(&mut one["spec"], json!({ "strategy": { "type": "RollingUpdate" }, "revisionHistoryLimit": 10, "progressDeadlineSeconds": 600 }));
                if one["spec"]["strategy"]["type"] == "RollingUpdate" {
                    usually(&mut one["spec"]["strategy"], json!({ "rollingUpdate": { "maxSurge": "25%", "maxUnavailable": "25%" } }));
                }
            }
        }
        "Service" => {
            usually(&mut one["spec"], json!({ "type": "ClusterIP", "sessionAffinity": "None" }));
            let spec = &mut one["spec"];
            if ["NodePort", "LoadBalancer"].contains(&spec["type"].as_str().unwrap_or("")) {
                usually(spec, json!({ "externalTrafficPolicy": "Cluster" }));
            }
            if spec["type"] != "ExternalName" {
                usually(spec, json!({ "internalTrafficPolicy": "Cluster", "ipFamilies": ["IPv4"], "ipFamilyPolicy": "SingleStack" }));
            }
            for port in each(spec, "ports") {
                usually(port, json!({ "protocol": "TCP", "targetPort": port["port"] }));
            }
        }
        "Namespace" => {
            usually(&mut one["spec"], json!({ "finalizers": ["kubernetes"] }));
            usually(&mut one["status"], json!({ "phase": "Active" }));
        }
        "Event" => usually(one, json!({ "type": "Normal", "source": empty })),
        _ => {}
    }
}
fn pod(spec: &mut Value) {
    usually(spec, json!({ "restartPolicy": "Always", "dnsPolicy": "ClusterFirst", "schedulerName": "default-scheduler", "securityContext": {}, "terminationGracePeriodSeconds": 30 }));
    for which in ["containers", "initContainers"] {
        for one in each(spec, which) {
            let image = text(&one["image"]);
            let tag = image.rsplit('/').next().unwrap_or("").split_once(':').map_or("latest", |(_, tag)| tag);
            usually(one, json!({ "imagePullPolicy": if tag == "latest" && !image.contains('@') { "Always" } else { "IfNotPresent" }, "resources": {}, "terminationMessagePath": "/dev/termination-log", "terminationMessagePolicy": "File" }));
            for port in each(one, "ports") {
                usually(port, json!({ "protocol": "TCP" }));
            }
            for probe in ["livenessProbe", "readinessProbe", "startupProbe"] {
                if let Some(probe) = one.get_mut(probe) {
                    usually(probe, json!({ "timeoutSeconds": 1, "periodSeconds": 10, "successThreshold": 1, "failureThreshold": 3 }));
                    if let Some(http) = probe.get_mut("httpGet") {
                        usually(http, json!({ "path": "/", "scheme": "HTTP" }));
                    }
                }
            }
        }
    }
}

// ---- what is refused

const NAME: &str = "a lowercase RFC 1123 subdomain must consist of lower case alphanumeric characters, '-' or '.', and must start and end with an alphanumeric character (e.g. 'example.com', regex used for validation is '[a-z0-9]([-a-z0-9]*[a-z0-9])?(\\.[a-z0-9]([-a-z0-9]*[a-z0-9])?)*')";
const LABEL: &str = "a lowercase RFC 1123 label must consist of lower case alphanumeric characters or '-', and must start and end with an alphanumeric character (e.g. 'my-name',  or '123-abc', regex used for validation is '[a-z0-9]([-a-z0-9]*[a-z0-9])?')";
fn is_name(name: &str, dots: bool) -> bool {
    let part = |one: &str| !one.is_empty() && !one.starts_with('-') && !one.ends_with('-') && one.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
    name.len() <= if dots { 253 } else { 63 } && if dots { name.split('.').all(part) } else { part(name) }
}

/// What is wrong with it. `was`: what was there before.
pub fn wrong(kind: &Kind, one: &Value, was: Option<&Value>) -> Vec<Cause> {
    let (mut all, name, spec) = (Vec::new(), text(&one["metadata"]["name"]), &one["spec"]);
    let dots = !["Service", "Namespace"].contains(&kind.kind);
    if name.is_empty() {
        all.push(Cause::required("metadata.name", "name or generateName is required"));
    } else if !is_name(&name, dots) {
        all.push(Cause::invalid("metadata.name", &json!(name), if dots { NAME } else { LABEL }));
    }
    match kind.kind {
        "Pod" => {
            containers(spec, "spec", &mut all);
            if let Some(was) = was.map(|was| &was["spec"]).filter(|_| all.is_empty()) {
                let (mut a, mut b) = (was.clone(), spec.clone());
                for one in [&mut a, &mut b] {
                    for c in one["containers"].as_array_mut().into_iter().flatten() {
                        c["image"] = Value::Null;
                    }
                    for free in ["activeDeadlineSeconds", "tolerations", "terminationGracePeriodSeconds"].iter().chain(was["nodeName"].is_null().then_some(&"nodeName")) {
                        one[*free] = Value::Null;
                    }
                }
                if a != b {
                    all.push(Cause { field: "spec".into(), reason: "FieldValueForbidden", message: "Forbidden: pod updates may not change fields other than `spec.containers[*].image`,`spec.initContainers[*].image`,`spec.activeDeadlineSeconds`,`spec.tolerations` (only additions to existing tolerations),`spec.terminationGracePeriodSeconds` (allow it to be set to 1 if it was previously negative)".into() });
                }
            }
        }
        "Deployment" | "ReplicaSet" => {
            if int(&spec["replicas"]) < 0 {
                all.push(Cause::invalid("spec.replicas", &spec["replicas"], "must be greater than or equal to 0"));
            }
            let (selector, labels) = (&spec["selector"], &spec["template"]["metadata"]["labels"]);
            if selector.is_null() {
                all.push(Cause::required("spec.selector", ""));
            } else if written(selector).is_empty() {
                all.push(Cause::invalid("spec.selector", selector, format!("empty selector is invalid for {}", kind.kind.to_lowercase())));
            }
            let of = json!({ "metadata": { "labels": labels } });
            if !selector.is_null() && !Only::of(kind, &json!({ "labels": written(selector) })).is_ok_and(|only| only.has(&of)) {
                all.push(Cause::invalid("spec.template.metadata.labels", if labels.is_null() { &Value::Null } else { labels }, "`selector` does not match template `labels`"));
            }
            if was.is_some_and(|was| was["spec"]["selector"] != *selector) {
                all.push(Cause::invalid("spec.selector", selector, "field is immutable"));
            }
            containers(&spec["template"]["spec"], "spec.template.spec", &mut all);
            if spec["template"]["spec"]["restartPolicy"] != "Always" {
                all.push(Cause::unsupported("spec.template.spec.restartPolicy", &spec["template"]["spec"]["restartPolicy"], &["Always"]));
            }
            if kind.kind == "Deployment" {
                strategy(&spec["strategy"], &mut all);
            }
        }
        "Service" => service(spec, &mut all),
        _ => {}
    }
    all
}
fn containers(spec: &Value, at: &str, all: &mut Vec<Cause>) {
    if list(&spec["containers"]).is_empty() {
        all.push(Cause::required(format!("{at}.containers"), ""));
    }
    let mut names = Vec::new();
    for which in ["containers", "initContainers"] {
        for (n, one) in list(&spec[which]).iter().enumerate() {
            let (at, name) = (format!("{at}.{which}[{n}]"), text(&one["name"]));
            if name.is_empty() {
                all.push(Cause::required(format!("{at}.name"), ""));
            } else if !is_name(&name, false) {
                all.push(Cause::invalid(format!("{at}.name"), &one["name"], LABEL));
            } else if names.contains(&name) {
                all.push(Cause { field: format!("{at}.name"), reason: "FieldValueDuplicate", message: format!("Duplicate value: \"{name}\"") });
            }
            if text(&one["image"]).trim().is_empty() {
                all.push(Cause::required(format!("{at}.image"), ""));
            }
            if !["Always", "IfNotPresent", "Never"].contains(&one["imagePullPolicy"].as_str().unwrap_or("")) {
                all.push(Cause::unsupported(format!("{at}.imagePullPolicy"), &one["imagePullPolicy"], &["Always", "IfNotPresent", "Never"]));
            }
            for (m, port) in list(&one["ports"]).iter().enumerate() {
                number(&port["containerPort"], format!("{at}.ports[{m}].containerPort"), all);
            }
            names.push(name);
        }
    }
    if !["Always", "OnFailure", "Never"].contains(&spec["restartPolicy"].as_str().unwrap_or("")) {
        all.push(Cause::unsupported(format!("{at}.restartPolicy"), &spec["restartPolicy"], &["Always", "OnFailure", "Never"]));
    }
}
fn number(port: &Value, at: String, all: &mut Vec<Cause>) {
    match port.as_i64() {
        None => all.push(Cause::required(at, "")),
        Some(1..=65_535) => {}
        Some(_) => all.push(Cause::invalid(at, port, "must be between 1 and 65535, inclusive")),
    }
}
/// How many of `all` such a word says: "25%", 2. None: it says nothing of the kind.
fn share(said: &Value) -> Option<i64> {
    said.as_i64().or_else(|| said.as_str()?.strip_suffix('%')?.parse().ok()).filter(|n| *n >= 0)
}
fn strategy(said: &Value, all: &mut Vec<Cause>) {
    let (kind, rolling) = (text(&said["type"]), &said["rollingUpdate"]);
    match kind.as_str() {
        "Recreate" if !rolling.is_null() => all.push(Cause { field: "spec.strategy.rollingUpdate".into(), reason: "FieldValueForbidden", message: "Forbidden: may not be specified when strategy `type` is 'Recreate'".into() }),
        "Recreate" => {}
        "RollingUpdate" => {
            for name in ["maxUnavailable", "maxSurge"] {
                if share(&rolling[name]).is_none() {
                    all.push(Cause::invalid(format!("spec.strategy.rollingUpdate.{name}"), &rolling[name], "a valid percent string must be a numeric string followed by an ending '%' (e.g. '1%',  or '93%', regex used for validation is '[0-9]+%')"));
                }
            }
            if share(&rolling["maxUnavailable"]) == Some(0) && share(&rolling["maxSurge"]) == Some(0) {
                all.push(Cause::invalid("spec.strategy.rollingUpdate.maxUnavailable", &rolling["maxUnavailable"], "may not be 0 when `maxSurge` is 0"));
            }
        }
        _ => all.push(Cause::unsupported("spec.strategy.type", &said["type"], &["Recreate", "RollingUpdate"])),
    }
}
fn service(spec: &Value, all: &mut Vec<Cause>) {
    let kinds = ["ClusterIP", "ExternalName", "LoadBalancer", "NodePort"];
    if !kinds.contains(&spec["type"].as_str().unwrap_or("")) {
        return all.push(Cause::unsupported("spec.type", &spec["type"], &kinds));
    }
    let ports = list(&spec["ports"]);
    if ports.is_empty() && spec["type"] != "ExternalName" && spec["clusterIP"] != "None" {
        all.push(Cause::required("spec.ports", ""));
    }
    for (n, port) in ports.iter().enumerate() {
        number(&port["port"], format!("spec.ports[{n}].port"), all);
        if ports.len() > 1 && text(&port["name"]).is_empty() {
            all.push(Cause::required(format!("spec.ports[{n}].name"), ""));
        }
        if !port["nodePort"].is_null() && !NODE_PORTS.contains(&int(&port["nodePort"])) && int(&port["nodePort"]) != 0 {
            all.push(Cause::invalid(format!("spec.ports[{n}].nodePort"), &port["nodePort"], format!("provided port is not in the valid range. The range of valid ports is {}-{}", NODE_PORTS.start(), NODE_PORTS.end())));
        }
    }
}
pub const NODE_PORTS: std::ops::RangeInclusive<i64> = 30_000..=32_767;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kinds::find;

    fn hello() -> Value {
        json!({ "apiVersion": "apps/v1", "kind": "Deployment", "metadata": { "name": "hello" }, "spec": { "selector": { "matchLabels": { "app": "hello" } }, "template": { "metadata": { "labels": { "app": "hello" } }, "spec": { "containers": [{ "name": "hello", "image": "hello:1", "ports": [{ "containerPort": 8080 }] }] } } } })
    }

    #[test]
    fn what_is_not_said_is_filled_in_and_what_is_said_stays() {
        let (deployments, mut one) = (find("apps", "v1", "deployments").unwrap(), hello());
        one["spec"]["strategy"] = json!({ "rollingUpdate": { "maxSurge": 1 } });
        fill(deployments, &mut one);
        let (spec, container) = (&one["spec"], &one["spec"]["template"]["spec"]["containers"][0]);
        assert_eq!((&spec["replicas"], &spec["strategy"]), (&json!(1), &json!({ "type": "RollingUpdate", "rollingUpdate": { "maxSurge": 1, "maxUnavailable": "25%" } })));
        assert_eq!((&spec["template"]["spec"]["terminationGracePeriodSeconds"], &container["imagePullPolicy"], &container["ports"][0]["protocol"]), (&json!(30), &json!("IfNotPresent"), &json!("TCP")));
        // Filled in once more, it is the same.
        let once = one.clone();
        fill(deployments, &mut one);
        assert_eq!(one, once);
        assert!(wrong(deployments, &one, Some(&once)).is_empty());
        for (image, policy) in [("hello", "Always"), ("host:5000/hello", "Always"), ("host:5000/hello:latest", "Always"), ("hello@sha256:00", "IfNotPresent")] {
            let mut one = json!({ "spec": { "containers": [{ "name": "a", "image": image }] } });
            fill(find("", "v1", "pods").unwrap(), &mut one);
            assert_eq!(one["spec"]["containers"][0]["imagePullPolicy"], policy, "{image}");
        }
    }

    #[test]
    fn what_is_wrong_is_said_of_the_field_it_is_in() {
        let deployments = find("apps", "v1", "deployments").unwrap();
        let said = |change: &dyn Fn(&mut Value)| {
            let mut one = hello();
            change(&mut one);
            let was = hello();
            fill(deployments, &mut one);
            wrong(deployments, &one, Some(&was)).into_iter().map(|c| format!("{}: {}", c.field, c.message)).collect::<Vec<_>>()
        };
        assert_eq!(said(&|one| one["spec"]["template"]["metadata"]["labels"] = json!({ "app": "b" })), ["spec.template.metadata.labels: Invalid value: {\"app\":\"b\"}: `selector` does not match template `labels`"]);
        assert!(said(&|one| one["spec"]["selector"] = json!({ "matchLabels": { "app": "hello", "new": "1" } })).iter().any(|c| c.ends_with("field is immutable")));
        assert_eq!(said(&|one| one["spec"]["template"]["spec"]["containers"][0]["image"] = Value::Null), ["spec.template.spec.containers[0].image: Required value"]);
        assert!(said(&|one| one["metadata"]["name"] = json!("Hello_1"))[0].starts_with("metadata.name: Invalid value: \"Hello_1\": a lowercase RFC 1123 subdomain"));
        assert!(said(&|one| one["spec"]["strategy"] = json!({ "rollingUpdate": { "maxSurge": 0, "maxUnavailable": "0%" } }))[0].contains("may not be 0 when `maxSurge` is 0"));
    }

    #[test]
    fn a_field_that_there_is_not_and_one_of_another_type_are_found() {
        let mut one = hello();
        one["spec"]["replica"] = json!(3);
        one["spec"]["template"]["spec"]["containers"][0]["ports"][0]["port"] = json!(1);
        one["spec"]["replicas"] = json!("three");
        let found = strange(find("apps", "v1", "deployments").unwrap(), &mut one);
        assert_eq!(found.unknown, ["spec.replica", "spec.template.spec.containers[0].ports[0].port"]);
        assert_eq!(found.mistaken, ["spec.replicas has to be a whole number, and is \"three\""]);
        assert_eq!((&one["spec"]["replica"], &one["spec"]["template"]["spec"]["containers"][0]["ports"]), (&Value::Null, &json!([{ "containerPort": 8080 }])));
    }
}
