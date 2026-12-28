//! What is done with messages that failed: they go back to where they were, or somebody has dealt with them otherwise.
use crate::At;
use appd::*;
use kafka_pieces::{because, checks, count, does, fact, would};

pub fn title(what: &str) -> &'static str { if what == "send" { "Send back" } else { "Leave them" } }

/// So many go at once at most.
const MOST: i64 = 2_000;

/// How many of them. `first` of them, where there are more, for whoever wants to see whether it helps.
fn how_many(open: i64, first: &str) -> Value {
    let mut options: Vec<Value> = [1, 10, 100].iter().filter(|n| **n < open).map(|n| json!({ "is": n.to_string(), "label": count(*n, "message") })).collect();
    let all = open.min(MOST);
    options.push(json!({ "is": all.to_string(), "label": if all < open { format!("{} (the most at once)", count(all, "message")) } else if open == 1 { "The one there is".into() } else { format!("All {all}") } }));
    let is = if options.iter().any(|o| o["is"] == first) { first.to_string() } else { all.to_string() };
    json!({ "name": "first", "label": "How many", "is": is, "options": options, "says": "The oldest go first" })
}

pub fn form(at: &At, r: &Value, what: &str) -> Result<Vec<Value>> {
    let chosen = screens::chosen;
    let open = int(&r["open"]);
    if open == 0 { return refuse(409, "None of these are left: they were sent back, or somebody has dealt with them"); }
    let send = what == "send";
    let mut inputs = vec![how_many(open, if send { "10" } else { "" })];
    let mut body = json!({ "topic": at.topic, "reason": at.reason, "first": chosen("first") });
    let mut first = json!({ "topic": at.topic, "reason": at.reason, "first": inputs[0]["is"] });
    if send {
        inputs.push(json!({ "name": "to", "label": "To", "is": r["topic"], "as": "code", "says": if r["topic"].is_null() { "Nobody wrote down which topic they were in" } else { "The topic they were in" } }));
        inputs.push(json!({ "name": "how", "label": "Their value", "is": "", "options": [{ "is": "", "label": "As it is" }, { "is": "set", "label": "With one field corrected" }] }));
        inputs.push(json!({ "name": "field", "label": "Field", "as": "code", "when": { "input": "how", "is": ["set"] }, "says": "One that is in another is written like order.total" }));
        inputs.push(json!({ "name": "value", "label": "Its value", "as": "code", "when": { "input": "how", "is": ["set"] }, "says": "The same in each of them. Everything else stays as it is" }));
        for name in ["to", "how", "field", "value"] { body[name] = chosen(name); }
        first["to"] = r["topic"].clone();
    }
    let tries = checks(format!("/clusters/{}/reason/would/{what}", at.cluster), body.clone());
    inputs.push(because());
    body["because"] = chosen("because");
    let would = comes_to(&at.cluster, what, &first)?;
    Ok(vec![json!({ "form": { "name": what, "inputs": inputs, "would": would, "tries": tries, "does": [does("", "POST", format!("/clusters/{}/reason/changed/{what}", at.cluster), body, &at.cluster)] } })])
}

/// What somebody typed as the value of a field: a number, true or false where it is one, and a text otherwise.
fn typed(is: &str) -> Value {
    let is = is.trim();
    match parse(is) { Value::Null if is != "null" => json!(is), it => it }
}

pub fn made(cluster: &str, what: &str, with: &Value, only_tried: bool) -> Result {
    let mut asked = json!({ "topic": with["topic"], "reason": with["reason"], "first": text(&with["first"]).parse::<i64>().ok(), "because": with["because"] });
    if only_tried { asked["try"] = json!(true); }
    if what == "send" {
        asked["to"] = json!(Some(text(&with["to"]).trim().to_string()).filter(|to| !to.is_empty()));
        if with["how"] == "set" {
            let field = text(&with["field"]).trim().to_string();
            if field.is_empty() { return refuse(422, "Which field is to be corrected?"); }
            asked["set"] = json!({ field: typed(&text(&with["value"])) });
        }
    } else if what != "leave" { return refuse(404, "There is no such change"); }
    call("failed", what, json!([cluster, asked]))
}

pub fn comes_to(cluster: &str, what: &str, with: &Value) -> Result {
    // (Where to, or which field, was not said yet.)
    if what == "send" && (text(&with["to"]).trim().is_empty() || (with["how"] == "set" && text(&with["field"]).trim().is_empty())) { return Ok(json!({ "pieces": [], "button": title(what), "idle": true })); }
    let said = made(cluster, what, with, true)?;
    let n = list(&said["messages"]).len() as i64;
    if what != "send" {
        let note = json!({ "note": { "title": format!("{} {} not counted any more", count(n, "message"), if n == 1 { "is" } else { "are" }), "text": "Nothing is sent. They stay in their topic, for whoever wants to see them.", "sign": "ok" } });
        return Ok(would(&said, title(what), false, vec![note]));
    }
    let mut pieces = vec![json!({ "pairs": { "pairs": [fact("Messages", &json!(n), "number"), fact("To", &said["to"], "text")] } }), read_by(&list(&said["readBy"]).iter().map(text).collect::<Vec<_>>())];
    if with["how"] == "set" { pieces.insert(1, json!({ "pairs": { "title": "Corrected in each", "pairs": [fact(text(&with["field"]).trim(), &json!(typed(&text(&with["value"])).to_string()), "data")], "code": true } })); }
    Ok(would(&said, title(what), false, pieces))
}
/// Kafka gives a message to a topic, and not to one group: all of them get it once more.
fn read_by(groups: &[String]) -> Value {
    json!({ "note": match groups {
        [] => json!({ "title": "No consumer group reads this topic", "text": "Nobody is given them, until one does.", "sign": "warn" }),
        [one] => json!({ "title": format!("{one} is given them once more"), "text": "No other consumer group reads this topic.", "sign": "ok" }),
        all => json!({ "title": format!("{} are given them once more", count(all.len() as i64, "consumer group")), "text": format!("Not only the one that failed: {}. Those that had no trouble with a message handle it a second time.", all.join(", ")), "sign": "warn" }),
    } })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_few_are_sent_back_first_and_all_are_left_alone_at_once() {
        let is = |open: i64, first: &str| { let input = how_many(open, first); (text(&input["is"]), list(&input["options"]).iter().map(|o| text(&o["label"])).collect::<Vec<_>>().join(", ")) };
        assert_eq!(is(214, "10"), ("10".into(), "1 message, 10 messages, 100 messages, All 214".into()));
        assert_eq!(is(6, "10"), ("6".into(), "1 message, All 6".into()));
        assert_eq!(is(1, "10"), ("1".into(), "The one there is".into()));
        assert_eq!(is(9000, ""), ("2000".into(), "1 message, 10 messages, 100 messages, 2,000 messages (the most at once)".into()));
    }

    #[test]
    fn what_is_typed_is_a_number_where_it_is_one() {
        assert_eq!([typed("12.5"), typed("true"), typed(" EUR "), typed("null"), typed("\"7\"")], [json!(12.5), json!(true), json!("EUR"), Value::Null, json!("7")]);
    }

    #[test]
    fn who_reads_them_again_is_said() {
        assert_eq!(read_by(&["ledger".into(), "capture".into()])["note"]["title"], "2 consumer groups are given them once more");
        assert_eq!(read_by(&[])["note"]["sign"], "warn");
    }
}
