//! A rule about what may be changed in Kafka, for some topics or groups. Whoever is responsible for them installs it for their own.
//!
//! Configuration, of which each part may be left out and then goes for all: `what` it is about (`["topics.delete"]`), `on` which (`["payments.*"]`), in which `clusters`; `may`: the groups
//! of people whom it does not hold; what it `says`, and which `team` says so. Then the change is refused. With `agree`, the name of a group, somebody of that group has to agree to it first instead, and with
//! `refuses: false` it only says something, to whoever is about to do it.
use appd::*;

component!(handle);

fn handle(request: &Request) -> Result {
    match request.target() {
        ("activate", _) => register("changes", "rule", &installed_as(), Value::Null, Some("Rule")).map(|()| Value::Null),
        ("Rule", "says") => {
            let (rule, change) = (config(), request.arg(0));
            let about = |of: &str, is: &Value| rule[of].is_null() || list(&rule[of]).iter().any(|name| named(&text(name), &text(is)));
            let may = list(&change["by"]["groups"]).iter().any(|group| list(&rule["may"]).contains(group));
            let holds = !may && about("what", &change["what"]) && about("on", &change["on"]) && about("clusters", &change["cluster"]);
            Ok(if holds { json!({ "text": rule["says"], "team": rule["team"], "agree": rule["agree"], "refuses": rule["agree"].is_null() && rule["refuses"] != false }) } else { Value::Null })
        }
        _ => unknown(request),
    }
}
/// `payments.*` is whatever begins with `payments.`.
fn named(name: &str, is: &str) -> bool { name == is || name.strip_suffix('*').is_some_and(|start| is.starts_with(start)) }
