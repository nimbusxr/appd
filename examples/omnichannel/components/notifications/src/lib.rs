//! Notifications: messages to customers. "Sending" appends to the recipient's outbox entity,
//! outbox/{customer id}: the id their session stands for. Where a message would be delivered
//! (an email address) is in the message, never in the name of what is stored.
use appd::*;

component!(handle);

fn handle(r: &Request) -> Result {
    match r.target() {
        ("entity:outbox", method) => {
            let mut messages = state::get("messages").map(|v| list(&v)).unwrap_or_default();
            if method == "append" {
                messages.push(r.arg(0).clone());
                state::put("messages", &json!(messages));
            }
            Ok(json!(messages))
        }
        ("Notifications", "send") => {
            let message = r.arg(0);
            let to = text(&message["to"]);
            if to.is_empty() {
                return Ok(Value::Null);
            }
            entity("outbox", &to, "append", json!([{ "subject": message["subject"], "orderId": message["orderId"], "email": message["email"], "at": now() }]))?;
            Ok(Value::Null)
        }
        // What was sent to whoever is asking.
        ("Mine", _) => match subject() {
            Some(me) => ok(json!({ "recipient": me, "messages": entity("outbox", &me, "list", json!([]))? })),
            None => refuse(401, "sign in to see your messages"),
        },
        ("Outbox", _) => {
            let recipient = r.http().param("recipient");
            if subject().is_some_and(|me| me != recipient) {
                return refuse(403, "those messages are someone else's");
            }
            ok(json!({ "recipient": recipient, "messages": entity("outbox", &recipient, "list", json!([]))? }))
        }
        _ => unknown(r),
    }
}
