use serde::{Serialize, Deserialize};
use std::collections::HashMap;

pub type Blocks = Vec<Block>;

/// Columns that line up over all the rows, each as wide as the widest thing in it
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Table {
    pub columns: Vec<TableColumn>,

    /// The first row stays in sight
    #[serde(skip_serializing_if = "Option::is_none")]
    pub header: Option<bool>,

    /// Each is a `row`, and what is in it stands in the columns. What else a row says is its
    /// own: a `press`, a `key`, a `style`
    pub rows: Vec<Block>,
}

/// What may be larger than its place
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Scroll {
    pub children: Vec<Block>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub direction: Option<Direction>,

    /// There is more than these. When somebody comes near the end, this panel is asked for
    /// again, through the shell, with these values (`{ "after": "row-200" }`). It answers `{
    /// "blocks": [ … ], "more": { … } }`, which come after those that are there; without `more`
    /// that was all. The same values come again when that part is drawn again, after a press for
    /// example, and the answer is the rows as they are then
    #[serde(skip_serializing_if = "Option::is_none")]
    pub more: Option<HashMap<String, Option<serde_json::Value>>>,

    /// How far it was scrolled is a number under this name on the screen, in points: other
    /// blocks `follow` it, and a `put` scrolls there
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,

    /// That number is how far it was scrolled of all that there is to scroll: 0 at the
    /// beginning, 1 at the end. Where all of it fits, there is no such number, and a `show` with
    /// `atLeast` 0 does not hold. It counts more than `ofSize`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub of_all: Option<bool>,

    /// That number counts pages, and not points: 1 is as far as the scroll is wide, or high
    #[serde(skip_serializing_if = "Option::is_none")]
    pub of_size: Option<bool>,

    /// It stops at each
    #[serde(skip_serializing_if = "Option::is_none")]
    pub snap: Option<bool>,
}

/// One beside the other
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Row {
    pub children: Vec<Block>,
}

/// It lies over the whole screen, wherever it is said, and takes no room where it stands.
/// Inside it is as `layers`: a sheet says `alignSelf` `end`, a dialog `center`. While it is
/// there (`show`), what is behind it is out of reach and the focus is inside, and `label` is
/// what it is called. `close` is what is done when somebody wants to get out of it: by
/// Escape, by the device's way back, or by a press beside it, where nothing is drawn or only
/// what darkens the screen. Without `close` there is no such way, and what is asked has to
/// be answered
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Over {
    pub children: Vec<Block>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub close: Option<Press>,
}

/// One on top of the other, each placed by its `alignSelf` and `justifySelf`, or by `left`,
/// `top`, `right`, `bottom`. One that says nothing of its place is as large as the layers
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Layers {
    pub children: Vec<Block>,
}

/// In columns
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Grid {
    pub children: Vec<Block>,

    /// So many. Beside `minColumn` it is the fewest there are, and not the most, as the number
    /// in CSS's `columns: 2 260px` is
    #[serde(skip_serializing_if = "Option::is_none")]
    pub columns: Option<i64>,

    /// Or as many as fit, each at least this wide. `{ "columns": 2, "minColumn": 260 }` is two
    /// on a phone, where they are narrower than that, and four on a wide page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_column: Option<f64>,
}

/// One below the other
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Column {
    pub children: Vec<Block>,
}

/// One thing on a screen. It has one of `row` … `choice`, which says what it is, and what is
/// beside that is the same for all
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Block {
    /// One of several
    #[serde(skip_serializing_if = "Option::is_none")]
    pub choice: Option<Choice>,

    /// One below the other
    #[serde(skip_serializing_if = "Option::is_none")]
    pub column: Option<Column>,

    /// Somebody can drag it, across, up and down, or both. How far is a number under a name on
    /// the screen, and changes on every frame: this block, or others, `follow` it. Nobody is
    /// asked while the finger is down
    #[serde(skip_serializing_if = "Option::is_none")]
    pub drag: Option<Drag>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub fallback: Option<Box<Block>>,

    /// What of it goes along with a number on the screen: how far something was dragged or
    /// scrolled, or what a slider is at. It counts more than the same word in `style`. There are
    /// only these five, because they move what is drawn already: anything else would lay out the
    /// screen again on each frame. All are around the middle of the block: first `scale`, then
    /// `rotate`, then where it is moved to. Where `opacity` is 0 it is neither pressed nor heard
    #[serde(skip_serializing_if = "Option::is_none")]
    pub follow: Option<Follow>,

    /// In columns
    #[serde(skip_serializing_if = "Option::is_none")]
    pub grid: Option<Grid>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub hold: Option<Press>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub image: Option<Image>,

    /// Something the person types. What `{ "$value": … }` of its name is then: nothing (`null`)
    /// while nobody has touched it and it begins with nothing, `""` once somebody emptied it,
    /// and else what stands in it. For the kind `number` that is a number; what is none, like
    /// `three`, is the text as it was typed, so that whoever is asked can say what is wrong with
    /// it
    #[serde(skip_serializing_if = "Option::is_none")]
    pub input: Option<Input>,

    /// Which one it is among the others beside it. Where more rows come at the top of a list, an
    /// app keeps in place what somebody reads there, if the rows have one
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,

    /// What it is called for somebody who hears the screen, and beside an input
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,

    /// One on top of the other, each placed by its `alignSelf` and `justifySelf`, or by `left`,
    /// `top`, `right`, `bottom`. One that says nothing of its place is as large as the layers
    #[serde(skip_serializing_if = "Option::is_none")]
    pub layers: Option<Layers>,

    /// What is done when a `piece` says that something happened, by the piece's own word for it:
    /// `{ "found": { "method": "POST", … } }`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub on: Option<HashMap<String, Press>>,

    /// It lies over the whole screen, wherever it is said, and takes no room where it stands.
    /// Inside it is as `layers`: a sheet says `alignSelf` `end`, a dialog `center`. While it is
    /// there (`show`), what is behind it is out of reach and the focus is inside, and `label` is
    /// what it is called. `close` is what is done when somebody wants to get out of it: by
    /// Escape, by the device's way back, or by a press beside it, where nothing is drawn or only
    /// what darkens the screen. Without `close` there is no such way, and what is asked has to
    /// be answered
    #[serde(skip_serializing_if = "Option::is_none")]
    pub over: Option<Over>,

    /// A shape. Its `fill`, `stroke`, `strokeWidth` and `strokeLinecap` are style, as in CSS
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<Path>,

    /// A piece of the app's own, by the name the app gave it. An app that has none of that name,
    /// or that finds it cannot be on this device, draws `fallback`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub piece: Option<Piece>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub press: Option<Press>,

    /// What it is for somebody who hears the screen. `radio`: one of several to choose from. It
    /// is the chosen one while the screen has what its press `put`s, and the row, column or grid
    /// around them that has a `label` is their group
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<Role>,

    /// One beside the other
    #[serde(skip_serializing_if = "Option::is_none")]
    pub row: Option<Row>,

    /// What may be larger than its place
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scroll: Option<Scroll>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub show: Option<Condition>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub slider: Option<Slider>,

    /// How it looks while something is so. Of two that say the same, the later one counts. What
    /// is sent is fainter until there is an answer, where nothing is said here of `sending`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub states: Option<Vec<State>>,

    /// It is scrolled with the others until it is at the upper edge, or `top` in its `style`
    /// away from it, and stays there while what it is in is in sight. For a direct child of what
    /// is scrolled, or of a column directly in it
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sticky: Option<bool>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub style: Option<Style>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub switch: Option<Switch>,

    /// Columns that line up over all the rows, each as wide as the widest thing in it
    #[serde(skip_serializing_if = "Option::is_none")]
    pub table: Option<Table>,

    /// It has one of `value`, `number`, `time`, `date`, `$value`, `$refusal`, `$agreed` and
    /// `spans`. A number, a time and a day are written by the device, in the language and the
    /// time zone of the person
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<Text>,

    /// In so many milliseconds a change of its style is seen to happen, and that it comes and
    /// goes
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transition: Option<f64>,

    /// What names on the screen have until somebody changes them, or the component says another
    /// value: `{ "tab": "about" }`. An input of that name on this block or in it begins with it
    /// too, unless it says a `value` itself
    #[serde(skip_serializing_if = "Option::is_none")]
    pub values: Option<HashMap<String, Option<serde_json::Value>>>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TableColumn {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub align: Option<Align>,

    /// Where there is little room, the column with the highest one goes first. Without one, it
    /// stays
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rank: Option<i64>,
}

/// `stretch` and `baseline` are for `alignItems` and `alignSelf`, the last three for
/// `justifyContent`
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Align {
    Start,

    Center,

    End,

    Stretch,

    Baseline,

    #[serde(rename = "space-between")]
    SpaceBetween,

    #[serde(rename = "space-around")]
    SpaceAround,

    #[serde(rename = "space-evenly")]
    SpaceEvenly,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Direction {
    Row,

    Column,
}

/// What a press does. It is a button as components have it: `method`, `path` and what stands
/// beside them. Or it goes to a screen (`to`). Or it changes values on this one (`put`).
/// With none of the three it does nothing
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Press {
    /// Nobody waits for it: it takes long, and nothing on the screens rests on it
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aside: Option<bool>,

    /// What is sent. `{ "$value": "stars" }` in it is what somebody chose or typed under that
    /// name
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<serde_json::Value>,

    /// It cannot be pressed now
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disabled: Option<bool>,

    /// What the screen says when it succeeds; `{name}` is that property of the answer
    #[serde(skip_serializing_if = "Option::is_none")]
    pub done: Option<String>,

    /// Each press counts, as with a key of a calculator
    #[serde(skip_serializing_if = "Option::is_none")]
    pub each: Option<bool>,

    /// The address of the screen to go to when it succeeds; `{name}` as in `done`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub go: Option<String>,

    /// What it is called for somebody who hears the screen, where the block has no `label`, and
    /// what `hold` is called for somebody who does not make the gesture
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub method: Option<String>,

    /// What it is called where the label alone does not say
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,

    /// The device asks for its owner first, by their finger, their face or their code, and this
    /// is what for: "To lend this book". Without their yes nothing happens, nor where a device
    /// cannot ask. It protects who left their device lying open. Nothing of it is sent, and to a
    /// component it proves nothing
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owner: Option<String>,

    /// A route of the screen's own scope
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,

    /// Values on the screen that it changes, at once and without asking anybody: this panel's,
    /// or another's by its name (`loan/back`)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub put: Option<HashMap<String, Option<serde_json::Value>>>,

    /// The property of the answer that is the person's new session. Empty: the session ends
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session: Option<String>,

    /// The device signs this request instead of sending it, for somebody to hand to another
    /// device, where it is done in their name: that needs no connection on either side. The app
    /// asks first, with `agrees` and two answers of its own, over everything there is on the
    /// screen. Without a yes nothing is signed. What was signed is good once, and for this
    /// request alone. A device that cannot sign refuses the press, and why is said for the field
    /// `into`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sign: Option<Sign>,

    /// A screen, by its name, and what it is of. Whoever draws gets its address, or no `to`
    /// where there is no such screen
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<serde_json::Value>,

    /// Somebody goes to an address outside for it, does something there that only they can do
    /// (pays, puts their name under a paper, lets something else of theirs be used) and comes
    /// back; and what they came back with is sent. Where `to` is known they leave at once. Where
    /// the answer has it (`{address}`) the press is sent first, and once more when they are
    /// back; an answer that has none is the end of it. Nothing more is sent where they close it.
    /// It is for a press that changes something, needs a connection, and does not go with `sign`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub visit: Option<Visit>,
}

/// The device signs this request instead of sending it, for somebody to hand to another
/// device, where it is done in their name: that needs no connection on either side. The app
/// asks first, with `agrees` and two answers of its own, over everything there is on the
/// screen. Without a yes nothing is signed. What was signed is good once, and for this
/// request alone. A device that cannot sign refuses the press, and why is said for the field
/// `into`
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Sign {
    /// The sentence that the person says yes to: "Hand back Emma at the main library". It is
    /// signed with the request, and whoever reads it on the other device sees the same one
    /// (`$agreed`)
    pub agrees: String,

    /// The name under which stands what the other device said to it, once this one has read its
    /// slip: this panel's, or another's (`loan/back`), which may then show it in the place of
    /// what is not so any more
    #[serde(skip_serializing_if = "Option::is_none")]
    pub came: Option<String>,

    /// For how long it is good, "30s" or "10m", and an hour at most. Left out: ten minutes
    #[serde(skip_serializing_if = "Option::is_none")]
    pub holds: Option<String>,

    /// The name on the screen under which what was signed then stands, a text, for a piece that
    /// hands it over. It is taken away once its time is over, or once the other device has
    /// answered. It can be drawn, and no request takes it along
    pub into: String,

    /// What is the person's own and is shown with it, so that somebody without a connection can
    /// see that it is so: records by their names, "main/loan/l-7". Of each this device has to
    /// have a copy
    #[serde(skip_serializing_if = "Option::is_none")]
    pub records: Option<Vec<String>>,
}

/// Somebody goes to an address outside for it, does something there that only they can do
/// (pays, puts their name under a paper, lets something else of theirs be used) and comes
/// back; and what they came back with is sent. Where `to` is known they leave at once. Where
/// the answer has it (`{address}`) the press is sent first, and once more when they are
/// back; an answer that has none is the end of it. Nothing more is sent where they close it.
/// It is for a press that changes something, needs a connection, and does not go with `sign`
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Visit {
    /// The name under which the body has what they came back with, `{ "$value": "came" }`: `at`,
    /// the address where they come back to, and once they are back `said`, what stood behind the
    /// `?` there by its names. It stands on no screen, and only the device puts it there. The
    /// component checks it: whoever comes back may have changed it
    pub came: String,

    /// The address, `https` only. `{back}` in it is where they come back to, and any other
    /// `{name}` that property of the answer; each is encoded, unless it is all there is
    pub to: String,
}

/// One of several
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Choice {
    pub name: String,

    pub options: Vec<OptionElement>,

    /// As an input's `value`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OptionElement {
    pub label: String,

    pub value: String,
}

/// Somebody can drag it, across, up and down, or both. How far is a number under a name on
/// the screen, and changes on every frame: this block, or others, `follow` it. Nobody is
/// asked while the finger is down
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Drag {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub x: Option<Dragged>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub y: Option<Dragged>,
}

/// One way that a block can be dragged
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Dragged {
    /// It goes to where the finger is, counted from the left or the top edge inside of its
    /// padding, as on a chart; `ofSize` is then the size inside of its padding too. Without it,
    /// it moves by as much as the finger does
    #[serde(skip_serializing_if = "Option::is_none")]
    pub jump: Option<bool>,

    /// No further than this, where that is not the last stop
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max: Option<f64>,

    /// No further than this, where that is not the first stop
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min: Option<f64>,

    /// What the number is called on the screen. It begins at 0, or at what `values` says
    pub name: String,

    /// Counted in the block's own width or height, and not in points: 1 is all of it
    #[serde(skip_serializing_if = "Option::is_none")]
    pub of_size: Option<bool>,

    /// Where it comes to rest when it is let go: at the one that is nearest to where it would
    /// have got to. Without any it stays where it is
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stops: Option<Vec<Stop>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Stop {
    pub at: f64,

    /// What it is to go there: "Remove Emma". Whoever does not drag has a button with this name,
    /// by keys, by ear or by voice
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub press: Option<Press>,
}

/// What of it goes along with a number on the screen: how far something was dragged or
/// scrolled, or what a slider is at. It counts more than the same word in `style`. There are
/// only these five, because they move what is drawn already: anything else would lay out the
/// screen again on each frame. All are around the middle of the block: first `scale`, then
/// `rotate`, then where it is moved to. Where `opacity` is 0 it is neither pressed nor heard
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Follow {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub opacity: Option<Followed>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub rotate: Option<Followed>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub scale: Option<Followed>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub translate_x: Option<Followed>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub translate_y: Option<Followed>,
}

/// A number that goes along with another one: straight from one point to the next, and held
/// at the first and the last. Without `from` and `to` it is that number itself
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Followed {
    /// The name of a value on the screen. `screen/top` is how far the screen itself was
    /// scrolled, in points, and never below 0. `block/sight` is how much of this block is in
    /// sight of the `scroll` that it is in: 0 while all of it is, up to 1 as it comes in from
    /// the right or from below, down to -1 as it goes at the left or above. Each block has its
    /// own, so nothing else can go by it than what `follow`s. Outside of any scroll it is 0, and
    /// for whoever wants less motion too, but for `opacity`
    #[serde(rename = "$value")]
    pub chosen: String,

    /// The points, the least first
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<Vec<f64>>,

    /// For `translateX` and `translateY`: times the block's own width or height, and not points
    #[serde(skip_serializing_if = "Option::is_none")]
    pub of_size: Option<bool>,

    /// What it is at each of them
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<Vec<f64>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Image {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fit: Option<Fit>,

    /// A key in the media store, or an address
    pub source: String,
}

/// How it fills its place, as CSS has it for a picture: whole (`contain`, for a path where
/// nothing is said), cut off (`cover`, for a picture where nothing is said), or stretched
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Fit {
    Contain,

    Cover,

    Fill,
}

/// Something the person types. What `{ "$value": … }` of its name is then: nothing (`null`)
/// while nobody has touched it and it begins with nothing, `""` once somebody emptied it,
/// and else what stands in it. For the kind `number` that is a number; what is none, like
/// `three`, is the text as it was typed, so that whoever is asked can say what is wrong with
/// it
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Input {
    /// `pin`: digits that are hidden while they are typed, and that the device neither offers to
    /// keep nor fills in, where several people share it. It is a text, "0123" keeps its nought,
    /// and that it is digits the component checks. `digits`: the same for a number that is a
    /// name, as on a label or a card: it is seen while it is typed. (`number` is one to count
    /// with)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<InputKind>,

    pub name: String,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub placeholder: Option<String>,

    /// What it begins with. Without it, what `values` says for its name, on this block or on one
    /// around it. What somebody typed or chose stays until the component says another value
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
}

/// `pin`: digits that are hidden while they are typed, and that the device neither offers to
/// keep nor fills in, where several people share it. It is a text, "0123" keeps its nought,
/// and that it is digits the component checks. `digits`: the same for a number that is a
/// name, as on a label or a card: it is seen while it is typed. (`number` is one to count
/// with)
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InputKind {
    Text,

    Email,

    Number,

    Password,

    Pin,

    Digits,

    Long,

    Date,
}

/// A shape. Its `fill`, `stroke`, `strokeWidth` and `strokeLinecap` are style, as in CSS
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Path {
    /// As SVG writes it
    pub d: String,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub fit: Option<Fit>,

    /// Where the line begins, 0 to 1
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<f64>,

    /// Where it ends, 0 to 1
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<f64>,

    /// [x, y, width, height]
    pub view_box: Vec<f64>,
}

/// A piece of the app's own, by the name the app gave it. An app that has none of that name,
/// or that finds it cannot be on this device, draws `fallback`
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Piece {
    pub name: String,

    /// What the piece is told. A property directly in it, and none further inside, that is `{
    /// "$value": "code" }` is told as what stands under that name, now and whenever it is
    /// another; and one that is `{ "$slip": id }` as this device's own signed word on what it
    /// did for somebody who had agreed to it on theirs (`sign`): a text, for their device to
    /// read. While there is none, the piece is told nothing for it
    #[serde(skip_serializing_if = "Option::is_none")]
    pub says: Option<serde_json::Value>,
}

/// What it is for somebody who hears the screen. `radio`: one of several to choose from. It
/// is the chosen one while the screen has what its press `put`s, and the row, column or grid
/// around them that has a `label` is their group
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Button,

    Heading,

    Image,

    #[serde(rename = "none")]
    RoleNone,

    Radio,
}

/// Something that is so or not: a state, what a value is, or the room there is. Where it
/// says two of these, both have to hold
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Condition {
    /// The name of a value on the screen, this panel's or another's (`loan/back`). What it has
    /// to be stands beside it: `equals`, `atLeast` or `below`
    #[serde(rename = "$value")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chosen: Option<String>,

    /// It is a number, and this or more. A text is never more or less than a number, `"7"`
    /// neither: what somebody types is a text, but for an `input` of the kind `number`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub at_least: Option<f64>,

    /// It is a number, as for `atLeast`, and less than this. With `atLeast` it is from there to
    /// here
    #[serde(skip_serializing_if = "Option::is_none")]
    pub below: Option<f64>,

    /// It is this. With `null` nothing is compared: for "nothing is chosen", let the value begin
    /// with something, `"values": { "shelf": "none" }`, and compare with that
    #[serde(skip_serializing_if = "Option::is_none")]
    pub equals: Option<serde_json::Value>,

    /// The panel has this much room, or less
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_width: Option<f64>,

    /// The panel has this much room, or more
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_width: Option<f64>,

    /// `focused`: what is typed goes to it, or to something in it, or the keys of a keyboard are
    /// there. `sending`: from the press until there is an answer. `refused`: an input whose
    /// field was refused. `away`: there is no connection, what is asked here reaches nobody but
    /// this device
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<StateName>,
}

/// `focused`: what is typed goes to it, or to something in it, or the keys of a keyboard are
/// there. `sending`: from the press until there is an answer. `refused`: an input whose
/// field was refused. `away`: there is no connection, what is asked here reaches nobody but
/// this device
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StateName {
    Pressed,

    Hover,

    Focused,

    Disabled,

    Sending,

    Refused,

    Away,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Slider {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max: Option<f64>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub min: Option<f64>,

    pub name: String,

    /// It is at `min`, or so many of these further. A hundredth of the way from `min` to `max`
    /// where nothing is said
    #[serde(skip_serializing_if = "Option::is_none")]
    pub step: Option<f64>,

    /// As an input's `value`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<f64>,
}

/// A style, and when it holds
///
/// Something that is so or not: a state, what a value is, or the room there is. Where it
/// says two of these, both have to hold
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct State {
    /// The name of a value on the screen, this panel's or another's (`loan/back`). What it has
    /// to be stands beside it: `equals`, `atLeast` or `below`
    #[serde(rename = "$value")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chosen: Option<String>,

    /// It is a number, and this or more. A text is never more or less than a number, `"7"`
    /// neither: what somebody types is a text, but for an `input` of the kind `number`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub at_least: Option<f64>,

    /// It is a number, as for `atLeast`, and less than this. With `atLeast` it is from there to
    /// here
    #[serde(skip_serializing_if = "Option::is_none")]
    pub below: Option<f64>,

    /// It is this. With `null` nothing is compared: for "nothing is chosen", let the value begin
    /// with something, `"values": { "shelf": "none" }`, and compare with that
    #[serde(skip_serializing_if = "Option::is_none")]
    pub equals: Option<serde_json::Value>,

    /// The panel has this much room, or less
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_width: Option<f64>,

    /// The panel has this much room, or more
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_width: Option<f64>,

    /// `focused`: what is typed goes to it, or to something in it, or the keys of a keyboard are
    /// there. `sending`: from the press until there is an answer. `refused`: an input whose
    /// field was refused. `away`: there is no connection, what is asked here reaches nobody but
    /// this device
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<StateName>,

    pub style: Style,
}

/// The words of CSS, with their meaning there. Lengths are numbers: points, dp, CSS px; a
/// `width` can be a share as well. What is said of color and letters (`color`, `textStyle`,
/// `font…`, `lineHeight`, `letterSpacing`, `textAlign`) holds for the children too, and
/// nothing else does
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Style {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub align_items: Option<Align>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub align_self: Option<Align>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub aspect_ratio: Option<f64>,

    /// A color: "#rrggbb", "#rrggbbaa", a word of the application's theme ("ink", "soft",
    /// "paper", "line", "accent", "onAccent" for letters on it, and "danger" for what was
    /// refused or takes something away), or "light-dark(#f6f3ec, #23211c)" with two of these
    #[serde(skip_serializing_if = "Option::is_none")]
    pub background: Option<String>,

    /// A color: "#rrggbb", "#rrggbbaa", a word of the application's theme ("ink", "soft",
    /// "paper", "line", "accent", "onAccent" for letters on it, and "danger" for what was
    /// refused or takes something away), or "light-dark(#f6f3ec, #23211c)" with two of these
    #[serde(skip_serializing_if = "Option::is_none")]
    pub border_color: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub border_radius: Option<f64>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub border_width: Option<f64>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub bottom: Option<f64>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub box_shadow: Option<Shadow>,

    /// A color: "#rrggbb", "#rrggbbaa", a word of the application's theme ("ink", "soft",
    /// "paper", "line", "accent", "onAccent" for letters on it, and "danger" for what was
    /// refused or takes something away), or "light-dark(#f6f3ec, #23211c)" with two of these
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,

    /// A color: "#rrggbb", "#rrggbbaa", a word of the application's theme ("ink", "soft",
    /// "paper", "line", "accent", "onAccent" for letters on it, and "danger" for what was
    /// refused or takes something away), or "light-dark(#f6f3ec, #23211c)" with two of these
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fill: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub flex: Option<f64>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub flex_wrap: Option<Wrap>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub font_family: Option<String>,

    /// At the usual setting of the device: letters grow with what the person has set
    #[serde(skip_serializing_if = "Option::is_none")]
    pub font_size: Option<f64>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub font_style: Option<FontStyle>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub font_variant_numeric: Option<Numerals>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub font_weight: Option<f64>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub gap: Option<f64>,

    /// A background from one color to the next
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gradient: Option<Gradient>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub height: Option<f64>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub justify_content: Option<Align>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub justify_self: Option<Align>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub left: Option<f64>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub letter_spacing: Option<f64>,

    /// Times the size
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line_height: Option<f64>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub margin: Option<f64>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub margin_bottom: Option<f64>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub margin_left: Option<f64>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub margin_right: Option<f64>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub margin_top: Option<f64>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub margin_x: Option<f64>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub margin_y: Option<f64>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_height: Option<f64>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_width: Option<f64>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_height: Option<f64>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_width: Option<f64>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub opacity: Option<f64>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub overflow: Option<Overflow>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub padding: Option<f64>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub padding_bottom: Option<f64>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub padding_left: Option<f64>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub padding_right: Option<f64>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub padding_top: Option<f64>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub padding_x: Option<f64>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub padding_y: Option<f64>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub right: Option<f64>,

    /// Degrees
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rotate: Option<f64>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub scale: Option<f64>,

    /// A color: "#rrggbb", "#rrggbbaa", a word of the application's theme ("ink", "soft",
    /// "paper", "line", "accent", "onAccent" for letters on it, and "danger" for what was
    /// refused or takes something away), or "light-dark(#f6f3ec, #23211c)" with two of these
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stroke: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub stroke_linecap: Option<Linecap>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub stroke_width: Option<f64>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_align: Option<Align>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_decoration: Option<TextDecoration>,

    /// Letters as the application's theme has them. Where it says nothing they are as large as
    /// the platform has them, and as heavy everywhere: `largeTitle` and `title` 700, `headline`
    /// 600, the others 400. What a block says beside it counts more
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_style: Option<TextStyle>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub top: Option<f64>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub translate_x: Option<f64>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub translate_y: Option<f64>,

    /// So many points. Or, as a text, a share of the inside of what the block stands in, without
    /// its padding: `1%` to `100%`, in whole numbers. In a row that scrolls it is a share of
    /// what is in sight of it, so of cards of `80%` the next one is seen as well. What is placed
    /// by an edge (`left`, `right`) has a share of all of it, with the padding. Where what it
    /// stands in is only as wide as what is in it, that is as wide as if no width were said
    /// here, and the share is of that
    #[serde(skip_serializing_if = "Option::is_none")]
    pub width: Option<Width>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub z_index: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Shadow {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub blur: Option<f64>,

    /// A color: "#rrggbb", "#rrggbbaa", a word of the application's theme ("ink", "soft",
    /// "paper", "line", "accent", "onAccent" for letters on it, and "danger" for what was
    /// refused or takes something away), or "light-dark(#f6f3ec, #23211c)" with two of these
    pub color: String,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub x: Option<f64>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub y: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Wrap {
    Nowrap,

    Wrap,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FontStyle {
    Normal,

    Italic,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Numerals {
    Normal,

    #[serde(rename = "tabular-nums")]
    TabularNums,
}

/// A background from one color to the next
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Gradient {
    /// As CSS has it: 90 is from left to right
    #[serde(skip_serializing_if = "Option::is_none")]
    pub angle: Option<f64>,

    pub colors: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Overflow {
    Visible,

    Hidden,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Linecap {
    Butt,

    Round,

    Square,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum TextDecoration {
    #[serde(rename = "none")]
    TextDecorationNone,

    Underline,

    #[serde(rename = "line-through")]
    LineThrough,
}

/// Letters as the application's theme has them. Where it says nothing they are as large as
/// the platform has them, and as heavy everywhere: `largeTitle` and `title` 700, `headline`
/// 600, the others 400. What a block says beside it counts more
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TextStyle {
    #[serde(rename = "largeTitle")]
    LargeTitle,

    Title,

    Headline,

    Body,

    Caption,
}

/// So many points. Or, as a text, a share of the inside of what the block stands in, without
/// its padding: `1%` to `100%`, in whole numbers. In a row that scrolls it is a share of
/// what is in sight of it, so of cards of `80%` the next one is seen as well. What is placed
/// by an edge (`left`, `right`) has a share of all of it, with the padding. Where what it
/// stands in is only as wide as what is in it, that is as wide as if no width were said
/// here, and the share is of that
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Width {
    Double(f64),

    PurpleString(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Switch {
    pub name: String,

    /// As an input's `value`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<bool>,
}

/// It has one of `value`, `number`, `time`, `date`, `$value`, `$refusal`, `$agreed` and
/// `spans`. A number, a time and a day are written by the device, in the language and the
/// time zone of the person
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Text {
    /// The sentence that somebody said yes to on their own device (`sign`), as this device read
    /// it: the id is the one that their request came with. The device draws it, and no component
    /// is told it. While this device knows none, the text is not there
    #[serde(rename = "$agreed")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agreed: Option<String>,

    /// Why the last press was refused, for the field of this name. While there is nothing to
    /// say, the text is not there. A refusal that no text shows is said where the application
    /// says those that are about no field
    #[serde(rename = "$refusal")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refusal: Option<String>,

    /// What stands under this name: what somebody chose or typed, or a press put there. A name
    /// is this panel's own. `loan/back` is `back` in the panel `loan`, on the same screen,
    /// wherever a name can be said: it is nothing while nobody has put or said one there
    #[serde(rename = "$value")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chosen: Option<String>,

    /// What the number is an amount of, as ISO 4217 has it: "EUR"
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,

    /// A day, as ISO 8601 has it, and no moment of it: the same day in every time zone
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date: Option<String>,

    /// How a time or a `date` is written. `date`: with its year. `day`: with its year only where
    /// that is not this year. `relative`: "3 min ago", and goes on counting. `compact` is for a
    /// number: "129K"
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<Format>,

    /// At most so many
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lines: Option<i64>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<f64>,

    /// The person can select it, to copy it
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selectable: Option<bool>,

    /// Text in parts: some look different, or are written by the device
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spans: Option<Vec<Span>>,

    /// Milliseconds since 1970
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time: Option<i64>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
}

/// How a time or a `date` is written. `date`: with its year. `day`: with its year only where
/// that is not this year. `relative`: "3 min ago", and goes on counting. `compact` is for a
/// number: "129K"
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Format {
    Time,

    Date,

    Day,

    Datetime,

    Relative,

    Compact,
}

/// A part of a line: what a text may be, and how it looks
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Span {
    /// The sentence that somebody said yes to on their own device (`sign`), as this device read
    /// it: the id is the one that their request came with. The device draws it, and no component
    /// is told it. While this device knows none, the text is not there
    #[serde(rename = "$agreed")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agreed: Option<String>,

    /// Why the last press was refused, for the field of this name. While there is nothing to
    /// say, the text is not there. A refusal that no text shows is said where the application
    /// says those that are about no field
    #[serde(rename = "$refusal")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refusal: Option<String>,

    /// What stands under this name: what somebody chose or typed, or a press put there. A name
    /// is this panel's own. `loan/back` is `back` in the panel `loan`, on the same screen,
    /// wherever a name can be said: it is nothing while nobody has put or said one there
    #[serde(rename = "$value")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chosen: Option<String>,

    /// What the number is an amount of, as ISO 4217 has it: "EUR"
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,

    /// A day, as ISO 8601 has it, and no moment of it: the same day in every time zone
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date: Option<String>,

    /// How a time or a `date` is written. `date`: with its year. `day`: with its year only where
    /// that is not this year. `relative`: "3 min ago", and goes on counting. `compact` is for a
    /// number: "129K"
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<Format>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<f64>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub style: Option<Style>,

    /// Milliseconds since 1970
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time: Option<i64>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
}
