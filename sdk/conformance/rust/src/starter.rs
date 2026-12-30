//! What the starter package has (`starters/pieces`), each once, and where a piece goes by how many it is given, with others too. (By itself: the SDK's own
//! tests read book.rs, and know no starter.)
use appd::blocks::{post, text, InputKind};
use appd::{json, screens::{self, chosen}};
use pieces::blocks::*;

pub fn pieces() -> appd::Result {
    let days: Vec<_> = (0..17).map(|n| (format!("Day {n}"), f64::from(n * n % 7) - 1.5)).collect();
    screens::show([
        title("Emma"),
        title(chosen("name")),
        button("Borrow", post("/loans", json!({ "book": "emma" }))),
        button("Emma", screens::to("book", &[("id", "emma")])),
        field("to", "Reader"),
        field("mail", "E-mail").kind(InputKind::Email).placeholder("ada@example.org"),
        sheet("lend", "Lend it", [text("For three weeks"), text("To Ada")]),
        dialog("sure", "Stop waiting", [text("Stop waiting?")]),
        carousel("new", 264, ["Emma", "Walden", "Villette", "Persuasion"].map(text)),
        carousel("one", "80%", [text("Emma")]),
        carousel("none", 264, []),
        swiped("emma", text("Emma"), "Give it back", post("/loans/emma/back", json!({}))),
        heading("All books"),
        heading(chosen("shelf")),
        chart("month", "How often it was lent", &[("3 in May".into(), 3.0), ("5 in June".into(), 5.0)]),
        // (With numbers that lie in the middle of two with one digit, and below nothing.)
        chart("days", "How often it was looked at", &days),
        chart("once", "Lent once", &[(String::new(), 0.35)]),
        chart("never", "Never lent", &[]),
    ])
}
