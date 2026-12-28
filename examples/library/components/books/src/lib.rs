//! Which books there are, and a page for each. No app has a view for any of this: what is here says how it looks, in building blocks.
//! How a book itself looks it asks of `card.ui`, as every component does that shows one.
use appd::{blocks::{text, *}, screens::*, text as words, *};
use pieces::blocks::*;

component!(handle);

const DESK: Face = Face { shell: "desk.ui", team: "Collection" };
/// Around what is on these screens, whoever's it is.
const ROOM: Room = Room { gap: 24, padding: 16 };

struct Book {
    id: &'static str,
    title: &'static str,
    by: &'static str,
    pages: i64,
    sky: [&'static str; 2],
}
const BOOKS: [Book; 9] = [
    Book { id: "persuasion", title: "Persuasion", by: "Jane Austen, 1817", pages: 253, sky: ["#1b3a4b", "#5b8a72"] },
    Book { id: "middlemarch", title: "Middlemarch", by: "George Eliot, 1871", pages: 880, sky: ["#4a2c40", "#c98b6b"] },
    Book { id: "walden", title: "Walden", by: "Henry David Thoreau, 1854", pages: 352, sky: ["#20403a", "#b9c08a"] },
    Book { id: "villette", title: "Villette", by: "Charlotte Brontë, 1853", pages: 657, sky: ["#2d2a4a", "#8a7bb8"] },
    Book { id: "emma", title: "Emma", by: "Jane Austen, 1815", pages: 474, sky: ["#5a2a27", "#d9a066"] },
    Book { id: "cranford", title: "Cranford", by: "Elizabeth Gaskell, 1853", pages: 257, sky: ["#2b4162", "#a5c4d4"] },
    Book { id: "shirley", title: "Shirley", by: "Charlotte Brontë, 1849", pages: 624, sky: ["#3d3522", "#c2a868"] },
    Book { id: "silas-marner", title: "Silas Marner", by: "George Eliot, 1861", pages: 240, sky: ["#3a2f3f", "#b58fa5"] },
    Book { id: "wives-and-daughters", title: "Wives and Daughters", by: "Elizabeth Gaskell, 1866", pages: 702, sky: ["#1f3d2f", "#8fbf9f"] },
];

/// How often each was lent, month by month: numbers made up for this example. Each book begins at another one of them.
const LENT: [f64; 24] = [14., 11., 16., 19., 17., 22., 28., 31., 24., 18., 15., 21., 17., 13., 18., 24., 23., 27., 35., 33., 26., 20., 19., 26.];
const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];

/// What others are told of a book.
fn told(book: &Book) -> Value {
    json!({ "id": book.id, "title": book.title, "by": book.by, "pages": book.pages, "sky": book.sky })
}

/// Cards for these, each of them the way to its book. Where nobody draws cards, it is the title that leads there.
fn cards(books: &[Value]) -> Vec<Block> {
    let cards = drawn_by("card.ui", "cards", books, |book| text(words(&book["title"])));
    cards.into_iter().zip(books).map(|(card, book)| (card, words(&book["id"]))).map(|(card, id)| card.press(to("book", &[("book", &id)])).key(id)).collect()
}

fn handle(r: &Request) -> Result {
    match r.target() {
        ("activate", _) => {
            DESK.screen_with("home", "Library", ROOM)?;
            DESK.screen_with("book/:book", "Book", ROOM)?;
            DESK.screen_with("all", "All books", ROOM)?;
            DESK.panel(Panel::new("new").screen("home").entrypoint("New").order(20))?;
            DESK.panel(Panel::new("book").screen("book").entrypoint("Page").order(0))?;
            DESK.panel(Panel::new("about").screen("book").entrypoint("About").order(10))?;
            DESK.panel(Panel::new("all").screen("all").entrypoint("All").order(0).edge())?;
            Ok(Value::Null)
        }
        // What other components ask: `call("books", "of", [["emma", "walden"]])`.
        ("Shelf", "of") => Ok(list(r.arg(0)).iter().filter_map(|id| BOOKS.iter().find(|book| *id == book.id)).map(told).collect()),
        ("New", _) => {
            let new: Vec<Value> = BOOKS[3..].iter().map(told).collect();
            show(column([title("New here"), carousel("new", 264, cards(&new)), text("All books").press(to("all", &[])).style(style! { color: "accent", text_style: Headline })])
                .style(style! { gap: 12 }))
        }
        // As many as a library shows at once: each of them twice and more, by volumes.
        ("All", _) => {
            let all: Vec<Value> = (0..200).map(|n| (n / BOOKS.len() + 1, told(&BOOKS[n % BOOKS.len()]))).map(|(volume, book)| json!({ "id": book["id"], "title": format!("{} {volume}", words(&book["title"])), "by": book["by"], "sky": book["sky"] })).collect();
            let all: Vec<Block> = cards(&all).into_iter().enumerate().map(|(n, card)| card.key(n.to_string())).collect();
            show(column([heading("All books"), grid_of(240, all).style(style! { gap: 16, padding: 16 })]))
        }
        ("Page", _) => {
            let id = Asked::of(r.arg(0)).id;
            let Some(book) = BOOKS.iter().find(|book| book.id == id) else { return hide() };
            show_titled(book.title, column(drawn_by("card.ui", "covers", &[told(book)], |_| column([title(book.title), text(book.by)]))).style(style! { max_width: 608 }))
        }
        // Below what others put there: lending it, or until when somebody has it.
        ("About", _) => {
            let id = Asked::of(r.arg(0)).id;
            let Some(book) = BOOKS.iter().find(|book| book.id == id) else { return hide() };
            let stars = int(&entity("opinion", book.id, "stars", json!([]))?);
            show(column([liked(book.id, stars)?, chart("month", "How often it was lent", &lent(book))]).style(style! { gap: 24, max_width: 608 }))
        }
        // POST /books/:book/stars
        ("Stars", _) => {
            let http = r.http();
            let (stars, note) = (http.int("stars")?, words(&http.body["note"]));
            if note.chars().count() > 80 {
                return refuse(422, "The note is too long").at("note", "80 letters at most, so that it fits on the card in the book");
            }
            ok(entity("opinion", &http.param("book"), "rate", json!([stars]))?)
        }
        ("entity:opinion", "stars") => Ok(state::get("stars").unwrap_or_default()),
        ("entity:opinion", "rate") => {
            state::put("stars", r.arg(0));
            Ok(json!({ "stars": r.arg(0) }))
        }
        _ => unknown(r),
    }
}

/// "17 in May 2025", and the number.
fn lent(book: &Book) -> Vec<(String, f64)> {
    let first = book.pages as usize;
    (0..24).map(|n| (LENT[(n + first) % 24], MONTHS[n % 12], 2025 + n / 12)).map(|(times, month, year)| (format!("{times} in {month} {year}"), times)).collect()
}

fn star(n: i32) -> Block {
    path("M12 2l3.1 6.3 6.9 1-5 4.9 1.2 6.8L12 17.8 5.8 21 7 14.2 2 9.3l6.9-1z", [0, 0, 24, 24])
        .label(["One star", "Two stars", "Three stars"][n as usize - 1])
        .press(put("stars", n))
        .style(style! { width: 40, height: 40, fill: "line" })
        .when(at_least("stars", n), style! { fill: "#f2a900" })
        .transition(150)
}

/// How somebody liked it. The stars are there at once; a note that is too long is refused at its field.
fn liked(book: &str, stars: i64) -> Result<Block> {
    let send = post(address("/books/:book/stars", &[("book", book)])?, json!({ "stars": chosen("stars"), "note": chosen("note") }));
    let said = column([
        text("How did you like it?").style(style! { text_style: Headline }),
        row([1, 2, 3].map(star)).style(style! { gap: 8 }).value("stars", stars),
        field("note", "A note for the next reader").show(at_least("stars", 1)).transition(200),
        button("Send it", send.done("Thank you"))
            .show(at_least("stars", 1))
            .style(style! { background: "ink", color: "paper" })
            .transition(200),
    ]);
    Ok(said.style(style! { gap: 12, padding: 16, border_radius: 20, background: "light-dark(#f6f3ec, #23211c)" }))
}
