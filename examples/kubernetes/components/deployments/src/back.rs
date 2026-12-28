//! An update that gets nowhere for as long as the deployment gives it (`progressDeadlineSeconds`) is taken back, as somebody would with
//! `kubectl rollout undo`: the deployment says again what the version before said, and the rest is an update like any other.
use crate::{number, template, ME, REVISION};
use appd::*;
use kubernetes::*;

/// A version that got nowhere has this annotation, so that nobody goes back to it.
const GAVE_UP: &str = "appd/gave-up";

pub fn go(it: &Value, sets: &[Value], new: Option<usize>) -> Result<()> {
    let gave_up = |set: &Value| !set["metadata"]["annotations"][GAVE_UP].is_null();
    let Some(new) = new.map(|new| &sets[new]) else { return Ok(()) };
    let Some(before) = sets.iter().filter(|set| set["metadata"]["uid"] != new["metadata"]["uid"] && !gave_up(set)).max_by_key(|set| number(set, REVISION)) else { return Ok(()) };
    patch(REPLICASETS, new, json!({ "metadata": { "annotations": { GAVE_UP: dates::written(now()) } } }))?;
    patch(DEPLOYMENTS, it, json!({ "spec": { "template": difference(&template(it), &template(before)) } }))?;
    warning(it, "DeploymentRollback", format!("Rolled back deployment \"{}\" to revision {}: revision {} got nowhere for {} seconds", text(&it["metadata"]["name"]), number(before, REVISION), number(new, REVISION), int(&it["spec"]["progressDeadlineSeconds"])), ME)
}

/// The patch that makes one the other: what only the first has is taken out.
fn difference(from: &Value, to: &Value) -> Value {
    let (Some(had), Some(has)) = (from.as_object(), to.as_object()) else { return to.clone() };
    let gone = had.keys().filter(|name| !has.contains_key(*name)).map(|name| (name.clone(), Value::Null));
    Value::Object(gone.chain(has.iter().filter(|(name, is)| had.get(*name) != Some(is)).map(|(name, is)| (name.clone(), difference(&from[name], is)))).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_patch_says_what_changed_and_what_is_gone() {
        let (from, to) = (json!({ "a": 1, "b": { "c": 1, "d": [1] }, "e": 5 }), json!({ "a": 1, "b": { "d": [2] }, "f": { "g": 6 } }));
        assert_eq!(difference(&from, &to), json!({ "b": { "c": null, "d": [2] }, "e": null, "f": { "g": 6 } }));
    }
}
