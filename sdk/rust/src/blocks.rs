//! A screen in building blocks, which the SDK of each platform draws by itself: rows, columns, text, pictures and shapes, with
//! the words of CSS for how they look. Nothing of it is in an app, so a component can show what no app was built for.
//!
//! ```ignore
//! use appd::{blocks::*, screens::to, style};
//!
//! row([
//!     text("Middlemarch").press(to("book", &[("id", "middlemarch")])).style(style! { font_size: 17, font_weight: 600, flex: 1 }),
//!     text("Borrow").press(post("/loans", json!({ "book": "middlemarch" })).done("It is yours for three weeks")).role(Role::Button),
//! ])
//! ```
//!
//! The types are generated from `sdk/schemas/blocks.schema.json` (`mise run types`), which says what each of them means. What is written by hand
//! here is how they are put together.
use crate::{screens::Shown, Map, Value};
use serde::{Deserialize, Serialize};

#[path = "blocks.gen.rs"]
mod types;
pub use types::{Align::*, Fit::*, Linecap::*, Overflow::*, StateName::*, TextStyle::*, *};
#[path = "blocks_moving.rs"]
mod moving;
pub use moving::*;

/// A [`Style`], with the names CSS has. One that there is not does not compile, nor does a word where a number goes. As with
/// any struct, `..card` at the end is what holds for all that is not said.
#[macro_export]
macro_rules! style {
    ($($name:ident: $value:expr,)+ ..$rest:expr) => {{
        let mut style: $crate::blocks::Style = $rest;
        $(style.$name = $crate::blocks::Given::given($value);)+
        style
    }};
    ($($name:ident: $value:expr),* $(,)?) => {{
        #[allow(unused_mut)]
        let mut style = $crate::blocks::Style::default();
        $(style.$name = $crate::blocks::Given::given($value);)*
        style
    }};
}

/// What of a block goes along with a number on the screen, with the words of `style!`: `follow! { opacity: between("sheet", [0, 1], [1, 0]) }`.
/// There are five: `translate_x`, `translate_y`, `scale`, `rotate` and `opacity`. Anything else would lay out the screen again on each frame.
#[macro_export]
macro_rules! follow {
    ($($name:ident: $value:expr),* $(,)?) => {{
        #[allow(unused_mut)]
        let mut follow = $crate::blocks::Follow::default();
        $(follow.$name = Some($value);)*
        follow
    }};
}

/// What may stand for a value that can be left out: itself, and `16` for `16.0`, and `"ink"` for a `String`.
pub trait Given<T> {
    /// The value, as the style takes it.
    fn given(self) -> T;
}
impl<T> Given<Option<T>> for T {
    fn given(self) -> Option<T> {
        Some(self)
    }
}
impl<T> Given<Option<T>> for Option<T> {
    fn given(self) -> Option<T> {
        self
    }
}
impl Given<Option<f64>> for i32 {
    fn given(self) -> Option<f64> {
        Some(self.into())
    }
}
/// So many points, or a share of what it stands in: `width: 264`, `width: "80%"`.
impl Given<Option<Width>> for i32 {
    fn given(self) -> Option<Width> {
        Some(Width::Double(self.into()))
    }
}
impl Given<Option<Width>> for f64 {
    fn given(self) -> Option<Width> {
        Some(Width::Double(self))
    }
}
impl Given<Option<Width>> for &str {
    fn given(self) -> Option<Width> {
        Some(Width::PurpleString(self.into()))
    }
}
impl Given<Option<String>> for &str {
    fn given(self) -> Option<String> {
        Some(self.into())
    }
}

/// One thing on a screen, and what is in it. It is what will be sent, so what another component gave stays as that component said it,
/// also with words that this SDK does not know yet: `Block::from(given).key("emma")`.
#[derive(Clone, Debug, Default, Serialize)]
pub struct Block(Map<String, Value>);

type Children = Vec<Block>;

/// As JSON, without what was not said.
fn said(says: impl Serialize) -> Value {
    let mut says = crate::json!(says);
    if let Some(words) = says.as_object_mut() {
        words.retain(|_, value| !value.is_null());
    }
    says
}

/// Blocks as JSON. They are moved, however much is in them.
pub(crate) fn all(blocks: Children) -> Value {
    blocks.into_iter().map(Value::from).collect()
}

impl Block {
    fn of(kind: &str, says: impl Serialize) -> Block {
        Block::default().with(kind, says)
    }
    /// One with these in it.
    fn holds(kind: &str, children: Children) -> Block {
        Block::default().beside(kind, crate::object([("children", all(children))]))
    }
    /// What more there is to say of what it is, of how many columns, say.
    fn also(mut self, word: &str, says: impl Into<Value>) -> Block {
        if let Some(of) = self.0.values_mut().next() {
            of[word] = says.into();
        }
        self
    }
    /// The word beside it, whatever it said before.
    fn with(self, word: &str, says: impl Serialize) -> Block {
        self.beside(word, said(says))
    }
    /// The same, of what is JSON already: it is moved there.
    fn beside(mut self, word: &str, says: Value) -> Block {
        self.0.insert(word.into(), says);
        self
    }
    /// What is in it: the inside of a [`path`], say.
    fn within(&mut self, kind: &str) -> Option<&mut Map<String, Value>> {
        self.0.get_mut(kind)?.as_object_mut()
    }
}

/// One beside the other.
pub fn row(children: impl Into<Children>) -> Block {
    Block::holds("row", children.into())
}

/// One below the other.
pub fn column(children: impl Into<Children>) -> Block {
    Block::holds("column", children.into())
}

/// One on top of the other.
pub fn layers(children: impl Into<Children>) -> Block {
    Block::holds("layers", children.into())
}

/// What lies over the whole screen, wherever it is said: inside it is as [`layers`]. While it is there ([`Block::show`]) what is behind it is
/// out of reach. Say how one gets out of it, with [`Block::close`], and what it is called, with [`Block::label`]. A
/// sheet is one with a column at the lower edge that can be dragged, a dialog one with a column in the middle.
pub fn over(children: impl Into<Children>) -> Block {
    Block::holds("over", children.into())
}

/// In so many columns.
pub fn grid(columns: i64, children: impl Into<Children>) -> Block {
    Block::holds("grid", children.into()).also("columns", columns)
}

/// In as many columns as fit, each at least so wide. See [`Block::fewest`].
pub fn grid_of(min_column: impl Into<f64>, children: impl Into<Children>) -> Block {
    Block::holds("grid", children.into()).also("minColumn", min_column.into())
}

/// What may be larger than its place.
pub fn scroll(direction: Direction, children: impl Into<Children>) -> Block {
    Block::holds("scroll", children.into()).also("direction", said(direction))
}

/// A line of text: what stands there, or with [`chosen`](crate::screens::chosen) what somebody chose or typed on the screen.
pub fn text(value: impl Into<Text>) -> Block {
    Block::of("text", value.into())
}

/// A number, as the person's language writes it.
pub fn number(number: impl Into<f64>) -> Block {
    text(Text { number: Some(number.into()), ..Text::default() })
}

/// An amount, as the person's language writes it: `money(18.75, "EUR")`.
pub fn money(amount: f64, currency: &str) -> Block {
    text(Text { number: Some(amount), currency: Some(currency.into()), ..Text::default() })
}

/// A time (milliseconds since 1970), in the language and the time zone of the person.
pub fn time(at: i64, format: Format) -> Block {
    text(Text { time: Some(at), format: Some(format), ..Text::default() })
}

/// A day, "2027-01-07", in the language of the person. It is that day wherever they are: what is due on a day is no [`time`].
/// With its year, or by [`Block::format`] only where that is not this year.
pub fn day(date: impl Into<String>) -> Block {
    text(Text { date: Some(date.into()), ..Text::default() })
}
/// Why the last press was refused, for the field of this name. While there is nothing to say, it is not there.
pub fn refusal(field: &str) -> Block {
    text(Text { refusal: Some(field.into()), ..Text::default() })
}

/// One line in parts, each a text with a style of its own: `line([text("Due back on "), time(due, Format::Date)])`.
pub fn line(parts: impl Into<Children>) -> Block {
    let span = |part: Block| {
        let mut part = part.0;
        let mut span = Block::from(part.remove("text").unwrap_or_default());
        if let Some(style) = part.remove("style") {
            span.0.insert("style".into(), style);
        }
        Value::from(span)
    };
    Block::default().beside("text", crate::object([("spans", parts.into().into_iter().map(span).collect())]))
}

/// A picture: `source` is its key in the media store, or an address. Say what it shows with [`Block::label`].
pub fn image(source: impl Into<String>) -> Block {
    Block::of("image", Image { source: source.into(), fit: None })
}

/// A shape, as SVG writes it, in a box of `[x, y, width, height]`. Its colors are style: `fill`, `stroke`.
pub fn path(d: impl Into<String>, view_box: [i32; 4]) -> Block {
    Block::of("path", Path { d: d.into(), view_box: view_box.map(f64::from).into(), from: None, to: None, fit: None })
}

/// A part of the line of a [`path`], from 0 to 1: a ring that is closed so far.
pub fn part(d: impl Into<String>, view_box: [i32; 4], from: f64, to: f64) -> Block {
    Block::of("path", Path { d: d.into(), view_box: view_box.map(f64::from).into(), from: Some(from), to: Some(to), fit: None })
}

/// A background from one color to the next. The angle is as CSS has it: 90 is from left to right.
pub fn gradient<const N: usize>(angle: impl Into<f64>, colors: [&str; N]) -> Gradient {
    Gradient { colors: colors.map(String::from).into(), angle: Some(angle.into()) }
}

/// Columns that line up. Each of the rows is a [`row`], and what is in it stands in the columns.
pub fn table(columns: impl Into<Vec<TableColumn>>, rows: impl Into<Children>) -> Block {
    let columns = said(columns.into());
    Block::default().beside("table", crate::object([("columns", columns), ("rows", all(rows.into()))]))
}

/// Something the person types, and only that. What is in it is asked for with [`chosen`](crate::screens::chosen), by this name, and
/// [`refusal`] says why it was refused.
pub fn input(name: impl Into<String>) -> Block {
    Block::of("input", Input { name: name.into(), kind: None, placeholder: None, value: None })
}

/// On or off.
pub fn switch(name: impl Into<String>, on: bool) -> Block {
    Block::of("switch", Switch { name: name.into(), value: Some(on) })
}

/// A number between two others: `slider("pages", 300, 100, 900).step(50)`.
pub fn slider(name: impl Into<String>, value: impl Into<f64>, min: impl Into<f64>, max: impl Into<f64>) -> Block {
    Block::of("slider", Slider { name: name.into(), value: Some(value.into()), min: Some(min.into()), max: Some(max.into()), step: None })
}

/// One of several, each with what it is and how it is called: `choice("size", "s", [("s", "Small"), ("l", "Large")])`.
pub fn choice<const N: usize>(name: impl Into<String>, value: &str, options: [(&str, &str); N]) -> Block {
    let options = options.map(|(value, label)| OptionElement { value: value.into(), label: label.into() }).into();
    Block::of("choice", Choice { name: name.into(), value: Some(value.into()), options })
}

/// A piece of the app's own, by the name the app gave it. Say what an app without it draws, with [`Block::fallback`]. What it is told may be a
/// value of the screen: `piece("code", json!({ "text": chosen("code") }))`.
pub fn piece(name: impl Into<String>, says: Value) -> Block {
    let of = Block::of("piece", Piece { name: name.into(), says: None });
    if says.is_null() { of } else { of.also("says", says) }
}

/// What a press sends to a route of the screen's own scope: `post("/loans", json!({ "book": "emma", "to": chosen("to") }))`.
pub fn post(path: impl Into<String>, body: Value) -> Press {
    send("POST", path, body)
}

/// As [`post`], with another method: `send("DELETE", "/loans/emma", Value::Null)`.
pub fn send(method: &str, path: impl Into<String>, body: Value) -> Press {
    Press { method: Some(method.into()), path: Some(path.into()), body: Some(body).filter(|body| !body.is_null()), ..Press::default() }
}

/// What more there is to say of a press. The words are those of [`action`](crate::screens::action), and mean what they do there.
impl Press {
    /// What the screen says when it succeeds; `{name}` is that property of the answer.
    pub fn done(self, says: impl Into<String>) -> Self {
        Press { done: Some(says.into()), ..self }
    }
    /// The address of the screen to go to when it succeeds; `{name}` as in [`done`](Press::done).
    pub fn go(self, to: impl Into<String>) -> Self {
        Press { go: Some(to.into()), ..self }
    }
    /// The property of the answer that is the person's new session; "" ends the session.
    pub fn session(self, property: impl Into<String>) -> Self {
        Press { session: Some(property.into()), ..self }
    }
    /// Each press counts, as with a key of a calculator.
    pub fn each(self) -> Self {
        Press { each: Some(true), ..self }
    }
    /// It cannot be pressed now, and [`Disabled`] holds.
    pub fn disabled(self, is: bool) -> Self {
        Press { disabled: Some(is), ..self }
    }
    /// Nobody waits for it: it takes long, and nothing on the screens rests on it.
    pub fn aside(self) -> Self {
        Press { aside: Some(true), ..self }
    }
    /// The device asks for its owner first, and says what for: `.owner("To lend this book")`. Without their yes nothing happens. It
    /// protects who left their device lying open; nothing of it is sent, and it proves nothing to a component.
    pub fn owner(self, what_for: impl Into<String>) -> Self {
        Press { owner: Some(what_for.into()), ..self }
    }
    /// Somebody goes to an address outside for it, does something there that only they can do, and what they come back with is sent under the name
    /// `came`: `post("/fees", json!({ "loan": "l-7", "came": chosen("came") })).visiting("{address}", "came")`. Where `to` names something of the
    /// answer, the press is sent first, to hear where (`came["at"]` is where they come back to, for whoever sends them back); and once more when
    /// they are back, with `came["said"]`, what stood behind the `?`. An answer without that address is the end of it. Where `to` is an address that is known,
    /// they leave at once, and `{back}` in it is where they come back to. Check what they came back with: they may have changed it.
    pub fn visiting(self, to: impl Into<String>, came: impl Into<String>) -> Self {
        Press { visit: Some(Visit { to: to.into(), came: came.into() }), ..self }
    }
    /// The device signs it instead of sending it, once the person said yes to a sentence: see [`sign`].
    pub fn sign(self, what: Sign) -> Self {
        Press { sign: Some(what), ..self }
    }
}

/// What the device asks the person before it signs a press for them, and the name on the screen under which what was signed then stands, for
/// a [`piece`] that hands it to another device: `post("/returns", body).sign(sign("Hand back Emma at the main library", "code"))`. There it is
/// done in their name, and neither side needs a connection. Where a device cannot sign, [`refusal`] of that name says why.
pub fn sign(agrees: impl Into<String>, into: impl Into<String>) -> Sign {
    Sign { agrees: agrees.into(), into: into.into(), holds: None, records: None, came: None }
}
impl Sign {
    /// For how long it is good: "30s", "10m", and "1h" at most. Ten minutes where nothing is said.
    pub fn holds(self, time: impl Into<String>) -> Self {
        Sign { holds: Some(time.into()), ..self }
    }
    /// A record of the person's own that is shown with it, by its name: `"main/loan/l-7"`, which is `{scope}/{kind}/{id}`.
    pub fn record(self, name: impl Into<String>) -> Self {
        let mut records = self.records.unwrap_or_default();
        records.push(name.into());
        Sign { records: Some(records), ..self }
    }
    /// The name under which stands what the other device said to it, once this one has read its slip.
    pub fn came(self, name: impl Into<String>) -> Self {
        Sign { came: Some(name.into()), ..self }
    }
}
/// The sentence somebody said yes to on their own device, on the screen of what they came for: `agreed(&who.id)`, of
/// [`presented`](crate::presented). The device that read it draws it, and no component is told it.
pub fn agreed(id: &str) -> Block {
    text(Text { agreed: Some(id.into()), ..Text::default() })
}
/// This device's signed word on what it did for somebody who had agreed to it, for a [`piece`] that hands it to theirs:
/// `piece("code", json!({ "text": slip(&who.id) }))`. The piece is told nothing for it until that is done.
pub fn slip(id: &str) -> Value {
    serde_json::json!({ "$slip": id })
}

/// Changes a value on the screen, at once and without asking anybody.
pub fn put(name: impl Into<String>, value: impl Into<Value>) -> Press {
    Press { put: Some([(name.into(), Some(value.into()))].into()), ..Press::default() }
}

/// While the value of that name is this. For "while nothing is chosen", let it begin with something and compare with that:
/// `.value("shelf", "none")` on what is around them, and `equals("shelf", "none")`. A [`choice`] has that as an option of its own, called "Choose a
/// shelf". Nothing is compared with `null`.
pub fn equals(name: impl Into<String>, value: impl Into<Value>) -> Condition {
    Condition { chosen: Some(name.into()), equals: Some(value.into()), ..Condition::default() }
}

/// While the value of that name is a number, and this or more. (A text is none, `"7"` neither. What is typed into [`number`] is one.)
pub fn at_least(name: impl Into<String>, value: impl Into<f64>) -> Condition {
    Condition { chosen: Some(name.into()), at_least: Some(value.into()), ..Condition::default() }
}

/// While the value of that name is a number, and less than this.
pub fn below(name: impl Into<String>, value: impl Into<f64>) -> Condition {
    Condition { chosen: Some(name.into()), below: Some(value.into()), ..Condition::default() }
}

/// Where the panel has this much room, or more.
pub fn min_width(width: impl Into<f64>) -> Condition {
    Condition { min_width: Some(width.into()), ..Condition::default() }
}

/// Where the panel has this much room, or less.
pub fn max_width(width: impl Into<f64>) -> Condition {
    Condition { max_width: Some(width.into()), ..Condition::default() }
}

/// What a condition says. One on a value says what that has to be: [`equals`] with `null` is no comparison.
fn compares(so: Condition) -> Value {
    let it = said(so);
    if !it["$value"].is_null() && ["equals", "atLeast", "below"].iter().all(|with| it[with].is_null()) {
        let name = &it["$value"];
        let why = format!("a condition on {name} has nothing to compare it with: equals (not with null), at_least or below. For \"while nothing is chosen\" let it begin with something, value({name}, \"none\"), and say equals({name}, \"none\")");
        // (A panic says nothing outside of the component.)
        crate::log(&why);
        panic!("{why}");
    }
    it
}

impl Condition {
    /// Both have to hold: `at_least("stars", 1).and(min_width(480))`.
    pub fn and(self, other: impl Into<Condition>) -> Condition {
        let Condition { state, chosen, equals, at_least, below, min_width, max_width } = other.into();
        Condition {
            state: state.or(self.state),
            chosen: chosen.or(self.chosen),
            equals: equals.or(self.equals),
            at_least: at_least.or(self.at_least),
            below: below.or(self.below),
            min_width: min_width.or(self.min_width),
            max_width: max_width.or(self.max_width),
        }
    }
}

impl Block {
    /// How it looks. Said twice, what the later one says counts, and what it leaves open stays.
    pub fn style(mut self, style: Style) -> Self {
        match (self.within("style"), said(&style)) {
            (Some(had), Value::Object(more)) => had.extend(more),
            (_, style) => return self.beside("style", style),
        }
        self
    }
    /// How it looks while something is so: a state ([`Pressed`], [`Sending`], …), a value ([`equals`], [`at_least`]),
    /// or the room there is ([`max_width`]). The later one counts.
    pub fn when(mut self, so: impl Into<Condition>, style: Style) -> Self {
        let mut state = compares(so.into());
        state["style"] = said(style);
        match self.0.get_mut("states").and_then(Value::as_array_mut) {
            Some(states) => states.push(state),
            None => return self.beside("states", vec![state].into()),
        }
        self
    }
    /// It is there only while this is so.
    pub fn show(self, so: impl Into<Condition>) -> Self {
        self.with("show", compares(so.into()))
    }
    /// Pressing it does this: it [`post`]s, goes [`to`](crate::screens::to) a screen, or [`put`]s a value on this one. An
    /// [`action`](crate::screens::action) does as well, with all that it says.
    pub fn press(self, press: impl Into<Press>) -> Self {
        self.with("press", press.into())
    }
    /// As [`Block::press`], for one that is held.
    pub fn hold(self, press: impl Into<Press>) -> Self {
        self.with("hold", press.into())
    }
    /// Somebody can drag it, [`across`] or [`down`]; said twice, both. Nobody is asked while the finger is down: what goes along says so
    /// beforehand, with [`Block::follow`].
    pub fn drag(mut self, drag: Drag) -> Self {
        match (self.within("drag"), said(&drag)) {
            (Some(had), Value::Object(more)) => had.extend(more),
            (_, drag) => return self.beside("drag", drag),
        }
        self
    }
    /// What of it goes along with a number on the screen, on every frame: how far something was dragged or scrolled, or what a [`slider`] is
    /// at. How far the screen itself was scrolled is `"screen/top"`. How much of the block itself is in sight of the [`scroll`] that it is in is
    /// `"block/sight"`: 0 while all of it is, up to 1 as it comes in from the right or from below, down to -1 as it goes on the other side.
    pub fn follow(self, follow: Follow) -> Self {
        self.with("follow", follow)
    }
    /// How far a [`scroll`] was scrolled is a number under this name, in points. Others [`follow`](Block::follow) it, and a [`put`] scrolls there.
    pub fn scrolled(mut self, name: impl Into<String>) -> Self {
        if let Some(scroll) = self.within("scroll") {
            scroll.insert("name".into(), said(name.into()));
        }
        self
    }
    /// As [`scrolled`](Block::scrolled), counted in pages: 1 is as far as the [`scroll`] is wide, or high.
    pub fn pages(mut self, name: impl Into<String>) -> Self {
        if let Some(scroll) = self.within("scroll") {
            scroll.insert("ofSize".into(), Value::Bool(true));
        }
        self.scrolled(name)
    }
    /// As [`scrolled`](Block::scrolled), of all there is to scroll: 0 at the beginning, 1 at the end. Where all of it fits there is no such number, and
    /// `at_least(name, 0)` does not hold.
    pub fn progress(mut self, name: impl Into<String>) -> Self {
        if let Some(scroll) = self.within("scroll") {
            scroll.insert("ofAll".into(), Value::Bool(true));
        }
        self.scrolled(name)
    }
    /// A [`scroll`] that stops at each of its children.
    pub fn snap(mut self) -> Self {
        if let Some(scroll) = self.within("scroll") {
            scroll.insert("snap".into(), Value::Bool(true));
        }
        self
    }
    /// What is done when a [`piece`] says that something happened, by the piece's own word for it: `.on("found", post(…))`.
    pub fn on(mut self, what: &str, press: impl Into<Press>) -> Self {
        let press = said(press.into());
        match self.within("on") {
            Some(on) => on.insert(what.into(), press),
            None => return self.beside("on", crate::object([(what, press)])),
        };
        self
    }
    /// A [`scroll`] that has more than these: when somebody comes near its end, the panel is asked for again with these values, which
    /// it finds in [`Asked::more`](crate::screens::Asked), and answers with [`show_more`](crate::screens::show_more).
    pub fn more(mut self, with: Value) -> Self {
        if let Some(scroll) = self.within("scroll") {
            scroll.insert("more".into(), with);
        }
        self
    }
    /// A [`table`] whose first row stays in sight while the others are scrolled.
    pub fn header(mut self) -> Self {
        if let Some(table) = self.within("table") {
            table.insert("header".into(), Value::Bool(true));
        }
        self
    }
    /// How far one step of a [`slider`] is. Where nothing is said it is a hundredth of the way from the least to the most.
    pub fn step(mut self, step: impl Into<f64>) -> Self {
        if let Some(slider) = self.within("slider") {
            slider.insert("step".into(), said(step.into()));
        }
        self
    }
    /// How a [`day`] is written: `day(due).format(Format::Day)` has its year only where that is not this year.
    pub fn format(mut self, format: Format) -> Self {
        if let Some(text) = self.within("text") {
            text.insert("format".into(), said(format));
        }
        self
    }
    /// How a [`path`] or an [`image`] fills its place.
    pub fn fit(mut self, fit: Fit) -> Self {
        for kind in ["path", "image"] {
            if let Some(it) = self.within(kind) {
                it.insert("fit".into(), said(&fit));
            }
        }
        self
    }
    /// What is typed into an [`input`], or into the one that is directly in a [`column`].
    fn typed(mut self, word: &str, says: Value) -> Self {
        let own = self.0.contains_key("input");
        let input = if own {
            self.within("input")
        } else {
            let children = self.within("column").and_then(|column| column.get_mut("children")?.as_array_mut());
            children.into_iter().flatten().find_map(|block| block.get_mut("input")?.as_object_mut())
        };
        if let Some(input) = input {
            input.insert(word.into(), says);
        }
        self
    }
    /// What kind of thing is typed: `input("mail").kind(InputKind::Email)`.
    pub fn kind(self, kind: InputKind) -> Self {
        self.typed("kind", said(kind))
    }
    /// What stands there while nothing is typed.
    pub fn placeholder(self, words: impl Into<String>) -> Self {
        self.typed("placeholder", said(words.into()))
    }
    /// What a name on the screen has until somebody changes it.
    pub fn value(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        match self.within("values") {
            Some(values) => values.insert(name.into(), value.into()),
            None => return self.beside("values", crate::object([(&name.into(), value.into())])),
        };
        self
    }
    /// A [`grid_of`] has no fewer columns than so many, narrower ones where there is little room: `grid_of(260, cards).fewest(2)` is two on a
    /// phone, and four on a wide page.
    pub fn fewest(mut self, columns: i64) -> Self {
        if let Some(grid) = self.within("grid") {
            grid.insert("columns".into(), columns.into());
        }
        self
    }
    /// What is done when somebody wants to get out of what lies [`over`] the screen: by Escape, by the device's way back, or by a press beside
    /// it. Without it there is no such way, and what is asked has to be answered.
    pub fn close(mut self, press: impl Into<Press>) -> Self {
        if let Some(over) = self.within("over") {
            over.insert("close".into(), said(press.into()));
        }
        self
    }
    /// It is scrolled with the others until it is at the upper edge, or `top` away from it, and stays there.
    pub fn sticky(self) -> Self {
        self.with("sticky", true)
    }
    /// In so many milliseconds a change of it is seen to happen.
    pub fn transition(self, milliseconds: impl Into<f64>) -> Self {
        self.with("transition", milliseconds.into())
    }
    /// Which one it is among the others beside it. Where more rows come at the top of a list, an app keeps in place what somebody reads there, if the rows have one.
    pub fn key(self, key: impl Into<String>) -> Self {
        self.with("key", key.into())
    }
    /// What it is for somebody who hears the screen.
    pub fn role(self, role: Role) -> Self {
        self.with("role", role)
    }
    /// What it is called for somebody who hears the screen.
    pub fn label(self, label: impl Into<String>) -> Self {
        self.with("label", label.into())
    }
    /// What is drawn instead where this cannot be: a [`piece`] that the app has not, or that finds it cannot be on this device.
    pub fn fallback(self, block: Block) -> Self {
        self.beside("fallback", block.into())
    }
}

/// A block for each of these, drawn by another component: `capability` answers `method(things)` with as many blocks, in the same order
/// (see [`draw_each`]). It is asked once for all of them. Where it breaks down, or gives none for one of them, that one is `plain`, so
/// nobody's screen is empty because of the looks:
///
/// ```ignore
/// drawn_by("card.ui", "cards", &books, |book| text(words(&book["title"])))
/// ```
pub fn drawn_by(capability: &str, method: &str, things: &[Value], plain: impl Fn(&Value) -> Block) -> Vec<Block> {
    let given = if things.is_empty() { Ok(Value::Null) } else { crate::call(capability, method, [things]) };
    let mut given = given.unwrap_or_else(|broken| {
        crate::log(format!("{method} of {capability} are drawn plainly: {}", broken.message));
        Value::Null
    });
    things.iter().enumerate().map(|(n, thing)| if given[n].is_object() { Block::from(given[n].take()) } else { plain(thing) }).collect()
}

/// The other side of [`drawn_by`]: a block for each of the things that somebody asked for, `things` being what they sent. One that cannot
/// be drawn (`draw` answers an error) is left to them, and the others are drawn. A panic ends the whole call, so answer with an error:
///
/// ```ignore
/// ("Cards", "cards") => draw_each(r.arg(0), |book| Ok(text(words(&book["title"])))),
/// ```
pub fn draw_each(things: &Value, draw: impl Fn(&Value) -> crate::Result<Block>) -> crate::Result {
    let one = |thing: &Value| match draw(thing) {
        Ok(block) => block.into(),
        Err(why) => {
            crate::log(format!("not drawn: {}", why.message));
            Value::Null
        }
    };
    Ok(things.as_array().into_iter().flatten().map(one).collect())
}

impl From<Block> for Value {
    fn from(block: Block) -> Value {
        Value::Object(block.0)
    }
}
/// What another component gave.
impl From<Value> for Block {
    fn from(given: Value) -> Block {
        Block(if let Value::Object(given) = given { given } else { Map::new() })
    }
}
impl From<&str> for Text {
    fn from(value: &str) -> Text {
        Text::from(String::from(value))
    }
}
impl From<String> for Text {
    fn from(value: String) -> Text {
        Text { value: Some(value), ..Text::default() }
    }
}
/// What [`chosen`](crate::screens::chosen) gives.
impl From<Value> for Text {
    fn from(said: Value) -> Text {
        Text::deserialize(said).expect("a text is words, or what somebody chose")
    }
}
/// What [`crate::screens`] gives for a button and for the way to a screen.
impl From<Value> for Press {
    fn from(mut said: Value) -> Press {
        if said.is_string() || said.get("screen").is_some() {
            return Press { to: Some(said), ..Press::default() };
        }
        let said = if said.get("action").is_some() { said["action"].take() } else { said };
        Press::deserialize(said).expect("a press is an action, or the way to a screen")
    }
}
impl From<StateName> for Condition {
    fn from(state: StateName) -> Condition {
        Condition { state: Some(state), ..Condition::default() }
    }
}

/// What a panel shows: the blocks one below the other, with some room between them.
impl<const N: usize> From<[Block; N]> for Shown {
    fn from(blocks: [Block; N]) -> Shown {
        Vec::from(blocks).into()
    }
}
impl From<Vec<Block>> for Shown {
    fn from(blocks: Vec<Block>) -> Shown {
        column(blocks).style(style! { gap: 12 }).into()
    }
}
/// One block, as it is.
impl From<Block> for Shown {
    fn from(block: Block) -> Shown {
        Shown(vec![crate::object([("blocks", all(vec![block]))])])
    }
}
