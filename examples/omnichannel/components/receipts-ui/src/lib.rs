//! Receipts' face on the register. The receipts team's component.
//!
//! After a sale, its receipt as a code beside the basket, for the customer's phone to read: the
//! sale is theirs from then on, among their orders (orders-ui keeps it).
use appd::*;
use appd::screens::Panel;

component!(handle);

const REGISTER: screens::Face = screens::Face { shell: "register.ui", team: "Receipts" };

/// The register this screen is: the same one the POS's face sells at.
fn register_id() -> String {
    let id = text(&config()["register"]);
    if id.is_empty() { "pos-1".to_string() } else { id }
}

fn handle(r: &Request) -> Result {
    match r.target() {
        ("activate", _) => {
            REGISTER.panel(Panel::new("receipt").screen("home").entrypoint("Last").title("Receipt").slot("side").order(20))?;
            Ok(Value::Null)
        }
        ("Last", "render") => match call("receipts", "last", json!([register_id()])) {
            Ok(last) => screens::show(vec![last["code"].clone()]),
            Err(_) => screens::hide(),
        },
        _ => unknown(r),
    }
}
