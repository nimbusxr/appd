//! Lends a book for so many days, thirty at most, and refuses the rest: "lender". And a desk where people ask for one,
//! "lending-desk", which asks the lender and knows no rule of its own: what becomes of a refusal on its way from one
//! component to another (ADR 128).
//!
//!   POST /loans     `{ "book", "days" }`, as the lender calls them.
//!   GET /loans      The same (`?book=emma&days=40`) for somebody who only wants to know: nothing is lent.
//!   QUERY /loans    As GET, with what is asked in the body, as for POST (ADR 130).
//!   POST /parcels   `{ "to", "loan": { "book", "days" } }`: here it is "loan.days" that was wrong.
use appd::*;

component!(handle);

fn lending(operation: &str, book: &Value, days: i64) -> Result {
    call("lending", operation, json!([book, days]))
}

fn handle(r: &Request) -> Result {
    match r.target() {
        ("Lending", operation) => entity("book", &text(r.arg(0)), operation, json!([r.arg(1)])),
        ("entity:book", "lend" | "ask") => {
            if int(r.arg(0)) > 30 {
                return refuse(422, "Nobody has a book for so long").at("days", "Thirty at most").why("too-long");
            }
            if state::get("days").is_some() {
                return refuse(409, "Somebody has it").why("lent");
            }
            if r.method == "lend" {
                state::put("days", r.arg(0));
            }
            Ok(json!({ "book": r.id, "days": r.arg(0) }))
        }
        ("Lend", _) => {
            let http = r.http();
            created(lending("lend", &http.body["book"], http.int("days")?)?)
        }
        ("Ask", _) => {
            let q = &r.http().query;
            ok(lending("ask", &q["book"], text(&q["days"]).parse().unwrap_or(0))?)
        }
        ("Would", _) => {
            let http = r.http();
            ok(lending("ask", &http.body["book"], http.int("days")?)?)
        }
        ("Send", _) => {
            let loan = &r.http().body["loan"];
            created(lending("lend", &loan["book"], int(&loan["days"])).rename("days", "loan.days")?)
        }
        _ => unknown(r),
    }
}
