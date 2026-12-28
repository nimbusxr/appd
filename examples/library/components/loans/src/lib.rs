//! What somebody has borrowed, and until when. It has no screen of its own: it puts a part on the first screen and one on each book's,
//! which are another component's. How a book looks it asks of `card.ui`.
use appd::{blocks::{text, *}, screens::*, text as words, *};
use pieces::blocks::*;

component!(handle);

const DESK: Face = Face { shell: "desk.ui", team: "Loans" };
const DAY: i64 = 86_400_000;
/// Which books are lent from the start, and how many pages of each are read.
const LENT: [(&str, i64); 3] = [("persuasion", 157), ("middlemarch", 212), ("walden", 338)];

/// A book that somebody has, and since when. (A day is a number here: so many since 1970.)
struct Loan {
    book: String,
    from: i64,
}
impl Loan {
    fn sample(&self) -> Option<&(&str, i64)> {
        LENT.iter().find(|(book, _)| *book == self.book)
    }
    fn read(&self) -> i64 {
        self.sample().map_or(0, |(_, pages)| *pages)
    }
    /// The day it is to be back: after three weeks, one that is lent from the start after five days, and so many weeks later as somebody
    /// keeps it longer. A device that is cut off and never had this loan does not know.
    fn due(&self) -> Option<i64> {
        let weeks = int(&entity("loan", &self.book, "weeks", json!([self.from])).ok()?);
        Some(self.ends(weeks))
    }
    fn ends(&self, weeks: i64) -> i64 {
        self.from + if self.sample().is_some() { 5 } else { 21 } + 7 * weeks
    }
}

/// All that are lent, those from today first.
fn lent() -> Result<Vec<Loan>> {
    let books = list(&entity("reader", "here", "books", json!([]))?);
    Ok(books.iter().map(|one| Loan { book: words(&one["book"]), from: int(&one["from"]) }).collect())
}
fn has(book: &str) -> Result<Option<Loan>> {
    Ok(lent()?.into_iter().find(|one| one.book == book))
}
fn today() -> i64 {
    minute() as i64 / DAY
}
/// A day as it is written, "2027-01-07".
fn date(day: i64) -> String {
    let n = day + 719_468;
    let (era, of) = (n.div_euclid(146_097), n.rem_euclid(146_097));
    let year = (of - of / 1_460 + of / 36_524 - of / 146_096) / 365;
    let rest = of - (365 * year + year / 4 - year / 100);
    let from_march = (5 * rest + 2) / 153;
    let (day, month) = (rest - (153 * from_march + 2) / 5 + 1, (from_march + 2) % 12 + 1);
    format!("{:04}-{month:02}-{day:02}", era * 400 + year + i64::from(month <= 2))
}

fn handle(r: &Request) -> Result {
    match r.target() {
        ("activate", _) => {
            DESK.panel(Panel::new("lent").screen("home").entrypoint("Lent"))?;
            DESK.panel(Panel::new("loan").screen("book").entrypoint("Loan").order(5))?;
            Ok(Value::Null)
        }
        ("Lent", _) => {
            let lent = lent()?;
            if lent.is_empty() {
                return hide();
            }
            let mut books = list(&call("books", "of", json!([lent.iter().map(|one| &one.book).collect::<Vec<_>>()]))?);
            for book in &mut books {
                book["due"] = json!(lent.iter().find(|one| json!(one.book) == book["id"]).and_then(Loan::due).map(date));
            }
            let cards = drawn_by("card.ui", "cards", &books, |book| text(words(&book["title"])));
            let cards = cards.into_iter().zip(&books).map(|(card, book)| (card, words(&book["id"]))).map(|(card, id)| {
                let card = card.press(to("book", &[("book", &id)]));
                let back = post(address("/loans/:book/back", &[("book", &id)])?, json!({})).done("Thank you");
                Ok(swiped(&format!("back-{id}"), card, "Give it back", back).key(id).transition(250))
            });
            show(column([title("You have"), grid_of(240, cards.collect::<Result<Vec<_>>>()?).style(style! { gap: 16 })]).style(style! { gap: 12 }))
        }
        ("Loan", _) => {
            let id = Asked::of(r.arg(0)).id;
            let Some(it) = has(&id)? else { return hide() };
            let pages = int(&call("books", "of", json!([[id]]))?[0]["pages"]);
            let it_is = match it.due() {
                Some(due) => loan(&it, pages, due)?,
                None => text("You have it. Until when is not known here while there is no connection."),
            };
            // Whoever took it back while this device had no connection says so under `loan/back`: then all the rest of this is not so any more.
            show(column([it_is.show(equals("back", "")), text(Text { chosen: Some("back".into()), ..Text::default() })]).value("back", ""))
        }
        // What other components ask: whether somebody has this book, which loan of it that is, until when, as far as that is known, to lend it, and to take it back.
        ("Loans", "has") => Ok(json!(has(&words(r.arg(0)))?.is_some())),
        // (When it was lent, or the day of that for one that is lent from the start.)
        ("Loans", "which") => Ok(list(&entity("reader", "here", "books", json!([]))?).into_iter().find(|one| one["book"] == *r.arg(0)).map_or(Value::Null, |one| if one["at"].is_null() { one["from"].clone() } else { one["at"].clone() })),
        ("Loans", "until") => Ok(json!(has(&words(r.arg(0)))?.and_then(|one| one.due()).map(date))),
        ("Loans", "lend") => entity("reader", "here", "lend", json!([r.arg(0)])),
        ("Loans", "back") => entity("reader", "here", "back", json!([r.arg(0)])),
        ("entity:reader", "books") => Ok(json!(mine())),
        ("entity:reader", "lend") => {
            let mut books = mine();
            if !books.iter().any(|one| one["book"] == *r.arg(0)) {
                books.insert(0, json!({ "book": r.arg(0), "from": today(), "at": now() }));
                state::put("lent", &json!(books));
            }
            Ok(json!({ "book": r.arg(0) }))
        }
        // POST /loans/:book/back
        ("Back", _) => ok(entity("reader", "here", "back", json!([r.http().param("book")]))?),
        ("entity:reader", "back") => {
            state::put("lent", &json!(mine().into_iter().filter(|one| one["book"] != *r.arg(0)).collect::<Vec<_>>()));
            Ok(json!({ "book": r.arg(0) }))
        }
        // POST /loans/:book/longer
        ("Longer", _) => match has(&r.http().param("book"))? {
            Some(one) => ok(entity("loan", &one.book, "longer", json!([one.from]))?),
            None => refuse(409, "You do not have it any more."),
        },
        ("entity:loan", "weeks") => Ok(json!(weeks(state::get("weeks"), int(r.arg(0))))),
        ("entity:loan", "longer") => {
            let from = int(r.arg(0));
            let weeks = weeks(state::get("weeks"), from) + 1;
            if weeks > 4 {
                return refuse(409, "Four weeks more is as long as it goes. Others are waiting for it.");
            }
            state::put("weeks", &json!({ "from": from, "weeks": weeks }));
            Ok(json!({ "weeks": weeks }))
        }
        _ => unknown(r),
    }
}

/// Which books somebody has, and since when. It is written down by whoever asks first: storing the same again is no change.
fn mine() -> Vec<Value> {
    let all = since(state::get("lent"), today());
    state::put("lent", &json!(all));
    all
}
/// What is stored, or the books that are lent from the start. One without a day, as all were at first, is lent from `today`.
fn since(stored: Option<Value>, today: i64) -> Vec<Value> {
    let all = stored.map_or_else(|| LENT.map(|(book, _)| json!(book)).into(), |books| list(&books));
    all.into_iter().map(|one| if one.is_string() { json!({ "book": one, "from": today }) } else { one }).collect()
}
/// How many weeks longer it is kept, by whoever has it since then. What was stored for a loan before that does not count for this one. (At
/// first only the number was stored.)
fn weeks(stored: Option<Value>, from: i64) -> i64 {
    match stored {
        Some(one) if one.is_number() => int(&one),
        Some(one) if one["from"] == from => int(&one["weeks"]),
        _ => 0,
    }
}

/// How much of it is read, as a ring that grows.
fn ring(read: f64) -> Block {
    const RING: &str = "M 32 4 A 28 28 0 1 1 31.99 4";
    let line = style! { width: 64, height: 64, stroke: "line", stroke_width: 7 };
    layers([
        path(RING, [0, 0, 64, 64]).style(line.clone()),
        part(RING, [0, 0, 64, 64], 0.0, read).style(style! { stroke: "accent", stroke_linecap: Round, ..line }).transition(600),
        text(format!("{:.0}%", read * 100.0)).style(style! { font_size: 15, font_weight: 700, align_self: Center, justify_self: Center }),
    ])
    .role(Role::Image)
    .label(format!("{:.0} percent read", read * 100.0))
    .style(style! { width: 64, height: 64 })
}

fn loan(it: &Loan, pages: i64, due: i64) -> Result<Block> {
    let (read, days) = (it.read(), due - today());
    let left = pages - read;
    let longer = post(address("/loans/:book/longer", &[("book", &it.book)])?, json!({}));
    let (when, each) = match days {
        ..0 => ("Was due back on ", format!("{left} pages left")),
        // (On the last day there is that day to read.)
        _ => ("Due back on ", format!("{left} pages left, about {} a day", (left + days.max(1) - 1) / days.max(1))),
    };
    let said = row([
        ring(read as f64 / pages as f64),
        column([
            line([text(when), day(date(due)).format(Format::Day)]).style(style! { text_style: Headline }),
            text(each).style(style! { text_style: Caption, color: "soft" }),
            text("No connection. What you press is kept here, and sent later.").show(Away).style(style! { text_style: Caption }),
        ])
        .style(style! { flex: 1, gap: 2 }),
        button("Keep longer", longer).style(style! { border_radius: 99, align_self: Center }),
    ]);
    Ok(said.style(style! { gap: 14, align_items: Center, padding: 16, max_width: 608, border_radius: 20, border_width: 1, border_color: "line" }))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The 7th of January 2027.
    const DAY_ONE: i64 = 20_825;
    fn has(all: &[Value], book: &str) -> Loan {
        let one = all.iter().find(|one| one["book"] == book).unwrap();
        Loan { book: words(&one["book"]), from: int(&one["from"]) }
    }

    #[test]
    fn a_day_is_written_as_in_a_calendar() {
        assert_eq!([date(0), date(DAY_ONE), date(11_016), date(DAY_ONE - 7)], ["1970-01-01", "2027-01-07", "2000-02-29", "2026-12-31"]);
    }

    #[test]
    fn what_is_due_does_not_move_on_with_the_days() {
        let mut stored = json!(since(None, DAY_ONE));
        stored.as_array_mut().unwrap().insert(0, json!({ "book": "emma", "from": DAY_ONE }));
        for later in 0..30 {
            let all = since(Some(stored.clone()), DAY_ONE + later);
            assert_eq!([date(has(&all, "emma").ends(0)), date(has(&all, "walden").ends(0))], ["2027-01-28", "2027-01-12"]);
            assert_eq!(date(has(&all, "emma").ends(2)), "2027-02-11");
        }
    }

    #[test]
    fn a_loan_from_before_keeps_the_day_it_is_first_asked_for() {
        let first = since(Some(json!(["emma", "walden"])), DAY_ONE);
        assert_eq!(since(Some(json!(first)), DAY_ONE + 9), first);
        assert_eq!(has(&first, "emma").from, DAY_ONE);
    }

    #[test]
    fn who_borrows_it_again_begins_with_no_week_more() {
        let stored = Some(json!({ "from": DAY_ONE, "weeks": 4 }));
        assert_eq!([weeks(stored.clone(), DAY_ONE), weeks(stored, DAY_ONE + 30), weeks(Some(json!(1)), DAY_ONE), weeks(None, DAY_ONE)], [4, 0, 1, 0]);
    }
}
