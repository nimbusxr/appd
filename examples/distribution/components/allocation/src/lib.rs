//! Allocation: which of what is there goes to whoever asks. The outbound team's component.
//!
//! What expires first goes first; of what expires on the same day, or never, what came first. A
//! batch on hold is not there, and neither is one past its day, or what stands on the dock. A
//! pallet that nobody has opened goes whole, from bulk. Less than that is picked from the pick
//! face; what is only in bulk has to be brought down first, and is `waiting`.
//!
//! It is a rule and nothing else: it keeps nothing and promises nothing. A center that wants
//! another installs another component that provides `allocation`.
use appd::*;

component!(handle);

/// "2027-03-31", of a time in milliseconds (Howard Hinnant's algorithm).
fn day(at: u64) -> String {
    let z = (at / 86_400_000) as i64 + 719_468;
    let (era, doe) = (z.div_euclid(146_097), z.rem_euclid(146_097));
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let (d, m) = (doy - (153 * mp + 2) / 5 + 1, if mp < 10 { mp + 3 } else { mp - 9 });
    format!("{:04}-{m:02}-{d:02}", yoe + era * 400 + i64::from(m <= 2))
}

fn free(row: &Value) -> i64 {
    int(&row["count"]) - int(&row["promised"])
}

/// What may go, what is to go first being first.
fn there(sku: &str) -> Result<Vec<Value>> {
    let (stock, held, today) = (call("stock", "where", json!([sku]))?, call("holds", "all", json!([]))?, day(minute()));
    let out = |row: &Value| {
        let on_hold = !held["batches"][format!("{sku} {}", text(&row["batch"]))].is_null();
        let past = !text(&row["best"]).is_empty() && text(&row["best"]) < today;
        free(row) > 0 && !on_hold && !past && (row["is"] == "bulk" || row["is"] == "face")
    };
    let mut rows: Vec<Value> = list(&stock["rows"]).into_iter().filter(out).collect();
    let last = |row: &Value| { let best = text(&row["best"]); if best.is_empty() { "9999".to_string() } else { best } };
    rows.sort_by(|a, b| (last(a), int(&a["came"]), text(&a["from"])).cmp(&(last(b), int(&b["came"]), text(&b["from"]))));
    Ok(rows)
}

fn pick(row: &Value, quantity: i64) -> Value {
    json!({ "from": row["from"], "place": row["place"], "batch": row["batch"], "best": row["best"], "came": row["came"], "quantity": quantity, "whole": row["is"] == "bulk" })
}

fn handle(r: &Request) -> Result {
    let (sku, mut wanted) = (text(r.arg(0)), int(r.arg(1)));
    match r.target() {
        // So many for a shipment: where to take them.
        ("Allocation", "choose") => {
            let rows = there(&sku)?;
            let (mut picks, mut bulk) = (Vec::new(), 0);
            for row in rows.iter().filter(|row| row["is"] == "bulk") {
                if row["full"] == true && int(&row["promised"]) == 0 && free(row) <= wanted {
                    wanted -= free(row);
                    picks.push(pick(row, free(row)));
                } else {
                    bulk += free(row);
                }
            }
            for row in rows.iter().filter(|row| row["is"] == "face") {
                let some = free(row).min(wanted);
                if some > 0 {
                    wanted -= some;
                    picks.push(pick(row, some));
                }
            }
            let waiting = wanted.min(bulk);
            Ok(json!({ "picks": picks, "waiting": waiting, "missing": wanted - waiting }))
        }
        // How many could be sent, if somebody asked for all of them.
        ("Allocation", "free") => Ok(json!(there(&sku)?.iter().map(free).sum::<i64>())),
        // So many for a pick face: which pallets to take them from.
        ("Allocation", "refill") => {
            let mut picks = Vec::new();
            for row in there(&sku)?.iter().filter(|row| row["is"] == "bulk") {
                let some = free(row).min(wanted);
                if some > 0 {
                    wanted -= some;
                    picks.push(pick(row, some));
                }
            }
            Ok(json!({ "picks": picks, "missing": wanted }))
        }
        _ => unknown(r),
    }
}
