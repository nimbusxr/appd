//! The payments team's: a message of theirs in words, in a column of the list of messages, and above everything else there is to see of one. How much it is, whether it was
//! taken, and for which order; and of one that could not be taken, why, and where it came from.
use appd::*;
use appd::screens::Panel;

component!(handle);

const FACE: screens::Face = screens::Face { shell: "console.ui", team: "Payments" };
const NAME: &str = "Payment in words";

fn handle(request: &Request) -> Result {
    match request.target() {
        ("activate", _) => {
            FACE.panel(Panel::new("payment").screen("cluster/topic/message").entrypoint("Payment").title(NAME).slot("hero"))?;
            register("messages.words", "reader", "payment", json!({ "topics": ["payments.*"], "label": "Payment", "team": FACE.team, "title": NAME }), Some("Words"))?;
            Ok(Value::Null)
        }
        ("Words", "read") => {
            let topic = text(request.arg(0));
            Ok(list(request.arg(1)).iter().map(|m| words(&topic, &parse(&text(&m["value"]["text"])), header(m, "error").as_deref())).collect())
        }
        ("Payment", "render") => {
            let asked = screens::Asked::of(request.arg(0));
            // (It is on the screen of every message there is, and has something to say of these only.)
            screens::show(if asked.param("topic").starts_with("payments.") { payment(&asked)? } else { vec![] })
        }
        _ => unknown(request),
    }
}

fn payment(asked: &screens::Asked) -> Result<Vec<Value>> {
    let (cluster, topic) = (asked.param("cluster"), asked.param("topic"));
    let Some(m) = found(call("messages", "get", json!([cluster, { "topic": topic, "partition": asked.param("partition"), "offset": asked.param("offset") }])))? else { return Ok(vec![]) };
    let header = |name: &str| header(&m, name);
    let (value, error) = (parse(&text(&m["value"]["text"])), header("error"));
    let (Some(says), order) = (words(&topic, &value, error.as_deref()), text(&value["order"])) else { return Ok(vec![]) };
    let mut ways = vec![];
    if error.is_some() {
        let from = [("cluster", cluster), ("topic", header("original-topic").unwrap_or_default()), ("partition", header("original-partition").unwrap_or_default()), ("offset", header("original-offset").unwrap_or_default())];
        if from.iter().all(|(_, is)| !is.is_empty()) { ways.push(json!({ "label": "The message it was", "to": screens::to("cluster/topic/message", &from.each_ref().map(|(name, is)| (*name, is.as_str()))) })); }
    } else {
        ways.push(json!({ "label": "Find the order", "to": screens::to("cluster/topic", &[("cluster", &cluster), ("topic", "orders.placed"), ("asked", &format!("find=key={order}"))]) }));
    }
    let (sign, tone) = if error.is_some() { (json!("broken"), json!("bad")) } else { (Value::Null, Value::Null) };
    Ok(vec![json!({ "note": { "title": says, "text": format!("For {order}"), "sign": sign, "tone": tone, "ways": ways } })])
}

fn header(m: &Value, name: &str) -> Option<String> { list(&m["headers"]).iter().find(|h| h["name"] == name).map(|h| text(&h["value"])) }

/// A payment as this team would say it. None: nobody can read one in this.
fn words(topic: &str, value: &Value, error: Option<&str>) -> Option<String> {
    let amount = format!("{:.2} {}", value["amount"].as_f64()?, text(&value["currency"]));
    let by = match text(&value["method"]).as_str() { "" => String::new(), "paypal" => " with PayPal".into(), method => format!(" by {method}") };
    Some(match (error, topic) {
        (Some(error), _) if error.contains("timed out") => format!("{amount} not taken: the bank did not answer in time"),
        (Some(_), _) => format!("{amount} not taken"),
        (None, "payments.captured") => format!("{amount} taken{by}"),
        (None, "payments.refunded") => format!("{amount} paid back"),
        _ => format!("{amount} agreed{by}, not taken yet"),
    })
}
