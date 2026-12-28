//! An access rule, in words.
use appd::*;

/// "may read", "may not write to": what it is about comes after it.
pub fn may(rule: &Value) -> String { format!("may{} {}", if rule["may"] == false { " not" } else { "" }, match text(&rule["what"]).as_str() { "all" => "do everything with".into(), "write" => "write to".into(), "describe" => "see".into(), "describe-configs" => "read the settings of".into(), "alter-configs" => "change the settings of".into(), what => what.replace('-', " ") }) }
/// "topic orders.placed", "topics that begin with orders.", "all topics".
pub fn on(rule: &Value) -> String {
    let (kind, name) = (text(&rule["kind"]), text(&rule["name"]));
    match (kind.as_str(), text(&rule["match"]).as_str()) { ("cluster", _) => "the cluster".into(), (_, "any") => format!("all {kind}s"), (_, "prefix") => format!("{kind}s that begin with {name}"), _ => format!("{kind} {name}") }
}
