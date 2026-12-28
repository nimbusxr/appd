//! Which kinds of resources there are, by the names the Kubernetes API has for them.
use appd::*;

pub struct Kind {
    /// Empty for those that have been there from the beginning (`v1`).
    pub group: &'static str,
    pub version: &'static str,
    pub kind: &'static str,
    pub plural: &'static str,
    pub short: &'static [&'static str],
    pub namespaced: bool,
    /// `kubectl get all` lists it.
    pub all: bool,
    /// What can be asked for of one besides itself: `/status`, `/scale`.
    pub parts: &'static [&'static str],
}

pub const KINDS: &[Kind] = &[
    Kind { group: "", version: "v1", kind: "Namespace", plural: "namespaces", short: &["ns"], namespaced: false, all: false, parts: &["status"] },
    Kind { group: "", version: "v1", kind: "Node", plural: "nodes", short: &["no"], namespaced: false, all: false, parts: &["status"] },
    Kind { group: "", version: "v1", kind: "Pod", plural: "pods", short: &["po"], namespaced: true, all: true, parts: &["status", "log", "eviction"] },
    Kind { group: "", version: "v1", kind: "Service", plural: "services", short: &["svc"], namespaced: true, all: true, parts: &["status"] },
    Kind { group: "", version: "v1", kind: "Event", plural: "events", short: &["ev"], namespaced: true, all: false, parts: &[] },
    Kind { group: "apps", version: "v1", kind: "Deployment", plural: "deployments", short: &["deploy"], namespaced: true, all: true, parts: &["status", "scale"] },
    Kind { group: "apps", version: "v1", kind: "ReplicaSet", plural: "replicasets", short: &["rs"], namespaced: true, all: true, parts: &["status", "scale"] },
    Kind { group: "discovery.k8s.io", version: "v1", kind: "EndpointSlice", plural: "endpointslices", short: &[], namespaced: true, all: false, parts: &[] },
    Kind { group: "coordination.k8s.io", version: "v1", kind: "Lease", plural: "leases", short: &[], namespaced: true, all: false, parts: &[] },
];

pub fn find(group: &str, version: &str, plural: &str) -> Option<&'static Kind> {
    KINDS.iter().find(|k| k.group == group && k.version == version && k.plural == plural)
}
/// By the name its record has: "pods", "deployments.apps".
pub fn named(resource: &str) -> Result<&'static Kind> {
    KINDS.iter().find(|k| k.resource() == resource).map_or_else(|| refuse(404, format!("there is no resource \"{resource}\"")), Ok)
}
/// The groups that have a name, in order, each with its version.
pub fn groups() -> Vec<(&'static str, &'static str)> {
    let mut all: Vec<_> = KINDS.iter().filter(|k| !k.group.is_empty()).map(|k| (k.group, k.version)).collect();
    all.dedup();
    all
}

impl Kind {
    pub fn resource(&self) -> String {
        if self.group.is_empty() { self.plural.into() } else { format!("{}.{}", self.plural, self.group) }
    }
    pub fn api_version(&self) -> String {
        if self.group.is_empty() { self.version.into() } else { format!("{}/{}", self.group, self.version) }
    }
    /// As one is told of it: `deployments.apps "hello"`.
    pub fn one(&self, name: &str) -> String {
        format!("{} \"{name}\"", self.resource())
    }
    /// The kind of record it is kept in. Events are news, and no news for the controllers.
    pub fn record(&self) -> &'static str {
        if self.kind == "Event" { "events" } else { "resource" }
    }
    /// How it is described to whoever wants to know what there is, with what can be asked for of one.
    pub fn described(&self) -> Vec<Value> {
        let mut all = vec![json!({
            "name": self.plural, "singularName": self.kind.to_lowercase(), "namespaced": self.namespaced, "kind": self.kind, "shortNames": self.short,
            "categories": if self.all { vec!["all"] } else { vec![] }, "verbs": ["create", "delete", "get", "list", "patch", "update", "watch"],
        })];
        all.extend(self.parts.iter().map(|part| {
            let (group, version, kind, verbs) = match *part {
                "scale" => ("autoscaling", "v1", "Scale", vec!["get", "patch", "update"]),
                "eviction" => ("policy", "v1", "Eviction", vec!["create"]),
                "log" => ("", "", self.kind, vec!["get"]),
                _ => ("", "", self.kind, vec!["get", "patch", "update"]),
            };
            let mut one = json!({ "name": format!("{}/{part}", self.plural), "singularName": "", "namespaced": self.namespaced, "kind": kind, "verbs": verbs });
            if !version.is_empty() {
                one["group"] = json!(group);
                one["version"] = json!(version);
            }
            one
        }));
        all
    }
}
