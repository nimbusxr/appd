// To read and write JSON, add kotlinx-serialization-json:
//
//   val blocks = Json.decodeFromString<Blocks>(json)
//   val json = Json.encodeToString(blocks)

package appd.blocks

import kotlinx.serialization.*
import kotlinx.serialization.json.*
import kotlinx.serialization.descriptors.*
import kotlinx.serialization.encoding.*

typealias Blocks = List<GeneratedBlock>

/**
 * Columns that line up over all the rows, each as wide as the widest thing in it
 */
@Serializable
data class Table (
    val columns: List<TableColumn>,

    /**
     * The first row stays in sight
     */
    val header: Boolean? = null,

    /**
     * Each is a `row`, and what is in it stands in the columns. What else a row says is its
     * own: a `press`, a `key`, a `style`
     */
    val rows: List<GeneratedBlock>
)

/**
 * What may be larger than its place
 */
@Serializable
data class Scroll (
    val children: List<GeneratedBlock>,
    val direction: Direction? = null,

    /**
     * There is more than these. When somebody comes near the end, this panel is asked for
     * again, through the shell, with these values (`{ "after": "row-200" }`). It answers `{
     * "blocks": [ … ], "more": { … } }`, which come after those that are there; without `more`
     * that was all. The same values come again when that part is drawn again, after a press for
     * example, and the answer is the rows as they are then
     */
    val more: JsonObject? = null,

    /**
     * How far it was scrolled is a number under this name on the screen, in points: other
     * blocks `follow` it, and a `put` scrolls there
     */
    val name: String? = null,

    /**
     * That number is how far it was scrolled of all that there is to scroll: 0 at the
     * beginning, 1 at the end. Where all of it fits, there is no such number, and a `show` with
     * `atLeast` 0 does not hold. It counts more than `ofSize`
     */
    val ofAll: Boolean? = null,

    /**
     * That number counts pages, and not points: 1 is as far as the scroll is wide, or high
     */
    val ofSize: Boolean? = null,

    /**
     * It stops at each
     */
    val snap: Boolean? = null
)

/**
 * One beside the other
 */
@Serializable
data class Row (
    val children: List<GeneratedBlock>
)

/**
 * It lies over the whole screen, wherever it is said, and takes no room where it stands.
 * Inside it is as `layers`: a sheet says `alignSelf` `end`, a dialog `center`. While it is
 * there (`show`), what is behind it is out of reach and the focus is inside, and `label` is
 * what it is called. `close` is what is done when somebody wants to get out of it: by
 * Escape, by the device's way back, or by a press beside it, where nothing is drawn or only
 * what darkens the screen. Without `close` there is no such way, and what is asked has to
 * be answered
 */
@Serializable
data class Over (
    val children: List<GeneratedBlock>,
    val close: Press? = null
)

/**
 * One on top of the other, each placed by its `alignSelf` and `justifySelf`, or by `left`,
 * `top`, `right`, `bottom`. One that says nothing of its place is as large as the layers
 */
@Serializable
data class Layers (
    val children: List<GeneratedBlock>
)

/**
 * In columns
 */
@Serializable
data class Grid (
    val children: List<GeneratedBlock>,

    /**
     * So many. Beside `minColumn` it is the fewest there are, and not the most, as the number
     * in CSS's `columns: 2 260px` is
     */
    val columns: Long? = null,

    /**
     * Or as many as fit, each at least this wide. `{ "columns": 2, "minColumn": 260 }` is two
     * on a phone, where they are narrower than that, and four on a wide page
     */
    val minColumn: Double? = null
)

/**
 * One below the other
 */
@Serializable
data class Column (
    val children: List<GeneratedBlock>
)

/**
 * One thing on a screen. It has one of `row` … `choice`, which says what it is, and what is
 * beside that is the same for all
 */
@Serializable
data class GeneratedBlock (
    /**
     * One of several
     */
    val choice: Choice? = null,

    /**
     * One below the other
     */
    val column: Column? = null,

    /**
     * Somebody can drag it, across, up and down, or both. How far is a number under a name on
     * the screen, and changes on every frame: this block, or others, `follow` it. Nobody is
     * asked while the finger is down
     */
    val drag: Drag? = null,

    val fallback: GeneratedBlock? = null,

    /**
     * What of it goes along with a number on the screen: how far something was dragged or
     * scrolled, or what a slider is at. It counts more than the same word in `style`. There are
     * only these five, because they move what is drawn already: anything else would lay out the
     * screen again on each frame. All are around the middle of the block: first `scale`, then
     * `rotate`, then where it is moved to. Where `opacity` is 0 it is neither pressed nor heard
     */
    val follow: Follow? = null,

    /**
     * In columns
     */
    val grid: Grid? = null,

    val hold: Press? = null,
    val image: Image? = null,

    /**
     * Something the person types. What `{ "$value": … }` of its name is then: nothing (`null`)
     * while nobody has touched it and it begins with nothing, `""` once somebody emptied it,
     * and else what stands in it. For the kind `number` that is a number; what is none, like
     * `three`, is the text as it was typed, so that whoever is asked can say what is wrong with
     * it
     */
    val input: Input? = null,

    /**
     * Which one it is among the others beside it. Where more rows come at the top of a list, an
     * app keeps in place what somebody reads there, if the rows have one
     */
    val key: String? = null,

    /**
     * What it is called for somebody who hears the screen, and beside an input
     */
    val label: String? = null,

    /**
     * One on top of the other, each placed by its `alignSelf` and `justifySelf`, or by `left`,
     * `top`, `right`, `bottom`. One that says nothing of its place is as large as the layers
     */
    val layers: Layers? = null,

    /**
     * What is done when a `piece` says that something happened, by the piece's own word for it:
     * `{ "found": { "method": "POST", … } }`
     */
    val on: Map<String, Press>? = null,

    /**
     * It lies over the whole screen, wherever it is said, and takes no room where it stands.
     * Inside it is as `layers`: a sheet says `alignSelf` `end`, a dialog `center`. While it is
     * there (`show`), what is behind it is out of reach and the focus is inside, and `label` is
     * what it is called. `close` is what is done when somebody wants to get out of it: by
     * Escape, by the device's way back, or by a press beside it, where nothing is drawn or only
     * what darkens the screen. Without `close` there is no such way, and what is asked has to
     * be answered
     */
    val over: Over? = null,

    /**
     * A shape. Its `fill`, `stroke`, `strokeWidth` and `strokeLinecap` are style, as in CSS
     */
    val path: Path? = null,

    /**
     * A piece of the app's own, by the name the app gave it. An app that has none of that name,
     * or that finds it cannot be on this device, draws `fallback`
     */
    val piece: Piece? = null,

    val press: Press? = null,

    /**
     * What it is for somebody who hears the screen. `radio`: one of several to choose from. It
     * is the chosen one while the screen has what its press `put`s, and the row, column or grid
     * around them that has a `label` is their group
     */
    val role: Role? = null,

    /**
     * One beside the other
     */
    val row: Row? = null,

    /**
     * What may be larger than its place
     */
    val scroll: Scroll? = null,

    val show: Condition? = null,
    val slider: Slider? = null,

    /**
     * How it looks while something is so. Of two that say the same, the later one counts. What
     * is sent is fainter until there is an answer, where nothing is said here of `sending`
     */
    val states: List<State>? = null,

    /**
     * It is scrolled with the others until it is at the upper edge, or `top` in its `style`
     * away from it, and stays there while what it is in is in sight. For a direct child of what
     * is scrolled, or of a column directly in it
     */
    val sticky: Boolean? = null,

    val style: Style? = null,
    val switch: Switch? = null,

    /**
     * Columns that line up over all the rows, each as wide as the widest thing in it
     */
    val table: Table? = null,

    /**
     * It has one of `value`, `number`, `time`, `date`, `$value`, `$refusal`, `$agreed` and
     * `spans`. A number, a time and a day are written by the device, in the language and the
     * time zone of the person
     */
    val text: Text? = null,

    /**
     * In so many milliseconds a change of its style is seen to happen, and that it comes and
     * goes
     */
    val transition: Double? = null,

    /**
     * What names on the screen have until somebody changes them, or the component says another
     * value: `{ "tab": "about" }`. An input of that name on this block or in it begins with it
     * too, unless it says a `value` itself
     */
    val values: JsonObject? = null
)

@Serializable
data class TableColumn (
    val align: Align? = null,

    /**
     * Where there is little room, the column with the highest one goes first. Without one, it
     * stays
     */
    val rank: Long? = null
)

/**
 * `stretch` and `baseline` are for `alignItems` and `alignSelf`, the last three for
 * `justifyContent`
 */
@Serializable
enum class Align(val value: String) {
    @SerialName("start") Start("start"),
    @SerialName("center") Center("center"),
    @SerialName("end") End("end"),
    @SerialName("stretch") Stretch("stretch"),
    @SerialName("baseline") Baseline("baseline"),
    @SerialName("space-between") SpaceBetween("space-between"),
    @SerialName("space-around") SpaceAround("space-around"),
    @SerialName("space-evenly") SpaceEvenly("space-evenly");
}

@Serializable
enum class Direction(val value: String) {
    @SerialName("row") Row("row"),
    @SerialName("column") Column("column");
}

/**
 * What a press does. It is a button as components have it: `method`, `path` and what stands
 * beside them. Or it goes to a screen (`to`). Or it changes values on this one (`put`).
 * With none of the three it does nothing
 */
@Serializable
data class Press (
    /**
     * Nobody waits for it: it takes long, and nothing on the screens rests on it
     */
    val aside: Boolean? = null,

    /**
     * What is sent. `{ "$value": "stars" }` in it is what somebody chose or typed under that
     * name
     */
    val body: JsonElement? = null,

    /**
     * It cannot be pressed now
     */
    val disabled: Boolean? = null,

    /**
     * What the screen says when it succeeds; `{name}` is that property of the answer
     */
    val done: String? = null,

    /**
     * Each press counts, as with a key of a calculator
     */
    val each: Boolean? = null,

    /**
     * The address of the screen to go to when it succeeds; `{name}` as in `done`
     */
    val go: String? = null,

    /**
     * What it is called for somebody who hears the screen, where the block has no `label`, and
     * what `hold` is called for somebody who does not make the gesture
     */
    val label: String? = null,

    val method: String? = null,

    /**
     * What it is called where the label alone does not say
     */
    val name: String? = null,

    /**
     * The device asks for its owner first, by their finger, their face or their code, and this
     * is what for: "To lend this book". Without their yes nothing happens, nor where a device
     * cannot ask. It protects who left their device lying open. Nothing of it is sent, and to a
     * component it proves nothing
     */
    val owner: String? = null,

    /**
     * A route of the screen's own scope
     */
    val path: String? = null,

    /**
     * Values on the screen that it changes, at once and without asking anybody: this panel's,
     * or another's by its name (`loan/back`)
     */
    val put: JsonObject? = null,

    /**
     * The property of the answer that is the person's new session. Empty: the session ends
     */
    val session: String? = null,

    /**
     * The device signs this request instead of sending it, for somebody to hand to another
     * device, where it is done in their name: that needs no connection on either side. The app
     * asks first, with `agrees` and two answers of its own, over everything there is on the
     * screen. Without a yes nothing is signed. What was signed is good once, and for this
     * request alone. A device that cannot sign refuses the press, and why is said for the field
     * `into`
     */
    val sign: Sign? = null,

    /**
     * A screen, by its name, and what it is of. Whoever draws gets its address, or no `to`
     * where there is no such screen
     */
    val to: JsonElement? = null,

    /**
     * Somebody goes to an address outside for it, does something there that only they can do
     * (pays, puts their name under a paper, lets something else of theirs be used) and comes
     * back; and what they came back with is sent. Where `to` is known they leave at once. Where
     * the answer has it (`{address}`) the press is sent first, and once more when they are
     * back; an answer that has none is the end of it. Nothing more is sent where they close it.
     * It is for a press that changes something, needs a connection, and does not go with `sign`
     */
    val visit: Visit? = null
)

/**
 * The device signs this request instead of sending it, for somebody to hand to another
 * device, where it is done in their name: that needs no connection on either side. The app
 * asks first, with `agrees` and two answers of its own, over everything there is on the
 * screen. Without a yes nothing is signed. What was signed is good once, and for this
 * request alone. A device that cannot sign refuses the press, and why is said for the field
 * `into`
 */
@Serializable
data class Sign (
    /**
     * The sentence that the person says yes to: "Hand back Emma at the main library". It is
     * signed with the request, and whoever reads it on the other device sees the same one
     * (`$agreed`)
     */
    val agrees: String,

    /**
     * The name under which stands what the other device said to it, once this one has read its
     * slip: this panel's, or another's (`loan/back`), which may then show it in the place of
     * what is not so any more
     */
    val came: String? = null,

    /**
     * For how long it is good, "30s" or "10m", and an hour at most. Left out: ten minutes
     */
    val holds: String? = null,

    /**
     * The name on the screen under which what was signed then stands, a text, for a piece that
     * hands it over. It is taken away once its time is over, or once the other device has
     * answered. It can be drawn, and no request takes it along
     */
    val into: String,

    /**
     * What is the person's own and is shown with it, so that somebody without a connection can
     * see that it is so: records by their names, "main/loan/l-7". Of each this device has to
     * have a copy
     */
    val records: List<String>? = null
)

/**
 * Somebody goes to an address outside for it, does something there that only they can do
 * (pays, puts their name under a paper, lets something else of theirs be used) and comes
 * back; and what they came back with is sent. Where `to` is known they leave at once. Where
 * the answer has it (`{address}`) the press is sent first, and once more when they are
 * back; an answer that has none is the end of it. Nothing more is sent where they close it.
 * It is for a press that changes something, needs a connection, and does not go with `sign`
 */
@Serializable
data class Visit (
    /**
     * The name under which the body has what they came back with, `{ "$value": "came" }`: `at`,
     * the address where they come back to, and once they are back `said`, what stood behind the
     * `?` there by its names. It stands on no screen, and only the device puts it there. The
     * component checks it: whoever comes back may have changed it
     */
    val came: String,

    /**
     * The address, `https` only. `{back}` in it is where they come back to, and any other
     * `{name}` that property of the answer; each is encoded, unless it is all there is
     */
    val to: String
)

/**
 * One of several
 */
@Serializable
data class Choice (
    val name: String,
    val options: List<Option>,

    /**
     * As an input's `value`
     */
    val value: String? = null
)

@Serializable
data class Option (
    val label: String,
    val value: String
)

/**
 * Somebody can drag it, across, up and down, or both. How far is a number under a name on
 * the screen, and changes on every frame: this block, or others, `follow` it. Nobody is
 * asked while the finger is down
 */
@Serializable
data class Drag (
    val x: Dragged? = null,
    val y: Dragged? = null
)

/**
 * One way that a block can be dragged
 */
@Serializable
data class Dragged (
    /**
     * It goes to where the finger is, counted from the left or the top edge inside of its
     * padding, as on a chart; `ofSize` is then the size inside of its padding too. Without it,
     * it moves by as much as the finger does
     */
    val jump: Boolean? = null,

    /**
     * No further than this, where that is not the last stop
     */
    val max: Double? = null,

    /**
     * No further than this, where that is not the first stop
     */
    val min: Double? = null,

    /**
     * What the number is called on the screen. It begins at 0, or at what `values` says
     */
    val name: String,

    /**
     * Counted in the block's own width or height, and not in points: 1 is all of it
     */
    val ofSize: Boolean? = null,

    /**
     * Where it comes to rest when it is let go: at the one that is nearest to where it would
     * have got to. Without any it stays where it is
     */
    val stops: List<Stop>? = null
)

@Serializable
data class Stop (
    val at: Double,

    /**
     * What it is to go there: "Remove Emma". Whoever does not drag has a button with this name,
     * by keys, by ear or by voice
     */
    val label: String? = null,

    val press: Press? = null
)

/**
 * What of it goes along with a number on the screen: how far something was dragged or
 * scrolled, or what a slider is at. It counts more than the same word in `style`. There are
 * only these five, because they move what is drawn already: anything else would lay out the
 * screen again on each frame. All are around the middle of the block: first `scale`, then
 * `rotate`, then where it is moved to. Where `opacity` is 0 it is neither pressed nor heard
 */
@Serializable
data class Follow (
    val opacity: Followed? = null,
    val rotate: Followed? = null,
    val scale: Followed? = null,
    val translateX: Followed? = null,
    val translateY: Followed? = null
)

/**
 * A number that goes along with another one: straight from one point to the next, and held
 * at the first and the last. Without `from` and `to` it is that number itself
 */
@Serializable
data class Followed (
    /**
     * The name of a value on the screen. `screen/top` is how far the screen itself was
     * scrolled, in points, and never below 0. `block/sight` is how much of this block is in
     * sight of the `scroll` that it is in: 0 while all of it is, up to 1 as it comes in from
     * the right or from below, down to -1 as it goes at the left or above. Each block has its
     * own, so nothing else can go by it than what `follow`s. Outside of any scroll it is 0, and
     * for whoever wants less motion too, but for `opacity`
     */
    @SerialName("\$value")
    val chosen: String,

    /**
     * The points, the least first
     */
    val from: List<Double>? = null,

    /**
     * For `translateX` and `translateY`: times the block's own width or height, and not points
     */
    val ofSize: Boolean? = null,

    /**
     * What it is at each of them
     */
    val to: List<Double>? = null
)

@Serializable
data class Image (
    val fit: Fit? = null,

    /**
     * A key in the media store, or an address
     */
    val source: String
)

/**
 * How it fills its place, as CSS has it for a picture: whole (`contain`, for a path where
 * nothing is said), cut off (`cover`, for a picture where nothing is said), or stretched
 */
@Serializable
enum class Fit(val value: String) {
    @SerialName("contain") Contain("contain"),
    @SerialName("cover") Cover("cover"),
    @SerialName("fill") Fill("fill");
}

/**
 * Something the person types. What `{ "$value": … }` of its name is then: nothing (`null`)
 * while nobody has touched it and it begins with nothing, `""` once somebody emptied it,
 * and else what stands in it. For the kind `number` that is a number; what is none, like
 * `three`, is the text as it was typed, so that whoever is asked can say what is wrong with
 * it
 */
@Serializable
data class Input (
    /**
     * `pin`: digits that are hidden while they are typed, and that the device neither offers to
     * keep nor fills in, where several people share it. It is a text, "0123" keeps its nought,
     * and that it is digits the component checks. `digits`: the same for a number that is a
     * name, as on a label or a card: it is seen while it is typed. (`number` is one to count
     * with)
     */
    val kind: InputKind? = null,

    val name: String,
    val placeholder: String? = null,

    /**
     * What it begins with. Without it, what `values` says for its name, on this block or on one
     * around it. What somebody typed or chose stays until the component says another value
     */
    val value: String? = null
)

/**
 * `pin`: digits that are hidden while they are typed, and that the device neither offers to
 * keep nor fills in, where several people share it. It is a text, "0123" keeps its nought,
 * and that it is digits the component checks. `digits`: the same for a number that is a
 * name, as on a label or a card: it is seen while it is typed. (`number` is one to count
 * with)
 */
@Serializable
enum class InputKind(val value: String) {
    @SerialName("text") Text("text"),
    @SerialName("email") Email("email"),
    @SerialName("number") Number("number"),
    @SerialName("password") Password("password"),
    @SerialName("pin") Pin("pin"),
    @SerialName("digits") Digits("digits"),
    @SerialName("long") InputKindLong("long"),
    @SerialName("date") Date("date");
}

/**
 * A shape. Its `fill`, `stroke`, `strokeWidth` and `strokeLinecap` are style, as in CSS
 */
@Serializable
data class Path (
    /**
     * As SVG writes it
     */
    val d: String,

    val fit: Fit? = null,

    /**
     * Where the line begins, 0 to 1
     */
    val from: Double? = null,

    /**
     * Where it ends, 0 to 1
     */
    val to: Double? = null,

    /**
     * [x, y, width, height]
     */
    val viewBox: List<Double>
)

/**
 * A piece of the app's own, by the name the app gave it. An app that has none of that name,
 * or that finds it cannot be on this device, draws `fallback`
 */
@Serializable
data class Piece (
    val name: String,

    /**
     * What the piece is told. A property directly in it, and none further inside, that is `{
     * "$value": "code" }` is told as what stands under that name, now and whenever it is
     * another; and one that is `{ "$slip": id }` as this device's own signed word on what it
     * did for somebody who had agreed to it on theirs (`sign`): a text, for their device to
     * read. While there is none, the piece is told nothing for it
     */
    val says: JsonElement? = null
)

/**
 * What it is for somebody who hears the screen. `radio`: one of several to choose from. It
 * is the chosen one while the screen has what its press `put`s, and the row, column or grid
 * around them that has a `label` is their group
 */
@Serializable
enum class Role(val value: String) {
    @SerialName("button") Button("button"),
    @SerialName("heading") Heading("heading"),
    @SerialName("image") Image("image"),
    @SerialName("none") None("none"),
    @SerialName("radio") Radio("radio");
}

/**
 * Something that is so or not: a state, what a value is, or the room there is. Where it
 * says two of these, both have to hold
 */
@Serializable
data class Condition (
    /**
     * The name of a value on the screen, this panel's or another's (`loan/back`). What it has
     * to be stands beside it: `equals`, `atLeast` or `below`
     */
    @SerialName("\$value")
    val chosen: String? = null,

    /**
     * It is a number, and this or more. A text is never more or less than a number, `"7"`
     * neither: what somebody types is a text, but for an `input` of the kind `number`
     */
    val atLeast: Double? = null,

    /**
     * It is a number, as for `atLeast`, and less than this. With `atLeast` it is from there to
     * here
     */
    val below: Double? = null,

    /**
     * It is this. With `null` nothing is compared: for "nothing is chosen", let the value begin
     * with something, `"values": { "shelf": "none" }`, and compare with that
     */
    val equals: JsonElement? = null,

    /**
     * The panel has this much room, or less
     */
    val maxWidth: Double? = null,

    /**
     * The panel has this much room, or more
     */
    val minWidth: Double? = null,

    /**
     * `focused`: what is typed goes to it, or to something in it, or the keys of a keyboard are
     * there. `sending`: from the press until there is an answer. `refused`: an input whose
     * field was refused. `away`: there is no connection, what is asked here reaches nobody but
     * this device
     */
    val state: StateName? = null
)

/**
 * `focused`: what is typed goes to it, or to something in it, or the keys of a keyboard are
 * there. `sending`: from the press until there is an answer. `refused`: an input whose
 * field was refused. `away`: there is no connection, what is asked here reaches nobody but
 * this device
 */
@Serializable
enum class StateName(val value: String) {
    @SerialName("pressed") Pressed("pressed"),
    @SerialName("hover") Hover("hover"),
    @SerialName("focused") Focused("focused"),
    @SerialName("disabled") Disabled("disabled"),
    @SerialName("sending") Sending("sending"),
    @SerialName("refused") Refused("refused"),
    @SerialName("away") Away("away");
}

@Serializable
data class Slider (
    val max: Double? = null,
    val min: Double? = null,
    val name: String,

    /**
     * It is at `min`, or so many of these further. A hundredth of the way from `min` to `max`
     * where nothing is said
     */
    val step: Double? = null,

    /**
     * As an input's `value`
     */
    val value: Double? = null
)

/**
 * A style, and when it holds
 *
 * Something that is so or not: a state, what a value is, or the room there is. Where it
 * says two of these, both have to hold
 */
@Serializable
data class State (
    /**
     * The name of a value on the screen, this panel's or another's (`loan/back`). What it has
     * to be stands beside it: `equals`, `atLeast` or `below`
     */
    @SerialName("\$value")
    val chosen: String? = null,

    /**
     * It is a number, and this or more. A text is never more or less than a number, `"7"`
     * neither: what somebody types is a text, but for an `input` of the kind `number`
     */
    val atLeast: Double? = null,

    /**
     * It is a number, as for `atLeast`, and less than this. With `atLeast` it is from there to
     * here
     */
    val below: Double? = null,

    /**
     * It is this. With `null` nothing is compared: for "nothing is chosen", let the value begin
     * with something, `"values": { "shelf": "none" }`, and compare with that
     */
    val equals: JsonElement? = null,

    /**
     * The panel has this much room, or less
     */
    val maxWidth: Double? = null,

    /**
     * The panel has this much room, or more
     */
    val minWidth: Double? = null,

    /**
     * `focused`: what is typed goes to it, or to something in it, or the keys of a keyboard are
     * there. `sending`: from the press until there is an answer. `refused`: an input whose
     * field was refused. `away`: there is no connection, what is asked here reaches nobody but
     * this device
     */
    val state: StateName? = null,

    val style: Style
)

/**
 * The words of CSS, with their meaning there. Lengths are numbers: points, dp, CSS px; a
 * `width` can be a share as well. What is said of color and letters (`color`, `textStyle`,
 * `font…`, `lineHeight`, `letterSpacing`, `textAlign`) holds for the children too, and
 * nothing else does
 */
@Serializable
data class Style (
    val alignItems: Align? = null,
    val alignSelf: Align? = null,
    val aspectRatio: Double? = null,

    /**
     * A color: "#rrggbb", "#rrggbbaa", a word of the application's theme ("ink", "soft",
     * "paper", "line", "accent", "onAccent" for letters on it, and "danger" for what was
     * refused or takes something away), or "light-dark(#f6f3ec, #23211c)" with two of these
     */
    val background: String? = null,

    /**
     * A color: "#rrggbb", "#rrggbbaa", a word of the application's theme ("ink", "soft",
     * "paper", "line", "accent", "onAccent" for letters on it, and "danger" for what was
     * refused or takes something away), or "light-dark(#f6f3ec, #23211c)" with two of these
     */
    val borderColor: String? = null,

    val borderRadius: Double? = null,
    val borderWidth: Double? = null,
    val bottom: Double? = null,
    val boxShadow: Shadow? = null,

    /**
     * A color: "#rrggbb", "#rrggbbaa", a word of the application's theme ("ink", "soft",
     * "paper", "line", "accent", "onAccent" for letters on it, and "danger" for what was
     * refused or takes something away), or "light-dark(#f6f3ec, #23211c)" with two of these
     */
    val color: String? = null,

    /**
     * A color: "#rrggbb", "#rrggbbaa", a word of the application's theme ("ink", "soft",
     * "paper", "line", "accent", "onAccent" for letters on it, and "danger" for what was
     * refused or takes something away), or "light-dark(#f6f3ec, #23211c)" with two of these
     */
    val fill: String? = null,

    val flex: Double? = null,
    val flexWrap: Wrap? = null,
    val fontFamily: String? = null,

    /**
     * At the usual setting of the device: letters grow with what the person has set
     */
    val fontSize: Double? = null,

    val fontStyle: FontStyle? = null,
    val fontVariantNumeric: Numerals? = null,
    val fontWeight: Double? = null,
    val gap: Double? = null,

    /**
     * A background from one color to the next
     */
    val gradient: Gradient? = null,

    val height: Double? = null,
    val justifyContent: Align? = null,
    val justifySelf: Align? = null,
    val left: Double? = null,
    val letterSpacing: Double? = null,

    /**
     * Times the size
     */
    val lineHeight: Double? = null,

    val margin: Double? = null,
    val marginBottom: Double? = null,
    val marginLeft: Double? = null,
    val marginRight: Double? = null,
    val marginTop: Double? = null,
    val marginX: Double? = null,
    val marginY: Double? = null,
    val maxHeight: Double? = null,
    val maxWidth: Double? = null,
    val minHeight: Double? = null,
    val minWidth: Double? = null,
    val opacity: Double? = null,
    val overflow: Overflow? = null,
    val padding: Double? = null,
    val paddingBottom: Double? = null,
    val paddingLeft: Double? = null,
    val paddingRight: Double? = null,
    val paddingTop: Double? = null,
    val paddingX: Double? = null,
    val paddingY: Double? = null,
    val right: Double? = null,

    /**
     * Degrees
     */
    val rotate: Double? = null,

    val scale: Double? = null,

    /**
     * A color: "#rrggbb", "#rrggbbaa", a word of the application's theme ("ink", "soft",
     * "paper", "line", "accent", "onAccent" for letters on it, and "danger" for what was
     * refused or takes something away), or "light-dark(#f6f3ec, #23211c)" with two of these
     */
    val stroke: String? = null,

    val strokeLinecap: Linecap? = null,
    val strokeWidth: Double? = null,
    val textAlign: Align? = null,
    val textDecoration: TextDecoration? = null,

    /**
     * Letters as the application's theme has them. Where it says nothing they are as large as
     * the platform has them, and as heavy everywhere: `largeTitle` and `title` 700, `headline`
     * 600, the others 400. What a block says beside it counts more
     */
    val textStyle: TextStyle? = null,

    val top: Double? = null,
    val translateX: Double? = null,
    val translateY: Double? = null,

    /**
     * So many points. Or, as a text, a share of the inside of what the block stands in, without
     * its padding: `1%` to `100%`, in whole numbers. In a row that scrolls it is a share of
     * what is in sight of it, so of cards of `80%` the next one is seen as well. What is placed
     * by an edge (`left`, `right`) has a share of all of it, with the padding. Where what it
     * stands in is only as wide as what is in it, that is as wide as if no width were said
     * here, and the share is of that
     */
    val width: JsonElement? = null,

    val zIndex: Double? = null
)

@Serializable
data class Shadow (
    val blur: Double? = null,

    /**
     * A color: "#rrggbb", "#rrggbbaa", a word of the application's theme ("ink", "soft",
     * "paper", "line", "accent", "onAccent" for letters on it, and "danger" for what was
     * refused or takes something away), or "light-dark(#f6f3ec, #23211c)" with two of these
     */
    val color: String,

    val x: Double? = null,
    val y: Double? = null
)

@Serializable
enum class Wrap(val value: String) {
    @SerialName("nowrap") Nowrap("nowrap"),
    @SerialName("wrap") WrapWrap("wrap");
}

@Serializable
enum class FontStyle(val value: String) {
    @SerialName("normal") Normal("normal"),
    @SerialName("italic") Italic("italic");
}

@Serializable
enum class Numerals(val value: String) {
    @SerialName("normal") Normal("normal"),
    @SerialName("tabular-nums") TabularNums("tabular-nums");
}

/**
 * A background from one color to the next
 */
@Serializable
data class Gradient (
    /**
     * As CSS has it: 90 is from left to right
     */
    val angle: Double? = null,

    val colors: List<String>
)

@Serializable
enum class Overflow(val value: String) {
    @SerialName("visible") Visible("visible"),
    @SerialName("hidden") Hidden("hidden");
}

@Serializable
enum class Linecap(val value: String) {
    @SerialName("butt") Butt("butt"),
    @SerialName("round") Round("round"),
    @SerialName("square") Square("square");
}

@Serializable
enum class TextDecoration(val value: String) {
    @SerialName("none") None("none"),
    @SerialName("underline") Underline("underline"),
    @SerialName("line-through") LineThrough("line-through");
}

/**
 * Letters as the application's theme has them. Where it says nothing they are as large as
 * the platform has them, and as heavy everywhere: `largeTitle` and `title` 700, `headline`
 * 600, the others 400. What a block says beside it counts more
 */
@Serializable
enum class TextStyle(val value: String) {
    @SerialName("largeTitle") LargeTitle("largeTitle"),
    @SerialName("title") Title("title"),
    @SerialName("headline") Headline("headline"),
    @SerialName("body") Body("body"),
    @SerialName("caption") Caption("caption");
}

typealias Width = JsonElement

@Serializable
data class Switch (
    val name: String,

    /**
     * As an input's `value`
     */
    val value: Boolean? = null
)

/**
 * It has one of `value`, `number`, `time`, `date`, `$value`, `$refusal`, `$agreed` and
 * `spans`. A number, a time and a day are written by the device, in the language and the
 * time zone of the person
 */
@Serializable
data class Text (
    /**
     * The sentence that somebody said yes to on their own device (`sign`), as this device read
     * it: the id is the one that their request came with. The device draws it, and no component
     * is told it. While this device knows none, the text is not there
     */
    @SerialName("\$agreed")
    val agreed: String? = null,

    /**
     * Why the last press was refused, for the field of this name. While there is nothing to
     * say, the text is not there. A refusal that no text shows is said where the application
     * says those that are about no field
     */
    @SerialName("\$refusal")
    val refusal: String? = null,

    /**
     * What stands under this name: what somebody chose or typed, or a press put there. A name
     * is this panel's own. `loan/back` is `back` in the panel `loan`, on the same screen,
     * wherever a name can be said: it is nothing while nobody has put or said one there
     */
    @SerialName("\$value")
    val chosen: String? = null,

    /**
     * What the number is an amount of, as ISO 4217 has it: "EUR"
     */
    val currency: String? = null,

    /**
     * A day, as ISO 8601 has it, and no moment of it: the same day in every time zone
     */
    val date: String? = null,

    /**
     * How a time or a `date` is written. `date`: with its year. `day`: with its year only where
     * that is not this year. `relative`: "3 min ago", and goes on counting. `compact` is for a
     * number: "129K"
     */
    val format: Format? = null,

    /**
     * At most so many
     */
    val lines: Long? = null,

    val number: Double? = null,

    /**
     * The person can select it, to copy it
     */
    val selectable: Boolean? = null,

    /**
     * Text in parts: some look different, or are written by the device
     */
    val spans: List<Span>? = null,

    /**
     * Milliseconds since 1970
     */
    val time: Long? = null,

    val value: String? = null
)

/**
 * How a time or a `date` is written. `date`: with its year. `day`: with its year only where
 * that is not this year. `relative`: "3 min ago", and goes on counting. `compact` is for a
 * number: "129K"
 */
@Serializable
enum class Format(val value: String) {
    @SerialName("time") Time("time"),
    @SerialName("date") Date("date"),
    @SerialName("day") Day("day"),
    @SerialName("datetime") Datetime("datetime"),
    @SerialName("relative") Relative("relative"),
    @SerialName("compact") Compact("compact");
}

/**
 * A part of a line: what a text may be, and how it looks
 */
@Serializable
data class Span (
    /**
     * The sentence that somebody said yes to on their own device (`sign`), as this device read
     * it: the id is the one that their request came with. The device draws it, and no component
     * is told it. While this device knows none, the text is not there
     */
    @SerialName("\$agreed")
    val agreed: String? = null,

    /**
     * Why the last press was refused, for the field of this name. While there is nothing to
     * say, the text is not there. A refusal that no text shows is said where the application
     * says those that are about no field
     */
    @SerialName("\$refusal")
    val refusal: String? = null,

    /**
     * What stands under this name: what somebody chose or typed, or a press put there. A name
     * is this panel's own. `loan/back` is `back` in the panel `loan`, on the same screen,
     * wherever a name can be said: it is nothing while nobody has put or said one there
     */
    @SerialName("\$value")
    val chosen: String? = null,

    /**
     * What the number is an amount of, as ISO 4217 has it: "EUR"
     */
    val currency: String? = null,

    /**
     * A day, as ISO 8601 has it, and no moment of it: the same day in every time zone
     */
    val date: String? = null,

    /**
     * How a time or a `date` is written. `date`: with its year. `day`: with its year only where
     * that is not this year. `relative`: "3 min ago", and goes on counting. `compact` is for a
     * number: "129K"
     */
    val format: Format? = null,

    val number: Double? = null,
    val style: Style? = null,

    /**
     * Milliseconds since 1970
     */
    val time: Long? = null,

    val value: String? = null
)

// Generated by https://quicktype.io
