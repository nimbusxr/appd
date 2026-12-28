//! All that somebody should look at in a cluster, the worst first: which group stands still, which connector has failed, where messages are about to be lost.
use appd::*;
use appd::screens::{Panel, Way};
use kafka_pieces::{again, shown, sign, FACE};

component!(handle);

fn handle(request: &Request) -> Result {
    match request.target() {
        ("activate", _) => {
            FACE.screen("cluster/:cluster/attention", "Needs a look")?;
            FACE.panel(Panel::new("attention").screen("cluster/attention").entrypoint("Attention"))?;
            FACE.nav(Way::new("attention").label("Needs a look").to("cluster/attention").icon("attention").order(10).entrypoint("Way"))?;
            Ok(Value::Null)
        }
        // How many there are, wherever one is in this cluster. (Who cannot be told now is told nothing: the rest of the page does not wait for it.)
        ("Way", "badge") => {
            let cluster = screens::Asked::of(request.arg(0)).param("cluster");
            let many = if cluster.is_empty() { 0 } else { all(&cluster).map_or(0, |(all, _)| all.len()) };
            Ok(if many > 0 { json!({ "badge": many }) } else { json!({}) })
        }
        ("Attention", "render") => shown(attention(&screens::Asked::of(request.arg(0)).param("cluster"))),
        _ => unknown(request),
    }
}

/// What there is, and when somebody last looked.
fn all(cluster: &str) -> Result<(Vec<Value>, Value)> {
    let said = call("watch", "attention", json!([cluster]))?;
    Ok((once(list(&said["attention"])), said["at"].clone()))
}
/// A connector that has failed is not in its group any more: that is one trouble, and not two.
fn once(all: Vec<Value>) -> Vec<Value> {
    let connectors: Vec<String> = all.iter().filter(|one| one["connector"].is_string()).map(|one| format!("connect-{}", text(&one["connector"]))).collect();
    all.into_iter().filter(|one| !connectors.contains(&text(&one["group"]))).collect()
}

fn attention(cluster: &str) -> Result<Vec<Value>> {
    let (all, at) = all(cluster)?;
    let mut pieces = vec![again(15), json!({ "head": { "title": "Needs a look", "text": "What is wrong or soon will be, the worst first. Level looks once a minute.", "facts": if int(&at) == 0 { json!([]) } else { json!([{ "label": "last looked", "is": at, "as": "when" }]) } } })];
    if int(&at) == 0 { pieces.push(json!({ "note": { "title": "Level has not seen this cluster yet", "text": "It looks once a minute. If this stays, Kafka does not answer.", "sign": "moving" } })); return Ok(pieces); }
    // (Level looks once a minute. Where that was longer ago nobody answered, and nobody knows whether all is well.)
    if minute() as i64 - int(&at) > 150_000 { pieces.push(json!({ "note": { "title": "Kafka has not answered since then", "text": if all.is_empty() { "Nothing needed a look before that. How it is now, nobody knows." } else { "What is below is from before that." }, "sign": "broken", "tone": "bad" } })); }
    else if all.is_empty() { pieces.push(json!({ "note": { "title": "Nothing needs a look", "text": "Every partition has a leader, every group keeps up, and nothing failed.", "sign": "ok" } })); }
    pieces.extend(all.iter().map(|one| entry(cluster, one)));
    Ok(pieces)
}

/// One of them: what it is about, what is wrong with it, and where one goes from there.
fn entry(cluster: &str, one: &Value) -> Value {
    let (sign, _) = sign(&one["how"]);
    let to = |screen: &str, with: &[(&str, &Value)]| { let with: Vec<(&str, String)> = with.iter().map(|(name, is)| (*name, text(is))).collect(); let mut all = vec![("cluster", cluster)]; all.extend(with.iter().map(|(name, is)| (*name, is.as_str()))); screens::to(screen, &all) };
    let (name, label, place) = if one["connector"].is_string() { (&one["connector"], "Look at the connector", to("cluster/connector", &[("connect", &one["connect"]), ("connector", &one["connector"])])) }
        else if one["group"].is_string() { (&one["group"], "Look at the group", to("cluster/group", &[("group", &one["group"])])) }
        else if one["how"] == "failed" { (&one["topic"], "Look at what failed", to("cluster/failed", &[])) }
        else { (&one["topic"], "Look at the topic", to("cluster/topic", &[("topic", &one["topic"])])) };
    let facts = if one["since"].is_null() { vec![] } else { vec![json!({ "label": "Since", "is": one["since"], "as": "when", "before": true })] };
    json!({ "note": { "title": name, "text": one["says"], "sign": sign, "tone": if sign == "broken" { json!("bad") } else { Value::Null }, "facts": facts, "ways": [{ "label": label, "to": place }] } })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_connector_that_failed_is_said_once() {
        let left = once(vec![json!({ "how": "broken", "connector": "to-archive" }), json!({ "how": "stopped", "group": "connect-to-archive" }), json!({ "how": "stopped", "group": "reminders" })]);
        assert_eq!(left.len(), 2);
        assert_eq!(left[1]["group"], "reminders");
    }
}
