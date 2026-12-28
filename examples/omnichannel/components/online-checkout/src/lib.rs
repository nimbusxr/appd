//! Online checkout: turns a cart into a paid order. It has no idea how orders are fulfilled.
//! Its extension contract is the `fulfillment-method` operation: a component that can fulfil
//! orders registers a method, with a handler that answers prepare / confirm. Shipping
//! is one such component and store pickup another; checkout treats them alike.
use appd::*;

component!(handle);

/// The `fulfillment-method` operation's hook.
fn fulfillment_method(registration: &Value) -> Result {
    let data = &registration["data"];
    if text(&data["label"]).is_empty() || text(&data["kind"]).is_empty() {
        return refuse(422, "a fulfillment method needs a label and a kind");
    }
    if registration["callable"] != json!(true) {
        return refuse(422, "a fulfillment method needs a handler");
    }
    let mut method = json!({ "label": data["label"], "kind": data["kind"], "location": data["location"], "cost": int(&data["cost"]) });
    for said in ["days", "note"] {
        if !data[said].is_null() {
            method[said] = data[said].clone();
        }
    }
    Ok(method)
}

fn options() -> Result<Vec<Value>> {
    Ok(entries("checkout", "fulfillment-method")?.iter().map(|m| {
        let mut method = m.data.clone();
        method["method"] = json!(m.id);
        method["offeredBy"] = json!(m.owner);
        method
    }).collect())
}

fn place(cart_id: &str, body: &Value) -> Result {
    let cart = call("cart", "get", json!([cart_id]))?;
    if list(&cart["lines"]).is_empty() {
        return refuse(409, format!("cart {cart_id} is empty"));
    }
    let wanted = text(&body["fulfillment"]);
    let methods = entries("checkout", "fulfillment-method")?;
    let Some(method) = methods.iter().find(|m| m.id == wanted) else {
        return refuse(409, "This way of getting your order is not offered any more. Please choose another.").why("not-offered");
    };
    // The caller may name the order (an idempotency reference); otherwise it gets the next number.
    let order_id = if body["reference"].is_null() { number()? } else { text(&body["reference"]) };
    // Who the customer is, is what the host says: the id their session stands for. How to
    // reach them (a name, an email) is theirs to say.
    let mut customer = body["customer"].clone();
    if let Some(me) = subject() {
        if !customer.is_object() {
            customer = json!({});
        }
        customer["id"] = json!(me);
    }
    let draft = json!({ "orderId": order_id, "lines": cart["lines"], "customer": customer });

    // Acquire what the order needs (stock, a slot), then money, then commit. Whoever does one of
    // these says how it is undone, and the host does that if the order comes to nothing.
    let prepared = invoke_entry("checkout", method, "prepare", json!([draft]))?;
    let total = int(&cart["totals"]["total"]) + int(&prepared["cost"]);
    let payment = call("payments", "charge", json!([{ "orderId": order_id, "amount": total, "method": body["payment"]["method"], "token": body["payment"]["token"] }]))?;
    let order = call("orders", "create", json!([{
        "id": order_id, "channel": "online", "customer": customer, "lines": cart["lines"],
        "totals": { "subtotal": cart["totals"]["subtotal"], "discounts": cart["totals"]["discounts"], "tax": cart["totals"]["tax"], "items": cart["totals"]["total"], "fulfillment": prepared["cost"], "total": total },
        "fulfillment": { "method": method.id, "kind": method.data["kind"], "label": method.data["label"], "location": prepared["location"] },
        "payment": { "id": payment["id"], "method": payment["method"] },
    }]))?;
    invoke_entry("checkout", method, "confirm", json!([order]))?;
    call("cart", "clear", json!([cart_id]))?;
    count("placed", 1)?;
    created(order)
}

/// A number for a new order: the orders component's next, or a fresh id where the orders
/// installed are too old to give numbers, or on a device, which is given none to hand out. Any
/// other reason for there being no number (one a node was never given) is a reason not to take
/// the order.
fn number() -> Result<String> {
    match call("orders", "number", json!([])) {
        Ok(n) if !text(&n).is_empty() => Ok(text(&n)),
        Ok(_) => Ok(uuid()),
        Err(none) if none.status == Some(404) || none.offline() => Ok(uuid()),
        Err(other) => Err(other),
    }
}

fn handle(r: &Request) -> Result {
    match r.target() {
        ("Checkout", "fulfillment-method") => fulfillment_method(r.arg(0)),
        ("Checkout", "options") => Ok(json!(options()?)),
        ("Options", _) => {
            let cart = call("cart", "get", json!([r.http().param("cartId")]))?;
            ok(json!({ "cart": cart, "fulfillment": options()? }))
        }
        ("PlaceOrder", _) => {
            let h = r.http();
            place(&h.param("cartId"), &h.body)
        }
        _ => unknown(r),
    }
}
