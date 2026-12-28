//! The three kinds of patch. The type of the body says which it is:
//!
//!   application/merge-patch+json            what it says is so, and what it says null of goes (RFC 7386)
//!   application/strategic-merge-patch+json  the same, but a list whose elements have a key is merged by it: Kubernetes' own, and
//!                                           what `kubectl apply` sends. What cannot be said that way, words with a "$" say
//!   application/json-patch+json             a list of steps (RFC 6902)
use appd::*;

pub fn merge(had: Value, says: &Value) -> Value {
    let Value::Object(says) = says else { return says.clone() };
    let mut out = if let Value::Object(had) = had { had } else { Map::new() };
    for (name, said) in says {
        match out.remove(name) {
            _ if said.is_null() => None,
            had => out.insert(name.clone(), merge(had.unwrap_or(Value::Null), said)),
        };
    }
    Value::Object(out)
}

/// By what the elements of a list are told apart: of `name`, a field of what stands under `under`. None: the list is one value.
fn key(under: &str, name: &str) -> Option<&'static str> {
    Some(match name {
        "containers" | "initContainers" | "ephemeralContainers" | "volumes" | "env" | "imagePullSecrets" | "schedulingGates" | "resourceClaims" => "name",
        "volumeMounts" => "mountPath",
        "volumeDevices" => "devicePath",
        "hostAliases" | "podIPs" | "hostIPs" => "ip",
        "conditions" | "addresses" => "type",
        "ownerReferences" => "uid",
        "topologySpreadConstraints" => "topologyKey",
        "ports" if under == "spec" => "port",
        "ports" => "containerPort",
        _ => return None,
    })
}
/// Lists of plain values that are sets.
const SETS: [&str; 2] = ["finalizers", "podCIDRs"];
const PATCH: &str = "$patch";

/// `under`: the field that `had` stands in.
pub fn strategic(had: Value, says: &Value, under: &str) -> Value {
    let Value::Object(says) = says else { return says.clone() };
    let plain = || Value::Object(says.iter().filter(|(name, _)| !name.starts_with('$')).map(|(name, one)| (name.clone(), one.clone())).collect());
    match says.get(PATCH).and_then(Value::as_str) {
        Some("delete") => return Value::Null,
        Some("replace") => return plain(),
        _ => {}
    }
    let mut out = if let Value::Object(had) = had { had } else { Map::new() };
    if let Some(Value::Array(only)) = says.get("$retainKeys") {
        out.retain(|name, _| only.iter().any(|one| one == name));
    }
    for (name, of) in says {
        if let (Some(name), Value::Array(gone)) = (name.strip_prefix("$deleteFromPrimitiveList/"), of) {
            if let Some(Value::Array(had)) = out.get_mut(name) {
                had.retain(|one| !gone.contains(one));
            }
        }
    }
    let order = |name: &str| says.get(&format!("$setElementOrder/{name}")).map(list);
    for (name, said) in says.iter().filter(|(name, _)| !name.starts_with('$')) {
        let had = out.remove(name);
        let next = match said {
            Value::Array(said) if key(under, name).is_some() || SETS.contains(&name.as_str()) => elements(list(&had.unwrap_or(Value::Null)), said, order(name), under, name),
            said => strategic(had.unwrap_or(Value::Null), said, name),
        };
        if !next.is_null() {
            out.insert(name.clone(), next);
        }
    }
    // Only the order of a list may be new.
    for name in says.keys().filter_map(|name| name.strip_prefix("$setElementOrder/")).filter(|name| !says.contains_key(*name)) {
        if let Some(Value::Array(had)) = out.remove(name) {
            out.insert(name.into(), elements(had, &[], order(name), under, name));
        }
    }
    Value::Object(out)
}

/// The elements of a list `name`: those that were there, with what is said of each.
fn elements(had: Vec<Value>, says: &[Value], order: Option<Vec<Value>>, under: &str, name: &str) -> Value {
    let replaced = says.iter().any(|one| one[PATCH] == "replace" && one.as_object().is_some_and(|one| one.len() == 1));
    let said: Vec<&Value> = says.iter().filter(|one| one[PATCH] != "replace" || !replaced).collect();
    let key = key(under, name).filter(|_| said.iter().all(|one| one.is_object()) && had.iter().all(Value::is_object));
    if replaced || (key.is_none() && !SETS.contains(&name)) {
        return if says.is_empty() && order.is_some() { Value::Array(had) } else { said.into_iter().cloned().collect() };
    }
    let of = |one: &Value| key.map_or_else(|| one.clone(), |key| one[key].clone());
    let before: Vec<Value> = had.iter().map(of).collect();
    let mut out = had;
    for one in said {
        let found = out.iter().position(|had| of(had) == of(one));
        match (found, one[PATCH] == "delete") {
            (Some(at), true) => drop(out.remove(at)),
            (Some(at), false) => out[at] = strategic(out[at].take(), one, name),
            (None, true) => {}
            (None, false) => out.push(strategic(Value::Null, one, name)),
        }
    }
    let Some(order) = order.map(|order| order.iter().map(|one| if one.is_object() { of(one) } else { one.clone() }).collect::<Vec<_>>()) else { return Value::Array(out) };
    // In the order that is said; whoever is not in it stays before those that came after it.
    let place = |one: &Value| order.iter().position(|is| *is == of(one));
    let was = |one: &Value| before.iter().position(|is| *is == of(one));
    let (mut told, others): (Vec<Value>, Vec<Value>) = out.into_iter().partition(|one| place(one).is_some());
    told.sort_by_key(|one| place(one));
    let mut all: Vec<Value> = Vec::new();
    let mut others = others.into_iter().peekable();
    for one in told {
        while others.peek().is_some_and(|other| was(&one).is_some_and(|at| was(other) < Some(at))) {
            all.extend(others.next());
        }
        all.push(one);
    }
    all.extend(others);
    Value::Array(all)
}

/// A list of steps, all of them or none. An error says which does not fit.
pub fn steps(mut doc: Value, all: &[Value]) -> core::result::Result<Value, String> {
    for step in all {
        let (op, path) = (text(&step["op"]), text(&step["path"]));
        let missing = || format!("{op} operation does not apply: doc is missing path: {path}: missing value");
        let read = |doc: &Value, path: &str| doc.pointer(path).cloned();
        match op.as_str() {
            "add" => put(&mut doc, &path, step["value"].clone(), true).ok_or_else(missing)?,
            "replace" => put(&mut doc, &path, step["value"].clone(), false).ok_or_else(missing)?,
            "remove" => drop(take(&mut doc, &path).ok_or_else(missing)?),
            "test" if read(&doc, &path).unwrap_or(Value::Null) == step["value"] => {}
            "test" => return Err(format!("testing value {path} failed: test failed")),
            "copy" => {
                let value = read(&doc, &text(&step["from"])).ok_or_else(missing)?;
                put(&mut doc, &path, value, true).ok_or_else(missing)?;
            }
            "move" => {
                let value = take(&mut doc, &text(&step["from"])).ok_or_else(missing)?;
                put(&mut doc, &path, value, true).ok_or_else(missing)?;
            }
            _ => return Err(format!("unexpected kind: {op}")),
        }
    }
    Ok(doc)
}
/// What a pointer leads to: the value it is in, and its name or place there.
fn into<'a>(doc: &'a mut Value, path: &str) -> Option<(&'a mut Value, String)> {
    let (parent, last) = path.rsplit_once('/')?;
    Some((doc.pointer_mut(parent)?, last.replace("~1", "/").replace("~0", "~")))
}
fn put(doc: &mut Value, path: &str, value: Value, new: bool) -> Option<()> {
    if path.is_empty() {
        *doc = value;
        return Some(());
    }
    match into(doc, path)? {
        (Value::Object(of), name) if new || of.contains_key(&name) => drop(of.insert(name, value)),
        (Value::Array(of), at) if new && at == "-" => of.push(value),
        (Value::Array(of), at) => {
            let at: usize = at.parse().ok()?;
            match new {
                true if at <= of.len() => of.insert(at, value),
                false if at < of.len() => of[at] = value,
                _ => return None,
            }
        }
        _ => return None,
    }
    Some(())
}
fn take(doc: &mut Value, path: &str) -> Option<Value> {
    match into(doc, path)? {
        (Value::Object(of), name) => of.remove(&name),
        (Value::Array(of), at) => at.parse().ok().filter(|at: &usize| *at < of.len()).map(|at| of.remove(at)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pod() -> Value {
        json!({ "spec": { "replicas": 3, "template": { "containers": [
            { "name": "web", "image": "hello:1", "env": [{ "name": "A", "value": "1" }], "ports": [{ "containerPort": 80, "protocol": "TCP" }], "args": ["-v"] },
            { "name": "beside", "image": "log:1" },
        ] } } })
    }

    #[test]
    fn a_merge_patch_puts_a_list_in_the_place_of_a_list_and_a_strategic_one_goes_into_it() {
        let says = json!({ "spec": { "replicas": null, "template": { "containers": [{ "name": "web", "image": "hello:2" }] } } });
        assert_eq!(merge(pod(), &says), json!({ "spec": { "template": { "containers": [{ "name": "web", "image": "hello:2" }] } } }));
        let containers = &strategic(pod(), &says, "")["spec"]["template"]["containers"];
        assert_eq!((&containers[0]["image"], &containers[0]["env"][0]["value"], &containers[0]["args"], &containers[1]["image"]), (&json!("hello:2"), &json!("1"), &json!(["-v"]), &json!("log:1")));
    }

    #[test]
    fn a_strategic_patch_takes_out_replaces_and_orders() {
        let of = |says: Value| strategic(pod(), &json!({ "spec": { "template": says } }), "")["spec"]["template"].clone();
        let names = |v: &Value| list(&v["containers"]).iter().map(|c| text(&c["name"])).collect::<Vec<_>>();
        assert_eq!(names(&of(json!({ "containers": [{ "$patch": "delete", "name": "web" }] }))), ["beside"]);
        assert_eq!(names(&of(json!({ "containers": [{ "$patch": "replace" }, { "name": "other" }] }))), ["other"]);
        // What `kubectl apply` sends when a container is put before the others.
        assert_eq!(names(&of(json!({ "$setElementOrder/containers": [{ "name": "first" }, { "name": "web" }], "containers": [{ "name": "first" }] }))), ["first", "web", "beside"]);
        assert_eq!(names(&of(json!({ "$setElementOrder/containers": [{ "name": "beside" }, { "name": "web" }] }))), ["beside", "web"]);
        let ports = of(json!({ "containers": [{ "name": "web", "ports": [{ "containerPort": 81 }], "args": ["-q"] }] }));
        assert_eq!((list(&ports["containers"][0]["ports"]).len(), &ports["containers"][0]["args"]), (2, &json!(["-q"])));
        // One way of rolling out is put in the place of another, with nothing of it left.
        let strategy = json!({ "strategy": { "type": "RollingUpdate", "rollingUpdate": { "maxSurge": 1 } } });
        assert_eq!(strategic(strategy, &json!({ "strategy": { "$retainKeys": ["type"], "type": "Recreate" } }), ""), json!({ "strategy": { "type": "Recreate" } }));
        let meta = json!({ "finalizers": ["a", "b"] });
        assert_eq!(strategic(meta, &json!({ "$deleteFromPrimitiveList/finalizers": ["a"], "finalizers": ["c", "b"] }), "metadata"), json!({ "finalizers": ["b", "c"] }));
    }

    #[test]
    fn steps_are_done_in_order_or_not_at_all() {
        // What `kubectl rollout undo` sends.
        let did = steps(pod(), &[json!({ "op": "replace", "path": "/spec/template", "value": { "containers": [] } }), json!({ "op": "add", "path": "/spec/template/containers/-", "value": 1 }), json!({ "op": "add", "path": "/metadata", "value": { "a/b": 1 } }), json!({ "op": "remove", "path": "/metadata/a~1b" })]).unwrap();
        assert_eq!(did, json!({ "metadata": {}, "spec": { "replicas": 3, "template": { "containers": [1] } } }));
        assert!(steps(pod(), &[json!({ "op": "replace", "path": "/spec/nothing", "value": 1 })]).unwrap_err().contains("missing path: /spec/nothing"));
        assert!(steps(pod(), &[json!({ "op": "test", "path": "/spec/replicas", "value": 4 })]).is_err());
        assert_eq!(steps(json!({ "a": [1, 2] }), &[json!({ "op": "move", "from": "/a/0", "path": "/a/1" })]).unwrap(), json!({ "a": [2, 1] }));
    }
}
