/**
 * A screen in building blocks, which the SDK of each platform draws by itself: rows, columns, text, pictures and shapes, with the
 * words of CSS for how they look. Nothing of it is in an app, so a component can show what no app was built for.
 *
 * ```
 * row(
 *     text("Middlemarch").press(to("book", "id" to "middlemarch")).style(Style(fontSize = 17.0, flex = 1.0)),
 *     button("Borrow", post("/loans", obj("book" to "middlemarch")).done("It is yours for three weeks")),
 * )
 * ```
 *
 * The types are generated from `sdk/schemas/blocks.schema.json`, which says what each of them means. What is written by hand here
 * is how they are put together.
 */
package appd.blocks

import appd.json
import appd.obj
import kotlinx.serialization.json.*

/** One thing on a screen, and what is in it. It is what will be sent, so what another component gave stays as that component said it, also
 *  with words that this SDK does not know yet: `Block(card).key("emma")`. */
class Block(val json: JsonObject)

private inline fun <reified T> said(says: T) = Json.encodeToJsonElement(says).jsonObject
private fun Block.with(word: String, says: JsonElement) = Block(JsonObject(json + (word to says)))
private fun of(kind: String, children: List<Block>, vararg more: Pair<String, JsonElement?>) =
    Block(obj(kind to JsonObject(mapOf<String, JsonElement>("children" to JsonArray(children.map { it.json })) + more.mapNotNull { (word, says) -> says?.let { word to it } })))

/** One beside the other. */
fun row(children: List<Block>) = of("row", children)
fun row(vararg children: Block) = row(children.toList())
/** One below the other. */
fun column(children: List<Block>) = of("column", children)
fun column(vararg children: Block) = column(children.toList())
/** One on top of the other. */
fun layers(vararg children: Block) = of("layers", children.toList())
/** What lies over the screen and all that is on it: a sheet, a question, a menu. Where in it a child stands say its `alignSelf` and
 *  `justifySelf`, or `left`, `top`, `right` and `bottom`. It is there while its [show] holds, and has the keys and the reader to itself. [close] is
 *  done when somebody wants to get out of it: by Escape, by the device's way back, or by a press beside it. Without it there is no such way. */
fun over(vararg children: Block, close: Press? = null) = of("over", children.toList(), "close" to close?.let { said(it) })
/** In so many columns, or in as many as fit, each at least [minColumn] wide. With both, [columns] is the fewest there are: 2 and 260.0 is two on a phone, and four on a wide page. */
fun grid(children: List<Block>, columns: Int? = null, minColumn: Double? = null) =
    of("grid", children, "columns" to columns?.let(::JsonPrimitive), "minColumn" to minColumn?.let(::JsonPrimitive))
/** What may be larger than its place. [more]: there is more than these. When somebody comes near the end, the panel is asked for again with
 *  these values, which it finds in `asked.more`, and answers with [showMore]. [name]: how far it was scrolled is a number under this name, in points,
 *  or in pages where [ofSize]; with [ofAll] it is 0 at the beginning and 1 at the end, and there is none where all of it fits. Others [follow] it,
 *  and a [put] scrolls there. [snap]: it stops at each of its children. */
fun scroll(direction: Direction, children: List<Block>, more: JsonObject? = null, name: String? = null, ofSize: Boolean? = null, ofAll: Boolean? = null, snap: Boolean? = null) =
    of("scroll", children, "direction" to JsonPrimitive(direction.value), "more" to more, "name" to name?.let(::JsonPrimitive), "ofSize" to ofSize?.let(::JsonPrimitive), "ofAll" to ofAll?.let(::JsonPrimitive), "snap" to snap?.let(::JsonPrimitive))
/** Columns that line up. Each of the rows is a [row], and what is in it stands in the columns. [header]: the first row stays in sight while the
 *  others are scrolled. */
fun table(columns: List<TableColumn>, rows: List<Block>, header: Boolean? = null) =
    Block(obj("table" to JsonObject(mapOf<String, JsonElement>("columns" to JsonArray(columns.map { said(it) }), "rows" to JsonArray(rows.map { it.json })) + listOfNotNull(header?.let { "header" to JsonPrimitive(it) }))))

private fun text(text: Text) = Block(obj("text" to said(text)))
/** A line of text. */
fun text(value: String) = text(Text(value = value))
/** What somebody chose or typed: `text(chosen("stars"))`. */
fun text(chosen: JsonObject) = Block(obj("text" to chosen))
/** A number as the person's language writes it. */
fun number(number: Double, format: Format? = null) = text(Text(number = number, format = format))
/** An amount as the person's language writes it: `money(18.75, "EUR")`. */
fun money(amount: Double, currency: String) = text(Text(number = amount, currency = currency))
/** A time (milliseconds since 1970), in the language and the time zone of the person. */
fun time(at: Long, format: Format) = text(Text(time = at, format = format))
/** A day, "2027-01-07", in the language of the person. It is that day wherever they are: what is due on a day is no [time]. With `Format.Day` it has its year only where that is not this year. */
fun day(date: String, format: Format? = null) = text(Text(date = date, format = format))
/** Why the last press was refused, for the field of this name. While there is nothing to say, it is not there. */
fun refusal(field: String) = text(Text(refusal = field))
/** One line in parts, each a text with a style of its own: `line(text("Due back on "), time(due, Format.Date))`. */
fun line(vararg parts: Block) = Block(obj("text" to obj("spans" to JsonArray(parts.mapNotNull { part ->
    (part.json["text"] as? JsonObject)?.let { text -> JsonObject(text + listOfNotNull(part.json["style"]?.let { "style" to it })) }
}))))

/** A picture: [source] is its key in the media store, or an address. Say what it shows with [label]. */
fun image(source: String, fit: Fit? = null) = Block(obj("image" to said(Image(source = source, fit = fit))))
/** A shape, as SVG writes it, in a box of x, y, width and height. Its colours are style. [from] and [to]: only that part of its line. */
fun path(d: String, viewBox: List<Int>, fit: Fit? = null, from: Double? = null, to: Double? = null) =
    Block(obj("path" to said(Path(d = d, viewBox = viewBox.map { it.toDouble() }, fit = fit, from = from, to = to))))
/** Something the person types, and only that. What is in it is asked for with `chosen`, by this name, and [refusal] says why it was refused. */
fun input(name: String, kind: InputKind? = null, placeholder: String? = null) = Block(obj("input" to said(Input(name = name, kind = kind, placeholder = placeholder))))
/** On or off. What it is, is asked for with `chosen`, by this name. */
fun switch(name: String, on: Boolean) = Block(obj("switch" to said(Switch(name = name, value = on))))
/** A number between two others: `slider("pages", 300.0, 100.0, 900.0, step = 50.0)`. [step]: how far one step is. Where nothing is said it is a
 *  hundredth of the way from the least to the most. */
fun slider(name: String, value: Double, min: Double, max: Double, step: Double? = null) = Block(obj("slider" to said(Slider(name = name, value = value, min = min, max = max, step = step))))
/** One of several, each with what it is and how it is called: `choice("size", "s", "s" to "Small", "l" to "Large")`. */
fun choice(name: String, value: String, vararg options: Pair<String, String>) =
    Block(obj("choice" to said(Choice(name = name, value = value, options = options.map { (value, label) -> Option(value = value, label = label) }))))
/** A piece of the app's own, by the name the app gave it. Say what an app without it draws, with [fallback]. */
fun piece(name: String, says: JsonElement) = Block(obj("piece" to obj("name" to name, "says" to says)))

/** How it looks. Said twice, what the later one says counts, and what it leaves open stays. */
fun Block.style(style: Style) = with("style", JsonObject((json["style"] as? JsonObject).orEmpty() + said(style)))
/** A width in points, as all other lengths are: `Style(width = points(64))`. */
fun points(n: Number): Width = JsonPrimitive(n)
/** A width that is a share of what the block stands in, 1 to 100: `Style(width = percent(80))`. In a row that scrolls it is a share of what is in sight of it. */
fun percent(n: Int): Width = JsonPrimitive("$n%")
/** How it looks while something is so: a state, or [equals], [atLeast], [minWidth], [maxWidth]. The later one counts. */
fun Block.on(so: Condition, style: Style) = with("states", JsonArray((json["states"] as? JsonArray).orEmpty() + JsonObject(compares(so) + ("style" to said(style)))))
fun Block.on(state: StateName, style: Style) = on(Condition(state = state), style)
/** It is there only while this is so. */
fun Block.show(so: Condition) = with("show", compares(so))
/** What a condition says. One on a value says what that has to be: [equals] with `null` is no comparison. */
private fun compares(so: Condition) = said(so).also { it ->
    val name = it["\$value"]
    require(name == null || listOf("equals", "atLeast", "below").any { with -> (it[with] ?: JsonNull) != JsonNull }) {
        "a condition on $name has nothing to compare it with: equals (not with null), atLeast or below. For \"while nothing is chosen\" let it begin with something, value($name, \"none\"), and say equals($name, \"none\")"
    }
}
/** Pressing it does this: it [post]s, or [put]s a value on the screen. */
fun Block.press(press: Press) = with("press", said(press))
/** Pressing it goes to a screen, `press(to("book", "id" to "emma"))`, or does what an `action` does. */
fun Block.press(said: JsonObject) = with("press", pressing(said))
/** As [press], for one that is held. */
fun Block.hold(press: Press) = with("hold", said(press))
fun Block.hold(said: JsonObject) = with("hold", pressing(said))
/** What is done when a [piece] says that something happened, by the piece's own word for it: `on("found", post(…))`. */
fun Block.on(what: String, press: Press) = on(what, said(press))
fun Block.on(what: String, said: JsonObject) = with("on", JsonObject((json["on"] as? JsonObject).orEmpty() + (what to pressing(said))))
private fun pressing(said: JsonObject) = if ("screen" in said) obj("to" to said) else said["action"] ?: said
/** Somebody can drag it, across (`x`), or up and down (`y`). How far is a number under its name, and let go, it rests at the nearest of its stops.
 *  Nobody is asked while the finger is down: what goes along says so beforehand, with [follow].
 *
 *  ```
 *  row.drag(Drag(x = Dragged(name = "emma", ofSize = true, stops = listOf(Stop(at = 0.0, label = "Keep Emma"), Stop(at = -1.0, label = "Remove Emma")))))
 *      .follow(Follow(translateX = Followed("emma", ofSize = true)))
 *  ``` */
fun Block.drag(drag: Drag) = with("drag", said(drag))
/** What of it goes along with a number on the screen, on every frame: how far something was dragged or scrolled, or what a slider is at. How far
 *  the screen itself was scrolled is `"screen/top"`. How much of the block itself is in sight of the [scroll] that it is in is `"block/sight"`: 0 while
 *  all of it is, up to 1 as it comes in from the right or from below, down to -1 as it goes on the other side. */
fun Block.follow(follow: Follow) = with("follow", said(follow))
/** It is scrolled with the others until it is at the upper edge, or `top` away from it, and stays there. */
fun Block.sticky() = with("sticky", JsonPrimitive(true))
/** What a name on the screen has until somebody changes it. */
fun Block.value(name: String, value: Any?) = with("values", JsonObject((json["values"] as? JsonObject).orEmpty() + (name to json(value))))
/** In so many milliseconds a change of it is seen to happen. */
fun Block.transition(milliseconds: Double) = with("transition", JsonPrimitive(milliseconds))
/** Which one it is among the others beside it. Where more rows come at the top of a list, an app keeps in place what somebody reads there, if the rows have one. */
fun Block.key(key: String) = with("key", JsonPrimitive(key))
/** What it is, and what it is called, for somebody who hears the screen. */
fun Block.role(role: Role) = with("role", JsonPrimitive(role.value))
fun Block.label(label: String) = with("label", JsonPrimitive(label))
/** What is drawn instead where this cannot be: a [piece] that the app has not, or that finds it cannot be on this device. */
fun Block.fallback(block: Block) = with("fallback", block.json)

/** A block for each of these, drawn by another component: [capability] answers `method(things)` with as many blocks, in the same order (see
 *  [drawEach]). It is asked once for all of them. Where it breaks down, or gives none for one of them, that one is [plain], so nobody's screen
 *  is empty because of the looks: `drawnBy("card.ui", "cards", books) { text(it["title"].text) }`. */
fun drawnBy(capability: String, method: String, things: List<JsonElement>, plain: (JsonElement) -> Block): List<Block> {
    val given = if (things.isEmpty()) null else try { appd.call(capability, method, things) as? JsonArray } catch (broken: Exception) {
        appd.log("$method of $capability are drawn plainly: ${broken.message}")
        null
    }
    return things.mapIndexed { n, thing -> (given?.getOrNull(n) as? JsonObject)?.let(::Block) ?: plain(thing) }
}
/** The other side of [drawnBy]: a block for each of the things that somebody asked for, [things] being what they sent. One that cannot be drawn
 *  ([draw] throws) is left to them, and the others are drawn: `"cards" -> drawEach(r.arg(0)) { text(it["title"].text) }`. */
fun drawEach(things: JsonElement?, draw: (JsonElement) -> Block): JsonElement = JsonArray((things as? JsonArray).orEmpty().map { thing ->
    try { draw(thing).json } catch (why: Exception) { appd.log("not drawn: ${why.message}"); JsonNull }
})

/** The value of that name is this. For "while nothing is chosen", let it begin with something and compare with that: `.value("shelf", "none")` on what is
 *  around them, and `equals("shelf", "none")`. A [choice] has that as an option of its own, called "Choose a shelf". Nothing is compared with `null`. */
fun equals(name: String, value: Any?) = Condition(chosen = name, equals = json(value))
/** The value of that name is a number, and this or more. (A text is none, `"7"` neither. What is typed into an input of the kind `number` is one.) */
fun atLeast(name: String, value: Double) = Condition(chosen = name, atLeast = value)
/** The value of that name is a number, and less than this. */
fun below(name: String, value: Double) = Condition(chosen = name, below = value)
/** The panel has this much room, or more. */
fun minWidth(width: Double) = Condition(minWidth = width)
/** The panel has this much room, or less. */
fun maxWidth(width: Double) = Condition(maxWidth = width)

/** What a press sends to a route of the screen's own scope: `post("/loans", obj("book" to "emma", "to" to chosen("to")))`. */
fun post(path: String, body: JsonElement? = null) = send("POST", path, body)
/** As [post], with another method. */
fun send(method: String, path: String, body: JsonElement? = null) = Press(method = method, path = path, body = body)
/** Changes a value on the screen, at once and without asking anybody. */
fun put(name: String, value: Any?) = Press(put = JsonObject(mapOf(name to json(value))))
/** What the screen says when it succeeds, and the address of the screen to go to then; `{name}` is that property of the answer. */
fun Press.done(says: String) = copy(done = says)
fun Press.go(to: String) = copy(go = to)
/** The property of the answer that is the person's new session; "" ends the session. */
fun Press.session(property: String) = copy(session = property)
/** Each press counts, as with a key of a calculator. */
fun Press.each() = copy(each = true)
/** It cannot be pressed now. */
fun Press.disabled(it: Boolean) = copy(disabled = it)
/** Nobody waits for it: it takes long, and nothing on the screens rests on it. */
fun Press.aside() = copy(aside = true)
/** The device asks for its owner first, and says [whatFor]: "To lend this book". Without their yes nothing happens. It protects who left
 *  their device lying open; nothing of it is sent, and it proves nothing to a component. */
fun Press.owner(whatFor: String) = copy(owner = whatFor)
/** Somebody goes to an address outside for it, does something there that only they can do, and what they come back with is sent under the name
 *  [came]: `post("/fees", obj("loan" to "l-7", "came" to chosen("came"))).visiting("{address}", "came")`. Where [to] names something of the answer,
 *  the press is sent first, to hear where (its `at` is where they come back to, for whoever sends them back); and once more when they are back, with `said`,
 *  what stood behind the `?`. An answer without that address is the end of it. Where [to] is an address that is known, they leave at once, and
 *  `{back}` in it is where they come back to. Check what they came back with: they may have changed it. */
fun Press.visiting(to: String, came: String) = copy(visit = Visit(to = to, came = came))
/** The device signs it instead of sending it, once the person said yes to the sentence [agrees], for them to hand to another device: there it is
 *  done in their name, and neither side needs a connection. What was signed stands under the name [into], for a [piece] that hands it over, and is
 *  good for as long as [holds] says ("30s", "10m", "1h" at most; ten minutes where nothing is said). [records] are the person's own that are shown
 *  with it, by their names: "main/loan/l-7". What the other device said to it stands under [came], once this one has read its slip. Where a device
 *  cannot sign, [refusal] of [into] says why. */
fun Press.sign(agrees: String, into: String, holds: String? = null, records: List<String>? = null, came: String? = null) = copy(sign = Sign(agrees = agrees, into = into, holds = holds, records = records, came = came))
/** The sentence somebody said yes to on their own device, on the screen of what they came for ([id] of `appd.presented()`). The device that read it
 *  draws it, and no component is told it. */
fun agreed(id: String) = text(Text(agreed = id))
/** This device's signed word on what it did for somebody who had agreed to it, for a [piece] that hands it to theirs: `piece("code", obj("text" to
 *  slip(who.id)))`. The piece is told nothing for it until that is done. */
fun slip(id: String) = obj("\$slip" to id)

/** What `render` answers: the blocks one below the other, with some room between them. */
fun show(vararg blocks: Block, title: String? = null, head: JsonElement? = null): JsonElement =
    appd.screens.show(listOf(obj("blocks" to listOf((blocks.singleOrNull() ?: column(*blocks).style(Style(gap = 12.0))).json))), title, head)
/** What `render` answers when it was asked for more of a list: what comes after those that are there, and what to go on with, or null where
 *  that was all. */
fun showMore(blocks: List<Block>, more: JsonObject? = null): JsonElement =
    appd.screens.show(listOf(JsonObject(obj("blocks" to blocks.map { it.json }) + listOfNotNull(more?.let { "more" to it }))))
