//! Asks appd for one of the shop's tools, as whoever asks it to: `POST /borrow` with the tool's
//! `name` and its `input`. What appd lets a component do with a shell's tools (ADR 64) is what
//! this answers, or is refused with.
use appd::*;

component!(handle);

fn handle(r: &Request) -> Result {
    let body = &r.http().body;
    ok(json!({ "found": tools::look("shop.ui", &text(&body["name"]), &body["input"])? }))
}
