/**
 * The SDK for components written in Kotlin.
 *
 * A component is one WebAssembly module with one function of its own and five of the host's; what
 * it is asked and what it answers are JSON. This wraps that in ordinary functions, the same ones
 * the Rust and Go SDKs have.
 *
 *     import appd.*
 *
 *     @WasmExport("appd_handle") fun run() = component { r ->
 *         when (r.target) {
 *             "Hello" -> ok(obj("hello" to r.http.param("name")))
 *             else -> unknown(r)
 *         }
 *     }
 *     fun main() {}
 *
 * The clock is the request's: it stands still while a component computes.
 */
package appd

import kotlinx.serialization.ExperimentalSerializationApi
import kotlinx.serialization.json.*
import kotlin.io.encoding.Base64

/** A refusal or a failure: throw it. All of it travels across components, and reaches whoever asked a route: the
 *  status becomes the HTTP status there. `fields` says which parts of what was sent are wrong, and `why` is the
 *  reason as a word ([refuse]). */
class Refused(message: String, val status: Int? = null, val fields: Map<String, String> = emptyMap(), val why: String? = null) : Exception(message) {
    /** Is this the host saying that what was asked for is out of reach: the component runs on a
     *  device or a machine that is cut off, and what it called does not run there? Whoever asked
     *  decides what that means. */
    val offline: Boolean get() = status == 503 && message.orEmpty().startsWith("offline:")
    /** Is this the host saying that a system outside was asked to do something, did not answer, and nobody
     *  knows whether it did it ([outside])? It may be done, so nobody asks again by themselves: whoever
     *  asked is told, and can look. */
    val unknown: Boolean get() = status == 504 && message.orEmpty().startsWith("unknown:")
}

/** Refuse with a status: `refuse(409, "Ada has it")`. It can say more, if its status is one of 400 to 499:
 *  `refuse(422, "That does not work", "due" to "Not before today", why = "too-soon")`.
 *
 *  `at` is which parts of what was sent are wrong, and why, so that an app can show each reason where it belongs.
 *  The names are those in the request's body; for what is inside something, "reader.email" or "copies.0". `why`
 *  is the reason as a word, so that an app can offer something else without reading the text.
 *
 *  Whoever asked is told, a person's app or another component, and a component that does not catch it hands on all of it
 *  ([rename]). In all it is at most 64 KB. */
fun refuse(status: Int, message: String, vararg at: Pair<String, String>, why: String? = null): Nothing = throw Refused(message, status, mapOf(*at), why)

/** What was wrong with one part is said of another. The names in a refusal are those of whoever refused, and the request
 *  in between may call them otherwise: `rename("due" to "until") { call("lending", "extend", id, until) }`. What is inside a part
 *  goes along: with `"reader" to "borrower"`, "reader.email" is "borrower.email". */
inline fun <T> rename(vararg parts: Pair<String, String>, call: () -> T): T = try { call() } catch (e: Refused) { throw e.renamed(parts) }

@PublishedApi
internal fun Refused.renamed(parts: Array<out Pair<String, String>>) = Refused(message.orEmpty(), status, fields.mapKeys { (name, _) ->
    parts.firstOrNull { (part) -> name == part || name.startsWith("$part.") }?.let { (part, to) -> to + name.removePrefix(part) } ?: name
}, why)

/** An error as the host tells it: its status is in front of its words, "[409] Ada has it". */
private fun told(error: JsonElement): Refused {
    val text = error["message"].text
    val status = if (text.length > 6 && text[0] == '[' && text[4] == ']' && text[5] == ' ') text.substring(1, 4).toIntOrNull() else null
    return more(error, if (status == null) text else text.substring(6), status)
}
/** What more it says goes with it. */
private fun more(error: JsonElement, message: String, status: Int?) =
    Refused(message, status, (error["fields"] as? JsonObject).orEmpty().mapValues { it.value.text }, error["why"].takeUnless { it.none }?.text)

/** What a call found, or null when it is not there for whoever asks: it does not exist, they may
 *  not see it, or it does not run here and cannot be reached. Any other failure stays one. */
inline fun <T> found(call: () -> T): T? = try { call() } catch (e: Refused) { if (e.status == 403 || e.status == 404 || e.offline) null else throw e }

// ---- JSON ---------------------------------------------------------------------------------------

/** Anything as JSON: JSON as it is, null, text, a number, a yes or no, and maps and lists of them. */
fun json(value: Any?): JsonElement = when (value) {
    null -> JsonNull
    is JsonElement -> value
    is String -> JsonPrimitive(value)
    is Number -> JsonPrimitive(value)
    is Boolean -> JsonPrimitive(value)
    is Map<*, *> -> JsonObject(value.entries.associate { (key, one) -> key.toString() to json(one) })
    is Iterable<*> -> JsonArray(value.map(::json))
    is Array<*> -> JsonArray(value.map(::json))
    else -> throw Refused("${value::class.simpleName} is not JSON: hand over its parts, or Json.encodeToJsonElement(it)")
}
/** An object: `obj("book" to "emma", "to" to "Ada")`. What is in it is made JSON as by [json]. */
fun obj(vararg of: Pair<String, Any?>): JsonObject = JsonObject(of.associate { (key, one) -> key to json(one) })
/** A list, likewise. */
fun arr(vararg of: Any?): JsonArray = JsonArray(of.map(::json))

/** What is under a name: null in JSON when there is no such thing. */
operator fun JsonElement?.get(key: String): JsonElement = (this as? JsonObject)?.get(key) ?: JsonNull
/** What is at a place in a list: null in JSON when there is no such place. */
operator fun JsonElement?.get(index: Int): JsonElement = (this as? JsonArray)?.getOrNull(index) ?: JsonNull
/** Words as they are, anything else as it is written, and nothing for null. */
val JsonElement?.text: String get() = when (this) { null, JsonNull -> ""; is JsonPrimitive -> content; else -> toString() }
/** A whole number; 0 when it is none. */
val JsonElement?.int: Long get() = (this as? JsonPrimitive)?.longOrNull ?: 0
/** Whether it is `true`. */
val JsonElement?.yes: Boolean get() = (this as? JsonPrimitive)?.booleanOrNull == true
/** What is in a list; nothing when it is none. */
val JsonElement?.list: List<JsonElement> get() = (this as? JsonArray) ?: emptyList()
/** Whether there is nothing: null, here or in JSON. */
val JsonElement?.none: Boolean get() = this == null || this is JsonNull

// ---- what is asked ------------------------------------------------------------------------------

/** What the component is being asked to do. */
class Request internal constructor(raw: JsonElement) {
    /** "call", "activate" or "entity". */
    val kind = raw["kind"].text
    /** For "call" and "activate": which of the component's entrypoints is addressed. */
    val entrypoint = raw["entrypoint"].text
    /** For "entity": the kind of entity, and its id. */
    val entity = raw["entity"].text
    val id = raw["id"].text
    /** Which operation is asked for, and what it is given. */
    val method = raw["method"].text
    val args = raw["args"].list

    /** What is addressed, for a `when`: "activate", "Catalog" for a call to an entrypoint,
     *  "entity:loan" for an operation on an entity. [method] says which operation. */
    val target = when (kind) { "activate" -> "activate"; "entity" -> "entity:$entity"; else -> entrypoint }
    /** One of the arguments; null in JSON when there are not that many. */
    fun arg(index: Int): JsonElement = args.getOrNull(index) ?: JsonNull

    /** For the handler of a route: the HTTP request it received. */
    val http get() = Http(arg(0))
    /** For whoever answers a condition: what is asked. */
    val condition get() = Condition(arg(0))
}

/** The request that a route received. */
class Http internal constructor(raw: JsonElement) {
    /** Its method, and its address under the component's scope. */
    val method = raw["method"].text
    val path = raw["path"].text
    /** What stood in the address where the route has a name: "book" in "/loans/:book". */
    val params = raw["params"]
    /** For a route that ends in "*": what is under its address, part by part. A name may have a "/" in it, so do not take
     *  `param("*")` apart, which is the same in one piece. (A host from before it said this has only that.) */
    val under: List<String> = (raw["under"] as? JsonArray)?.map { it.text } ?: params["*"].text.split('/').filter { it.isNotEmpty() }
    /** What followed the question mark. */
    val query = raw["query"]
    /** What was sent with it, as JSON; null when nothing was. */
    val body = raw["body"]
    /** What the body is, as its `content-type` header said; empty when it did not. */
    val contentType = raw["type"].text
    /** The forms of answer the asker takes, as its `accept` header said; empty when it did not. */
    val accept = raw["accept"].text
    /** Where an answer goes on ([goingOn]) and this is asked again for the rest of it: up to where they were told. Empty the first
     *  time. */
    val follows = raw["follows"].text
    /** One of [params]; empty when the route has no such name. */
    fun param(name: String) = params[name].text

    /** A text that has to be in the body under this name. Whoever leaves it out, or sends something else
     *  there, is refused with 422 and told which it is ([refuse]). (`body["note"].text` is for one that may
     *  be missing: it is empty then.) */
    fun text(name: String): String = said(name).let { if (it is JsonPrimitive && it.isString) it.content else refuse(422, "\"$name\" has to be text", name to "This has to be text") }
    /** The same of a whole number. Whoever typed "three" or "1,000", which is a thousand to one person and one to another, is told how to write it. */
    fun int(name: String): Long = (said(name) as? JsonPrimitive)?.takeUnless { it.isString }?.longOrNull ?: refuse(422, "\"$name\" has to be a whole number", name to "Write a whole number in digits only, like 1000")
    private fun said(name: String): JsonElement = body[name].also { if (it is JsonNull || it is JsonPrimitive && it.content.isEmpty()) refuse(422, "\"$name\" is missing", name to "This is missing") }

    /** Did a browser ask, to show a person a page? Anything else that asks is answered with data. */
    val wantsPage get() = accept.split(',').any { it.substringBefore(';').trim().equals("text/html", ignoreCase = true) }
}

/** A condition this component answers: does it hold for whoever is asking, on the device they ask
 *  from? Another component named it in its manifest (`when`, `embed`), and is not run, or not
 *  embedded, unless this one says yes. */
class Condition internal constructor(raw: JsonElement) {
    /** The name this component provides it under, and the scope it is asked for. */
    val name = raw["condition"].text
    val scope = raw["scope"].text
    /** The session of whoever asks, and their id, as the scope's identity component said it. */
    val session = raw["session"].text.ifEmpty { null }
    val subject = raw["subject"].text.ifEmpty { null }
    /** The device they ask from, if it carries the application. */
    val device = (raw["device"] as? JsonObject)?.let { Device(it["key"].text, it["name"].text.ifEmpty { null }, it["registered"].yes) }
}
/** Its public key (no other device has it), and what the operator called it, if they registered it. */
class Device(val key: String, val name: String?, val registered: Boolean)

/** The answer to a condition. Anything else, a failure included, is a no. */
fun holds(yes: Boolean): JsonElement = JsonPrimitive(yes)

// ---- what is answered ---------------------------------------------------------------------------

/** An answer with a status and a JSON body. */
fun respond(status: Int, body: Any?): JsonElement = obj("status" to status, "body" to body)
/** The same with status 200. */
fun ok(body: Any?) = respond(200, body)
/** And with 201: something is there now that was not. */
fun created(body: Any?) = respond(201, body)
/** A page, for whoever opens this address in a browser (`wantsPage`): something to print, say. It is
 *  shown, and no script in it is run (ADR 94): what draws an application is its web app. */
fun html(page: String): JsonElement = obj("status" to 200, "html" to page)
/** Text of some other kind: a stylesheet, a script, an image drawn as SVG. `keep` says how long a
 *  client may keep it, as a `cache-control` value. */
fun page(kind: String, text: String, keep: String): JsonElement = obj("status" to 200, "type" to kind, "text" to text, "cache" to keep)
/** An answer that goes on: whoever asked stays, and this component is asked the same again, with `follows` in the request, as
 *  soon as something has changed that it went by. What it answers then, which may be nothing (empty), is sent after this. `kind`
 *  is what the text is ("application/json" for lines of JSON), and `follows` up to where they were told, in 4 KB at most. It ends
 *  after half an hour, and when a device loses its connection or has it back: whoever wants more asks again. */
fun goingOn(kind: String, text: String, follows: String): JsonElement = obj("status" to 200, "type" to kind, "text" to text, "follows" to follows)

/** The answer to a request a component has no handler for. */
fun unknown(r: Request): Nothing = refuse(404, "no ${r.kind} ${if (r.kind == "entity") r.entity else r.entrypoint}.${r.method}")

/** Has `handle` answer what the component is asked: the body of its one export, `appd_handle`.
 *  What it returns is made JSON ([json]); returning nothing answers null. */
fun component(handle: (Request) -> Any?) {
    val request = Request(Json.parseToJsonElement(input()))
    val answer = try {
        val said = handle(request)
        obj("ok" to if (said == Unit) null else said)
    } catch (e: Exception) {
        val more = (e as? Refused)?.let { listOfNotNull(it.why?.let { "why" to it }, it.fields.takeIf { it.isNotEmpty() }?.let { "fields" to it }) }.orEmpty()
        obj("error" to obj("message" to (e.message ?: e.toString()), "status" to (e as? Refused)?.status, *more.toTypedArray()))
    }
    output(answer.toString())
}

// ---- what can be asked of the host ----------------------------------------------------------------

/** One request to the host. Every other function here is a wrapper around it. */
fun host(op: String, vararg with: Pair<String, Any?>): JsonElement = read(exchange(obj("op" to op, *with).toString()))
private fun read(answer: String): JsonElement {
    val said = Json.parseToJsonElement(answer)
    if (!said["error"].none) throw told(said["error"])
    return said["ok"]
}

/** Use a capability this component requires: `call("catalog", "copies", "north", "42")`. */
fun call(capability: String, method: String, vararg args: Any?): JsonElement = host("call", "capability" to capability, "method" to method, "args" to args)

/** As [call], for what is only handed on: the answer is not read, so nothing can be looked up in it. Put it where it is to go, `show(unread(…))`,
 *  and it is there as it came. Do so where whoever gets it looks at all of it, as the shell does with what is on a panel. */
@OptIn(ExperimentalSerializationApi::class)
fun unread(capability: String, method: String, vararg args: Any?): JsonElement {
    val answer = exchange(obj("op" to "call", "capability" to capability, "method" to method, "args" to args).toString())
    val said = if (answer.startsWith("{\"ok\":")) answer.substring(6, answer.length - 1) else return read(answer)
    return if (said == "null") JsonNull else JsonUnquotedLiteral(said)
}

/** Ask another entrypoint of this component: itself and nobody else, in the version that is running. For one that puts much
 *  together: what an entrypoint answers is remembered by itself, so where one part has changed, only that part is made again. */
fun own(entrypoint: String, method: String, vararg args: Any?): JsonElement = host("own", "entrypoint" to entrypoint, "method" to method, "args" to args)

/** Operate on a durable entity of a kind this component implements. */
fun entity(kind: String, id: String, method: String, vararg args: Any?): JsonElement = host("entity", "kind" to kind, "id" to id, "method" to method, "args" to args)

/** Something another component registered with a capability. */
class Entry internal constructor(raw: JsonElement) {
    /** What the host knows it by. */
    val ref = raw["ref"].text
    /** The component that registered it. */
    val owner = raw["owner"].text
    /** The operation it was registered with, and the id it was given. */
    val operation = raw["operation"].text
    val id = raw["id"].text
    /** What was said with it. */
    val data = raw["data"]
    /** Whether it named a handler that can be asked, with [invoke]. */
    val callable = raw["callable"].yes
    /** The release of that component which registered it. Where two run side by side, the one that whoever asks is given. */
    val release = Release(raw["release"])
}

/** A release of a component. */
class Release internal constructor(raw: JsonElement) {
    /** The name it is published under, which need not be the one it is installed as. */
    val name = raw["name"].text
    /** Which version of it. */
    val version = raw["version"].text
}

/** What has been registered with a capability this component provides or requires. */
fun entries(capability: String, operation: String): List<Entry> = host("entries", "capability" to capability, "operation" to operation).list.map(::Entry)

/** As [entries], but only those where one property of what was said with them is this: `entriesWhere("desk.ui", "panel", "screen", "book")`.
 *  Where many are registered and few are needed, the others are not even sent. */
fun entriesWhere(capability: String, operation: String, property: String, value: Any?): List<Entry> =
    host("entries", "capability" to capability, "operation" to operation, "where" to property, "is" to value).list.map(::Entry)
        // (An app on somebody's device may be older than this question, and sends them all.)
        .filter { it.data[property] == json(value) }

/** Call the component behind an entry made with a capability this component provides. */
fun invoke(capability: String, entry: Entry, method: String, vararg args: Any?): JsonElement = host("invokeEntry", "capability" to capability, "ref" to entry.ref, "method" to method, "args" to args)

/** Hands on what this component was asked, all of it, to the one behind an entry, as its `method`. What that one says is the answer: return
 *  this as it is. For a component that only decides who answers. */
fun handOn(r: Request, capability: String, entry: Entry, method: String): JsonElement =
    host("invokeEntry", "capability" to capability, "ref" to entry.ref, "method" to method, "args" to r.args)

/** During activation: perform one of a provider's operations. appd records the entry as this
 *  component's and removes it when this component leaves. `handler`: the entrypoint asked about it. */
fun register(capability: String, operation: String, id: String, data: Any?, handler: String? = null) { host("register", "capability" to capability, "operation" to operation, "id" to id, "data" to data, "handler" to handler) }

/** During activation: install another component as a child of this one. Its configuration may name a secret, or a system outside, only as this
 *  component's own does: which there are for a component, the composition says. */
fun install(name: String, artifact: String, config: Any? = obj()) { host("install", "name" to name, "artifact" to artifact, "config" to config) }

/** Record an obligation: while any is held, a component that is being removed keeps serving. */
fun hold(id: String) { host("hold", "id" to id) }
/** What [hold] recorded is done with. */
fun release(id: String) { host("release", "id" to id) }

private var known: JsonElement? = null

/** Who this component is: app, scope, name, entry, artifact and its configuration. An instance only ever runs for one
 *  component, installed once, so this is asked for once. */
fun info(): JsonElement = known ?: host("info").also { known = it }
/** The configuration that the composition gives this component. */
fun config(): JsonElement = info()["config"]
/** The scope this component is installed in. */
fun scope(): String = info()["scope"].text
/** The name this component is installed under: what "$name" in its manifest stands for. */
fun installedAs(): String = info()["name"].text.substringAfterLast('>').substringBefore('~')

/** Who the request being handled is from, as the scope's identity component said where the request
 *  entered; null when nobody is identified. A caller cannot set it, so it is what a component
 *  checks before it shows or changes something that belongs to someone. */
fun subject(): String? = host("subject").text.ifEmpty { null }

/** Someone who is there, and whose own device showed who they are for the request being handled. */
class Presented internal constructor(raw: JsonElement) {
    /** What they agreed to has this id, and is good for one request. */
    val id = raw["id"].text
    /** Their id, and the scope they signed in to. */
    val subject = raw["subject"].text
    val knownIn = raw["scope"].text
    /** The one request they agreed to: its scope, method, path and whole body. */
    val scope = raw["for"]["scope"].text
    val method = raw["for"]["method"].text
    val path = raw["for"]["path"].text
    val body = raw["for"]["body"]
    /** The names of the records their device showed ("{app}/{scope}/{kind}/{id}"). */
    val records = raw["records"].list.map { it.text }
}
/** Who showed who they are for this request; null: nobody did. The host has checked it. What they
 *  may have done to what is whose is for the component to check, against its own records. */
fun presented(): Presented? = host("presented").takeUnless { it.none }?.let(::Presented)

/** When the request is handled, in milliseconds since 1970: the same if it is run again. */
fun now(): Long = host("now").int

/** The same, at the start of its minute. Ask for this where a minute is near enough: what only looks
 *  and asks for the exact time has to run for everybody who looks, and with this at most once a
 *  minute for each thing it is asked. */
fun minute(): Long = host("now", "to" to MINUTE).int.let { it - it % MINUTE }
private const val MINUTE = 60_000L

/** An id that nothing else has: the same if the request is run again. */
fun uuid(): String = host("uuid").text

/** Something this component's manifest says it counts (`counts`) happened, `amount` times. It is
 *  counted once however often the request is run, and not at all if the request comes to nothing.
 *  Only a change is counted, and not from within an entity. */
fun count(name: String, amount: Int = 1) { host("count", "name" to name, "amount" to amount) }

/** Something happened that others are to hear of: `event("loan.returned", loan, obj("book" to book))`.
 *  `kind` is what it was, `key` what it was about: the same for all that happens to one thing. The host
 *  keeps it in the same step in which the change is over: both are there or neither, and it is there
 *  once however often the request is run. Two events may arrive in another order than they happened:
 *  where that matters, let the record count its own changes, and say that number in `data`. Whoever
 *  hears of it is told what is in `data`, and nothing else of this component's. Only in a change, and
 *  not from within an entity. This does not wait for the host: what cannot be told so (no key, or more
 *  than 64 KB) ends the component later. */
fun event(kind: String, key: String, data: Any?) { host("event", "kind" to kind, "key" to key, "data" to data) }

/** Has what is run after a record was changed (`after` of a kind, in the manifest) run once more, so many seconds after it is
 *  over, or sooner if the record is changed before that. Only such a run can ask for it. */
fun again(seconds: Int) { host("again", "seconds" to seconds) }

/** The next number of a sequence this component's manifest names (`sequences`). No number is
 *  handed out twice. */
fun sequence(name: String): Long = host("sequence", "name" to name).int

/** An address with names in it, for the `path` of a button or of a system outside: `address("/authors/:author/books",
 *  "author" to "Ada/Bea")` is "/authors/Ada%2FBea/books", and the route "/authors/:author/books" is told "Ada/Bea". What
 *  "/authors/$author/books" makes of the same is the address of something else.
 *
 *  After a "?" as well: "/books?by=:author". What is only known at the screen is left open: "{id}". There is no address
 *  for something called "", "." or "..": that is refused (422), and so is a name that is not given. */
fun address(path: String, vararg names: Pair<String, String>): String = buildString {
    val given = mapOf(*names)
    var asks = false
    for (piece in path.split(Regex("(?<=[/?=&])"))) {
        val part = piece.trimEnd('/', '?', '=', '&')
        if (part.startsWith(":")) {
            val said = given[part.drop(1)] ?: refuse(422, "\"$path\" needs \"${part.drop(1)}\"")
            if (!asks && said in listOf("", ".", "..")) refuse(422, "there is no address for something called \"$said\"")
            for (b in said.encodeToByteArray()) {
                val c = (b.toInt() and 255).toChar()
                if (c in 'a'..'z' || c in 'A'..'Z' || c in '0'..'9' || c in "-._~{}") append(c)
                else append('%').append("0123456789ABCDEF"[c.code shr 4]).append("0123456789ABCDEF"[c.code and 15])
            }
        } else append(part)
        append(piece.drop(part.length))
        if (piece.endsWith("?")) asks = true
    }
}

/** Ask a system outside, one this application does not run: charge a card, book a parcel. `system`
 *  is a name; where it is, and the key it is asked with, the composition says. If whatever runs
 *  this dies, the same question is asked again under the same name, so it is done once. If the
 *  system does not answer, this component does not hear of it: it is run again later. The answer
 *  is its `status` and `body`.
 *
 *  The code is the same wherever this component runs. Where the origin cannot be reached, or cannot reach
 *  the system itself, a server in a building or a device asks, if it may. Then two errors say what became of
 *  it. [Refused.offline]: it was certainly not asked. [Refused.unknown]: it was, and may have done it, so tell
 *  the person, and do not ask again by yourself. */
fun outside(system: String, path: String, body: Any? = null): JsonElement = host("outside", "system" to system, "path" to path, "body" to body)
/** As [outside], for a question that changes nothing there. If nobody answers, this component is
 *  told so (status 504) and goes on with what it has. So a request that only looks may use it too. */
fun outsideLook(system: String, path: String, body: Any? = null): JsonElement = host("outside", "system" to system, "path" to path, "body" to body, "looks" to true)
/** As [outside], for a system that goes by the method (`GET`, `POST`, `PUT` or `DELETE`) and by the
 *  status it answers with: `outsideHttp("PUT", "registry", "/config/orders", mapOf("compatibility" to "FULL"))`.
 *
 *  Take [outside] where something is to happen once and a refusal is an error, [outsideLook] where a
 *  POST only asks, and this one for everything that speaks of things by their address, as most systems do.
 *
 *  The answer is the `status` and the `body` of whatever the system said, a 404 or a 409 too. `GET`
 *  changes nothing, has no body, and may be used by a request that only looks: if nobody
 *  answers it, this component is told so (504). With the others it is as with [outside]: the same
 *  question is asked again under the same name until it is answered, which 408, 425, 429 and 5xx are
 *  not. So the second `DELETE` may hear a 404, because the first one worked: both mean that it is gone.
 *
 *  What stands in the path is encoded (`/books/War%20and%20Peace`). */
fun outsideHttp(method: String, system: String, path: String, body: Any? = null): JsonElement = host("outside", "method" to method, "system" to system, "path" to path, "body" to body)
/** As [outsideHttp], for a `POST` or a `PUT` that changes nothing there, because the system wants a body
 *  for a question: `outsideHttpLook("POST", "registry", "/compatibility/orders", schema)`.
 *
 *  It is as with `GET`: a request that only looks may use it, it is asked twice at most, and if nobody
 *  answers, this component is told so (504). appd cannot know whether something changes there, and
 *  believes this component. If something does, it happens as often as somebody looks. */
fun outsideHttpLook(method: String, system: String, path: String, body: Any? = null): JsonElement = host("outside", "method" to method, "system" to system, "path" to path, "body" to body, "looks" to true)

/** A connection to a system outside that does not speak HTTP: a database, a broker. It is there for as long as this
 *  component handles its request. */
class Line internal constructor(raw: JsonElement) {
    private val line = raw["line"].int
    /** Where it goes to. */
    val at = raw["at"].text
    /** Whom to sign in as there, if the composition says so, and in which way if it says that too: see [prove]. */
    val user = raw["user"].text.ifEmpty { null }
    val mechanism = raw["mechanism"].text.ifEmpty { null }

    /** Sends these bytes. */
    fun send(bytes: ByteArray) { host("send", "line" to line, "bytes" to Base64.encode(bytes)) }
    /** Waits for so many bytes, no fewer and no more, for some seconds at most. */
    fun read(many: Int): ByteArray = bytes(obj("op" to "read", "line" to line, "many" to many))
    /** Signs in with a system that has both sides prove that they know the password: `by` SCRAM-SHA-256 or
     *  SCRAM-SHA-512. `hands` gives it what is said to it, as it wants to have that, and answers with what it says to
     *  it. The host works out the proof, and this component sees that. */
    fun prove(by: String, hands: (String) -> String) {
        fun proof(said: String) = host("proof", "line" to line, "by" to by, "said" to said)
        val last = proof(hands(proof("")["say"].text))
        if (hands(last["say"].text) != last["expects"].text) refuse(502, "$at does not know the password itself: it is not who it should be")
    }
    /** Has the host tell the system the password itself, where it wants to be told that (PLAIN), over an encrypted
     *  connection only. All that the system hears until then is in the composition (`"says"`, beside `"user"` and
     *  `"password"`): each call sends the next message of it, and the answer to that is this component's to read. It is told
     *  no message, and has no say in any.
     *
     *  Do it before anything else: once this component has sent something on a connection itself, no password is told
     *  there any more, and until the last of these messages is sent it can send nothing. */
    fun password() { host("password", "line" to line) }
}

/** Connect to a system outside that speaks a protocol of its own. Where it is, the composition says
 *  (`"outside": { "<system>": { "tcp": "log-1.example:9092", "tls": true } }`). `at` is empty, or another address that the
 *  system named, as the members of a cluster do of each other: the composition says which are allowed
 *  (`"hosts": ["*.example:9092"]`). It also says who signs in there, where somebody has to (`"user"`, `"password"`): this
 *  component is told the name, and not the password.
 *
 *  What is said there is known to this component only. So a request that only looks may connect too, and is not to
 *  change anything; and what a change says there is said again if the change has to be run again, unless this component
 *  makes sure that it is not. Nobody can connect where the application is cut off: that is refused (`offline`), as when
 *  nobody answers. */
fun connect(system: String, at: String = ""): Line = Line(host("connect", "system" to system, "at" to at))

/** What the host answers with bytes: they come as they are, after a 0, with which no JSON begins. */
private fun bytes(question: JsonObject): ByteArray {
    val answer = exchanged(question.toString())
    if (answer.firstOrNull() == 0.toByte()) return answer.copyOfRange(1, answer.size)
    read(answer.decodeToString())
    throw Refused("the host sent no bytes")
}

/** What to do should the request being handled come to nothing after all: the host calls this
 *  component's `entrypoint`, the last thing promised first, until it is done. Say in `args` what was done by
 *  the name the other side gave it: the ids made here are the same when the request is tried anew. */
fun undo(entrypoint: String, method: String, vararg args: Any?) { host("undo", "entrypoint" to entrypoint, "method" to method, "args" to args) }

/** A tool of a shell's, as its team registered it. One that `acts` changes something: the person
 *  presses it themselves. */
class Tool internal constructor(of: Entry) {
    /** What it is called, for [useTool]. */
    val name = of.id
    /** What it does and when to use it, said to a model. */
    val description = of.data["description"].text
    /** The JSON schema of what it takes. */
    val input = of.data["input"]
    /** It changes something. */
    val acts = of.data["acts"].yes
    /** Whose it is. */
    val team = of.data["team"].text
}
/** What a shell ("desk.ui") offers whoever this request is for, by name. */
fun tools(shell: String): List<Tool> = entries(shell, "tool").map(::Tool).sortedBy { it.name }
/** Use a tool that looks, as the person: what its route answered. A refusal has its status. */
fun useTool(shell: String, name: String, input: Any?): JsonElement {
    val said = host("tool", "shell" to shell, "name" to name, "input" to input)
    val (status, error) = said["status"].int.toInt() to said["body"]["error"]
    if (status >= 400) throw more(error, error["message"].text.ifEmpty { "$name was refused ($status)" }, status)
    return said["body"]
}

/** An assistant that somebody let in (ADR 62 and 109). */
class Assistant internal constructor(raw: JsonElement) {
    /** For [cutOff]. */
    val id = raw["id"].text
    /** What it calls itself. Anybody can call themselves so: who it is, is its [address]. */
    val name = raw["name"].text
    val address = raw["address"].text
    /** The shell whose tools it uses ("desk"). */
    val shell = raw["shell"].text
    /** It may change something with them, and not only look. */
    val acts = raw["acts"].yes
    /** When it was let in, when it came last (to about ten minutes), and when it has to ask again, however
     *  much it is used: in milliseconds since 1970. */
    val since = raw["since"].int
    val used = raw["used"].int
    val ends = raw["ends"].int
}
/** Which assistants whoever this request is for let in, for them to see and to decide about. Only for a component
 *  whose composition hands it that ("assistants": true in its configuration). The origin alone knows: at a device
 *  that is cut off this is a refusal with status 503. */
fun assistants(): List<Assistant> = host("assistants").list.map(::Assistant)
/** One of them is let in no more, from this moment on. False: it was not. */
fun cutOff(id: String): Boolean = host("cutOff", "id" to id).yes

/** Wait, as a slow outside system would make this component wait. */
fun sleep(ms: Long) { host("sleep", "ms" to ms) }
/** A line in the component's log. What is printed goes there too. */
fun log(message: String) { host("log", "message" to message) }

/** An entity's own durable state: only while an "entity" request is handled. What anything else of a
 *  component wants kept, it gives to an entity ([entity]). What cannot be stored or read ends the component
 *  there, caught or not, so it never goes on as if it had been, and whoever called it is told why. */
object state {
    /** What is kept under a key: `state["n"]`. Null in JSON when nothing is. */
    operator fun get(key: String): JsonElement = host("state.get", "key" to key)
    /** Keep a value under a key, in place of what was there: `state["n"] = 1`. */
    operator fun set(key: String, value: Any?) { host("state.put", "key" to key, "value" to value) }
    /** Whether anything is kept under a key. */
    fun has(key: String) = !get(key).none
    /** Keep nothing under a key any more. */
    fun delete(key: String) { host("state.delete", "key" to key) }
    /** What it keeps under every key that begins with `prefix`, in the keys' order. */
    fun list(prefix: String = ""): List<Pair<String, JsonElement>> = host("state.list", "prefix" to prefix).list.map { it["key"].text to it["value"] }
}
