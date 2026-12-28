//! By what some of a kind are asked for: a namespace, labels (`app=web,tier in (a,b),!old`) and fields (`spec.nodeName=mac-1`).
use crate::at;
use crate::kinds::Kind;
use crate::refusals::{bad_request, Refused};
use appd::*;

pub struct Only {
    namespace: String,
    labels: Vec<(String, Rule)>,
    /// Field, whether it is to be that, and what.
    fields: Vec<(String, bool, String)>,
}
enum Rule {
    In(Vec<String>),
    NotIn(Vec<String>),
    There(bool),
}

/// Whose controller it is, which only the controllers here ask for: Kubernetes has them look through all.
pub const OWNER: &str = "metadata.ownerReferences.uid";

/// The fields that one can select by. Any other is refused: to be given too many is worse than an error.
fn fields(kind: &Kind) -> &'static [&'static str] {
    match kind.kind {
        "Pod" => &["spec.nodeName", "spec.restartPolicy", "spec.schedulerName", "status.phase", "status.podIP"],
        "Event" => &["involvedObject.kind", "involvedObject.namespace", "involvedObject.name", "involvedObject.uid", "involvedObject.apiVersion", "involvedObject.fieldPath", "reason", "type", "source.component", "reportingComponent"],
        "Node" => &["spec.unschedulable"],
        "Namespace" => &["status.phase"],
        "ReplicaSet" => &["status.replicas"],
        "Service" => &["spec.clusterIP", "spec.type"],
        _ => &[],
    }
}
const ALL: [&str; 3] = ["metadata.name", "metadata.namespace", OWNER];

/// As much of an object as one can select by: enough to say of what it was before whether somebody had it.
pub fn seen(kind: &Kind, object: &Value) -> Value {
    let mut of = json!({ "metadata": { "name": object["metadata"]["name"], "namespace": object["metadata"]["namespace"], "labels": object["metadata"]["labels"], "ownerReferences": object["metadata"]["ownerReferences"] } });
    for path in fields(kind) {
        let mut into = &mut of;
        for name in path.split('.') {
            into = &mut into[name];
        }
        *into = at(object, path).clone();
    }
    of
}

impl Only {
    /// `said`: `namespace`, `labels` and `fields`, each as it was asked for.
    pub fn of(kind: &Kind, said: &Value) -> Refused<Only> {
        let (labels, fields_said) = (text(&said["labels"]), text(&said["fields"]));
        let mut only = Only { namespace: text(&said["namespace"]), labels: Vec::new(), fields: Vec::new() };
        for one in apart(&labels) {
            only.labels.push(rule(one.trim()).ok_or_else(|| bad_request(format!("unable to parse requirement: \"{}\" in \"{labels}\"", one.trim())))?);
        }
        for one in fields_said.split(',').filter(|one| !one.is_empty()) {
            let (name, is, value) = if let Some((name, value)) = one.split_once("!=") { (name, false, value) } else if let Some((name, value)) = one.split_once("==").or_else(|| one.split_once('=')) { (name, true, value) } else {
                return Err(bad_request(format!("invalid selector: '{fields_said}'; can't understand '{one}'")));
            };
            let name = if name == "source" { "source.component" } else { name };
            if !ALL.contains(&name) && !fields(kind).contains(&name) {
                return Err(bad_request(format!("field label not supported: {name}")));
            }
            only.fields.push((name.into(), is, value.into()));
        }
        Ok(only)
    }
    /// Of an object, or of what was `seen` of it.
    pub fn has(&self, one: &Value) -> bool {
        let (meta, labels) = (&one["metadata"], &one["metadata"]["labels"]);
        (self.namespace.is_empty() || meta["namespace"] == json!(self.namespace))
            && self.labels.iter().all(|(name, rule)| {
                let is = labels[name].as_str();
                match rule {
                    Rule::In(of) => is.is_some_and(|is| of.iter().any(|one| one == is)),
                    Rule::NotIn(of) => is.is_none_or(|is| of.iter().all(|one| one != is)),
                    Rule::There(there) => is.is_some() == *there,
                }
            })
            && self.fields.iter().all(|(name, is, value)| {
                let same = if name == OWNER {
                    list(&meta["ownerReferences"]).iter().any(|of| of["uid"] == json!(value))
                } else {
                    // (What is not said reads as empty, and a yes or no as no.)
                    let said = text(at(one, name));
                    said == *value || (said.is_empty() && value == "false")
                };
                same == *is
            })
    }
}

/// The parts between the commas that are in no brackets.
fn apart(said: &str) -> Vec<&str> {
    let (mut all, mut from, mut deep) = (Vec::new(), 0, 0);
    for (at, c) in said.char_indices() {
        match c {
            '(' => deep += 1,
            ')' => deep -= 1,
            ',' if deep == 0 => {
                all.push(&said[from..at]);
                from = at + 1;
            }
            _ => {}
        }
    }
    all.push(&said[from..]);
    all.retain(|one| !one.trim().is_empty());
    all
}
fn rule(said: &str) -> Option<(String, Rule)> {
    let word = |said: &str| Some(said.trim()).filter(|w| !w.is_empty() && !w.contains(|c: char| c.is_whitespace() || "()=!,".contains(c))).map(str::to_string);
    let value = |said: &str| if said.trim().is_empty() { Some(String::new()) } else { word(said) };
    if let Some(name) = said.strip_prefix('!') {
        return Some((word(name)?, Rule::There(false)));
    }
    if let Some((name, of)) = said.split_once('(') {
        let of = of.strip_suffix(')')?.split(',').map(value).collect::<Option<Vec<_>>>()?;
        let mut name = name.split_whitespace();
        let (name, how, None) = (name.next()?, name.next()?, name.next()) else { return None };
        return Some((word(name)?, match how { "in" => Rule::In(of), "notin" => Rule::NotIn(of), _ => return None }));
    }
    if let Some((name, of)) = said.split_once("!=") {
        return Some((word(name)?, Rule::NotIn(vec![value(of)?])));
    }
    if let Some((name, of)) = said.split_once("==").or_else(|| said.split_once('=')) {
        return Some((word(name)?, Rule::In(vec![value(of)?])));
    }
    Some((word(said)?, Rule::There(true)))
}

/// The labels a `selector` of a resource asks for (`matchLabels`, `matchExpressions`), as one would ask for them.
pub fn written(selector: &Value) -> String {
    let mut all: Vec<String> = selector["matchLabels"].as_object().into_iter().flatten().map(|(name, is)| format!("{name}={}", text(is))).collect();
    for one in list(&selector["matchExpressions"]) {
        let (name, of) = (text(&one["key"]), list(&one["values"]).iter().map(text).collect::<Vec<_>>().join(","));
        all.push(match text(&one["operator"]).as_str() {
            "In" => format!("{name} in ({of})"),
            "NotIn" => format!("{name} notin ({of})"),
            "DoesNotExist" => format!("!{name}"),
            _ => name,
        });
    }
    all.join(",")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn some_are_asked_for_by_labels_and_by_fields() {
        let pods = crate::kinds::find("", "v1", "pods").unwrap();
        let pod = json!({ "metadata": { "name": "web-1", "namespace": "default", "labels": { "app": "web", "tier": "a" } }, "spec": { "nodeName": "mac-1" }, "status": { "phase": "Running" } });
        let has = |labels: &str, fields: &str| Only::of(pods, &json!({ "namespace": "default", "labels": labels, "fields": fields })).map(|only| (only.has(&pod), only.has(&seen(pods, &pod))));
        for (labels, fields) in [("app=web", ""), ("app==web,tier in (a, b)", ""), ("app!=db,!old,tier", ""), ("tier notin (c),new notin (x)", ""), ("", "spec.nodeName=mac-1,status.phase!=Failed"), ("", "metadata.name=web-1,status.podIP=")] {
            assert_eq!(has(labels, fields), Ok((true, true)), "{labels} {fields}");
        }
        for (labels, fields) in [("app=db", ""), ("!tier", ""), ("old", ""), ("tier in (b)", ""), ("", "spec.nodeName!=mac-1"), ("", "metadata.name=web-2")] {
            assert_eq!(has(labels, fields), Ok((false, false)), "{labels} {fields}");
        }
        assert!(has("a=b=c", "").is_err() && has("a in b", "").is_err() && has("a b", "").is_err());
        assert_eq!(has("", "spec.color=red").unwrap_err()["message"], "field label not supported: spec.color");
    }

    #[test]
    fn what_a_resource_selects_is_written_as_one_would_ask_for_it() {
        assert_eq!(written(&json!({ "matchLabels": { "app": "web" }, "matchExpressions": [{ "key": "tier", "operator": "In", "values": ["a", "b"] }, { "key": "old", "operator": "DoesNotExist" }, { "key": "new", "operator": "Exists" }] })), "app=web,tier in (a,b),!old,new");
    }
}
