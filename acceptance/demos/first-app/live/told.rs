//! What somebody who waits for a book is told.
use appd::*;

pub fn told(book: &str, to: Option<Value>) -> Value {
    match to {
        Some(to) => json!({ "book": book, "to": to, "weeks": 3 }),
        None => json!({ "book": book, "to": null }),
    }
}
