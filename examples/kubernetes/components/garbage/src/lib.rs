//! What belonged to something that is gone goes too: the replica sets of a deployment, the pods of a replica set, the addresses
//! behind a service. So `kubectl delete deployment` is one deletion, and the rest follows, each when the one before it is gone.
use appd::*;
use kubernetes::*;

component!(handle);

/// What there may be something to do for.
const DUE: &str = "due-owners";

/// Whose things there may be, and what those are.
const OWNERS: [(&str, &str, &str); 3] = [("Deployment", DEPLOYMENTS, REPLICASETS), ("ReplicaSet", REPLICASETS, PODS), ("Service", SERVICES, SLICES)];

fn handle(r: &Request) -> Result {
    match r.target() {
        ("activate", _) => register("cluster", "controller", "garbage", json!({ "resources": [DEPLOYMENTS, REPLICASETS, SERVICES, PODS, SLICES] }), Some("Changed")).map(|_| Value::Null),
        ("Changed", _) => {
            let mut concerns = Vec::new();
            for one in changes(r) {
                if let Some((kind, ..)) = OWNERS.iter().find(|(_, resource, _)| one.deleted && *resource == one.resource) {
                    concerns.push(format!("{kind}/{}/{}", one.id(), text(&one.meta["uid"])));
                }
                // One that comes when its owner is gone already: whoever made it did not know yet.
                if let Some(of) = controller(&one.meta).filter(|_| !one.deleted) {
                    concerns.push(format!("{}/{}/{}/{}", text(&of["kind"]), one.namespace, text(&of["name"]), text(&of["uid"])));
                }
            }
            note_each(DUE, concerns)
        }
        ("Reconcile", _) => reconcile(&text(&r.arg(0)["id"])),
        (_, "note") => noted(),
        _ => unknown(r),
    }
}

/// `which`: "ReplicaSet/default/hello-5d8f/<uid>", whether that is still there.
fn reconcile(which: &str) -> Result {
    let mut parts = which.splitn(4, '/');
    let (kind, namespace, name, uid) = (parts.next().unwrap_or(""), parts.next().unwrap_or(""), parts.next().unwrap_or(""), parts.next().unwrap_or(""));
    let Some((_, resource, its)) = OWNERS.iter().find(|(one, ..)| *one == kind) else { return Ok(Value::Null) };
    if get(resource, &format!("{namespace}/{name}"))?.is_some_and(|one| one["metadata"]["uid"] == uid) {
        return Ok(Value::Null);
    }
    for one in all(its, json!({ "namespace": namespace, "owner": uid }))?.iter().filter(|one| !going(one)) {
        delete(its, one)?;
    }
    Ok(Value::Null)
}
