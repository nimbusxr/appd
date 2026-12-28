//! Payments. Version 1 can only void a payment in full; version 2 (feature "v2") replaces the void
//! route with partial refunds and talks to a newer provider. Both keep a payment in the entity
//! payment/{id}, in the same form.
//!
//! Cards are charged by a provider outside (`outside: { provider: ... }` in this component's
//! configuration), through Stripe's API: a PaymentIntent, confirmed at once, and refunds of it.
//! provider.mjs stands in for it. Where none is configured a card is charged here, in words only.
//! Whoever asks for a charge need not think of giving it back: should the request it is for come
//! to nothing, the host has it refunded.
use appd::*;

component!(handle);

const V2: bool = cfg!(feature = "v2");
const PROCESSOR: &str = if V2 { "sim-2" } else { "sim-1" };

/// Is there a provider outside to ask?
fn provided() -> bool {
    list(&config()["outside"]).contains(&json!("provider"))
}

fn on_entity(r: &Request) -> Result {
    let mut payment = state::get("payment").unwrap_or(Value::Null);
    match r.method.as_str() {
        "get" => {}
        "record" => payment = r.arg(0).clone(),
        "refund" if !payment.is_null() => {
            let refunded = int(&payment["refunded"]) + int(r.arg(0));
            if refunded > int(&payment["amount"]) {
                return refuse(409, format!("cannot refund more than was captured on payment {}", r.id));
            }
            payment["refunded"] = json!(refunded);
            payment["status"] = json!(if refunded == int(&payment["amount"]) { "refunded" } else { "partially-refunded" });
        }
        "refund" => {}
        _ => return unknown(r),
    }
    if payment.is_null() {
        return refuse(404, format!("no payment {}", r.id));
    }
    state::put("payment", &payment);
    Ok(payment)
}

fn charge(request: &Value) -> Result {
    let amount = int(&request["amount"]);
    if amount <= 0 {
        return refuse(422, "a payment needs a positive amount");
    }
    let method = if request["method"].is_null() { "card".to_string() } else { text(&request["method"]) };
    let id = if request["id"].is_null() { uuid() } else { text(&request["id"]) };
    let intent = if method == "card" && provided() {
        outside("provider", "/payment_intents", json!({ "amount": amount, "currency": "usd", "payment_method": request["token"], "confirm": true, "metadata": { "reference": id, "order": request["orderId"] } }))?["body"]["id"].clone()
    } else {
        // In words only: it can be slow, and one particular card is declined.
        if int(&request["delayMs"]) > 0 {
            sleep(int(&request["delayMs"]) as u64);
        }
        if method == "card" && text(&request["token"]) == "tok_decline" {
            return refuse(402, "the card was declined");
        }
        Value::Null
    };
    undo("Payments", "giveBack", json!([id, method, intent]))?;
    let payment = json!({ "id": id, "orderId": request["orderId"], "amount": amount, "refunded": 0, "method": method, "status": "captured", "processor": PROCESSOR, "intent": intent, "at": now() });
    tell("payment.captured", entity("payment", &id, "record", json!([payment]))?)
}

/// What others hear of a payment, under the order it is for: so all that happens to an order has one key.
fn tell(kind: &str, payment: Value) -> Result {
    let key = if payment["orderId"].is_null() { &payment["id"] } else { &payment["orderId"] };
    event(kind, &text(key), json!({ "payment": payment["id"], "order": payment["orderId"], "method": payment["method"], "amount": payment["amount"], "refunded": payment["refunded"], "status": payment["status"] }))?;
    Ok(payment)
}

/// The entity is asked first: it knows how much there is to give back, and says no to more.
fn refund(id: &str, amount: &Value) -> Result {
    let payment = entity("payment", id, "get", json!([]))?;
    let amount = if amount.is_null() { int(&payment["amount"]) - int(&payment["refunded"]) } else { int(amount) };
    let payment = entity("payment", id, "refund", json!([amount]))?;
    if amount > 0 && text(&payment["method"]) == "card" && provided() {
        outside("provider", "/refunds", json!({ "payment_intent": payment["intent"], "amount": amount }))?;
    }
    Ok(payment)
}

/// A payment whose request came to nothing: what is given back is the PaymentIntent that was made for it, by the name the provider gave it.
/// It may not be written down here, or another one may be, which another attempt made under the same id: then the provider alone is asked.
fn give_back(id: &str, method: &str, intent: &Value) -> Result {
    match entity("payment", id, "get", json!([])) {
        Ok(payment) if payment["intent"] == *intent => refund(id, &Value::Null),
        Err(e) if e.status != Some(404) => Err(e),
        _ if method == "card" && !intent.is_null() && provided() => outside("provider", "/refunds", json!({ "payment_intent": intent })),
        _ => Ok(Value::Null),
    }
}

fn handle(r: &Request) -> Result {
    match r.target() {
        ("entity:payment", _) => on_entity(r),
        ("Payments", "charge") => charge(r.arg(0)),
        ("Payments", "get") => entity("payment", &text(r.arg(0)), "get", json!([])),
        ("Payments", "refund") => tell("payment.refunded", refund(&text(r.arg(0)), r.arg(1))?),
        ("Payments", "giveBack") => give_back(&text(r.arg(0)), &text(r.arg(1)), r.arg(2)),
        ("Charge", _) => created(charge(&r.http().body)?),
        ("GetPayment", _) => {
            let mut payment = entity("payment", &r.http().param("id"), "get", json!([]))?;
            payment["servedBy"] = json!(PROCESSOR);
            ok(payment)
        }
        ("Void", _) if !V2 => ok(tell("payment.refunded", refund(&r.http().param("id"), &Value::Null)?)?),
        ("Refund", _) if V2 => {
            let h = r.http();
            ok(tell("payment.refunded", refund(&h.param("id"), &h.body["amount"])?)?)
        }
        _ => unknown(r),
    }
}
