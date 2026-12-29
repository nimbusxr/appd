package us.nimbusxr.appd

import kotlinx.coroutines.channels.Channel
import kotlinx.coroutines.channels.awaitClose
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.buffer
import kotlinx.coroutines.flow.callbackFlow
import kotlinx.coroutines.suspendCancellableCoroutine
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import okhttp3.Call
import okhttp3.Callback
import okhttp3.Headers
import okhttp3.HttpUrl
import okhttp3.HttpUrl.Companion.toHttpUrlOrNull
import okhttp3.MediaType.Companion.toMediaType
import okhttp3.OkHttpClient
import okhttp3.Request
import okhttp3.RequestBody.Companion.toRequestBody
import okhttp3.Response
import okhttp3.WebSocket
import okhttp3.WebSocketListener
import okio.Buffer
import java.io.IOException
import java.security.MessageDigest
import java.util.UUID
import java.util.concurrent.TimeUnit
import kotlin.coroutines.resumeWithException
import kotlin.random.Random
import kotlin.time.Duration
import kotlin.time.Duration.Companion.hours
import kotlin.time.Duration.Companion.milliseconds
import kotlin.time.Duration.Companion.minutes
import kotlin.time.Duration.Companion.seconds
import kotlin.time.TimeSource

/** What only looks: nothing changes by it, so it waits for nothing and has no key. For every host the core says so
 *  (framework/core/src/method.rs, ADR 130); this is for an app that has none in it. */
internal fun onlyLooks(method: String) = method in setOf("GET", "HEAD", "QUERY")

/** What came back. */
internal class Reply(val status: Int, val headers: Headers, val body: JsonElement)

/** How a request leaves this device: the network in an app, and something that stands in for it in the tests. */
internal interface Wire {
    /** Throws an IOException where nobody answered. */
    suspend fun ask(request: Request, within: Duration = 10.seconds): Reply
    /** What is said on a socket, until it breaks. */
    fun hear(request: Request): Flow<JsonElement>
}

internal class Network : Wire {
    private val http = OkHttpClient.Builder().connectTimeout(5, TimeUnit.SECONDS).build()

    override suspend fun ask(request: Request, within: Duration): Reply = suspendCancellableCoroutine { waiting ->
        val call = http.newCall(request).apply { timeout().timeout(within.inWholeMilliseconds, TimeUnit.MILLISECONDS) }
        waiting.invokeOnCancellation { call.cancel() }
        call.enqueue(object : Callback {
            override fun onFailure(call: Call, e: IOException) = waiting.resumeWithException(e)
            // It is read here, and not where the app draws.
            override fun onResponse(call: Call, response: Response) = waiting.resumeWith(runCatching { response.use { Reply(it.code, it.headers, json(it.body?.string() ?: "")) } })
        })
    }

    override fun hear(request: Request): Flow<JsonElement> = callbackFlow {
        val socket = http.newWebSocket(request, object : WebSocketListener() {
            override fun onMessage(webSocket: WebSocket, text: String) { trySend(json(text)) }
            override fun onClosing(webSocket: WebSocket, code: Int, reason: String) { webSocket.close(code, null); close() }
            override fun onFailure(webSocket: WebSocket, t: Throwable, response: Response?) { close() }
        })
        awaitClose { socket.cancel() }
    }.buffer(Channel.UNLIMITED)
}

/** How long things take, so that a test need not take as long. */
internal class Pace(
    /** For how long a change is asked for again while nobody answers. */
    val patience: Duration = 1.minutes,
    /** After so long without an answer, whoever pressed is told that it takes a moment longer; and how that time goes by. */
    val late: Duration = 3.seconds, val goesBy: suspend (Duration) -> Unit = { delay(it) },
    /** The first wait before asking again. The next are longer each time. */
    val wait: Duration = 300.milliseconds,
    /** How often a node is asked what became of what it keeps, and everything where there is nothing to listen to. */
    val look: Duration = 1.seconds, val poll: Duration = 3.seconds,
    /** Several things that change at once are one read of the screen. And whoever is back this soon never left it. */
    val together: Duration = 40.milliseconds,
    /**
     * A screen that led somewhere, and is still shown after this, has something over it only. And one that is not shown this
     * long after the app came back into view was left.
     */
    val stayed: Duration = 1.seconds,
) {
    companion object {
        /**
         * How long to wait before asking again: about this long, and never as long as everybody else who was refused in the
         * same moment, or all of them would be back in the same moment too. `said`: for how many seconds whoever refused
         * wants to be left alone, where that is more than a moment. Then it is no less.
         */
        fun again(wait: Duration, said: String? = null): Duration {
            val least = said?.toDoubleOrNull() ?: 0.0
            return if (least > 1) least.seconds * Random.nextDouble(1.0, 2.0) else wait * Random.nextDouble(0.5, 1.5)
        }
    }
}

/** An application at its address: where it is asked, and what is kept for it here. */
internal class Site(
    /** Where requests go: the origin, or the node this app carries. */
    val base: String,
    /** The scope's own address at the origin, whatever the app talks to; and the shell's name in it. */
    val home: String, val kind: String,
    val node: Node?,
) {
    val shell get() = home + kind
    /** "main": the scope that its screens are of. */
    val scope get() = home.toHttpUrlOrNull()?.pathSegments?.lastOrNull { it.isNotEmpty() }.orEmpty()
    /** "main/desk": what a node calls it. */
    val named get() = "${home.trimEnd('/').substringAfterLast('/')}/$kind"
}

/** An answer of appd's. */
internal class Answer private constructor(
    val status: Int,
    /** What the component said, and the screen, where that was asked for too. */
    val answer: JsonElement, val then: JsonElement,
    /** This device gave it by itself, because the origin could not be reached. */
    val alone: Boolean,
    /** This device has yet to tell the origin of it, under this name. */
    val pending: String?,
) {
    /** Both are in one answer where both were asked for; where it did not come to that, there is only why. */
    private constructor(reply: Reply, both: Boolean) : this(reply.status, if (both) reply.body["answer"] else reply.body, if (both) reply.body["then"] else JsonNull, reply.headers["x-appd-offline"] == "true", reply.headers["x-appd-pending"])
    constructor(reply: Reply, to: Request) : this(reply, listOf("x-then", "x-then-as").any { to.header(it) != null } && reply.body.has("answer") && reply.body.has("then"))
    /** One of several that were asked for together. */
    constructor(one: JsonElement) : this(one["status"].number?.toInt() ?: 0, one["answer"], JsonNull, one["headers"]["x-appd-offline"].text == "true", one["headers"]["x-appd-pending"].text.ifEmpty { null })

    val ok get() = status in 200..299
    /** A node keeps it, and it is not done yet. */
    val kept get() = status == 202 && answer["pending"].isTrue
    /** This device cannot do it alone, and does not keep it. */
    val away get() = status == 503 && answer["error"]["code"].text == "OFFLINE"
}

/**
 * An application, asked as somebody. Another application, or somebody else, is another one of these: what was asked of this
 * one, and what waits to be sent, ends with it.
 */
internal class Talk(val site: Site, val session: String, private val wire: Wire, private val pace: Pace, private val device: Device) {
    sealed interface Heard {
        class Said(val answer: Answer) : Heard
        class Nobody(val said: String? = null) : Heard
    }

    val keys = Keys(site.shell, device)
    /** What was pressed and has no outcome yet, in the order it was pressed in. The first is being sent. */
    val line = mutableListOf<Press>()
    /** What had its turn, and nobody waits for (`aside`): it is being sent while others are. */
    val aside = mutableListOf<Press>()
    /** What only looks: it never waits for a turn. */
    val looking = mutableListOf<Press>()
    /** Whose person is at an address outside: it is sent when they are back. */
    val away = mutableListOf<Press>()
    var working = false
    /** Nobody there takes several in one request: they are sent one by one, until the app is opened again. */
    var apart = false

    /**
     * What goes out now: the first, whose turn it is, and what was pressed after it, up to something that goes by itself or was pressed
     * on another screen.
     */
    fun joined(): List<Press> {
        val first = line.firstOrNull() ?: return emptyList()
        val may = { one: Press -> !one.alone && !one.action["aside"].isTrue && !one.action.has("session") && one.leads == null && one.screen === first.screen }
        if (apart || !may(first)) return listOf(first)
        var much = 0
        return line.take(MOST).takeWhile { one ->
            much += (one.body?.written()?.length ?: 0) + one.action["path"].text.length
            one === first || may(one) && much <= MUCH
        }
    }

    /** These in one request, each as it would be sent by itself. */
    fun together(all: List<Request>, then: String?, watch: String?, presented: String?): Request? {
        val base = site.base.toHttpUrlOrNull()?.toString() ?: return null; val scope = base.trimEnd('/').substringAfterLast('/')
        val asks = all.map { one ->
            // (Letter for letter what it would be by itself: a change is known again by that.)
            val body = one.body?.let { body -> Buffer().also(body::writeTo).readUtf8() }?.ifEmpty { null }
            jsonOf(mapOf("key" to one.header("idempotency-key"), "method" to one.method, "path" to "/" + one.url.toString().removePrefix(base)) + if (body == null) emptyMap() else mapOf("body" to body))
        }
        return request("POST", (base.trimEnd('/').removeSuffix(scope) + "_together").toHttpUrlOrNull(), jsonOf(mapOf("scope" to scope, "asks" to asks)), then, watch, presented, null)
    }

    /** Whether it still counts: not where somebody signed out meanwhile, or another application was opened. */
    fun has(press: Press) = line.firstOrNull() === press || press in aside || press in looking || press in away
    fun over(press: Press) { line -= press; aside -= press; looking -= press; away -= press }

    /**
     * One request, as it is sent; null where a component did not say which. `then`: the address of a screen to have in the same answer. `theirs`:
     * that of whoever is here from this answer on (`Screen.asks`).
     */
    fun request(method: String, path: String, body: JsonElement? = null, then: String? = null, watch: String? = null, presented: String? = null, key: String? = null, theirs: String? = null): Request? =
        request(method, (site.base + path).toHttpUrlOrNull(), body, then, watch, presented, key, theirs)
    private fun request(method: String, address: HttpUrl?, body: JsonElement?, then: String?, watch: String?, presented: String?, key: String?, theirs: String? = null): Request? {
        if (method.isEmpty()) return null
        val request = Request.Builder().url(address ?: return null)
        // A place may come out of a link that anybody wrote: what cannot be sent there is left out.
        fun say(name: String, value: String?) { if (value != null && value.all { it in ' '..'~' }) request.header(name, value) }
        if (site.node != null) Node.say(request)
        say("accept", "application/json")
        if (session.isNotEmpty()) say("authorization", "Bearer $session")
        say("x-watch", watch)
        say("x-then", then)
        say("x-then-as", theirs)
        say("x-appd-presented", presented)
        if (method == "GET") return request.build()
        if (!onlyLooks(method)) say("idempotency-key", key ?: Keys.new())
        return request.method(method, body?.written()?.toRequestBody(JSON) ?: "".toRequestBody(null)).build()
    }

    /**
     * What this person did through the node while the origin could not be reached, and what became of each: nobody else's.
     * null: it cannot say just now, and is asked again.
     */
    suspend fun changes(): List<JsonElement>? {
        val said = try { request("GET", "_changes")?.let { wire.ask(it) } } catch (_: IOException) { null }
        return if (said == null || said.status == 503) null else if (said.status == 200) said.body["changes"].list else emptyList()
    }

    /**
     * Asks, and asks again while whoever holds this is being taken over by another process, or another region: that takes
     * seconds, or half a minute. A read is given up where nobody is there at all; a change (`again`) is not, unless this
     * device knows that it has no connection.
     */
    suspend fun ask(request: Request?, again: Boolean = false): Heard {
        if (request == null) return Heard.Nobody()
        val began = TimeSource.Monotonic.markNow()
        var wait = pace.wait
        while (true) {
            var said: String? = null; var why: String? = null
            try {
                val reply = wire.ask(request)
                // What does not say that it is appd's is no answer (ADR 118): a proxy's page, a hotel's, a firewall's.
                if (reply.headers["x-appd"] != null) {
                    val error = (if (reply.body.has("answer")) reply.body["answer"] else reply.body)["error"]
                    said = reply.headers["retry-after"]
                    why = error["message"].text.ifEmpty { null }
                    if (said == null) {
                        // This device cannot do it alone, and does not keep it.
                        if (reply.status == 503 && error["code"].text == "OFFLINE") return Heard.Nobody(why)
                        return Heard.Said(Answer(reply, request))
                    }
                } else if (!again) return Heard.Nobody()
            } catch (_: IOException) {
                if (!again || device.cut) return Heard.Nobody()
            }
            val pause = Pace.again(wait, said)
            if (began.elapsedNow() + pause > pace.patience) return Heard.Nobody(why)
            delay(pause)
            wait = minOf(wait * 1.6, 2.5.seconds)
        }
    }

    private companion object {
        val JSON = "application/json".toMediaType()
        /** So much goes in one request: this many presses, and this many characters (four times that is what appd takes in, and text may grow on its way). */
        const val MOST = 32
        const val MUCH = 1_000_000
    }
}

/**
 * The key of the last change that was asked for at each address, while it has no answer: of several, where they went in one request,
 * for nobody knows of any of them whether it was done. The same thing asked for again is still that one change, unless something
 * else was asked for there since; also when the app was closed in between: so a key is written down before it is sent.
 */
internal class Keys(shell: String, private val device: Device) {
    /** `what`: which change it is. */
    private class Held(val what: String, val key: String, val at: Long, val written: Boolean)
    private val place = "unanswered:$shell"
    /** By their addresses. That and what each is are fingerprints, because what was sent is nobody's business but the application's. */
    private val held = (json(device[place] ?: "") as? JsonObject).orEmpty().mapValuesTo(mutableMapOf()) { (_, all) ->
        // (One, and no list, is how it was written down before several could go in one request.)
        (if (all is JsonObject) listOf(all) else all.list).map { Held(it["what"].text, it["key"].text, it["at"].number?.toLong() ?: 0, true) }
    }

    /**
     * The key of the change that this is. `each`: it is another one each time. `write`: also for after a restart. `others`: those of
     * what waits with it, which are other changes.
     */
    suspend fun give(method: String, path: String, session: String, body: JsonElement?, each: Boolean, write: Boolean, others: List<String> = emptyList()): String {
        val print = { said: String -> MessageDigest.getInstance("SHA-256").digest(said.toByteArray()).joinToString("") { "%02x".format(it) } }
        val at = print(path); val what = if (each) "" else print(listOf(method, path, session, body?.written() ?: "").joinToString("\n"))
        val young = System.currentTimeMillis() - 12.hours.inWholeMilliseconds
        held.values.removeAll { all -> all.all { it.at < young } }
        val had = held[at].orEmpty()
        if (!each) had.lastOrNull { it.what == what && it.key !in others && it.at >= young }?.let { return it.key }
        val one = Held(what, new(), System.currentTimeMillis(), write)
        held[at] = had.filter { it.key in others } + one
        if (write || had.any { it.written }) { save(); device.written() }
        return one.key
    }

    /**
     * The change with this key has an answer: asked for again, it is another. `kept`: this device has it, and it is still that one.
     * What was asked for before it at the same address is over either way.
     */
    fun over(key: String, kept: Boolean = false) {
        val (at, all) = held.entries.firstOrNull { (_, all) -> all.any { it.key == key } } ?: return
        val left = all.drop(all.indexOfFirst { it.key == key } + if (kept) 0 else 1)
        if (left.size == all.size) return
        if (left.isEmpty()) held -= at else held[at] = left
        if (all.any { it.written }) save()
    }
    fun forget() { held.clear(); save() }

    private fun save() {
        val all = held.mapValues { (_, all) -> all.filter { it.written } }.filterValues { it.isNotEmpty() }
            .mapValues { (_, all) -> JsonArray(all.map { JsonObject(mapOf("what" to JsonPrimitive(it.what), "key" to JsonPrimitive(it.key), "at" to JsonPrimitive(it.at))) }) }
        device[place] = if (all.isEmpty()) null else JsonObject(all).toString()
    }

    companion object { fun new() = UUID.randomUUID().toString().replace("-", "") }
}
