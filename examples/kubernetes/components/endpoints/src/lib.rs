//! Says for each service which pods are behind it and which of them can answer. Whoever forwards what is sent to the service goes by that:
//! here the program on each machine, elsewhere kube-proxy.
use appd::*;
use kubernetes::*;

component!(handle);

/// What there may be something to do for.
const DUE: &str = "due-services";

const SERVICE: &str = "kubernetes.io/service-name";
const MANAGED: &str = "endpointslice.kubernetes.io/managed-by";

fn handle(r: &Request) -> Result {
    match r.target() {
        ("activate", _) => register("cluster", "controller", "endpoints", json!({ "resources": [SERVICES, PODS] }), Some("Changed")).map(|_| Value::Null),
        ("Changed", _) => {
            let mut concerns = Vec::new();
            for one in changes(r) {
                match one.resource.as_str() {
                    SERVICES => concerns.push(one.id()),
                    // (One whose label was changed may have been behind another service before.)
                    _ => concerns.extend(all(SERVICES, json!({ "namespace": one.namespace }))?.iter().filter(|service| !service["spec"]["selector"].is_null()).map(id)),
                }
            }
            note_each(DUE, concerns)
        }
        ("Resync", _) => note_each(DUE, all(SERVICES, json!({}))?.iter().map(id)),
        ("Reconcile", _) => reconcile(&text(&r.arg(0)["id"])),
        (_, "note") => noted(),
        _ => unknown(r),
    }
}

fn reconcile(which: &str) -> Result {
    let Some(service) = get(SERVICES, which)? else { return Ok(Value::Null) };
    let (meta, selector) = (&service["metadata"], &service["spec"]["selector"]);
    // One that selects nothing says itself who is behind it.
    if going(&service) || selector.as_object().is_none_or(|all| all.is_empty()) {
        return Ok(Value::Null);
    }
    let pods: Vec<Value> = all(PODS, json!({ "namespace": meta["namespace"], "labels": selector }))?.into_iter().filter(|pod| !over(pod) && pod["status"]["podIP"].is_string()).collect();
    let labels = json!({ SERVICE: meta["name"], MANAGED: "endpointslice-controller.k8s.io" });
    let next = json!({ "endpoints": pods.iter().map(endpoint).collect::<Vec<_>>(), "ports": ports(&service, pods.first()) });
    match all(SLICES, json!({ "namespace": meta["namespace"], "labels": labels }))?.first() {
        Some(slice) => drop(patch(SLICES, slice, next)?),
        None => {
            let mut slice = json!({ "apiVersion": "discovery.k8s.io/v1", "kind": "EndpointSlice", "addressType": "IPv4", "metadata": { "generateName": format!("{}-", text(&meta["name"])), "namespace": meta["namespace"], "labels": labels, "ownerReferences": owned(&service) } });
            slice["endpoints"] = next["endpoints"].clone();
            slice["ports"] = next["ports"].clone();
            create(SLICES, slice)?;
        }
    }
    Ok(Value::Null)
}

/// A pod that was told to end gets nothing new, and may finish what it has.
fn endpoint(pod: &Value) -> Value {
    let (meta, up, ends) = (&pod["metadata"], ready(pod), going(pod));
    json!({
        "addresses": [pod["status"]["podIP"]], "nodeName": pod["spec"]["nodeName"],
        "conditions": { "ready": up && !ends, "serving": up, "terminating": ends },
        "targetRef": { "kind": "Pod", "namespace": meta["namespace"], "name": meta["name"], "uid": meta["uid"] },
    })
}
/// The ports of the pods, by number: a service may say the name that a container gives its port.
fn ports(service: &Value, pod: Option<&Value>) -> Vec<Value> {
    let named = |name: &str| pod.into_iter().flat_map(|pod| list(&pod["spec"]["containers"])).flat_map(|one| list(&one["ports"])).find(|port| port["name"] == name).map(|port| port["containerPort"].clone());
    list(&service["spec"]["ports"]).iter().filter_map(|port| {
        let to = match &port["targetPort"] {
            Value::Null => port["port"].clone(),
            Value::String(name) => name.parse::<i64>().map(|n| json!(n)).ok().or_else(|| named(name))?,
            number => number.clone(),
        };
        Some(json!({ "name": text(&port["name"]), "protocol": port["protocol"], "port": to }))
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_port_is_found_by_its_number_or_by_the_name_the_container_gives_it() {
        let pod = json!({ "spec": { "containers": [{ "ports": [{ "name": "web", "containerPort": 8080 }] }] } });
        let of = |to: Value| ports(&json!({ "spec": { "ports": [{ "port": 80, "targetPort": to, "protocol": "TCP" }] } }), Some(&pod)).iter().map(|port| port["port"].clone()).collect::<Vec<_>>();
        assert_eq!([of(json!(8080)), of(json!("web")), of(Value::Null), of(json!("other"))], [vec![json!(8080)], vec![json!(8080)], vec![json!(80)], vec![]]);
    }
}
