//! Payment terminals: card-present payments at the point of sale, on a simulated terminal.
//!
//! With no connection the card is still taken, as card terminals do (Stripe Terminal's and
//! Square's offline payments): the payment is stored, and the card is charged when the sale is
//! run again at the origin, where payments can ask the provider. Until then nobody knows whether
//! the card will be declined, and the store carries that risk, so a stored payment is capped.
//! A decline when it is forwarded refuses the sale at the origin, and it is kept there as a claim
//! for a person to settle.
//!
//! Configuration: `offlineLimit`, the most one stored card payment may be, in cents (10000 if
//! not given).
use appd::*;

component!(handle);

fn handle(r: &Request) -> Result {
    match r.target() {
        ("activate", _) => {
            register("pos", "tender", "card", json!({ "label": "Card (terminal)" }), Some("Terminal"))?;
            Ok(Value::Null)
        }
        ("Terminal", "collect") => {
            let asked = r.arg(0);
            let token = if asked["tender"]["token"].is_null() { json!("tok_terminal") } else { asked["tender"]["token"].clone() };
            // Named here, so the payment the origin makes later is this one.
            let id = uuid();
            match call("payments", "charge", json!([{ "id": id, "orderId": asked["orderId"], "amount": asked["amount"], "method": "card", "token": token }])) {
                Ok(payment) => Ok(json!({ "paymentId": payment["id"], "method": "card", "change": 0 })),
                Err(cut_off) if cut_off.offline() => {
                    let most = config()["offlineLimit"].as_i64().unwrap_or(10_000);
                    if int(&asked["amount"]) > most {
                        return refuse(409, format!("a card payment of {} has to wait until the store is online: without it, the most is {}", pieces::money(int(&asked["amount"])), pieces::money(most)));
                    }
                    Ok(json!({ "paymentId": id, "method": "card", "change": 0, "status": "stored" }))
                }
                Err(other) => Err(other),
            }
        }
        _ => unknown(r),
    }
}
