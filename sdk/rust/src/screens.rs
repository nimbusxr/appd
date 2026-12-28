//! Screens, for components that have a part of one.
//!
//! Which screens an application has, where they are and what is on them is its components' to say.
//! A shell is a component that provides screens as a capability: installed as "desk" it provides
//! `desk.ui` and answers at `/desk` and everything under it. Every team's components put their own
//! parts there:
//!
//!   * a **screen** ([`Face::screen`]): a place with an address under the shell. It has one
//!     owner, the component whose manifest claims it (`"claims": { "desk.ui": { "screen":
//!     ["book"] } }`), and a second claimant is refused before anything runs. Its owner
//!     says where it is, "book/:id", and its name is that without the parameters:
//!     "book", at `/desk/book/42`.
//!   * a **panel** ([`Face::panel`]): a part of one screen, in a slot of that screen's layout.
//!     Each time the screen is asked for, the component is asked to `render` it, and answers with
//!     pieces ([`show`]): never markup, never script.
//!   * a **way in** ([`Face::nav`]): an entry of the shell's navigation, which may carry a
//!     badge.
//!
//! A panel is on a screen and a way in goes to one, by its name. While nothing declares that
//! screen they wait: they are recorded, shown to nobody, and `appd wiring --waiting` says what
//! they wait for. So a team can ship a panel for a screen another team has not shipped yet.
//!
//! A panel and a way in are registrations like any other: they are on the screen while their
//! component is installed, a variant's are there for that variant's audience, and a component
//! that fails to render loses its own panel and no other.
//!
//! ## Pieces
//!
//! A piece is an object with one key that says what it is, `{ "table": … }`. Which pieces there
//! are is between an application's components and whatever draws them: appd has no list of them
//! and reads none of them. A library of UI components says which it draws (`starters/pieces` for the
//! ones in `starters/`), and an application adds its own.
//!
//! What appd's SDKs for the web and for apps on a phone do understand, wherever in a piece it is,
//! is what a person can do there: an [`action`], a way [`to`] somewhere, a value they chose or
//! typed ([`chosen`]); and two pieces with nothing to draw, [`follow`] and [`renew`].
//!
//! One screen's name has a meaning of its own. When a code that one device reads off another is a
//! person showing who they are, the device goes to `shown/{id}`: a component that does something
//! for such a person puts a panel there, and asks [`crate::presented`] who it is.
use crate::{json, object, register, text as words_of, Map, Result, Value};
use serde::Serialize;

/// A team's face on one shell: which shell, and whose parts these are. The team is shown to
/// people who ask what a screen is made of.
pub struct Face {
    /// The capability the shell provides: "desk.ui".
    pub shell: &'static str,
    /// The team's name, for people.
    pub team: &'static str,
}

impl Face {
    /// During activation: declare a screen of the shell, which this component's manifest
    /// claims. `address` is where it is under the shell, fixed parts and parameters:
    /// "loans", "book/:id", "loan/:id/extend/:days". The screen's name is its address
    /// without the parameters ("loans", "book", "loan/extend", see [`screen_name`]): that is
    /// what the manifest claims and what panels and ways in name. Parameters at the end of an
    /// address may be left off it. The screen the shell's configuration calls `home` is also at
    /// the shell's own address. `title` is what the screen is called where a panel says
    /// nothing else ([`show_titled`]).
    pub fn screen(&self, address: &str, title: &str) -> Result<()> {
        register(self.shell, "screen", &screen_name(address), json!({ "at": address, "title": title, "team": self.team }), None)
    }

    /// The same, and how much [`Room`] there is around the parts that are on it. Whose the screen is says it for all of them:
    /// a panel leaves no room around itself.
    ///
    /// ```ignore
    /// DESK.screen_with("book/:id", "Book", Room { gap: 24, padding: 16 })?;
    /// ```
    pub fn screen_with(&self, address: &str, title: &str, Room { gap, padding }: Room) -> Result<()> {
        register(self.shell, "screen", &screen_name(address), json!({ "at": address, "title": title, "team": self.team, "gap": gap, "padding": padding }), None)
    }

    /// During activation: put a [`Panel`] on a screen of the shell.
    ///
    /// ```ignore
    /// DESK.panel(Panel::new("held").screen("book").entrypoint("Held").title("On hold").slot("side").order(20))?;
    /// ```
    pub fn panel(&self, panel: Panel<&str, &str>) -> Result<()> {
        let Panel { id, screen, entrypoint, title, slot, order, edge, alike } = panel;
        register(self.shell, "panel", id, json!({ "screen": screen, "slot": slot, "order": order, "title": title, "edge": edge, "alike": alike, "team": self.team }), Some(entrypoint))
    }

    /// During activation: add a [`Way`] in to the shell's navigation.
    ///
    /// ```ignore
    /// DESK.nav(Way::new("loans").label("Loans").to("loans").icon("book").order(20).entrypoint("Overdue"))?;
    /// ```
    pub fn nav(&self, way: Way<&str, &str>) -> Result<()> {
        let Way { id, label, to, icon, order, entrypoint, alike } = way;
        register(self.shell, "nav", id, json!({ "label": label, "icon": icon, "to": to, "order": order, "alike": alike, "team": self.team }), entrypoint)
    }

    /// During activation: offer one of this scope's routes to assistants, as a tool (ADR 61).
    /// Whoever uses the shell can ask an assistant to use it: through MCP, in the browser, with
    /// Siri or Gemini. `name` is lower case with underscores (`find_book`); `description`
    /// says what it does and when to use it, to a model; `input` is the JSON schema of what it
    /// takes, an object of strings, numbers, integers and booleans. `{name}` in `path` is taken
    /// from the input; the rest of the input is the query of a GET and the body of anything
    /// else. What `path` leaves open, the route leaves open too: "/loans/{id}" is for
    /// "/loans/:id", and does not reach what is served at "/loans/all". A tool that `acts`
    /// changes something, and an assistant asks the person first.
    pub fn tool(&self, name: &str, description: &str, method: &str, path: &str, input: Value, acts: bool) -> Result<()> {
        register(self.shell, "tool", name, json!({ "description": description, "method": method, "path": path, "input": input, "acts": acts, "team": self.team }), None)
    }
}

/// How much room there is around the parts of a screen, for [`Face::screen_with`].
/// ([`Panel::edge`] is for one that goes to the edge all the same.)
pub struct Room {
    /// Between two of them.
    pub gap: u32,
    /// Around all of them.
    pub padding: u32,
}

/// A part of one screen, for [`Face::panel`]. Its screen and its entrypoint have to be said: without
/// them it does not compile. The rest may be left out.
#[must_use = "a panel is put on a screen with Face::panel"]
pub struct Panel<'a, Screen = (), Entrypoint = ()> {
    id: &'a str,
    screen: Screen,
    entrypoint: Entrypoint,
    title: &'a str,
    slot: &'a str,
    order: i64,
    edge: bool,
    alike: bool,
}

impl<'a> Panel<'a> {
    /// `id` is its name among this component's panels.
    pub fn new(id: &'a str) -> Self {
        Panel { id, screen: (), entrypoint: (), title: "", slot: "main", order: 10, edge: false, alike: false }
    }
}

impl<'a, Entrypoint> Panel<'a, (), Entrypoint> {
    /// The name of the screen it is on, or "*" for every screen.
    pub fn screen(self, name: &'a str) -> Panel<'a, &'a str, Entrypoint> {
        let Panel { id, entrypoint, title, slot, order, edge, alike, .. } = self;
        Panel { id, screen: name, entrypoint, title, slot, order, edge, alike }
    }
}

impl<'a, Screen> Panel<'a, Screen> {
    /// The entrypoint of this component that is asked to `render` it.
    pub fn entrypoint(self, name: &'a str) -> Panel<'a, Screen, &'a str> {
        let Panel { id, screen, title, slot, order, edge, alike, .. } = self;
        Panel { id, screen, entrypoint: name, title, slot, order, edge, alike }
    }
}

impl<'a, Screen, Entrypoint> Panel<'a, Screen, Entrypoint> {
    /// What stands over it. Left out, nothing does.
    pub fn title(self, title: &'a str) -> Self {
        Panel { title, ..self }
    }

    /// Where in the screen's layout it is: "announce", "strip", "hero", "main", "side", "wide" or
    /// "foot". Left out, it is "main".
    pub fn slot(self, slot: &'a str) -> Self {
        Panel { slot, ..self }
    }

    /// Where it is among the panels of its slot: the lowest comes first. Left out, it is 10.
    pub fn order(self, order: i64) -> Self {
        Panel { order, ..self }
    }

    /// It goes to the edge of the screen, whatever [`Room`] the others have around them: a picture at the top, say.
    pub fn edge(self) -> Self {
        Panel { edge: true, ..self }
    }

    /// It is the same on every screen: a notice, say. It is told nothing of the present one ([`Asked`] has no screen, no id
    /// and no parameters), so it cannot say anything that holds only there. In return a screen that
    /// nobody has opened yet does not wait for it: appd still knows what it said on another.
    pub fn alike(self) -> Self {
        Panel { alike: true, ..self }
    }
}

/// An entry of the shell's navigation, for [`Face::nav`]. What it is called and where it leads have to
/// be said: without them it does not compile. The rest may be left out.
#[must_use = "a way in is added with Face::nav"]
pub struct Way<'a, Label = (), To = ()> {
    id: &'a str,
    label: Label,
    to: To,
    icon: &'a str,
    order: i64,
    entrypoint: Option<&'a str>,
    alike: bool,
}

impl<'a> Way<'a> {
    /// `id` is its name among this component's ways in.
    pub fn new(id: &'a str) -> Self {
        Way { id, label: (), to: (), icon: "", order: 10, entrypoint: None, alike: false }
    }
}

impl<'a, To> Way<'a, (), To> {
    /// What it is called, for people.
    pub fn label(self, label: &'a str) -> Way<'a, &'a str, To> {
        let Way { id, to, icon, order, entrypoint, alike, .. } = self;
        Way { id, label, to, icon, order, entrypoint, alike }
    }
}

impl<'a, Label> Way<'a, Label> {
    /// The name of the screen it leads to. Where that screen's address says of what it is,
    /// "branch/:branch/loans", the way leads to the one of what the present screen is of: from
    /// "branch/north/books" to "branch/north/loans". On a screen that is of no branch it is left out,
    /// and so it is for whoever has no screen of that name.
    pub fn to(self, screen: &'a str) -> Way<'a, Label, &'a str> {
        let Way { id, label, icon, order, entrypoint, alike, .. } = self;
        Way { id, label, to: screen, icon, order, entrypoint, alike }
    }
}

impl<'a, Label, To> Way<'a, Label, To> {
    /// The name of a picture: which there are is for whatever draws the application to say.
    pub fn icon(self, icon: &'a str) -> Self {
        Way { icon, ..self }
    }

    /// Where it is among the ways in: the lowest comes first. Left out, it is 10.
    pub fn order(self, order: i64) -> Self {
        Way { order, ..self }
    }

    /// The entrypoint of this component that is asked for the entry's `badge` each time:
    /// `{ "badge": 3 }`, `{}` for none, or null to leave the entry out; it may also say another
    /// `label`. Left out, nobody is asked.
    pub fn entrypoint(self, name: &'a str) -> Self {
        Way { entrypoint: Some(name), ..self }
    }

    /// Its `badge` is the same on every screen, as how many loans are overdue is. It is told nothing of the present one, as a
    /// panel is that says so ([`Panel::alike`]). Where it leads still goes by the screen.
    pub fn alike(self) -> Self {
        Way { alike: true, ..self }
    }
}

/// The name of the screen at an address: the address without its parameters. "book/:id"
/// is "book", "loan/:id/extend/:days" is "loan/extend".
pub fn screen_name(address: &str) -> String {
    address.split('/').filter(|part| !part.is_empty() && !part.starts_with(':')).collect::<Vec<_>>().join("/")
}

/// What a panel is asked to render for: the screen, what the screen is of (`book/42` has
/// the id "42", its first parameter), where the person is if their device says, and the
/// scope of the shell.
pub struct Asked {
    /// The screen's name.
    pub screen: String,
    /// What the screen is of: the first of its parameters.
    pub id: String,
    /// The screen's parameters by the names its owner gave them: `{ "id": "42" }`.
    pub params: Value,
    /// The scope the shell is installed in.
    pub scope: String,
    /// Latitude and longitude, when the client sent them.
    pub place: Option<(f64, f64)>,
    /// Somebody came near the end of a list that has more: what it said to go on with ([`crate::blocks::Block::more`]). Else null.
    pub more: Value,
}

impl Asked {
    /// Read it from what `render` is given: `Asked::of(r.arg(0))`.
    pub fn of(arg: &Value) -> Asked {
        let place = match (arg["place"]["lat"].as_f64(), arg["place"]["lng"].as_f64()) {
            (Some(lat), Some(lng)) => Some((lat, lng)),
            _ => None,
        };
        Asked { screen: words_of(&arg["screen"]), id: words_of(&arg["id"]), params: arg["params"].clone(), scope: words_of(&arg["scope"]), place, more: arg["more"].clone() }
    }
    /// One of the screen's parameters; empty when the address did not go that far.
    pub fn param(&self, name: &str) -> String {
        words_of(&self.params[name])
    }
}

/// What a panel shows: building blocks ([`crate::blocks`]), or pieces of the app's own.
pub struct Shown(pub(crate) Vec<Value>);
impl From<Vec<Value>> for Shown {
    fn from(pieces: Vec<Value>) -> Shown {
        Shown(pieces)
    }
}

/// What `render` answers: the panel's contents, top to bottom.
pub fn show(contents: impl Into<Shown>) -> Result {
    Ok(object([("blocks", contents.into().0.into())]))
}

/// As [`show`], and the screen takes this as its title (a book's name on its own screen).
pub fn show_titled(title: impl Into<String>, contents: impl Into<Shown>) -> Result {
    Ok(object([("blocks", contents.into().0.into()), ("screenTitle", Value::String(title.into()))]))
}

/// What `render` answers when it was asked for more of a list ([`Asked::more`]): what comes after those that are there, and what to go
/// on with; `Value::Null` where that was all. The same values may come again, when that part is drawn again.
pub fn show_more(blocks: impl Into<Vec<crate::blocks::Block>>, more: Value) -> Result {
    Ok(object([("blocks", vec![with(object([("blocks", crate::blocks::all(blocks.into()))]), "more", more)].into())]))
}

/// What the page of a screen says of itself before any script runs: to a search engine, or to a messenger that shows what is
/// behind a link somebody sent. Whoever owns the screen says it, with what one of its panels shows:
///
/// ```ignore
/// show_headed(&book.title, Head::new().description(&book.about).image(&book.cover), contents)
/// ```
///
/// It is asked for nobody in particular, and the same for all. All of it may be left out: a page has its screen's title at least.
#[must_use = "a page has it from show_headed"]
#[derive(Clone, Debug, Default)]
pub struct Head(Map<String, Value>);

impl Head {
    /// One that says nothing yet.
    pub fn new() -> Head {
        Head::default()
    }
    fn says(mut self, what: &str, said: Value) -> Head {
        self.0.insert(what.into(), said);
        self
    }
    /// What stands above the page and on a link to it. Left out, it is the screen's title and what the application is called.
    pub fn title(self, title: impl Into<String>) -> Head {
        self.says("title", json!(title.into()))
    }
    /// A sentence or two.
    pub fn description(self, description: impl Into<String>) -> Head {
        self.says("description", json!(description.into()))
    }
    /// A picture of it: its whole address, one within this scope ("/covers/emma.jpg"), or a name among the application's
    /// pictures ("emma.jpg").
    pub fn image(self, image: impl Into<String>) -> Head {
        self.says("image", json!(image.into()))
    }
    fn also(mut self, kind: &str, name: String, content: String) -> Head {
        if let Value::Array(all) = self.0.entry("meta").or_insert_with(|| json!([])) {
            all.push(json!({ kind: name, "content": content }));
        }
        self
    }
    /// Anything else that others look for on a page and appd knows nothing of, by its name: `name("robots", "noindex")`.
    pub fn name(self, name: impl Into<String>, content: impl Into<String>) -> Head {
        self.also("name", name.into(), content.into())
    }
    /// The same for what is called a property (Open Graph): `property("og:type", "book")`.
    pub fn property(self, property: impl Into<String>, content: impl Into<String>) -> Head {
        self.also("property", property.into(), content.into())
    }
}

/// As [`show_titled`], and the screen's page says this of itself.
pub fn show_headed(title: impl Into<String>, head: Head, contents: impl Into<Shown>) -> Result {
    Ok(object([("blocks", contents.into().0.into()), ("screenTitle", Value::String(title.into())), ("head", head.0.into())]))
}

/// What `render` answers when the panel has nothing to say right now: it is left out.
pub fn hide() -> Result {
    Ok(Value::Null)
}

/// A block or a part of one, with one more property: `with(card, "tag", json!("New"))`.
pub fn with(mut block: Value, key: &str, value: Value) -> Value {
    if value.is_null() {
        return block;
    }
    let inner = match block.as_object_mut() {
        Some(o) if o.len() == 1 && o.values().next().map(Value::is_object).unwrap_or(false) => o.values_mut().next().unwrap(),
        _ => &mut block,
    };
    inner[key] = value;
    block
}

/// A button. Pressing it sends `body` to a route of the screen's own scope, as the person at
/// the screen; a refusal is shown to them as it was worded. Where a name is in `path`, make it with [`crate::address`]:
/// a name may have a "/" in it. A request with nothing to send
/// has no body. More, with [`with`]:
///
///   * `name`: what the button is called where its label alone does not say ("Borrow"
///     is on every card; its name is "Borrow Middlemarch").
///   * `done`: what the screen says when it succeeds; `{name}` is that property of the answer.
///   * `go`: the screen to go to when it succeeds; `{name}` as in `done`.
///   * `style`: "primary" (the default where a panel has one action), "plain", "quiet", "danger".
///   * `session`: the property of the answer that is the person's new session ("token"), for
///     signing in; "" ends the session.
///   * `each`: `true` where each press counts, as with a key of a calculator. Otherwise a button that is
///     pressed again while the last press is still being sent is that one change.
///   * `aside`: `true` for what takes long. Presses happen in the order they were made, and the next one
///     waits for the answer to this; what is done aside nobody waits for. So whatever is pressed after it
///     may happen before it is done: say it only where nothing on the screens rests on it.
///
/// With `"GET"` it only looks: more rows of a long list, or what fits a word. What `body` asks for goes into the
/// address instead, the page is handed the route's answer, and nothing on the screen is asked for again. With `"QUERY"` it is
/// the same, and `body` stays one: for what is long, or is not to be written down on its way, as an address is.
pub fn action(label: impl Into<String>, method: &str, path: impl Into<String>, body: Value) -> Value {
    let mut action = json!({ "label": label.into(), "method": method, "path": path.into() });
    if !body.is_null() {
        action["body"] = body;
    }
    json!({ "action": action })
}

/// As [`action`], and when it succeeds the screen says `done`.
pub fn action_then(label: impl Into<String>, method: &str, path: impl Into<String>, body: Value, done: &str) -> Value {
    with(action(label, method, path, body), "done", json!(done))
}

/// In an action's body: what the person chose or typed in the panel's choice or field of
/// that name. It is `null` while nobody has touched the field, and `""` once somebody emptied it again: where a field
/// may be left out, take both for nothing. In one for a number, what is no number is the text as it was typed.
pub fn chosen(name: &str) -> Value {
    json!({ "$value": name })
}

/// A button that uses one of the shell's tools as the person at the screen (ADR 61): what the
/// application's own assistant gives them when a tool would change something, since no
/// component uses such a tool for them (ADR 64). `shell` is the shell's name in an address
/// ("desk"), `input` what the tool takes. `tell` is a route of this scope's that is told what
/// came of it, as the person (`{ tool, input, status, answer }`), once it is done; pressed
/// again, it is still that one change.
pub fn offer(label: impl Into<String>, shell: &str, tool: &str, input: Value, tell: &str) -> Value {
    action(label, "POST", format!("/_tools/{shell}/{tool}?tell={tell}"), input)
}

/// Where a link goes, or a button once it is done (`with(…, "go", to(…))`): a screen of the same shell, by its name, and
/// what it is of, by the names the screen's owner gave its parameters. `to("book", &[("id", "42")])`. The shell
/// makes the address, as that owner declared it, so nobody who links to a screen knows where it
/// is; and while no such screen is declared, what leads to it is left out.
///
/// What it is of may be called anything: "/", "%" and "?" in it are written so that they stay a part of it. What is only
/// known at the screen is left open: `("id", "{id}")` is filled in from what a button is answered, or from a row.
///
/// An address under the shell ("book/42") can be given wherever this can. It is the same
/// link for as long as the screen's owner keeps the screen where it is.
pub fn to(screen: &str, with: &[(&str, &str)]) -> Value {
    json!({ "screen": screen, "with": with.iter().map(|(name, value)| (name.to_string(), json!(value))).collect::<crate::Map<String, Value>>() })
}

/// While it is shown, the device says where it is: it posts `{ lat, lng }` to `path` when it
/// moves, and stops when the screen is gone. `says` tells the person so, in their words.
pub fn follow(path: impl Into<String>, says: impl Into<String>) -> Value {
    json!({ "follow": { "method": "POST", "path": path.into(), "says": says.into() } })
}

/// While the panel is shown and somebody has the screen before them, `path` is asked at once and
/// then every so many seconds, as they: for what has to be fetched before it can be shown.
/// Nothing is said of it on the screen, also not that it failed: say how old what you show is.
pub fn renew(path: impl Into<String>, every: u32) -> Value {
    json!({ "renew": { "method": "POST", "path": path.into(), "every": every.max(2) } })
}

/// A short name for what a description is, that changes when it does: a client that says
/// which version it has is not sent the same thing again.
pub fn version(of: &impl Serialize) -> String {
    /// FNV-1a of what is written to it.
    struct Hash(u64);
    impl std::io::Write for Hash {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            self.0 = bytes.iter().fold(self.0, |hash, byte| (hash ^ *byte as u64).wrapping_mul(0x100000001b3));
            Ok(bytes.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    let mut hash = Hash(0xcbf29ce484222325);
    let _ = serde_json::to_writer(&mut hash, of);
    format!("{:016x}", hash.0)
}
