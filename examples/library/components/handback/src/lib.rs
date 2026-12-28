//! Handing a book back at the desk, while neither the reader's device nor the one at the desk has a connection.
//!
//! On the page of a book that they have, the reader presses a button. Their device asks them whether they agree, and signs this one return for them.
//! What it signed is a text, which the piece `code` holds up. The device at the desk reads it, checks it by itself and opens the screen `handed`: who is
//! there, which book it is, and the sentence they said yes to, which the device draws and this component never sees. Once the book is taken back that
//! device hands over its own signed word on it, the same way round.
use appd::{blocks::{text, *}, screens::*, text as words, *};
use pieces::blocks::*;

component!(handle);

const DESK: Face = Face { shell: "desk.ui", team: "The desk" };

fn told(book: &str) -> Result<Option<Value>> {
    Ok(list(&call("books", "of", json!([[book]]))?).into_iter().next())
}
fn has(book: &str) -> Result<bool> {
    Ok(call("loans", "has", json!([book]))? == true)
}
fn small(said: impl Into<Text>) -> Block {
    text(said).style(style! { text_style: Caption, color: "soft" })
}
/// What holds a text up for another device, and what stands below it while there is one.
fn held_up(what: Value, below: &str, more: Vec<Block>) -> Block {
    let below = column([vec![small(below).style(style! { text_style: Caption, color: "soft", text_align: Center })], more].concat()).style(style! { gap: 10 });
    piece("code", json!({ "text": what, "below": below })).label("For the other device to read").fallback(small("This app cannot show it to another device.")).style(style! { max_width: 360 })
}

fn handle(r: &Request) -> Result {
    match r.target() {
        ("activate", _) => {
            DESK.screen_with("handed/:id", "Handed back", Room { gap: 24, padding: 16 })?;
            DESK.panel(Panel::new("hand-back").screen("book").entrypoint("Offer").order(7))?;
            DESK.panel(Panel::new("handed").screen("handed").entrypoint("Handed"))?;
            Ok(Value::Null)
        }
        // On a book's own page, for the reader who has it.
        ("Offer", _) => {
            let id = Asked::of(r.arg(0)).id;
            let (Some(me), Some(book)) = (subject(), told(&id)?) else { return hide() };
            // (Which loan it is stands in what they agree to: whoever borrows it once more later has not handed that one back.)
            let loan = call("loans", "which", json!([id]))?;
            if loan.is_null() {
                return hide();
            }
            // (Their own card is asked for here so that their device has a copy to show.)
            call("readers", "card", json!([me]))?;
            let agrees = format!("Hand back {} at the main library", words(&book["title"]));
            let back = post("/returns", json!({ "book": id, "loan": loan })).sign(sign(agrees, "code").holds("10m").record(format!("{}/card/{me}", scope())).came("loan/back"));
            let offer = column([button("Hand it back at the desk", back), small("It works with no connection, here and there.")]).show(equals("code", ""));
            let held = held_up(chosen("code"), "Hold this up to the device at the desk. It is good for ten minutes.", vec![button("Then read their receipt", put("receipt", 0))]);
            // (What is read there is for this device: it puts what the desk said under `loan/back`, a name of the panel that says until when the book
            // is lent. That one shows it in the place of what is not so any more, and all of this is gone.)
            let camera = piece("scanner", json!({ "name": "read", "formats": ["qr_code"] })).fallback(text("No camera here.")).style(style! { border_radius: 24 });
            let receipt = sheet("receipt", "Read the receipt", [title("The desk shows it once the book is back"), camera]);
            show(column([offer, held, refusal("code"), receipt]).show(equals("loan/back", "")).value("code", "").style(style! { gap: 10, max_width: 608 }))
        }
        // At the desk: what a reader's device said.
        ("Handed", _) => {
            let Some(who) = presented().filter(|who| who.id == Asked::of(r.arg(0)).id && who.path == "/returns") else {
                return show(column([title("That is not good any more"), text("Ask the reader to press the button on the book's page again.")]).style(style! { gap: 8 }));
            };
            let id = words(&who.body["book"]);
            let (Some(book), card) = (told(&id)?, call("readers", "card", json!([who.subject]))?) else { return hide() };
            let cover = drawn_by("card.ui", "covers", &[book.clone()], |book| title(words(&book["title"])));
            let who_is = column([title(words(&card["name"])), small(format!("Card {}", words(&card["number"])))]).style(style! { gap: 2 });
            let said = column([small("They said yes to"), agreed(&who.id).style(style! { text_style: Headline })])
                .style(style! { gap: 4, padding: 16, border_radius: 16, border_width: 1, border_color: "line" });
            let does = if entity("return", &who.id, "taken", json!([]))? == true {
                column([text(back(&book)), held_up(slip(&who.id), "Let the reader's device read this: it is their receipt.", vec![])])
            } else if has(&id)? {
                column([button("Take it back", post("/returns", who.body.clone()))])
            } else {
                column([text(format!("Nobody has {} at the moment.", words(&book["title"])))])
            };
            // (Beside each other where there is room.)
            let part = |of: Vec<Block>| column(of).style(style! { gap: 20 });
            show(grid_of(340, [part([vec![who_is], cover].concat()), part(vec![said, does.style(style! { gap: 10 })])]).style(style! { gap: 24 }))
        }
        // POST /returns: somebody's book, once their own device says that they agree to it.
        ("Take", _) => {
            let Some(who) = presented() else { return refuse(403, "The reader has to agree to it, on their own device") };
            let Some(book) = told(&words(&who.body["book"]))? else { return refuse(404, "This library has no such book") };
            if !has(&words(&book["id"]))? {
                return refuse(409, &format!("Nobody has {} at the moment", words(&book["title"])));
            }
            call("loans", "back", json!([book["id"]]))?;
            entity("return", &who.id, "take", json!([book["id"], who.subject, now()]))?;
            ok(json!({ "book": book["id"], "says": back(&book) }))
        }
        ("entity:return", "taken") => Ok(json!(state::get("taken").is_some())),
        ("entity:return", "take") => {
            state::put("taken", &json!({ "book": r.arg(0), "reader": r.arg(1), "at": r.arg(2) }));
            Ok(Value::Null)
        }
        _ => unknown(r),
    }
}

fn back(book: &Value) -> String {
    format!("{} is back. Thank you.", words(&book["title"]))
}
