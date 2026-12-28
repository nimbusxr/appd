//! Who may do what in a cluster: Kafka's ACLs.
use appd::*;
use kafka::{change, error, look, question, refuse_fields, Work};

component!(handle);

/// Kafka writes each of these as a number: its place here.
const KINDS: [&str; 8] = ["", "any", "topic", "group", "cluster", "transaction", "token", "user"];
const DOES: [&str; 16] = ["", "any", "all", "read", "write", "create", "delete", "alter", "describe", "cluster-action", "describe-configs", "alter-configs", "idempotent-write", "create-tokens", "describe-tokens", "two-phase-commit"];
fn number(of: &[&str], word: &Value) -> Option<i64> { of.iter().position(|w| !w.is_empty() && word == w).map(|n| n as i64) }
fn word(of: &[&'static str], number: &Value) -> &'static str { of.get(int(number) as usize).copied().unwrap_or("") }

/// Anything, in a question.
const ANY: i64 = 1;

fn handle(request: &Request) -> Result {
    if request.target().0 == "activate" { return kafka::does("acls"); }
    kafka::answers(request, |what, cluster, with| match what {
        "add" | "remove" => changes(cluster, with, what == "add"),
        _ => all(cluster, with),
    })
}

fn all(cluster: &str, with: &Value) -> Result {
    let asked = json!({ "resourceTypeFilter": ANY, "patternTypeFilter": ANY, "operation": ANY, "permissionType": ANY, "principalFilter": with["who"].as_str() });
    let said = look(cluster, json!([]), vec![question(Value::Null, "DescribeAcls", asked)])?.next()?;
    if int(&said["errorCode"]) == 54 { return Ok(json!({ "on": false, "why": "This cluster lets everybody do everything: it was started without an authorizer", "acls": [] })); }
    if let Some(e) = error(&said["errorCode"], &said["errorMessage"]) { return Err(e); }
    let topic = with["topic"].as_str();
    let acls: Vec<Value> = list(&said["resources"]).iter().filter(|r| topic.is_none_or(|topic| word(&KINDS, &r["resourceType"]) == "topic" && decides(r, topic))).flat_map(|r| {
        let everything = r["resourceName"] == "*";
        list(&r["acls"]).into_iter().map(|acl| json!({ "who": acl["principal"], "from": acl["host"], "may": acl["permissionType"] == 3, "what": word(&DOES, &acl["operation"]), "kind": word(&KINDS, &r["resourceType"]), "name": r["resourceName"],
            "match": if everything { "any" } else if r["patternType"] == 4 { "prefix" } else { "exact" } })).collect::<Vec<_>>()
    }).collect();
    Ok(json!({ "on": true, "why": null, "acls": acls }))
}
fn decides(resource: &Value, topic: &str) -> bool { let name = text(&resource["resourceName"]); name == "*" || name == topic || (resource["patternType"] == 4 && topic.starts_with(&name)) }

fn changes(cluster: &str, with: &Value, adds: bool) -> Result { change(cluster, if adds { "acls.add" } else { "acls.remove" }, with, || changed(cluster, with, adds)) }
fn changed(cluster: &str, with: &Value, adds: bool) -> Result<Work> {
    let acls = list(&with["acls"]);
    if acls.is_empty() { return refuse_fields(422, "Nothing was said that is to change", [("acls", "At least one")]); }
    let (mut wrong, mut asked) = (Vec::new(), Vec::new());
    for (n, acl) in acls.iter().enumerate() {
        let (kind, does, prefix) = (number(&KINDS, &acl["kind"]), number(&DOES, &acl["what"]), acl["match"] == "prefix");
        let mut says = |field: &str, why: String| wrong.push((format!("acls.{n}.{field}"), why));
        if kind.is_none_or(|k| k == ANY) { says("kind", format!("One of {}", KINDS[2..].join(", "))); }
        if does.is_none_or(|d| d == ANY) { says("what", format!("One of {}", DOES[2..].join(", "))); }
        if !text(&acl["who"]).starts_with("User:") { says("who", "Kafka writes it \"User:name\"".into()); }
        if text(&acl["name"]).is_empty() { says("name", "This is missing".into()); }
        let (pattern, may, from) = (if prefix { 4 } else { 3 }, if acl["may"] == false { 2 } else { 3 }, acl["from"].as_str().unwrap_or("*"));
        asked.push(if adds { json!({ "resourceType": kind, "resourceName": acl["name"], "resourcePatternType": pattern, "principal": acl["who"], "host": from, "operation": does, "permissionType": may }) }
            else { json!({ "resourceTypeFilter": kind, "resourceNameFilter": acl["name"], "patternTypeFilter": pattern, "principalFilter": acl["who"], "hostFilter": from, "operation": does, "permissionType": may }) });
    }
    if wrong.is_empty() {
        let known = list(&all(cluster, &json!({}))?["acls"]);
        let same = |a: &Value, b: &Value| ["who", "what", "kind", "name"].iter().all(|of| a[*of] == b[*of]) && a["may"] == (b["may"] != false) && a["from"] == b["from"].as_str().unwrap_or("*") && (a["match"] == "prefix") == (b["match"] == "prefix");
        for (n, acl) in acls.iter().enumerate() { if known.iter().any(|one| same(one, acl)) == adds { wrong.push((format!("acls.{n}"), if adds { "There is this rule already" } else { "There is no such rule" }.into())); } }
    }
    if !wrong.is_empty() { return refuse_fields(422, "These rules cannot be changed so", wrong); }
    let on = { let mut who: Vec<String> = acls.iter().map(|a| text(&a["who"])).collect(); who.dedup(); who.join(", ") };
    let (message, field) = if adds { ("CreateAcls", "creations") } else { ("DeleteAcls", "filters") };
    Ok(Work::of(&on, with, Value::Null, json!({ if adds { "added" } else { "removed" }: acls.len() }), vec![question("controller", message, json!({ field: asked }))]))
}
