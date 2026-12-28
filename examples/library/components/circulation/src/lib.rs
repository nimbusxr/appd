//! Lending a book by yourself, with the label on its back or on its own page, waiting for one that somebody else has, and where its copies are. Camera and map are pieces of the app's own, by name; what
//! lies over the picture, what a pin looks like and what is there without them is said here. How it all looks is in `look.rs`, and the reading room
//! in three dimensions in `room.rs`.
use appd::{blocks::{text, *}, screens::*, text as words, *};
use pieces::blocks::*;

mod look;
mod room;

component!(handle);

const DESK: Face = Face { shell: "desk.ui", team: "Circulation" };
const ROOM: Room = Room { gap: 24, padding: 16 };

pub struct Branch {
    pub id: &'static str,
    pub name: &'static str,
    pub open: &'static str,
    /// Longitude and latitude, as in GeoJSON.
    pub at: [f64; 2],
}
const BRANCHES: [Branch; 3] = [
    Branch { id: "main", name: "Main library", open: "Open until ten", at: [4.9008, 52.3702] },
    Branch { id: "east", name: "East branch", open: "Open until six", at: [4.9120, 52.3735] },
    Branch { id: "south", name: "South branch", open: "Closed today", at: [4.8925, 52.3640] },
];
/// Which book each label is on: a number for each copy, as libraries have them. The digit after the 3 and three noughts says the branch.
/// (The one copy of "Wives and Daughters" is with somebody else.)
const COPIES: [(&str, &str); 11] = [
    ("30001000028171", "persuasion"),
    ("30001000034427", "emma"),
    ("30002000011268", "emma"),
    ("30003000009984", "emma"),
    ("30001000051843", "villette"),
    ("30003000017730", "cranford"),
    ("30002000063313", "shirley"),
    ("30001000063315", "shirley"),
    ("30001000071540", "silas-marner"),
    ("30001000019630", "middlemarch"),
    ("30002000022079", "walden"),
];

/// And which book it is that a publisher's number is on, for whoever scans that.
const ISBN: [(&str, &str); 2] = [("9780141439686", "persuasion"), ("9780141439587", "emma")];

fn branch_of(code: &str) -> usize {
    usize::from(code.as_bytes()[4] - b'1')
}
/// How many copies of a book are on the shelf in each branch. The one that somebody has here is on none.
fn shelves(book: &str, lent: bool) -> [(&'static Branch, usize); 3] {
    let mut copies = COPIES.iter().filter(|(_, of)| *of == book).skip(usize::from(lent)).map(|(code, _)| branch_of(code)).collect::<Vec<_>>();
    copies.sort();
    std::array::from_fn(|i| (&BRANCHES[i], copies.iter().filter(|branch| **branch == i).count()))
}
/// Has somebody got it here?
fn has(book: &str) -> Result<bool> {
    Ok(call("loans", "has", json!([book]))? == true)
}
/// However it is lent, this device asks for its owner first.
fn lend(book: &str) -> Result<Press> {
    Ok(post(address("/lend/:book", &[("book", book)])?, json!({})).done("It is yours for three weeks").owner("To lend this book"))
}
fn told(book: &str) -> Result<Option<Value>> {
    Ok(list(&call("books", "of", json!([[book]]))?).into_iter().next())
}

fn handle(r: &Request) -> Result {
    match r.target() {
        ("activate", _) => {
            DESK.screen_with("scan", "Lend a book", ROOM)?;
            DESK.screen_with("lend/:book", "Lend it", ROOM)?;
            DESK.screen_with("where/:book", "Where it is", ROOM)?;
            DESK.panel(Panel::new("way").screen("home").entrypoint("Way").order(15))?;
            DESK.panel(Panel::new("scan").screen("scan").entrypoint("Scan"))?;
            DESK.panel(Panel::new("lend").screen("lend").entrypoint("Offer"))?;
            DESK.panel(Panel::new("take").screen("book").entrypoint("Take").order(5))?;
            DESK.panel(Panel::new("where").screen("where").entrypoint("Where"))?;
            Ok(Value::Null)
        }
        // On the first screen, which is another component's.
        ("Way", _) => show(look::way(to("scan", &[]))),
        ("Scan", _) => {
            // One that nobody knows is refused, and the camera goes on.
            let found = || send("GET", "/copies", json!({ "code": chosen("code") })).go("lend/{book}");
            // (What a reader's device holds up is a QR code here. The device takes that by itself, and opens the screen for it: it is no `code` of ours.)
            let camera = piece("scanner", json!({ "name": "code", "formats": ["code_39", "codabar", "ean_13", "qr_code"], "over": look::over() })).on("found", found());
            let typed = column([text("No camera here. Type the number on the back."), field("code", "Number").kind(InputKind::Digits), button("Find it", found())]).style(style! { gap: 12 });
            show(look::scan(camera.fallback(typed)))
        }
        ("Offer", _) => {
            let id = Asked::of(r.arg(0)).id;
            let Some(book) = told(&id)? else { return hide() };
            let cover = drawn_by("card.ui", "covers", &[book.clone()], |book| title(words(&book["title"])));
            let until = if has(&id)? { Some(words(&call("loans", "until", json!([id]))?)) } else { None };
            show(look::offer(cover, until, lend(&id)?, to("where", &[("book", &id)])))
        }
        // On a book's own page, which is another component's: for whoever has not got it.
        ("Take", _) => {
            let id = Asked::of(r.arg(0)).id;
            let Some(book) = told(&id)? else { return hide() };
            if has(&id)? {
                return hide();
            }
            let on: Vec<_> = shelves(&id, false).into_iter().filter(|(_, copies)| *copies > 0).collect();
            let waiting = address("/waiting/:book", &[("book", &id)])?;
            show(match on.is_empty() {
                true => look::wait(entity("wait", &id, "waits", json!([]))? == true, |method| send(method, waiting.as_str(), Value::Null)),
                false => look::take(&words(&book["title"]), &on, lend(&id)?, to("where", &[("book", &id)])),
            })
        }
        ("Where", _) => {
            let id = Asked::of(r.arg(0)).id;
            let Some(book) = told(&id)? else { return hide() };
            let shelves = shelves(&id, has(&id)?);
            let pins = || shelves.iter().map(|(branch, copies)| (branch, look::pin(branch.id, *copies).press(put("branch", branch.id)).label(branch.name)));
            let markers: Vec<Value> = pins().map(|(branch, pin)| json!({ "at": branch.at, "key": branch.id, "block": pin })).collect();
            let without = column(pins().map(|(branch, pin)| row([pin, text(branch.name)]).style(style! { gap: 12, align_items: Center })).collect::<Vec<_>>());
            let map = piece("map", json!({ "center": [4.9015, 52.3690], "zoom": 14, "markers": markers })).fallback(without.style(style! { gap: 12 }));
            let branches = shelves.iter().map(|(branch, copies)| look::branch(branch, *copies).show(equals("branch", branch.id)));
            let mut all = vec![title("Where it is"), look::map(map), column(branches.collect::<Vec<_>>())];
            if COPIES.iter().any(|(code, of)| *of == id && branch_of(code) == 0) {
                all.push(room::room(&words(&book["title"]), &words(&book["by"])));
            }
            show_titled(&words(&book["title"]), column(all).value("branch", "main").style(style! { gap: 16, max_width: 608 }))
        }
        // GET /copies?code=30001000028171
        ("Copy", _) => {
            let code = words(&r.http().query["code"]);
            match COPIES.iter().chain(&ISBN).find(|(copy, _)| *copy == code) {
                Some((_, book)) => ok(json!({ "book": book })),
                None => refuse(404, &format!("No book of this library has the number {code}")),
            }
        }
        // POST /lend/:book
        ("Lend", _) => ok(call("loans", "lend", json!([r.http().param("book")]))?),
        // POST and DELETE /waiting/:book
        ("Wait", _) => ok(entity("wait", &r.http().param("book"), "set", json!([true]))?),
        ("Leave", _) => ok(entity("wait", &r.http().param("book"), "set", json!([false]))?),
        ("entity:wait", "waits") => Ok(state::get("waits").unwrap_or(json!(false))),
        ("entity:wait", "set") => {
            state::put("waits", r.arg(0));
            Ok(json!({ "waits": r.arg(0) }))
        }
        _ => unknown(r),
    }
}
