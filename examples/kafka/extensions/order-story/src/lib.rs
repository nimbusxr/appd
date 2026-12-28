//! The support team's: what became of one order, in the words they use on the phone, for whoever has a customer on the line and does not know which topics there are. A screen of their own, with a way to it
//! beside the console's. What they have to know for it is what the shop's messages say; where they are is found by the console (`where`).
use appd::*;
use appd::screens::{Panel, Way};

component!(handle);

const FACE: screens::Face = screens::Face { shell: "console.ui", team: "Support" };

fn handle(request: &Request) -> Result {
    match request.target() {
        ("activate", _) => {
            FACE.screen("cluster/:cluster/order/:asked", "An order")?;
            FACE.panel(Panel::new("order").screen("cluster/order").entrypoint("Order").title("What became of an order"))?;
            FACE.nav(Way::new("order").label("An order").to("cluster/order").icon("order").order(60))?;
            Ok(Value::Null)
        }
        ("Order", "render") => {
            let asked = screens::Asked::of(request.arg(0));
            screens::show(page(&asked.param("cluster"), asked.param("asked").strip_prefix("order=").unwrap_or("")))
        }
        ("Story", _) => {
            let http = request.http();
            ok(story(&http.param("cluster"), &text(&http.query["order"]), &http.query["after"])?)
        }
        _ => unknown(request),
    }
}

fn page(cluster: &str, order: &str) -> Vec<Value> {
    let column = |name: &str, label: &str, is: &str, rank: i64| json!({ "name": name, "label": label, "as": is, "rank": rank });
    vec![json!({ "head": { "title": "An order", "text": "What became of it, from the first message to the last. Its number is on the customer's confirmation." } }), json!({ "feed": {
        "label": "What became of an order", "order": "time",
        "columns": [column("time", "When", "when", 2), column("what", "What happened", "name", 1), column("more", "Details", "text", 3), column("topic", "Topic", "text", 4), column("partition", "Partition", "id", 9), column("offset", "Offset", "id", 9)],
        "ask": { "method": "GET", "path": format!("/clusters/{cluster}/orders/story") },
        "to": screens::to("cluster/topic/message", &[("cluster", cluster), ("topic", "{cells.3}"), ("partition", "{cells.4}"), ("offset", "{cells.5}")]),
        "self": { "to": screens::to("cluster/order", &[("cluster", cluster), ("asked", "{asked}")]) },
        "filled": if order.is_empty() { json!({}) } else { json!({ "order": order }) },
        "inputs": [{ "name": "order", "label": "Number of the order, such as HW-50275 or 088004" }],
        "says": { "live": "", "newer": "", "show": "", "found": "steps", "stop": "Stop", "on": "Search further" },
        "none": { "title": "Which order?", "text": "Its number is enough: HW-50275, or 088004." },
        "missed": { "title": "Nobody knows this order", "text": "Is the number right? Its letters are part of it." },
    } })]
}

/// What an order's messages have as their key, from its number as somebody reads it out: "HW-50275", or "088004" of the older shop, which writes "order-088004".
fn key(number: &str) -> String {
    let said = number.trim();
    let digits = said.strip_prefix("order-").unwrap_or(said);
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) { digits.to_uppercase() } else { format!("order-{digits}") }
}

fn story(cluster: &str, order: &str, after: &Value) -> Result {
    let key = key(order);
    if key.is_empty() { return Ok(json!({ "rows": [] })); }
    let said = call("where", "find", json!([cluster, { "key": key, "after": after }]))?;
    // (Whoever brings an event to Kafka may bring it twice: the same `id` is the same event.)
    let mut seen: Vec<String> = Vec::new();
    let rows: Vec<Value> = list(&said["messages"]).iter().filter_map(|m| {
        let topic = text(&m["topic"]);
        let value = parse(&text(&m["value"]["text"]));
        let kind = header(m, "type");
        let (what, more) = happened(&topic, &kind, &value)?;
        let id = Some(header(m, "id")).filter(|id| !id.is_empty()).unwrap_or_else(|| format!("{topic}/{}/{}", int(&m["partition"]), int(&m["offset"])));
        if seen.contains(&id) { return None; }
        seen.push(id.clone());
        // When it was: an event's message has the time at which it happened, the older shop writes it into the message; what was put aside, was put aside later.
        let when = if topic.ends_with(".dlt") || !kind.is_empty() { &m["time"] } else { ["at", "placedAt"].iter().map(|of| &value[*of]).find(|at| at.is_i64()).unwrap_or(&m["time"]) };
        Some(json!({ "id": id, "cells": [when, what, more, topic, m["partition"], m["offset"]] }))
    }).collect();
    Ok(json!({ "rows": rows, "next": said["next"], "looks": true, "facts": [],
        "notes": list(&said["missing"]).iter().map(|one| json!({ "title": format!("{} cannot be read now", text(&one["topic"])), "text": "Something may be missing here. Try again in a few minutes.", "sign": "warn" })).collect::<Vec<_>>() }))
}

fn header(message: &Value, name: &str) -> String {
    list(&message["headers"]).iter().find(|h| h["name"] == name).map(|h| text(&h["value"])).unwrap_or_default()
}

fn items(m: &Value) -> String {
    let n: i64 = list(&m["lines"]).iter().map(|line| int(&line["quantity"])).sum();
    if n == 1 { "1 item".into() } else { format!("{n} items") }
}

fn by(method: &Value) -> String {
    match text(method).as_str() { "paypal" => "with PayPal".into(), "cash" => "in cash".into(), other => format!("by {other}") }
}

/// What a message means for the order it is about, and what one would tell a customer of it. `kind`: what happened, where a message says so itself.
fn happened(topic: &str, kind: &str, m: &Value) -> Option<(Value, String)> {
    if topic.ends_with(".dlt") {
        let what = if topic.starts_with("payments.") { "Its payment got stuck" } else if topic.starts_with("shipping.") { "Its label got stuck" } else { "Something got stuck" };
        return Some((json!({ "is": what, "sign": "broken" }), "See Failed messages".into()));
    }
    if kind.is_empty() { older(topic, m) } else { Some(told(kind, m)) }
}

/// The shop's own events, by their kind. One that nobody told us of yet is there under its name: something happened, and whoever is on the phone can ask what.
fn told(kind: &str, m: &Value) -> (Value, String) {
    // (The shop counts in cents.)
    let money = |of: &str| { let cents = int(&m[of]); format!("${}.{:02}", cents / 100, cents % 100) };
    match kind {
        "order.placed" if m["channel"] == "pos" => (json!("Bought in a store"), format!("{}, {}", items(m), money("total"))),
        "order.placed" => {
            let how = text(&m["fulfillment"]);
            let how = if how == "shipping" { ", to be shipped" } else if how.starts_with("pickup") { ", to be picked up" } else { "" };
            (json!("Ordered"), format!("{}, {}{how}", items(m), money("total")))
        }
        "order.shipped" => (json!({ "is": "Shipped", "sign": "ok" }), "On its way to the customer".into()),
        "order.delivered" => (json!({ "is": "Delivered", "sign": "ok" }), "Handed to the customer".into()),
        "order.ready-for-pickup" => (json!({ "is": "Ready for pickup", "sign": "ok" }), "Put together, waiting in the store".into()),
        "order.picked-up" => (json!({ "is": "Picked up", "sign": "ok" }), "Handed to the customer in the store".into()),
        "order.cancelled" => (json!({ "is": "Cancelled", "sign": "warn" }), String::new()),
        "payment.captured" => (json!({ "is": "Paid", "sign": "ok" }), format!("{} {}", money("amount"), by(&m["method"]))),
        // (`refunded` is all that was given back so far, not only this time.)
        "payment.refunded" if int(&m["refunded"]) >= int(&m["amount"]) => (json!({ "is": "Refunded", "sign": "ok" }), format!("All of it, {}", money("amount"))),
        "payment.refunded" => (json!({ "is": "Refunded in part", "sign": "ok" }), format!("{} of {} so far", money("refunded"), money("amount"))),
        _ => (json!(kind), String::new()),
    }
}

/// The older shop has a topic for each thing that happens. Topics that say nothing of an order are left out.
fn older(topic: &str, m: &Value) -> Option<(Value, String)> {
    let money = |of: &str| format!("{:.2} {}", m[of].as_f64().unwrap_or(0.0), text(&m["currency"]));
    Some(match topic {
        "orders.placed" => (json!("Ordered"), format!("{}, {}", items(m), money("total"))),
        "orders.cancelled" => (json!({ "is": "Cancelled", "sign": "warn" }), text(&m["why"])),
        "email.outbox" => (json!("Confirmation sent"), format!("To {}", text(&m["to"]))),
        "returns.requested" => (json!("Return requested"), text(&m["reason"]).replace('-', " ")),
        "payments.authorized" => (json!("Payment authorized"), format!("{} {}", money("amount"), by(&m["method"]))),
        "payments.captured" => (json!({ "is": "Paid", "sign": "ok" }), format!("{} {}", money("amount"), by(&m["method"]))),
        "shipping.labels" => (json!({ "is": "Label printed", "sign": "ok" }), format!("{}, {} kg, to {} {}", text(&m["carrier"]).to_uppercase(), text(&m["weight"]), text(&m["to"]["country"]), text(&m["to"]["postcode"]))),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn said(topic: &str, kind: &str, m: Value) -> (String, String) {
        let (what, more) = happened(topic, kind, &m).unwrap();
        (what["is"].as_str().or(what.as_str()).unwrap().to_string(), more)
    }
    fn is(what: &str, more: &str) -> (String, String) { (what.into(), more.into()) }

    #[test]
    fn the_older_shops_messages_are_said_in_words() {
        assert_eq!(said("payments.captured", "", json!({ "amount": 95.4, "currency": "EUR", "method": "card" })), is("Paid", "95.40 EUR by card"));
        assert_eq!(said("orders.placed", "", json!({ "total": 12, "currency": "EUR", "lines": [{ "quantity": 2 }, { "quantity": 1 }] })), is("Ordered", "3 items, 12.00 EUR"));
        assert_eq!(said("returns.requested", "", json!({ "reason": "too-small" })).1, "too small");
        assert_eq!(happened("payments.authorized.dlt", "", &Value::Null).unwrap().0["sign"], "broken");
        assert!(happened("clicks.raw", "", &Value::Null).is_none());
    }

    #[test]
    fn the_shops_events_are_said_in_words_whatever_their_topic() {
        let order = |channel: &str, how: &str| json!({ "channel": channel, "fulfillment": how, "lines": [{ "sku": "tee", "quantity": 1 }], "total": 3218 });
        assert_eq!(said("a.order", "order.placed", order("online", "shipping")), is("Ordered", "1 item, $32.18, to be shipped"));
        assert_eq!(said("a.order", "order.placed", order("online", "pickup-mission")), is("Ordered", "1 item, $32.18, to be picked up"));
        assert_eq!(said("a.order", "order.placed", order("pos", "carry-out")), is("Bought in a store", "1 item, $32.18"));
        assert_eq!(said("a.payment", "payment.captured", json!({ "amount": 3205, "method": "cash" })), is("Paid", "$32.05 in cash"));
        assert_eq!(said("a.payment", "payment.refunded", json!({ "amount": 3218, "refunded": 1000 })), is("Refunded in part", "$10.00 of $32.18 so far"));
        assert_eq!(said("a.payment", "payment.refunded", json!({ "amount": 3218, "refunded": 3218 })), is("Refunded", "All of it, $32.18"));
        assert_eq!(said("a.order", "order.gift-wrapped", order("online", "shipping")), is("order.gift-wrapped", ""));
        assert_eq!(said("a.order.dlt", "order.placed", Value::Null).0, "Something got stuck");
    }

    #[test]
    fn a_number_is_found_as_it_is_read_out() {
        for (number, wanted) in [("HW-50275", "HW-50275"), (" hw-50275 ", "HW-50275"), ("088004", "order-088004"), ("order-088004", "order-088004"), ("", ""), ("order-", "")] { assert_eq!(key(number), wanted); }
    }
}
