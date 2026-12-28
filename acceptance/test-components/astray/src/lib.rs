//! Stores something where there is nothing to store it in, and goes on as if it were stored: an easy
//! mistake, and one that tells somebody a thing is kept that is not. `right` keeps it in an entity;
//! `wrong` stores it in the request itself, adds a line to the entity afterwards, and says that all is
//! well; `reads` looks for it there. With `"starts": "wrong"` in its configuration it does the same while
//! it starts.
use appd::*;

component!(handle);

fn handle(r: &Request) -> Result {
    match r.target() {
        ("entity:list", method) => {
            let mut all = state::get("all").map(|v| list(&v)).unwrap_or_default();
            if method == "add" {
                all.push(r.arg(0).clone());
                state::put("all", &json!(all));
            }
            Ok(json!(all))
        }
        ("activate", _) => {
            if config()["starts"] == "wrong" {
                state::put("note", &json!("kept while it starts"));
            }
            Ok(Value::Null)
        }
        ("List", _) => ok(json!({ "all": entity("list", "one", "all", json!([]))? })),
        ("Reads", _) => ok(json!({ "note": state::get("note") })),
        ("Right", _) => created(json!({ "all": entity("list", "one", "add", json!([r.http().body["note"]]))? })),
        ("Wrong", _) => {
            state::put("note", &r.http().body["note"]);
            entity("list", "one", "add", json!(["what came after it"]))?;
            created(json!({ "kept": r.http().body["note"] }))
        }
        _ => unknown(r),
    }
}
