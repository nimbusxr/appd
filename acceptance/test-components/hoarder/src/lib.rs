//! Keeps something to itself: in a variable of its own it counts how often it was asked, and that is what it says. An easy
//! mistake. There is one such variable wherever it runs, and none after the next release, so none of them is right. And
//! it says something else each time, though it is asked the same and told the same.
use appd::*;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

component!(handle);

static ASKED: AtomicU32 = AtomicU32::new(0);

fn handle(r: &Request) -> Result {
    match r.target() {
        ("Asked", _) => ok(json!({ "asked": ASKED.fetch_add(1, Relaxed) + 1 })),
        _ => unknown(r),
    }
}
