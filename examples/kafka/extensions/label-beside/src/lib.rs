//! The shipping team's: beside a message about an order, whether its label was printed, and where that says it goes. To find it takes a while, and nobody waits for that: the
//! message is there, and this is asked for by itself.
use appd::*;
use appd::screens::Panel;

component!(handle);

const FACE: screens::Face = screens::Face { shell: "console.ui", team: "Shipping" };
/// Where labels are. Each answer of a search takes a second at most, and so many are waited for.
const LABELS: &str = "shipping.labels";
const ANSWERS: usize = 5;

fn handle(request: &Request) -> Result {
    match request.target() {
        ("activate", _) => FACE.panel(Panel::new("label").screen("cluster/topic/message").entrypoint("Beside").title("Label of an order").slot("hero").order(20)).map(|_| Value::Null),
        ("Beside", "render") => screens::show(beside(&screens::Asked::of(request.arg(0)))?),
        ("Label", _) => {
            let http = request.http();
            ok(label(&http.param("cluster"), &http.param("order"))?)
        }
        _ => unknown(request),
    }
}

fn beside(asked: &screens::Asked) -> Result<Vec<Value>> {
    let (cluster, topic) = (asked.param("cluster"), asked.param("topic"));
    if !["orders.", "payments."].iter().any(|of| topic.starts_with(of)) { return Ok(vec![]); }
    let Some(m) = found(call("messages", "get", json!([cluster, { "topic": topic, "partition": asked.param("partition"), "offset": asked.param("offset") }])))? else { return Ok(vec![]) };
    let order = text(&parse(&text(&m["value"]["text"]))["order"]);
    if order.is_empty() { return Ok(vec![]); }
    Ok(vec![json!({ "later": {
        "ask": { "method": "GET", "path": format!("/clusters/{cluster}/orders/{order}/label") },
        "until": { "title": "Label", "text": format!("Looking for the one of {order}") },
        "to": screens::to("cluster/topic/message", &[("cluster", &cluster), ("topic", LABELS), ("partition", "{partition}"), ("offset", "{offset}")]),
    } })])
}

/// The label of an order, as a note, and which message it is.
fn label(cluster: &str, order: &str) -> Result {
    let (mut after, mut looked) = (Value::Null, 0);
    for _ in 0..ANSWERS {
        let said = call("messages", "list", json!([cluster, { "topic": LABELS, "key": order, "limit": 1, "after": after }]))?;
        if let Some(m) = list(&said["messages"]).first() {
            let label = parse(&text(&m["value"]["text"]));
            return Ok(json!({
                "title": format!("Label printed, {}", text(&label["carrier"]).to_uppercase()), "text": format!("{} kg, to {} {}", label["weight"], text(&label["to"]["country"]), text(&label["to"]["postcode"])),
                "facts": [{ "label": "Printed", "is": if label["at"].is_null() { &m["time"] } else { &label["at"] }, "as": "when", "before": true }], "ways": [{ "label": "Look at the label" }], "partition": m["partition"], "offset": m["offset"],
            }));
        }
        looked += int(&said["looked"]["records"]);
        if said["more"] != true { return Ok(json!({ "title": "No label yet", "text": format!("None was printed for {order}") })); }
        after = said["next"].clone();
    }
    Ok(json!({ "title": "No label found", "text": format!("None for {order} among the newest {looked}") }))
}
