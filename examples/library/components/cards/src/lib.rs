//! How a book looks in this library, wherever one is shown. It belongs to those who care for the looks. A component that shows books
//! says which, and is given a block for each to put among its own:
//!
//!   call("card.ui", "cards",  [[{ "title", "by", "sky": [colour, colour], "due"?: "2027-01-07" }]])   one among others
//!   call("card.ui", "covers", [[{ "title", "by", "sky" }]])                             the large one, on the book's own page
//!
//! So another card is a release of this component and of nothing else: it is on every screen a moment later. No other component is
//! built for it, and no app.
use appd::{blocks::*, list, refuse, style, unknown, Request, Result, Value};

mod card;
#[cfg(not(feature = "sun"))]
mod hill;
#[cfg(feature = "sun")]
mod sun;

appd::component!(handle);

fn handle(r: &Request) -> Result {
    match r.target() {
        ("Cards", "cards") => draw_each(r.arg(0), card::card),
        ("Cards", "covers") => draw_each(r.arg(0), card::cover),
        _ => unknown(r),
    }
}
