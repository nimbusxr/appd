//! What a change is about, for whoever has to agree to it, and for whoever reads later what was done: which access rule, which
//! settings, what schema, who reads what goes. (What it came to, before and after, is in `did`.)
use appd::*;
use kafka_pieces::{acl, fact};

/// So many are named one by one.
const NAMED: usize = 20;

/// `of`: a line of `changes`; `did`: what it comes to, or came to.
pub fn asked(cluster: &str, of: &Value, did: &Value) -> Vec<Value> {
    let (what, with, on) = (text(&of["what"]), &of["with"], text(&of["on"]));
    let (mut pairs, mut pieces) = (vec![], vec![]);
    let to = |screen: &str, name: &str, of: &Value| json!({ "is": of, "to": screens::to(screen, &[("cluster", cluster), (name, &text(of))]) });
    let topic = |label: &str, of: &Value| fact(label, &to("cluster/topic", "topic", of), "text");
    match what.as_str() {
        "acls.add" | "acls.remove" => pairs.extend(some(list(&with["acls"]), "Rule", |rule| {
            let from = text(&rule["from"]);
            json!(format!("{} {}{}", acl::may(rule), acl::on(rule), if from.is_empty() || from == "*" { String::new() } else { format!(", from {from}") }))
        })),
        "topics.create" => pairs.extend(list(&did["topic"]["settings"]).iter().map(|s| fact(&text(&s["name"]), &s["value"], "code"))),
        "topics.empty" | "topics.delete" => pairs.extend(some(list(&did["readBy"]), "Read by", |group| to("cluster/group", "group", &group["group"]))),
        "messages.send" => if let [message] = &list(&with["messages"])[..] {
            pairs.push(fact("Key", &json!({ "is": message["key"], "none": "none" }), "code"));
            pairs.push(fact("Value", &json!({ "is": message["bytes"], "none": "none" }), "size"));
        },
        "groups.delete" => pairs.extend(some(list(&did["topics"]), "It read", |one| to("cluster/topic", "topic", one))),
        "groups.forget" => pairs.push(topic("Topic", &with["topic"])),
        "groups.back" => pairs.push(fact("As before", &json!({ "is": "this change", "to": screens::to("cluster/change", &[("cluster", cluster), ("change", &text(&with["change"]))]) }), "text")),
        "schemas.add" => {
            pairs.extend(some(list(&with["references"]), "Refers to", |one| json!(format!("{}, version {}", text(&one["subject"]), text(&one["version"])))));
            pieces.push(json!({ "code": { "title": "Schema", "text": with["text"], "as": if with["kind"] == "protobuf" { "text" } else { "json" } } }));
        }
        "schemas.delete" => pairs.extend(some(list(&did["topics"]), "Used by", |one| to("cluster/topic", "topic", one))),
        "connectors.create" => pieces.push(json!({ "code": { "title": "Settings", "text": did["connector"]["settings"].to_string(), "as": "json" } })),
        "connectors.restart" => pairs.push(fact("What", &json!(match with["task"].as_i64() { Some(task) => format!("task {task}"), _ if with["only"] == "all" => "all of it".into(), _ => "only what has failed".into() }), "text")),
        "connectors.delete" => pairs.extend(some(list(&did["topics"]), "Its topic", |one| to("cluster/topic", "topic", one))),
        "failed.send" | "failed.leave" => {
            if !did["in"].is_null() && did["in"] != on.as_str() { pairs.push(topic("Put aside in", &did["in"])); }
            pairs.extend(with["set"].as_object().into_iter().flatten().map(|(field, value)| fact(&format!("{field} becomes"), &json!(value.to_string()), "code")));
        }
        _ => {}
    }
    if !pairs.is_empty() { pieces.insert(0, json!({ "pairs": { "pairs": pairs } })); }
    pieces
}

/// The first of them, each under this label, and how many more there are.
fn some(of: Vec<Value>, label: &str, says: impl Fn(&Value) -> Value) -> Vec<Value> {
    let mut pairs: Vec<Value> = of.iter().take(NAMED).map(|one| fact(label, &says(one), "text")).collect();
    if of.len() > NAMED { pairs.push(fact("And", &json!(format!("{} more", of.len() - NAMED)), "text")); }
    pairs
}

#[cfg(test)]
mod tests {
    use super::*;

    /// All that is said, as somebody reads it.
    fn read(what: &str, with: Value, did: Value) -> String {
        let said = asked("small", &json!({ "what": what, "on": "books.lent", "with": with }), &did);
        said.iter().flat_map(|piece| if piece["code"].is_object() { vec![format!("{}: {}", text(&piece["code"]["title"]), text(&piece["code"]["text"]))] } else {
            list(&piece["pairs"]["pairs"]).iter().map(|p| format!("{}: {}", text(&p["label"]), text(p["is"].get("is").unwrap_or(&p["is"])))).collect()
        }).collect::<Vec<_>>().join("; ")
    }

    #[test]
    fn whoever_agrees_reads_what_to() {
        let rule = |from: &str| json!({ "from": from, "kind": "topic", "match": "prefix", "may": true, "name": "books.", "what": "read", "who": "User:loans" });
        assert_eq!(read("acls.add", json!({ "acls": [rule("*"), rule("10.0.0.7")] }), json!({ "added": 2 })), "Rule: may read topics that begin with books.; Rule: may read topics that begin with books., from 10.0.0.7");
        assert_eq!(read("connectors.create", json!({}), json!({ "connector": { "settings": { "file": "/tmp/books" } } })), "Settings: {\"file\":\"/tmp/books\"}");
        assert_eq!(read("schemas.add", json!({ "kind": "avro", "references": [], "text": "\"string\"" }), json!({ "version": 2 })), "Schema: \"string\"");
        assert_eq!(read("failed.send", json!({ "reason": "1", "set": { "days": 14 } }), json!({ "in": "books.lent.dlt" })), "Put aside in: books.lent.dlt; days becomes: 14");
        assert_eq!(read("topics.delete", json!({}), json!({ "readBy": [{ "group": "loans" }] })), "Read by: loans");
        assert_eq!(read("connectors.restart", json!({ "task": 0 }), json!({})), "What: task 0");
        assert_eq!(read("topics.grow", json!({ "to": 3 }), json!({ "from": 1, "to": 3 })), "");
    }

    #[test]
    fn a_long_list_ends_with_how_many_more_there_are() {
        let groups: Vec<Value> = (0..23).map(|n| json!({ "group": format!("loans-{n}") })).collect();
        assert!(read("topics.empty", json!({}), json!({ "readBy": groups })).ends_with("Read by: loans-19; And: 3 more"));
    }
}
