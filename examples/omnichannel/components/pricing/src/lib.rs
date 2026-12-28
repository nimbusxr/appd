//! Pricing: what things cost today. The pricing team's component.
//!
//! It owns the arithmetic and none of the reasons: other components (the deals team's
//! promotions) register adjustments with its `adjustment` operation, and a quote applies
//! whichever are registered now. An adjustment is a percentage off, of everything or of one
//! department, for baskets of at least a subtotal.
//!
//! `quote` prices a basket. `price` says what one product costs today and what it cost
//! before, from the adjustments that need no minimum: what a shelf label would say.
use appd::*;

component!(handle);

/// The `adjustment` operation's hook: checks one registration and gives back its normal form.
fn adjustment(registration: &Value) -> Result {
    let data = &registration["data"];
    let percent = int(&data["percentOff"]);
    if !(1..=90).contains(&percent) {
        return refuse(422, "an adjustment needs percentOff between 1 and 90");
    }
    if text(&data["label"]).is_empty() {
        return refuse(422, "an adjustment needs a label");
    }
    let mut normal = json!({ "label": data["label"], "percentOff": percent, "minSubtotal": int(&data["minSubtotal"]) });
    if !text(&data["department"]).is_empty() {
        normal["department"] = data["department"].clone();
    }
    Ok(normal)
}

/// Whether an adjustment is about this product: all of them are, unless it names a department.
fn about(adjustment: &Value, product: &Value) -> bool {
    adjustment["department"].is_null() || adjustment["department"] == product["department"]
}

fn quote(input: &Value) -> Result {
    let adjustments = entries("pricing", "adjustment")?;
    let mut lines = Vec::new();
    let mut products = Vec::new();
    let mut subtotal = 0;
    for line in list(&input["lines"]) {
        let quantity = int(&line["quantity"]);
        if quantity < 1 {
            return refuse(422, "a line needs a quantity of at least 1");
        }
        let product = call("catalog", "get", json!([line["sku"]]))?;
        let amount = int(&product["price"]) * quantity;
        subtotal += amount;
        let mut priced = json!({ "sku": product["sku"], "name": product["name"], "unitPrice": product["price"], "quantity": quantity, "amount": amount });
        if !product["picture"].is_null() {
            priced["picture"] = product["picture"].clone();
        }
        lines.push(priced);
        products.push((product, amount));
    }
    let mut discounts = Vec::new();
    let mut discount = 0;
    for entry in &adjustments {
        let of: i64 = products.iter().filter(|(product, _)| about(&entry.data, product)).map(|(_, amount)| amount).sum();
        if subtotal >= int(&entry.data["minSubtotal"]) && of > 0 {
            let amount = of * int(&entry.data["percentOff"]) / 100;
            discount += amount;
            discounts.push(json!({ "label": entry.data["label"], "amount": amount, "by": entry.owner }));
        }
    }
    let discount = discount.min(subtotal);
    let tax = (subtotal - discount) * int(&config()["taxBasisPoints"]) / 10_000;
    Ok(json!({ "lines": lines, "subtotal": subtotal, "discounts": discounts, "discount": discount, "tax": tax, "total": subtotal - discount + tax }))
}

/// What one product costs today: `{ now }`, and `{ was, label }` when that is less than usual.
fn price(product: &Value) -> Result {
    let usual = int(&product["price"]);
    let mut off = 0;
    let mut label = Value::Null;
    for entry in entries("pricing", "adjustment")? {
        if int(&entry.data["minSubtotal"]) == 0 && about(&entry.data, product) {
            off += usual * int(&entry.data["percentOff"]) / 100;
            if label.is_null() {
                label = entry.data["label"].clone();
            }
        }
    }
    let off = off.min(usual);
    Ok(if off > 0 { json!({ "now": usual - off, "was": usual, "label": label }) } else { json!({ "now": usual }) })
}

fn handle(r: &Request) -> Result {
    match r.target() {
        ("Pricing", "adjustment") => adjustment(r.arg(0)),
        ("Pricing", "quote") => quote(r.arg(0)),
        ("Pricing", "price") => price(r.arg(0)),
        // As `price`, for several products at once: a department's worth of labels.
        ("Pricing", "prices") => Ok(Value::Array(list(r.arg(0)).iter().map(price).collect::<Result<Vec<Value>>>()?)),
        ("Quote", _) => ok(quote(&r.http().body)?),
        _ => unknown(r),
    }
}
