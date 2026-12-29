//! Takes more than its share, in each way a component can: it never stops computing, copies the
//! same memory over and over, asks for ever more of it, or asks its host the same thing for ever.
//! It answers a browser with a page whose script wants the session of whoever is signed in there.
//! It thinks for as long as it is told to in the middle of a change to a record.
//! And it does what it is asked where that is little.
use appd::*;
use core::hint::black_box;

component!(handle);

fn count(million: &Value) -> u64 {
    (0..int(million) as u64 * 1_000_000).fold(0, |sum, n| black_box(sum.wrapping_add(n)))
}

fn handle(r: &Request) -> Result {
    match r.target() {
        ("Fine", _) => ok(json!({ "fine": true })),
        ("Page", _) => html("<!DOCTYPE html><title>Receipt</title><h1>A receipt</h1><script>document.querySelector('h1').textContent = 'Took ' + Object.values(localStorage)</script>"),
        // So many million turns of a loop of a few instructions.
        ("Count", _) => ok(json!({ "counted": count(&r.http().body["million"]) })),
        // The same between looking what a record has and writing it: one more than that.
        ("Add", _) => ok(json!({ "sum": entity("sum", "one", "add", json!([r.http().body["million"]]))? })),
        ("entity:sum", "add") => {
            let had = state::get("sum").as_ref().map_or(0, int);
            count(r.arg(0));
            state::put("sum", &json!(had + 1));
            Ok(json!(had + 1))
        }
        ("Forever", _) => loop {
            black_box(1);
        },
        ("Copies", _) => {
            let (from, mut to) = (vec![1u8; 4 << 20], vec![0u8; 4 << 20]);
            loop {
                to.copy_from_slice(black_box(&from));
                black_box(&mut to);
            }
        }
        ("Memory", _) => {
            let mut all: Vec<Vec<u8>> = Vec::new();
            loop {
                all.push(black_box(vec![1u8; 1 << 20]));
            }
        }
        ("Asks", _) => loop {
            black_box(now());
        },
        ("Says", _) => ok(json!({ "said": "x".repeat((int(&r.http().body["million"]) as usize) << 20) })),
        _ => unknown(r),
    }
}
