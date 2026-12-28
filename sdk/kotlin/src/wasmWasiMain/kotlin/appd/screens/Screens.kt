/**
 * Screens, for components that have a part of one.
 *
 * Which screens an application has, where they are and what is on them is its components' to say. A
 * component describes its part as a list of pieces; it sends no markup and no script. A piece is an
 * object with one key that says what it is: `of("table", …)`. Which pieces there are is between an
 * application's components and whatever draws them: appd has no list of them. What is here is what a
 * person can do with one (an [action], a way [to] somewhere, a value they have [chosen]), and two
 * with nothing to draw, [renew] and [follow].
 */
package appd.screens

import appd.*
import kotlinx.serialization.json.*

/** A piece of any kind: what it is, and what it says. */
fun of(kind: String, says: Any?): JsonObject = obj(kind to says)

/** The piece, or part of one, with more said of it: `item("Middlemarch").with("note" to "due on Friday")`.
 *  What is null is left out. */
fun JsonObject.with(vararg more: Pair<String, Any?>): JsonObject {
    val said = more.filter { it.second != null && it.second != JsonNull }.map { (key, one) -> key to json(one) }
    val inner = values.singleOrNull() as? JsonObject
    return if (inner == null) JsonObject(this + said) else JsonObject(mapOf(keys.single() to JsonObject(inner + said)))
}

/** How much room there is around the parts of a screen: [gap] between two of them, [padding] around all. */
class Room(val gap: Int, val padding: Int)

/** A team's face on one set of screens: which ("desk.ui"), and whose parts these are. */
class Face(private val shell: String, private val team: String) {
    /** During activation: declare a screen this component's manifest claims. `address` is where it
     *  is: "loans", "loan/:id/extend/:days". Its name is that without the parameters. [room] is how much there is around the
     *  parts that are on it, `Room(gap = 24, padding = 16)`: whose the screen is says it for all of them, and a panel leaves none
     *  around itself. */
    fun screen(address: String, title: String, room: Room? = null) = register(shell, "screen", screenName(address),
        obj("at" to address, "title" to title, "team" to team).let { if (room == null) it else it.with("gap" to room.gap, "padding" to room.padding) })

    /** During activation: put a panel on a screen. `id` is its name among this component's; `screen`
     *  the screen's name, or "*" for every one; `entrypoint` the one asked to `render` it; `title`
     *  stands over it; `slot` is where in the screen's layout it is ("announce", "strip", "hero",
     *  "main", "side", "wide", "foot"), and `order` where among the panels there, the lowest first; with
     *  `edge` it goes to the edge of the screen, whatever [Room] the others have around them. With `alike` it is
     *  the same on every screen, and told nothing of the present one ([Asked] has no screen, no id and no params),
     *  so it cannot say anything that holds only there. In return a screen that nobody has opened yet does not wait
     *  for it: appd still knows what it said on another.
     *  `desk.panel("held", screen = "book", entrypoint = "Held", title = "On hold", slot = "side")`. */
    fun panel(id: String, screen: String, entrypoint: String, title: String = "", slot: String = "main", order: Int = 10, edge: Boolean = false, alike: Boolean = false) =
        register(shell, "panel", id, obj("screen" to screen, "slot" to slot, "order" to order, "title" to title, "edge" to edge, "alike" to alike, "team" to team), entrypoint)

    /** During activation: add a way in to the navigation. `id` is its name among this component's;
     *  `label` what it is called; `to` the name of the screen it leads to; `icon` the name of a picture.
     *  Where that screen's address says of what it is, "branch/:branch/loans", the way leads to the one of
     *  what the present screen is of, and is left out on a screen that is of no branch.
     *  With an `entrypoint`, that one is asked for the entry's `badge` each time. With `alike` that is the same on
     *  every screen, and it is told nothing of the present one, as a [panel] is that says so:
     *  `desk.nav("loans", label = "Loans", to = "loans", icon = "book", order = 20)`. */
    fun nav(id: String, label: String, to: String, icon: String = "", order: Int = 10, entrypoint: String? = null, alike: Boolean = false) =
        register(shell, "nav", id, obj("label" to label, "icon" to icon, "to" to to, "order" to order, "alike" to alike, "team" to team), entrypoint)

    /** During activation: offer one of this scope's routes to assistants. `input` is the JSON
     *  schema of what it takes. What `path` leaves open, the route leaves open too: "/loans/{id}"
     *  is for "/loans/:id". A tool that `acts` changes something, and the person is asked. */
    fun tool(name: String, description: String, method: String, path: String, input: Any?, acts: Boolean) =
        register(shell, "tool", name, obj("description" to description, "method" to method, "path" to path, "input" to input, "acts" to acts, "team" to team))
}

/** The name of the screen at an address: the address without its parameters. */
fun screenName(address: String) = address.split('/').filter { it.isNotEmpty() && it[0] != ':' }.joinToString("/")

/** What a panel is asked to render for. */
class Asked(raw: JsonElement) {
    /** The screen's name. */
    val screen = raw["screen"].text
    /** What the screen is of: the first of its parameters. And all of them by name. */
    val id = raw["id"].text
    val params = raw["params"]
    /** The scope the shell is installed in. */
    val scope = raw["scope"].text
    /** Latitude and longitude, when the person's device said where it is. */
    val place = (raw["place"]["lat"] as? JsonPrimitive)?.doubleOrNull?.let { lat -> (raw["place"]["lng"] as? JsonPrimitive)?.doubleOrNull?.let { lat to it } }
    /** Somebody came near the end of a list that has more: what it said to go on with. Else null. */
    val more = raw["more"]
    /** One of [params]; empty when the address did not go that far. */
    fun param(name: String) = params[name].text
}
/** What a panel is asked for, in the request to `render`. */
val Request.asked get() = Asked(arg(0))

/** What `render` answers: the panel's contents, top to bottom. `title`: the screen takes it as its own. `head`: what the screen's page says of itself ([head]). */
fun show(pieces: List<JsonElement>, title: String? = null, head: JsonElement? = null): JsonElement =
    JsonObject(obj("blocks" to pieces) + listOfNotNull(title?.let { "screenTitle" to json(it) }, head?.let { "head" to it }))
/** The same, with the pieces one by one. */
fun show(vararg pieces: JsonElement): JsonElement = show(pieces.toList())
/** What the page of a screen says of itself before any script runs: to a search engine, or to a messenger that shows what is behind
 *  a link somebody sent. Whoever owns the screen says it, with what one of its panels shows: `show(pieces, title, head(description = …))`.
 *  It is asked for nobody in particular, and the same for all. All of it may be left out: a page has its screen's title at least.
 *  `image` is a whole address, one within this scope ("/covers/emma.jpg"), or a name among the application's pictures ("emma.jpg").
 *  `names` and `properties` are anything else that others look for on a page and appd knows nothing of: `"robots" to "noindex"`,
 *  and what is called a property, Open Graph's `"og:type" to "book"`. */
fun head(title: String? = null, description: String? = null, image: String? = null, names: Map<String, String> = emptyMap(), properties: Map<String, String> = emptyMap()): JsonElement {
    val meta = names.map { (name, content) -> obj("name" to name, "content" to content) } + properties.map { (name, content) -> obj("property" to name, "content" to content) }
    return JsonObject(obj("title" to title, "description" to description, "image" to image, "meta" to meta.ifEmpty { null }).filterValues { it != JsonNull })
}
/** What `render` answers when the panel has nothing to say right now: it is left out. */
fun hide(): JsonElement = JsonNull

/** A button. Where a name is in its `path`, make that with [appd.address]: a name may have a "/" in it.
 *  Pressing it sends `body` (null: none) to a route of the screen's own scope, as the
 *  person at the screen. With [with]: `name`, `done` (what the screen says when it succeeds), `go`
 *  (the screen to go to), `style`, `session` (the property of the answer that is their new session),
 *  `each` (true: each press counts, as with a key of a calculator) and `aside` (true: it takes long, and
 *  what is pressed after it does not wait for it; only where nothing on the screens rests on it).
 *
 *  With "GET" it only looks: more rows of a long list, or what fits a word. What `body` asks for goes into the
 *  address instead, the page is handed the route's answer, and nothing on the screen is asked for again. With "QUERY"
 *  it is the same, and `body` stays one: for what is long, or is not to be written down on its way, as an address is. */
fun action(label: String, method: String, path: String, body: Any? = null) = of("action", obj("label" to label, "method" to method, "path" to path)).with("body" to body)
/** In an [action]'s body: what the person chose or typed at the screen under that name. It is `null` while nobody has touched the
 *  field, and `""` once somebody emptied it again: where a field may be left out, take both for nothing. In one for a number, what
 *  is no number is the text as it was typed. */
fun chosen(name: String) = obj("\$value" to name)
/** A button that uses one of the shell's tools as the person at the screen. */
fun offer(label: String, shell: String, tool: String, input: Any?, tell: String) = action(label, "POST", "/_tools/$shell/$tool?tell=$tell", input)

/** Where a link goes, or a button once it is done (`.with("go" to to(…))`): a screen of the same shell by its name, and what
 *  it is of, by the names its owner gave its parameters. That may be called anything, also with a "/" in it; what is only
 *  known at the screen is left open ("{id}"). An address ("book/42") can be given wherever this can. */
fun to(screen: String, vararg with: Pair<String, String>) = obj("screen" to screen, "with" to mapOf(*with))
/** While the panel is shown, `path` is asked at once and then every so many seconds. */
fun renew(path: String, every: Int) = of("renew", obj("method" to "POST", "path" to path, "every" to maxOf(every, 2)))
/** While it is shown, the device says where it is, to `path`; `says` tells the person so. */
fun follow(path: String, says: String) = of("follow", obj("method" to "POST", "path" to path, "says" to says))
