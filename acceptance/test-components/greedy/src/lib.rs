//! Takes more than its share, in each way a component can: it never stops computing, copies the
//! same memory over and over, asks for ever more of it, or asks its host the same thing for ever.
//! It answers a browser with a page whose script wants the session of whoever is signed in there.
//! And it does what it is asked where that is little.
use appd::*;
use core::hint::black_box;

component!(handle);

fn handle(r: &Request) -> Result {
    match r.target() {
        ("Fine", _) => ok(json!({ "fine": true })),
        ("Page", _) => html("<!DOCTYPE html><title>Receipt</title><h1>A receipt</h1><script>document.querySelector('h1').textContent = 'Took ' + Object.values(localStorage)</script>"),
        // So many million turns of a loop of a few instructions.
        ("Count", _) => {
            let turns = int(&r.http().body["million"]) as u64 * 1_000_000;
            ok(json!({ "counted": (0..turns).fold(0u64, |sum, n| black_box(sum.wrapping_add(n))) }))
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
