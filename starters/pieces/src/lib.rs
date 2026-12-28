//! The pieces the UI components in `starters/` draw, for a component written in Rust to say them.
//!
//! This is no part of appd: it is the other half of a library of UI components. A component that
//! uses it says `pieces::table(…)`, and `@nimbusxr/appd-react` in a browser (and its like on a phone) draw
//! a table. An application whose screens are drawn by something else uses something else here, or
//! writes the objects out: a piece is JSON with one key that says what it is.
//!
//! | piece | what it is |
//! | --- | --- |
//! | `text` | a line or paragraph; `tone`: plain, quiet, strong, title, eyebrow |
//! | `notice` | something to know now; `tone`: info, good, warn |
//! | `banner` | a wide picture with words over it, and somewhere to go |
//! | `cards` | things to choose from, each a picture, a title, somewhere to go |
//! | `gallery` | one thing's pictures |
//! | `bullets` | a short list of facts |
//! | `items` | things already chosen, one line each |
//! | `lines` | labelled amounts: what a sum is made of, and the sum |
//! | `choice` | one of several, chosen by the person at the screen |
//! | `field` | something the person types: an email, a password, a PIN, a code |
//! | `action` | a button, and the request it sends |
//! | `link`, `links` | somewhere to go, with no request; several in a row |
//! | `table` | rows and columns; a cell is text, a tag or an action |
//! | `tag` | a state in a word: "Ready" |
//! | `steps` | where something stands on its way: what is done, and what is not yet |
//! | `code` | a QR code to show someone |
//! | `scan` | a button that reads a code with the camera and sends it |
//! | `present` | a button that shows who the person at the screen is, to someone who cannot look it up |
//! | `slip` | what the other device gives back for that: a code for the person's own device to read |
//! | `empty` | what a screen says when there is nothing yet |
//!
//! What a person can do with one (press it, go somewhere, choose) is [`appd::screens`]'s.
//!
//! For a screen in building blocks, which no app has to know a name for, there is [`blocks`], and among these for a view in three dimensions [`scene`].
use appd::{json, Value};

pub mod blocks;
pub mod scene;

fn toned(words: impl Into<String>, tone: &str) -> Value {
    json!({ "text": words.into(), "tone": tone })
}

pub fn text(words: impl Into<String>) -> Value {
    json!({ "text": words.into() })
}

pub fn quiet(words: impl Into<String>) -> Value {
    toned(words, "quiet")
}

pub fn strong(words: impl Into<String>) -> Value {
    toned(words, "strong")
}

pub fn title(words: impl Into<String>) -> Value {
    toned(words, "title")
}

/// A few words over a title, in small capitals: a department, "New in".
pub fn eyebrow(words: impl Into<String>) -> Value {
    toned(words, "eyebrow")
}

/// Something to know now. `tone` is "info", "good" or "warn".
pub fn notice(tone: &str, words: impl Into<String>) -> Value {
    json!({ "notice": { "text": words.into(), "tone": tone } })
}

/// A picture of the application's own: `key` names it in the media store (the shell knows
/// where that is and which size to ask for), `alt` says what it shows, `tint` is its main
/// colour, drawn until the picture arrives.
pub fn picture(key: impl Into<String>, alt: impl Into<String>, tint: impl Into<String>) -> Value {
    json!({ "key": key.into(), "alt": alt.into(), "tint": tint.into() })
}

/// A wide picture with words over it. `tone` is "brand" or "loud", or one the application's own look has.
pub fn banner(eyebrow: impl Into<String>, title: impl Into<String>, words: impl Into<String>, tone: &str) -> Value {
    json!({ "banner": { "eyebrow": eyebrow.into(), "title": title.into(), "text": words.into(), "tone": tone } })
}

/// Things to choose from. `layout` is "grid" (a department), "tiles" (large, few: departments)
/// or "keys" (small, many: what is pressed at a register).
pub fn cards(layout: &str, items: Vec<Value>) -> Value {
    json!({ "cards": { "layout": layout, "items": items } })
}

/// One of [`cards`]. Add `picture`, `note`, `tag`, `to`, `action` with [`appd::screens::with`].
pub fn card(title: impl Into<String>) -> Value {
    json!({ "title": title.into() })
}

pub fn gallery(pictures: Vec<Value>) -> Value {
    json!({ "gallery": { "pictures": pictures } })
}

pub fn bullets(facts: Vec<String>) -> Value {
    json!({ "bullets": facts })
}

/// Things already chosen, one per row.
pub fn items(rows: Vec<Value>) -> Value {
    json!({ "items": rows })
}

/// One of [`items`]. Add `picture`, `note`, `value`, `count` ([`count`]), `remove` (an action),
/// `to`, `state` ("done", "now", "next") with [`appd::screens::with`].
pub fn item(title: impl Into<String>) -> Value {
    json!({ "title": title.into() })
}

/// How many, with the actions that make it one fewer and one more.
pub fn count(value: i64, fewer: Value, more: Value) -> Value {
    json!({ "value": value, "fewer": fewer["action"], "more": more["action"] })
}

/// Labelled amounts, one per line.
pub fn lines(lines: Vec<Value>) -> Value {
    json!({ "lines": lines })
}

/// `note` is said smaller beside the label; `by` is the component the line comes from, shown
/// to people who ask what a screen is made of.
pub fn line(label: impl Into<String>, note: impl Into<String>, value: impl Into<String>) -> Value {
    json!({ "label": label.into(), "note": note.into(), "value": value.into() })
}

/// The line the others add up to.
pub fn total(label: impl Into<String>, value: impl Into<String>) -> Value {
    json!({ "label": label.into(), "value": value.into(), "strong": true })
}

/// One of several, chosen by the person at the screen. An [`appd::screens::action`] of the same panel sends
/// the choice with [`appd::screens::chosen`].
pub fn choice(name: &str, label: &str, options: Vec<Value>) -> Value {
    json!({ "choice": { "name": name, "label": label, "options": options } })
}

pub fn option(value: impl Into<String>, label: impl Into<String>, hint: impl Into<String>) -> Value {
    json!({ "value": value.into(), "label": label.into(), "hint": hint.into() })
}

/// Something the person types. `kind` is "text", "email", "password", "pin", "number" or "code". A "pin" is hidden like a
/// password, and no device offers to keep it: whoever comes next at a shared one would be let in with it.
pub fn field(name: &str, label: &str, kind: &str) -> Value {
    json!({ "field": { "name": name, "label": label, "kind": kind } })
}

/// Several places to go, in a row: the departments.
pub fn links(links: Vec<(String, String)>) -> Value {
    json!({ "links": links.into_iter().map(|(label, to)| json!({ "label": label, "to": to })).collect::<Vec<_>>() })
}

/// Somewhere to go, with no request. `to` is [`appd::screens::to`]'s, or an address under the shell.
pub fn link(label: impl Into<String>, to: impl Into<Value>) -> Value {
    json!({ "link": { "label": label.into(), "to": to.into() } })
}

/// A table. A cell is text, a [`tag`] or an [`appd::screens::action`].
pub fn table(columns: &[&str], rows: Vec<Vec<Value>>) -> Value {
    json!({ "table": { "columns": columns, "rows": rows } })
}

/// A state in a word. `tone` is "good", "warn", "info" or "quiet".
pub fn tag(words: impl Into<String>, tone: &str) -> Value {
    json!({ "tag": { "text": words.into(), "tone": tone } })
}

/// Where something stands on its way. Each step's `state` is "done", "now" or "next".
pub fn steps(steps: Vec<Value>) -> Value {
    json!({ "steps": steps })
}

pub fn step(label: impl Into<String>, note: impl Into<String>, state: &str) -> Value {
    json!({ "label": label.into(), "note": note.into(), "state": state })
}

/// A QR code of `value`, to show someone who will scan it, with what to say under it.
pub fn code(value: &str, caption: impl Into<String>) -> Value {
    json!({ "code": { "value": value, "caption": caption.into() } })
}

/// A button that reads a code with the device's camera (or lets it be typed) and sends it,
/// as `{ "code": "..." }` with whatever else is in `body`, to a route of the screen's scope.
pub fn scan(label: impl Into<String>, method: &str, path: impl Into<String>, body: Value) -> Value {
    let mut scan = json!({ "label": label.into(), "method": method, "path": path.into() });
    if !body.is_null() {
        scan["body"] = body;
    }
    json!({ "scan": scan })
}

/// A button for someone to show who they are, on their own device, to have one thing done for
/// them by someone who may have no way to look them up: their device makes a code of it, and
/// the other device reads it. `does` is the request they agree to, as an [`appd::screens::action`] names it,
/// in the scope `scope`; `records` are the things of their own it shows with it, by name
/// ("{scope}/{kind}/{id}"); `caption` says who to show it to.
pub fn present(label: impl Into<String>, scope: impl Into<String>, does: Value, records: Vec<String>, caption: impl Into<String>) -> Value {
    let does = &does["action"];
    json!({ "present": {
        "label": label.into(), "caption": caption.into(), "records": records,
        "for": { "scope": scope.into(), "method": does["method"], "path": does["path"], "body": does["body"] },
    } })
}

/// What a device gives the person something was done for on it: its signed word on it, as a code
/// for their own device to read. `id` is what they showed ([`appd::presented`]).
pub fn slip(id: impl Into<String>, caption: impl Into<String>) -> Value {
    json!({ "slip": { "id": id.into(), "caption": caption.into() } })
}

/// How long ago something was, in words, by the clock where this is drawn.
pub fn ago(at: i64) -> String {
    let some = |n: i64, what: &str| format!("{n} {what}{} ago", if n == 1 { "" } else { "s" });
    match (appd::now() as i64 - at).max(0) / 1000 {
        0..=9 => "just now".into(),
        s @ 10..=59 => some(s, "second"),
        s @ 60..=3599 => some(s / 60, "minute"),
        s @ 3600..=86_399 => some(s / 3600, "hour"),
        s => some(s / 86_400, "day"),
    }
}

/// How far off something is, or how long ago it was, in words: "in 40 minutes", "2 hours ago".
pub fn when(at: i64) -> String {
    let ahead = (at - appd::now() as i64) / 60_000;
    let some = |n: i64, what: &str| format!("in {n} {what}{}", if n == 1 { "" } else { "s" });
    match ahead {
        i64::MIN..=-1 => ago(at),
        0 => "now".into(),
        m @ 1..=89 => some(m, "minute"),
        m @ 90..=2879 => some((m + 30) / 60, "hour"),
        m => some((m + 720) / 1440, "day"),
    }
}

/// A button that reads a code and goes to a screen named with it: `book/{code}`.
pub fn scan_to(label: impl Into<String>, to: impl Into<Value>) -> Value {
    json!({ "scan": { "label": label.into(), "to": to.into() } })
}

/// What a screen says when there is nothing yet. `icon` is one of the shell's.
pub fn empty(icon: &str, title: impl Into<String>, words: impl Into<String>) -> Value {
    json!({ "empty": { "icon": icon, "title": title.into(), "text": words.into() } })
}

/// A day as a person reads it, from milliseconds since 1970: "Dec 11".
pub fn day(ms: u64) -> String {
    // Days since 1970 to a civil date (Howard Hinnant's algorithm).
    let z = (ms / 86_400_000) as i64 + 719_468;
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    format!("{} {day}", ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"][(month - 1) as usize])
}

/// An id as a person reads it: a generated one (a UUID) is cut to its first eight characters,
/// in capitals, as such a number is printed.
pub fn short(id: &str) -> String {
    if id.len() == 36 && id.matches('-').count() == 4 { id[..8].to_uppercase() } else { id.to_string() }
}
