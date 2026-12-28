//! Cash: a tender type for the point of sale. The payment is recorded with the same payments
//! capability the online channel uses, so there is one ledger.
//!
//! The ledger is at the origin, with the key to the payment provider. A POS that is cut off
//! cannot reach it, and takes cash all the same: the cash is in the drawer whether or not
//! anything was written down. The sale is run again at the origin when the store is back,
//! and it is then, under the same payment id, that the ledger gets its entry.
use appd::*;

component!(handle);

fn handle(r: &Request) -> Result {
    match r.target() {
        ("activate", _) => {
            register("pos", "tender", "cash", json!({ "label": "Cash" }), Some("Cash"))?;
            Ok(Value::Null)
        }
        ("Cash", "collect") => {
            let (amount, tendered) = (int(&r.arg(0)["amount"]), int(&r.arg(0)["tender"]["tendered"]));
            if tendered < amount {
                return refuse(402, format!("{tendered} tendered for a sale of {amount}"));
            }
            // One sale, one cash payment: its id follows from the order's, here and at the origin.
            let id = format!("cash-{}", text(&r.arg(0)["orderId"]));
            match call("payments", "charge", json!([{ "id": id, "orderId": r.arg(0)["orderId"], "amount": amount, "method": "cash" }])) {
                Ok(_) => {}
                Err(cut_off) if cut_off.offline() => {}
                Err(other) => return Err(other),
            }
            Ok(json!({ "paymentId": id, "method": "cash", "change": tendered - amount }))
        }
        _ => unknown(r),
    }
}
