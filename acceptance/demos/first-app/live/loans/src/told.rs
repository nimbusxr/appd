//! What somebody who waits for a book is told.
use appd::*;

pub fn told(book: &str, to: Option<Value>) -> Value {
    json!({ "book": book, "to": to })
}
