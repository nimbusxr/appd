//! Receipts: follows every sale at the point of sale and keeps a receipt for it, and knows the
//! last one at each register (`last`), for the customer's phone to read and keep.
use appd::*;

component!(handle);

/// The last sale's receipt at a register, as its code: what the customer's phone reads.
fn last(register: &str) -> Result {
    let order = entity("register-receipt", register, "read", json!([]))?;
    let id = text(&order["orderId"]);
    Ok(json!({ "orderId": id, "code": pieces::code(&id, "Scan with the Hartwell app to keep your receipt") }))
}

fn handle(r: &Request) -> Result {
    match r.target() {
        ("activate", _) => {
            register("pos", "after-sale", "receipt", Value::Null, Some("Receipts"))?;
            Ok(Value::Null)
        }
        ("entity:register-receipt", "write") => {
            state::put("last", r.arg(0));
            Ok(r.arg(0).clone())
        }
        ("entity:register-receipt", "read") => match state::get("last") {
            Some(last) => Ok(last),
            None => refuse(404, format!("no sale yet at register {}", r.id)),
        },
        ("Receipts", "last") => last(&text(r.arg(0))),
        ("LastReceipt", _) => ok(last(&r.http().param("register"))?),
        ("entity:receipt", "write") => {
            state::put("receipt", r.arg(0));
            Ok(r.arg(0).clone())
        }
        ("entity:receipt", "read") => match state::get("receipt") {
            Some(receipt) => Ok(receipt),
            None => refuse(404, format!("no receipt for order {}", r.id)),
        },
        ("Receipts", "saleCompleted") => {
            let order = r.arg(0);
            let id = text(&order["id"]);
            let mut text_lines: Vec<String> = list(&order["lines"]).iter()
                .map(|l| format!("{} x {} @ {} = {}", int(&l["quantity"]), text(&l["name"]), int(&l["unitPrice"]), int(&l["amount"]))).collect();
            text_lines.push(format!("TOTAL {}", int(&order["totals"]["total"])));
            entity("receipt", &id, "write", json!([{ "orderId": id, "store": order["location"], "lines": text_lines, "paidBy": order["payment"]["method"] }]))?;
            entity("register-receipt", &text(&order["register"]), "write", json!([{ "orderId": id }]))?;
            Ok(json!({ "path": format!("/receipts/{id}") }))
        }
        ("GetReceipt", _) => ok(entity("receipt", &r.http().param("orderId"), "read", json!([]))?),
        _ => unknown(r),
    }
}
