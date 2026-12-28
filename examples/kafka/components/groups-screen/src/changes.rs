//! What can be changed of a group: where it goes on reading, and that it is there at all. Each says what it would come to before anybody does it.
use appd::*;
use kafka_pieces::{because, checks, count, does, fact, offsets, would};

pub fn title(what: &str, group: &str) -> String {
    match what { "move" => format!("Move the offsets of {group}"), "forget" => format!("Forget a topic of {group}"), "back" => format!("Put the offsets of {group} back"), _ => format!("Delete {group}") }
}

/// What there is to fill in for one of them. `of`: the change after which it is put back.
pub fn form(cluster: &str, group: &str, what: &str, of: &str) -> Result<Vec<Value>> {
    // (A group may be called anything, "a/b" too, so its name is in the body and not in the address.)
    let (chosen, at) = (screens::chosen, format!("/clusters/{cluster}/group"));
    let (mut inputs, mut body) = (vec![], json!({ "group": group }));
    if what == "move" || what == "forget" {
        let topics = list(&call("groups", "get", json!([cluster, { "group": group }]))?["topics"]);
        let Some(first) = topics.iter().max_by_key(|t| int(&t["lag"])) else { return refuse(404, format!("{group} reads no topic")) };
        // (Of one there is nothing to choose.)
        if topics.len() == 1 { body["topic"] = first["topic"].clone(); } else {
            inputs.push(json!({ "name": "topic", "label": "Topic", "is": first["topic"], "options": topics.iter().map(|t| json!({ "is": t["topic"], "label": t["topic"] })).collect::<Vec<_>>() }));
            body["topic"] = chosen("topic");
        }
    }
    if what == "move" {
        inputs.extend([
            json!({ "name": "to", "label": "Where it goes on", "is": "earliest", "options": [{ "is": "earliest", "label": "Oldest" }, { "is": "latest", "label": "Newest" }, { "is": "time", "label": "Time" }, { "is": "offset", "label": "Offset" }] }),
            json!({ "name": "time", "label": "From the first message at", "as": "moment", "is": (now().saturating_sub(3_600_000)).to_string(), "when": { "input": "to", "is": ["time"] } }),
            json!({ "name": "offset", "label": "From this offset, in each partition", "as": "number", "is": "0", "when": { "input": "to", "is": ["offset"] } }),
        ]);
        for name in ["to", "time", "offset"] { body[name] = chosen(name); }
    }
    if what == "back" { body["of"] = json!(of); }
    let first: Map<String, Value> = inputs.iter().map(|input| (text(&input["name"]), input["is"].clone())).chain(["topic", "of"].iter().filter(|name| body[**name].is_string()).map(|name| (name.to_string(), body[*name].clone()))).collect();
    let tries = if inputs.is_empty() { Value::Null } else { checks(format!("{at}/would/{what}"), body.clone()) };
    inputs.push(because());
    if what == "delete" { inputs.push(json!({ "name": "sure", "label": "Write the group's name to go on", "match": group, "as": "code" })); }
    body["because"] = chosen("because");
    let does = does("", "POST", format!("{at}/changed/{what}"), body, cluster);
    Ok(vec![json!({ "form": { "name": format!("{what} {of}"), "inputs": inputs, "would": comes_to(cluster, group, what, &Value::Object(first))?, "tries": tries, "does": [does] } })])
}

/// One of them, made or only tried. `with`: what was filled in.
pub fn made(cluster: &str, group: &str, what: &str, with: &Value, only_tried: bool) -> Result {
    let mut asked = json!({ "group": group, "topic": with["topic"], "because": with["because"] });
    if only_tried { asked["try"] = json!(true); }
    if what == "move" { asked["to"] = to(with)?; }
    if what == "back" { asked["change"] = with["of"].clone(); }
    if !["move", "forget", "back", "delete"].contains(&what) { return refuse(404, "There is no such change"); }
    call("groups", what, json!([cluster, asked]))
}
/// Where it is to go on, as `groups` takes it.
fn to(with: &Value) -> Result {
    let (kind, number) = (text(&with["to"]), |name: &str| text(&with[name]).trim().parse::<i64>().ok().filter(|n| *n >= 0));
    match kind.as_str() {
        "time" => number("time").map_or_else(|| refuse(422, "From when on?").at("time", "Say a day and a time"), |time| Ok(json!({ "time": time }))),
        "offset" => number("offset").map_or_else(|| refuse(422, "From which offset on?").at("offset", "This has to be a number"), |offset| Ok(json!({ "offset": offset }))),
        _ => Ok(json!(kind)),
    }
}

pub fn comes_to(cluster: &str, group: &str, what: &str, with: &Value) -> Result {
    let said = made(cluster, group, what, with, true)?;
    let (mut pieces, mut stays) = (vec![], false);
    let members = match said["members"].as_i64() { Some(members) => members, None => list(&call("groups", "get", json!([cluster, { "group": group }]))?["members"]).len() as i64 };
    match what {
        "forget" => pieces.push(json!({ "note": { "title": format!("{group} has {} of this topic still to read", count(int(&said["unread"]), "message")), "text": "If it reads the topic again, it begins where its own configuration says: at the newest, or at the oldest.", "sign": "warn" } })),
        "delete" => pieces.push(json!({ "note": { "title": "Kafka forgets how far it was", "text": "A group with this name is there again as soon as a consumer connects with it, and begins where its own configuration says. Its offsets can be put back from Changes.", "sign": "warn" } })),
        _ => {
            // (Put back where it has no offsets now, there is nothing to count from.)
            if list(&said["partitions"]).iter().any(|p| p["from"].is_number()) { pieces.push(json!({ "figures": [fact("messages it reads again", &said["again"], "many"), fact("messages it never reads", &said["skipped"], "many")] })); }
            let moved = offsets(&said, "Now", "Then");
            stays = moved.is_none();
            pieces.push(moved.unwrap_or_else(|| json!({ "note": { "title": "It is there already", "sign": "ok" } })));
        }
    }
    // Kafka changes only groups that nobody is in: with members it is no use to press anything.
    if members > 0 { pieces.insert(0, json!({ "note": { "title": format!("Stop {} first", if members == 1 { "its member".to_string() } else { format!("its {}", count(members, "member")) }), "text": "Kafka changes only groups that nobody is in.", "sign": "warn" } })); }
    let mut would = would(&said, match what { "move" => "Move", "forget" => "Forget the topic", "back" => "Put back", _ => "Delete" }, what == "delete" || what == "forget", pieces);
    if members > 0 { would["button"] = Value::Null; } else if stays { would["idle"] = json!(true); }
    Ok(would)
}
