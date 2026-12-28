//! What Hartwell's design team draws, by its name. A team's component says what is on its panel, with these among its own blocks:
//!
//! ```ignore
//! look::show(r, [look::title("Everyday Crew Tee"), look::price(2500, None, ""), look::words("It holds its shape.")])
//! ```
//!
//! How a title or a price looks is not in here, and so not in any team's component either. [`show`] asks the design team's own
//! component, `look.ui` (`../components/look`), once for the whole panel, and gets it back with a drawing (`../components/drawing`) in the
//! place of each name. So another price is a release of the drawing alone, and is on every screen a moment later.
//!
//! Where that component is not there, or breaks down, the panel is drawn all the same, plainly ([`plainly`]): everything on it can be read
//! and pressed. So is a single name that the version which runs does not draw. No team's part of a screen goes because of how things look, so
//! whoever uses this says in its manifest that it can do without, and takes any version: `"optional": { "look.ui": "*" }`.
//!
//! What is said beside one of them, a press, a key, a style, goes on what is drawn. A component in another language says the same in JSON:
//! `{ "piece": { "name": "price", "says": { "now": 2500 } } }`.
use appd::{answer_with, blocks::*, call_as, json, log, screens, text as words_of, unread, Map, Request, Result, Unread, Value};
use serde::Serialize;

mod plain;
pub use plain::plainly;

/// What `render` answers: the panel, as the design team draws it.
pub fn show(r: &Request, blocks: impl Into<Vec<Block>>) -> Result {
    panel(r, None, blocks.into())
}
/// As [`show`], and the screen takes this as its title.
pub fn show_titled(r: &Request, title: impl Into<String>, blocks: impl Into<Vec<Block>>) -> Result {
    panel(r, Some(title.into()), blocks.into())
}
fn panel(r: &Request, title: Option<String>, blocks: Vec<Block>) -> Result {
    answer_with(r, &Panel { blocks: [Shown { blocks: [drawn(blocks)?] }], title })
}
/// What `screens::show` answers, around a block that nobody has read.
#[derive(Serialize)]
struct Panel {
    blocks: [Shown; 1],
    #[serde(rename = "screenTitle", skip_serializing_if = "Option::is_none")]
    title: Option<String>,
}
#[derive(Serialize)]
struct Shown {
    blocks: [Box<Unread>; 1],
}
/// The drawing is handed on as it came. Nobody but the shell reads it, which looks where its ways lead.
fn drawn(blocks: Vec<Block>) -> Result<Box<Unread>> {
    match call_as::<Box<Unread>>("look.ui", "draw", [&blocks]) {
        // (Unless there is a name left in it, which the drawing that runs does not know.)
        Ok(drawn) if drawn.get().contains(r#""piece""#) => return unread(&one(serde_json::from_str(drawn.get()).unwrap_or_default(), &plain::plain)),
        Ok(drawn) if drawn.get().starts_with('{') => return Ok(drawn),
        Ok(_) => log("drawn plainly: look.ui answered no block"),
        Err(why) => log(format!("drawn plainly: {}", why.message)),
    }
    unread(&plainly(json!(blocks)))
}

/// How one name is drawn, with what is said of it. `None`: there is no drawing of that name.
pub type Draw<'a> = &'a dyn Fn(&str, &mut Value) -> Option<Block>;

/// Blocks with a drawing in the place of each name that `draw` has one for. A name that it has none for is a piece of the app's own, and stays.
pub fn named(blocks: Value, draw: Draw) -> Vec<Block> {
    let Value::Array(blocks) = blocks else { return vec![] };
    blocks.into_iter().map(|block| one(block, draw)).collect()
}
fn one(block: Value, draw: Draw) -> Block {
    let Value::Object(mut block) = block else { return block.into() };
    let drawing = block.get_mut("piece").and_then(Value::as_object_mut).and_then(|piece| {
        let name = words_of(piece.get("name")?);
        draw(&name, piece.get_mut("says").unwrap_or(&mut Value::Null))
    });
    if let Some(drawing) = drawing {
        block.remove("piece");
        return with(drawing, block);
    }
    for inside in block.values_mut().filter_map(Value::as_object_mut) {
        for of in ["children", "rows"] {
            if let Some(blocks) = inside.get_mut(of) {
                *blocks = named(blocks.take(), draw).into_iter().map(Value::from).collect();
            }
        }
    }
    Value::Object(block).into()
}
/// What a team said beside the name goes on the drawing: its style on top of what is there, its states after those, and all else in the place of it.
fn with(drawing: Block, beside: Map<String, Value>) -> Block {
    let mut drawing = Value::from(drawing);
    for (word, says) in beside {
        match (&mut drawing[&word], says) {
            (Value::Object(ours), Value::Object(theirs)) if word == "style" => ours.extend(theirs),
            (Value::Array(ours), Value::Array(theirs)) if word == "states" => ours.extend(theirs),
            (ours, theirs) => *ours = theirs,
        }
    }
    drawing.into()
}

/// What stands above a title: which department it is from.
pub fn eyebrow(words: impl Into<String>) -> Block {
    piece("eyebrow", json!(words.into()))
}
/// What a screen is about.
pub fn title(words: impl Into<String>) -> Block {
    piece("title", json!(words.into()))
}
/// What there is to read.
pub fn words(words: impl Into<String>) -> Block {
    piece("words", json!(words.into()))
}
/// What is said less loudly.
pub fn quiet(words: impl Into<String>) -> Block {
    piece("quiet", json!(words.into()))
}
/// What there is to know about something, one below the other.
pub fn facts(all: &[String]) -> Block {
    piece("facts", json!(all))
}
/// A photo as large as its place. `picture` is what the catalog says of one: its `key`, what is on it (`alt`), and its `tint`.
pub fn photo(picture: &Value) -> Block {
    piece("photo", picture.clone())
}

/// What one thing costs, in cents: now, before where that was more, and why ("Autumn sale").
pub fn price(now: i64, was: Option<i64>, why: impl Into<String>) -> Block {
    piece("price", json!({ "now": now, "was": was, "why": why.into() }))
}
/// An amount in cents, as the person's device writes it.
pub fn cents(amount: i64) -> Block {
    money(amount as f64 / 100.0, "USD")
}

/// What a panel is there for: `button("Add to bag", post(…))`, or `button("Check out", to("checkout", &[]))`.
pub fn button(label: impl Into<String>, press: impl Into<Press>) -> Block {
    piece("button", json!(label.into())).press(press)
}
/// What can be done besides: "Sign out".
pub fn other(label: impl Into<String>, press: impl Into<Press>) -> Block {
    piece("other", json!(label.into())).press(press)
}
/// Somewhere to go, where there is no button.
pub fn link(label: impl Into<String>, press: impl Into<Press>) -> Block {
    piece("link", json!(label.into())).press(press)
}
/// Something that can be done as well, and that nobody is to press by mistake: "Remove".
pub fn aside(label: impl Into<String>, press: impl Into<Press>) -> Block {
    piece("aside", json!(label.into())).press(press)
}
/// How many of something there are, with a button for one fewer and one for one more. `of` is what they are called for somebody who hears them.
pub fn count(quantity: i64, of: impl Into<String>, fewer: Press, more: Press) -> Block {
    piece("count", json!({ "quantity": quantity, "of": of.into(), "fewer": fewer, "more": more }))
}

/// Something to choose from: its photo, what it is called, a line about it, and where it leads. One of [`cards`], or of [`tiles`].
#[derive(Default)]
pub struct Card {
    pub picture: Value,
    pub name: String,
    pub note: String,
    /// What it costs in cents, now and before.
    pub price: Option<(i64, Option<i64>)>,
    /// What is said on its photo, and loudly: "Autumn sale".
    pub flag: String,
    pub press: Press,
}
impl From<Card> for Value {
    fn from(Card { picture, name, note, price, flag, press }: Card) -> Value {
        json!({ "picture": picture, "name": name, "note": note, "now": price.map(|(now, _)| now), "was": price.and_then(|(_, was)| was), "flag": flag, "press": press })
    }
}
/// Things to choose from.
pub fn cards(all: impl IntoIterator<Item = Card>) -> Block {
    piece("cards", all.into_iter().map(Value::from).collect())
}
/// A few of them, larger, with their words on the photo: what there is to choose from first.
pub fn tiles(all: impl IntoIterator<Item = Card>) -> Block {
    piece("tiles", all.into_iter().map(Value::from).collect())
}
/// A wide colour with a few words on it, all of which leads to one place. `kind`: "season", for what opens the shop and has a `picture`, "deal", or "store".
pub fn banner(kind: &str, eyebrow: impl Into<String>, title: impl Into<String>, words: impl Into<String>, call: &str, press: impl Into<Press>) -> Block {
    piece("banner", json!({ "kind": kind, "eyebrow": eyebrow.into(), "title": title.into(), "words": words.into(), "call": call, "press": press.into() }))
}
/// Somewhere to go, one beside the other: what it is called, whether one is there already, and the way.
pub fn links(all: impl IntoIterator<Item = (String, bool, Press)>) -> Block {
    piece("links", all.into_iter().map(|(name, here, press)| json!({ "name": name, "here": here, "press": press })).collect())
}

/// One of several, chosen by whoever is at the screen, under a `title`: what is sent for it, what it is called, and what else there is to know of it.
/// The first is chosen until they choose. A button sends what is chosen with `chosen`, by this `name`.
pub fn options(name: &str, title: &str, all: impl IntoIterator<Item = (String, String, Block)>) -> Block {
    let all: Vec<Value> = all.into_iter().map(|(value, label, hint)| json!({ "value": value, "label": label, "hint": hint })).collect();
    let first = all.first().map_or(Value::Null, |first| first["value"].clone());
    piece("options", json!({ "name": name, "title": title, "all": all })).value(name, first)
}
/// Something to know now. `kind`: "info", "good" or "warn".
pub fn notice(kind: &str, words: Block) -> Block {
    piece("notice", json!({ "kind": kind, "words": words }))
}

/// A button that has a code read by this device's camera, or typed where it has none. `press` sends it, as `code`, with what else it says.
pub fn scan(label: &str, mut press: Press) -> Block {
    press.body.get_or_insert_with(|| json!({}))["code"] = screens::chosen("code");
    piece("scan", json!({ "label": label, "press": press }))
}

/// Something the person types, and below it why it was refused. The return key does what the button of the panel does: `press`.
pub fn field(name: &str, label: &str, kind: InputKind, press: &Press) -> Block {
    piece("field", json!({ "name": name, "label": label, "kind": kind, "press": press }))
}
/// Something that is known of somebody or of something: "Email", and what it is.
pub fn detail(label: &str, is: impl Into<String>) -> Block {
    piece("detail", json!({ "label": label, "is": is.into() }))
}

/// How something stands, in a word or two. `kind`: "good", "warn", "info", or "" where nobody has to do anything about it.
pub fn tag(kind: &str, words: impl Into<String>) -> Block {
    piece("tag", json!({ "kind": kind, "words": words.into() }))
}
/// The way something goes, one step below the other: what it is called, when it was or what there is to know, and whether that is done.
pub fn steps(all: impl IntoIterator<Item = (String, Block, bool)>) -> Block {
    piece("steps", all.into_iter().map(|(name, note, done)| json!({ "name": name, "note": note, "done": done })).collect())
}
/// A code for somebody else's camera, with what it says below it, and what it is for.
pub fn code(of: &str, words: impl Into<String>) -> Block {
    piece("code", json!({ "of": of, "words": words.into() }))
}

/// The number of something as a person reads it: one that was made up for it (a UUID) is cut to its first eight characters, in capitals.
pub fn short(id: &str) -> String {
    if id.len() == 36 && id.matches('-').count() == 4 { id[..8].to_uppercase() } else { id.to_string() }
}

/// One of several things somebody has: its photo, if there is one, what is said of it, and what stands at the end of the line.
pub fn entry(picture: &Value, about: impl Into<Vec<Block>>, end: impl Into<Vec<Block>>) -> Block {
    piece("entry", json!({ "picture": picture, "about": about.into(), "end": end.into() }))
}
/// Amounts that make up a [`total`]. `by` is the component one is from, for whoever asks what a screen is made of.
pub fn sum(label: impl Into<String>, amount: i64, by: impl Into<String>) -> Block {
    piece("sum", json!({ "label": label.into(), "amount": amount, "by": by.into() }))
}
pub fn total(label: impl Into<String>, amount: i64) -> Block {
    piece("total", json!({ "label": label.into(), "amount": amount }))
}
/// There is nothing here yet, or not any more. `sign` is one that the design team has: "bag", "grid", "box".
pub fn nothing(sign: &str, title: impl Into<String>, words: impl Into<String>) -> Block {
    piece("nothing", json!({ "sign": sign, "title": title.into(), "words": words.into() }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_panel_that_nobody_read_is_the_one_that_the_sdk_would_write() {
        let block = || column([text("a"), text("b").press(screens::to("bag", &[]))]);
        let handed_on = |title: Option<&str>| serde_json::to_value(Panel { blocks: [Shown { blocks: [unread(&block()).unwrap()] }], title: title.map(str::to_string) }).unwrap();
        assert_eq!(handed_on(None), screens::show(block()).unwrap());
        assert_eq!(handed_on(Some("Your bag")), screens::show_titled("Your bag", block()).unwrap());
    }
}
