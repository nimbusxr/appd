//! Turns what somebody wants of a deployment into replica sets: one for each version of its pods. A new version gets a set of its
//! own, which grows while the ones before it shrink (`steps.rs`); they stay, empty, so that one can go back (`kubectl rollout
//! undo`). It makes no pods itself: the replica sets have theirs, and that they change is what has the next step taken.
//!
//! What it goes by is Kubernetes' own controller (`pkg/controller/deployment`): the same names, numbers, conditions and words, since
//! `kubectl rollout` reads them. Version 1.1.0 (the feature `back`) does one thing more, which Kubernetes leaves to people: an
//! update that gets nowhere is taken back (`back.rs`).
use appd::*;
use kubernetes::*;
use kubernetes::event; // (and not appd's)
use steps::{resize, step, Set, Wants};

#[cfg(feature = "back")]
mod back;
mod steps;

component!(handle);

/// What there may be something to do for.
const DUE: &str = "due-deployments";

const ME: &str = "deployment-controller";
const HASH: &str = "pod-template-hash";
const REVISION: &str = "deployment.kubernetes.io/revision";
const HISTORY: &str = "deployment.kubernetes.io/revision-history";
const OF: &str = "deployment.kubernetes.io/desired-replicas";
const MOST: &str = "deployment.kubernetes.io/max-replicas";

fn handle(r: &Request) -> Result {
    match r.target() {
        ("activate", _) => register("cluster", "controller", "deployments", json!({ "resources": [DEPLOYMENTS, REPLICASETS, PODS] }), Some("Changed")).map(|_| Value::Null),
        ("Changed", _) => {
            let mut concerns = Vec::new();
            for one in changes(r) {
                let near = |which: &dyn Fn(&Value) -> bool| -> Result<Vec<String>> {
                    Ok(all(DEPLOYMENTS, json!({ "namespace": one.namespace }))?.iter().filter(|it| which(it) && selects(&it["spec"]["selector"], &one.meta["labels"])).map(id).collect())
                };
                match (one.resource.as_str(), one.owner("Deployment")) {
                    (DEPLOYMENTS, _) => concerns.push(one.id()),
                    (REPLICASETS, Some(owner)) => concerns.push(owner),
                    // It belongs to nobody. Somebody may be looking for one like it.
                    (REPLICASETS, None) if !one.deleted => concerns.extend(near(&|_| true)?),
                    // Where the old ones have to be gone before a new one comes, it matters that the last of them is gone.
                    (PODS, _) if one.deleted => concerns.extend(near(&recreates)?),
                    _ => {}
                }
            }
            note_each(DUE, concerns)
        }
        ("Resync", _) => note_each(DUE, all(DEPLOYMENTS, json!({}))?.iter().map(id)),
        ("Reconcile", _) => reconcile(&text(&r.arg(0)["id"])),
        (_, "note") => noted(),
        _ => unknown(r),
    }
}

fn recreates(it: &Value) -> bool {
    it["spec"]["strategy"]["type"] == "Recreate"
}
fn wanted(set: &Value) -> i64 {
    int(&set["spec"]["replicas"])
}
fn number(one: &Value, name: &str) -> i64 {
    one["metadata"]["annotations"][name].as_str().and_then(|n| n.parse().ok()).unwrap_or(0)
}
fn sizes(sets: &[Value]) -> Vec<Set> {
    sets.iter().map(|set| Set { wants: wanted(set), available: int(&set["status"]["availableReplicas"]), of: number(set, OF), most: number(set, MOST) }).collect()
}
/// The template of its pods, without the label that says which one it is.
fn template(of: &Value) -> Value {
    let mut template = of["spec"]["template"].clone();
    if let Some(labels) = template["metadata"]["labels"].as_object_mut() {
        labels.remove(HASH);
    }
    template
}
/// A short name for a template, the same for the same one: in the letters that Kubernetes has for it, which make up no words.
fn hash(template: &Value) -> String {
    let print = template.to_string().bytes().fold(0x811c_9dc5_u32, |h, b| (h ^ u32::from(b)).wrapping_mul(0x0100_0193));
    print.to_string().bytes().map(|digit| b"bcdfghjklmnpqrstvwxz2456789"[digit as usize % 27] as char).collect()
}

fn reconcile(which: &str) -> Result {
    let Some(it) = get(DEPLOYMENTS, which)? else { return Ok(Value::Null) };
    if going(&it) {
        return Ok(Value::Null);
    }
    let mut sets = claim(REPLICASETS, &it)?;
    sets.sort_by_key(|set| (text(&set["metadata"]["creationTimestamp"]), number(set, REVISION)));
    let (wants, now_is) = (Wants::of(&it), template(&it));
    let mut new = sets.iter().position(|set| template(set) == now_is);
    let old_ones = |sets: &[Value], new: Option<usize>| (0..sets.len()).filter(|n| Some(*n) != new && wanted(&sets[*n]) > 0).map(|n| (n, 0)).collect::<Vec<_>>();

    // Paused, or of another size than when its sets were told theirs: its size is all that is looked after for now.
    if it["spec"]["paused"] == true || sets.iter().any(|set| wanted(set) > 0 && number(set, OF) != wants.replicas) {
        if !sets.is_empty() {
            let to = resize(wants, &sizes(&sets), new);
            scale(&it, &mut sets, to, wants)?;
        }
        return say(&it, &sets, new, wants, None);
    }
    if recreates(&it) {
        // First all that is old goes, and then something new comes.
        let to = old_ones(&sets, new);
        if !to.is_empty() || old_pods(&it, new.map(|new| &sets[new]))? {
            scale(&it, &mut sets, to, wants)?;
            return say(&it, &sets, new, wants, None);
        }
    }
    let revision = sets.iter().enumerate().filter(|(n, _)| Some(*n) != new).map(|(_, set)| number(set, REVISION)).max().unwrap_or(0) + 1;
    let mut made = None;
    match new {
        // It is there already. From now on it is the newest, also where somebody went back to it.
        Some(new) => {
            let (had, mut notes) = (&sets[new]["metadata"]["annotations"], noted_on(&it, wants));
            if number(&sets[new], REVISION) < revision {
                let before: Vec<String> = [&had[HISTORY], &had[REVISION]].iter().map(|one| text(one)).filter(|one| !one.is_empty()).collect();
                notes[REVISION] = json!(revision.to_string());
                notes[HISTORY] = json!(before.join(","));
            }
            if !has_all(&notes, had) {
                if let Some(set) = patch(REPLICASETS, &sets[new], json!({ "metadata": { "annotations": notes } }))? {
                    sets[new] = set;
                }
            }
        }
        None => {
            let replicas = if recreates(&it) { wants.replicas } else { wants.next(0, sets.iter().map(wanted).sum()) };
            let set = create(REPLICASETS, set(&it, now_is, replicas, revision, wants))?;
            if replicas > 0 {
                event(&it, "ScalingReplicaSet", format!("Scaled up replica set {} from 0 to {replicas}", text(&set["metadata"]["name"])), ME)?;
            }
            made = Some(text(&set["metadata"]["name"]));
            sets.push(set);
            new = Some(sets.len() - 1);
        }
    }
    let newest = new.unwrap_or(0);
    if number(&it, REVISION) != number(&sets[newest], REVISION) {
        patch(DEPLOYMENTS, &it, json!({ "metadata": { "annotations": { REVISION: sets[newest]["metadata"]["annotations"][REVISION] } } }))?;
    }
    if made.is_none() {
        let to = if recreates(&it) { vec![(newest, wants.replicas)] } else { step(wants, &sizes(&sets), newest) };
        scale(&it, &mut sets, to, wants)?;
    }
    say(&it, &sets, new, wants, made)
}

/// The set for a version of its pods.
fn set(it: &Value, mut template: Value, replicas: i64, revision: i64, wants: Wants) -> Value {
    let (meta, mut selector, hash) = (&it["metadata"], it["spec"]["selector"].clone(), hash(&template));
    template["metadata"]["labels"][HASH] = json!(hash);
    selector["matchLabels"][HASH] = json!(hash);
    let mut notes = noted_on(it, wants);
    notes[REVISION] = json!(revision.to_string());
    json!({
        "apiVersion": "apps/v1", "kind": "ReplicaSet",
        "metadata": { "name": format!("{}-{hash}", text(&meta["name"])), "namespace": meta["namespace"], "labels": template["metadata"]["labels"], "annotations": notes, "ownerReferences": owned(it) },
        "spec": { "replicas": replicas, "minReadySeconds": it["spec"]["minReadySeconds"], "selector": selector, "template": template },
    })
}
/// For which size of the deployment a set was told its own.
fn told(wants: Wants) -> Value {
    json!({ OF: wants.replicas.to_string(), MOST: (wants.replicas + wants.surge).to_string() })
}
/// That, and what a set has of its deployment's annotations: `kubectl rollout history` prints one of them (`kubernetes.io/change-cause`).
fn noted_on(it: &Value, wants: Wants) -> Value {
    let mut notes = told(wants);
    for (name, is) in it["metadata"]["annotations"].as_object().into_iter().flatten() {
        if ![REVISION, HISTORY, OF, MOST, "kubectl.kubernetes.io/last-applied-configuration"].contains(&name.as_str()) {
            notes[name] = is.clone();
        }
    }
    notes
}

/// Tells the sets how many pods they are to have.
fn scale(it: &Value, sets: &mut [Value], to: Vec<(usize, i64)>, wants: Wants) -> Result<()> {
    let notes = told(wants);
    for (n, set) in sets.iter_mut().enumerate() {
        let has = wanted(set);
        let to = to.iter().find(|(which, _)| *which == n).map_or(has, |(_, to)| *to);
        if to == has && (has == 0 || has_all(&notes, &set["metadata"]["annotations"])) {
            continue;
        }
        let Some(next) = patch(REPLICASETS, set, json!({ "metadata": { "annotations": notes }, "spec": { "replicas": to } }))? else { continue };
        *set = next;
        if to != has {
            event(it, "ScalingReplicaSet", format!("Scaled {} replica set {} from {has} to {to}", if to > has { "up" } else { "down" }, text(&set["metadata"]["name"])), ME)?;
        }
    }
    Ok(())
}
/// Whether a pod of an older version is still there, if only for its last seconds.
fn old_pods(it: &Value, new: Option<&Value>) -> Result<bool> {
    let is_new = |pod: &Value| controller(&pod["metadata"]).is_some_and(|of| new.is_some_and(|new| of["uid"] == new["metadata"]["uid"]));
    Ok(all(PODS, json!({ "namespace": it["metadata"]["namespace"] }))?.iter().any(|pod| selects(&it["spec"]["selector"], &pod["metadata"]["labels"]) && !over(pod) && !is_new(pod)))
}

/// Says how far it is. `kubectl rollout status` waits for what is said here.
fn say(it: &Value, sets: &[Value], new: Option<usize>, wants: Wants, made: Option<String>) -> Result {
    let (was, sum) = (&it["status"], |of: &str| sets.iter().map(|set| int(&set["status"][of])).sum::<i64>());
    let (replicas, ready, available, updated) = (sum("replicas"), sum("readyReplicas"), sum("availableReplicas"), new.map_or(0, |new| int(&sets[new]["status"]["replicas"])));
    let mut next = json!({
        "observedGeneration": it["metadata"]["generation"], "replicas": replicas, "updatedReplicas": updated, "readyReplicas": ready, "availableReplicas": available,
        "unavailableReplicas": (sets.iter().map(wanted).sum::<i64>() - available).max(0), "conditions": was["conditions"],
    });
    let at = json!({ "lastUpdateTime": dates::written(now()) });
    let mut stamp = |which: &str, is: &str, reason: &str, message: String, anew: bool| {
        let had = condition(&next, which);
        if anew || had["status"] != is || had["reason"] != reason {
            next["conditions"] = with(&next, which, is, reason, message, at.clone());
        }
    };
    if available >= wants.replicas - wants.unavailable {
        stamp("Available", "True", "MinimumReplicasAvailable", "Deployment has minimum availability.".into(), false);
    } else {
        stamp("Available", "False", "MinimumReplicasUnavailable", "Deployment does not have minimum availability.".into(), false);
    }
    // Whether an update gets anywhere. (`kubectl rollout status` gives up where nothing has moved for so long.)
    let (had, deadline, paused) = (condition(was, "Progressing"), int(&it["spec"]["progressDeadlineSeconds"]), it["spec"]["paused"] == true);
    let about = new.map_or_else(|| format!("Deployment \"{}\"", text(&it["metadata"]["name"])), |new| format!("ReplicaSet \"{}\"", text(&sets[new]["metadata"]["name"])));
    let done = [updated, replicas, available] == [wants.replicas; 3];
    let moved = updated > int(&was["updatedReplicas"]) || replicas - updated < int(&was["replicas"]) - int(&was["updatedReplicas"]) || ready > int(&was["readyReplicas"]) || available > int(&was["availableReplicas"]);
    let stands = if had.is_null() || had["reason"] == "NewReplicaSetAvailable" { 0 } else { (now() as i64 - dates::read(&text(&had["lastUpdateTime"])) as i64) / 1000 };
    let mut wait = None;
    if paused {
        stamp("Progressing", "Unknown", "DeploymentPaused", "Deployment is paused".into(), false);
    } else if had["reason"] == "DeploymentPaused" {
        stamp("Progressing", "Unknown", "DeploymentResumed", "Deployment is resumed".into(), false);
        wait = Some(deadline);
    } else if let Some(made) = made {
        stamp("Progressing", "True", "NewReplicaSetCreated", format!("Created new replica set \"{made}\""), true);
        wait = Some(deadline);
    } else if done {
        stamp("Progressing", "True", "NewReplicaSetAvailable", format!("{about} has successfully progressed."), false);
    } else if had["reason"] == "NewReplicaSetAvailable" && replicas == updated {
        // It was done, and is only short of a pod or two.
    } else if moved {
        stamp("Progressing", "True", "ReplicaSetUpdated", format!("{about} is progressing."), true);
        wait = Some(deadline);
    } else if stands >= deadline {
        stamp("Progressing", "False", "ProgressDeadlineExceeded", format!("{about} has timed out progressing."), false);
        #[cfg(feature = "back")]
        back::go(it, sets, new)?;
    } else {
        // Nobody will tell it that nothing moves: it looks again when the time is over.
        wait = Some(deadline - stands);
    }
    status(DEPLOYMENTS, it, next)?;
    if done {
        forget(it, sets, new)?;
    }
    if let Some(s) = wait {
        again(s.clamp(1, 86_400) as u32)?;
    }
    Ok(Value::Null)
}

/// How many of the versions before are kept, to go back to: ten, if nothing else is said (`revisionHistoryLimit`).
fn forget(it: &Value, sets: &[Value], new: Option<usize>) -> Result<()> {
    let mut old: Vec<&Value> = sets.iter().enumerate().filter(|(n, set)| Some(*n) != new && wanted(set) == 0 && int(&set["status"]["replicas"]) == 0 && !going(set)).map(|(_, set)| set).collect();
    old.sort_by_key(|set| number(set, REVISION));
    let many = old.len().saturating_sub(it["spec"]["revisionHistoryLimit"].as_i64().unwrap_or(10).max(0) as usize);
    old.iter().take(many).try_for_each(|set| delete(REPLICASETS, set))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_template_has_the_same_name_and_another_has_another() {
        let of = |image: &str| json!({ "spec": { "template": { "metadata": { "labels": { "app": "hello", HASH: "x" } }, "spec": { "containers": [{ "image": image }] } } } });
        assert_eq!(template(&of("hello:1"))["metadata"]["labels"], json!({ "app": "hello" }));
        let name = hash(&template(&of("hello:1")));
        assert_eq!(name, hash(&template(&of("hello:1"))));
        assert_ne!(name, hash(&template(&of("hello:2"))));
        assert!(name.len() <= 10 && name.bytes().all(|c| b"bcdfghjklmnpqrstvwxz2456789".contains(&c)));
    }
}
