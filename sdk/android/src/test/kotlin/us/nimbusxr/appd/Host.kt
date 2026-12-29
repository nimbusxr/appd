package us.nimbusxr.appd

import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.CoroutineExceptionHandler
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Job
import kotlinx.coroutines.Runnable
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import kotlinx.coroutines.channels.Channel
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.consumeAsFlow
import kotlinx.coroutines.launch
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.coroutines.withTimeout
import kotlinx.coroutines.withTimeoutOrNull
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonObject
import okhttp3.Headers.Companion.toHeaders
import okhttp3.HttpUrl.Companion.toHttpUrl
import okhttp3.Request
import okio.Buffer
import org.junit.Assert.assertEquals
import java.io.IOException
import java.net.URLDecoder
import kotlin.coroutines.ContinuationInterceptor
import kotlin.coroutines.CoroutineContext
import kotlin.time.Duration
import kotlin.time.Duration.Companion.milliseconds
import kotlin.time.Duration.Companion.seconds

/**
 * What stands in for a host: a guest book, and all that can go wrong on the way to it. Like a host it does each change once,
 * by its key.
 */
internal class Host : Wire {
    class Asked(val method: String, val path: String, val body: JsonElement, val key: String, val then: String?, val watch: String?, val session: String?, /** The screen that is to be of whoever the answer lets in, after the property that has their session. */ val theirs: String? = null) {
        /** What whoever asks says that they have. */
        val has get() = "http://host/$path".toHttpUrl().queryParameter("have")?.split("|") ?: emptyList()
    }
    sealed interface Fault {
        data object Silent : Fault
        data object SilentOnceDone : Fault
        data class Stranger(val status: Int) : Fault
        data object Again : Fault
        data object Offline : Fault
        data object Broken : Fault
        data object Unknown : Fault
    }

    // What is in the book, and what was asked for.
    var lines = listOf<String>()
    var letters = ""
    /** What the application is called; and which one it says once that whoever asks has, though they never said so. */
    var brand = "Library"
    var claims: String? = null
    val asked = mutableListOf<Asked>()
    val changes get() = asked.filter { it.method != "GET" }
    /** The screens that were asked for, and what only looks. */
    val reads get() = asked.filter { it.method == "GET" && listOf("found", "_present", "_shown").none(it.path::startsWith) }
    val looks get() = asked.filter { it.path.startsWith("found") }
    private val done = mutableMapOf<String, Pair<Int, JsonElement>>()
    /**
     * What was asked for together, each time: each of these as if it had come by itself, and the screen that came with all of them. An older
     * host knows nothing of it. And how many are done before it says how far it is.
     */
    class Several(val all: List<Asked>, val then: String?)
    val lists = mutableListOf<Several>()
    var older = false
    var most = 32
    /** An older host knows nothing of a screen for whoever its answer lets in. */
    var letsIn = true

    /** What goes wrong with changes, one after another; and with reads, for as long as it is there. */
    var faults = listOf<Fault>()
    var blind: Fault? = null
    /** What is asked for at these addresses waits here until it is let through; and what this says is to wait. */
    var held = setOf<String>()
    var waits: (Asked) -> Boolean = { false }
    /** What waited here when whoever had asked for it did not want to know any more. */
    val given = mutableListOf<Asked>()
    /** Where a fee is paid. */
    var fee = ""
    /** The session that the shell gives to whoever comes with none. */
    var hands: String? = null
    /** A node that is cut off says it. */
    var alone = false
    /** One that it does not know any more; and how often the node was told that whoever used it has left. */
    var over: String? = null
    var left = 0
    /** In how many seconds whoever is to come again may do so. */
    var moment = 1
    /** Whoever wants to know what is there when a change arrives. */
    var arrives: () -> Unit = {}
    /** A node with no connection: a line is kept, a letter is done by itself, and a list says what became of each. */
    var node = false
    var outbox = listOf<Map<String, Any?>>()
    /** What the node answers when it is asked for that list: 503 as often as this says, and then this. */
    var later = 0
    var listing = 200

    /**
     * What the node was to sign, or why it cannot, and for how many milliseconds what it signs is good; what it says that it signed; and whether
     * something was done for what another device handed over.
     */
    val signed = mutableListOf<JsonElement>()
    var cannot: String? = null
    var holds = 600_000L
    private var presented = listOf<Map<String, Any?>>()
    private var slip: JsonElement = JsonNull
    var did = false
    fun answers(id: String, says: String) {
        presented = presented.map { if (it["id"] == id) it + ("slip" to obj("says" to says, "by" to "the desk")) else it }
        slip = obj("consent" to id, "says" to says)
    }
    private fun hands(asks: Asked): Pair<Int, JsonElement>? = when ("${asks.method} ${asks.path}") {
        "GET _present" -> 200 to obj("presentations" to presented)
        "POST _present" -> cannot?.let { 404 to error(it, "code" to "NO_NODE") } ?: run {
            signed += asks.body
            val id = "${signed.size}"; val now = System.currentTimeMillis()
            presented = listOf(mapOf("id" to id, "for" to asks.body["for"], "slip" to null)) + presented
            201 to obj("id" to id, "for" to asks.body["for"], "agrees" to asks.body["agrees"], "made" to now, "expires" to now + holds, "code" to "APPD1:$id")
        }
        "POST _read" -> 201 to if (asks.body["code"].text == "APPD1:SLIP") obj("slip" to slip) else obj("shown" to obj("id" to "7"))
        "GET _shown/7" -> 200 to obj("agrees" to "Strike out Ada in the guest book", "slip" to if (did) obj("code" to "APPD1:DONE") else null)
        else -> null
    }

    // ---- how a request comes in -------------------------------------------------------------------

    override suspend fun ask(request: Request, within: Duration): Reply {
        val url = request.url.toString(); val told = "http://host/_edge/nodes/here"
        if (url == "$told/leave") left += 1
        if (url.startsWith(told)) return reply(200, told(url.removePrefix(told)))
        if (url == "http://host/library/_together") return several(json(Buffer().also(request.body!!::writeTo).readUtf8()), request)
        val path = url.removePrefix("http://host/library/main/"); val at = URLDecoder.decode(path.substringBefore("?"), "UTF-8")
        val body = request.body?.let { body -> json(Buffer().also(body::writeTo).readUtf8()) } ?: JsonNull
        val asks = Asked(request.method, path, body, request.header("idempotency-key") ?: "", request.header("x-then"), request.header("x-watch"), request.header("authorization")?.removePrefix("Bearer "), request.header("x-then-as"))
        asked += asks
        // Everybody's own: of what somebody else did, nothing is said.
        if (path == "_changes") {
            if (later > 0) { later -= 1; return reply(503, error("In a moment", "code" to "ASK_AGAIN")) }
            return reply(listing, obj("changes" to outbox.filter { it["session"] == asks.session }.map { it - "session" - "body" }))
        }
        hands(asks)?.let { (status, said) -> return reply(status, said) }
        // A read says how it was when it was asked for, however long that takes to arrive.
        val seen = if (asks.method != "GET") JsonNull else view(path, asks.has).let { if (hands == null || asks.session != null && asks.session != over) it else JsonObject(it as JsonObject + ("session" to obj("token" to hands))) }
        if (asks.method != "GET") arrives()
        try { while (at in held || waits(asks)) delay(1) } catch (gone: CancellationException) { given += asks; throw gone }
        if (at == "found") return find(if (asks.method == "GET") request.url.queryParameterValues("word").last() ?: "" else asks.body["word"].text).let { (status, said) -> reply(status, said) }
        if (asks.method == "GET") return wrong(blind) ?: reply(200, seen, *(if (alone) arrayOf("x-appd-offline" to "true") else emptyArray()))

        val fault = faults.firstOrNull()
        faults = faults.drop(1)
        if (fault == Fault.SilentOnceDone) { change(asks); throw IOException("lost") }
        wrong(fault)?.let { return it }
        if (node) return keep(asks)
        val (status, said) = change(asks)
        return joined(status, said, asks)
    }

    private suspend fun several(said: JsonElement, request: Request): Reply {
        assertEquals("main", said["scope"].text)
        val then = request.header("x-then")
        val all = said["asks"].list.map { Asked(it["method"].text, it["path"].text.removePrefix("/"), json(it["body"].text), it["key"].text, null, request.header("x-watch"), request.header("authorization")?.removePrefix("Bearer ")) }
        lists += Several(all, then)
        if (older) return reply(404, error("Nothing is there", "code" to "NO_ROUTE"))
        while (all.any { it.path in held || waits(it) }) delay(1)
        val fault = faults.firstOrNull()
        faults = faults.drop(1)
        if (fault == Fault.SilentOnceDone) { all.forEach(::change); throw IOException("lost") }
        if (fault != Fault.Offline) wrong(fault)?.let { return it }
        val answers = mutableListOf<JsonElement>()
        for (one in all.take(most)) {
            asked += one
            val its = if (fault == Fault.Offline && answers.size == 1) wrong(fault)!! else if (node) keep(one) else change(one).let { (status, said) -> reply(status, said) }
            answers += obj("status" to its.status, "headers" to its.headers.toMap(), "answer" to its.body)
            if (its.status == 503) break
        }
        return reply(200, obj("answers" to answers, "then" to then?.let { view(it) }), *(if (node) arrayOf("x-appd-offline" to "true") else emptyArray()))
    }

    private fun wrong(fault: Fault?): Reply? = when (fault) {
        Fault.Silent -> throw IOException("timed out")
        is Fault.Stranger -> Reply(fault.status, mapOf("retry-after" to "1").toHeaders(), JsonNull)
        Fault.Again -> reply(503, error("In a moment", "code" to "ASK_AGAIN"), "retry-after" to "$moment")
        Fault.Offline -> reply(503, error("This needs a connection", "code" to "OFFLINE"))
        Fault.Unknown -> reply(409, error("How far it got is not known", "code" to "HALF_DONE"))
        Fault.Broken -> reply(502, error("It broke down", "code" to "COMPONENT_ERROR"))
        Fault.SilentOnceDone, null -> null
    }
    private fun reply(status: Int, body: JsonElement, vararg headers: Pair<String, String>) = Reply(status, (mapOf("x-appd" to "1") + headers).toHeaders(), body)
    /** With the screen beside it, where that was asked for. */
    private fun joined(status: Int, said: JsonElement, asks: Asked, vararg headers: Pair<String, String>): Reply {
        val theirs = asks.theirs?.split(" ")?.takeIf { (name) -> letsIn && !node && said.has(name) }?.last()
        return reply(status, (theirs ?: asks.then)?.let { obj("status" to status, "answer" to said, "then" to view(it)) } ?: said, *headers)
    }

    // ---- the guest book -----------------------------------------------------------------------------

    private fun change(asks: Asked) = done.getOrPut(asks.key) { act(asks) }
    private fun act(asks: Asked): Pair<Int, JsonElement> = when ("${asks.method} ${asks.path.substringBefore("/")}") {
        "POST lines" -> {
            val name = asks.body["by"]["name"].text
            if (name.length < 2) 422 to error("Nobody is called that", "code" to "REFUSED", "why" to "short", "fields" to obj("by.name" to "At least two letters", "place" to "Not here"))
            else { lines += name; 201 to obj("n" to lines.size, "name" to name) }
        }
        "POST letters" -> { letters += asks.body["letter"].text; 200 to obj("letters" to letters) }
        "POST enter" -> 200 to obj("token" to "ada")
        "POST papers" -> 201 to obj("n" to 7)
        // What it costs is paid at an address outside, if it says one. Whoever was there has paid.
        "POST fees" -> 200 to if (fee.isEmpty() || asks.body["came"].has("said")) obj("paid" to true) else obj("address" to fee)
        "DELETE lines" -> {
            val name = asks.path.removePrefix("lines/")
            if (name !in lines) 404 to error("that line is struck out already") else { lines -= name; 200 to obj() }
        }
        else -> 404 to error("no such thing")
    }
    /** Looks for the lines that have a word in them. */
    private fun find(word: String): Pair<Int, JsonElement> {
        if (word.isEmpty()) return 422 to error("What for?", "fields" to obj("word" to "At least one letter"))
        return lines.filter { word in it }.let { 200 to obj("n" to it.size, "lines" to it) }
    }
    private fun error(message: String, vararg more: Pair<String, Any>) = obj("error" to obj("message" to message, *more))

    private fun view(path: String, has: List<String> = emptyList()): JsonElement {
        val at = path.substringBefore("?").substringAfter("/", "")
        fun panel(id: String, vararg blocks: JsonElement) = obj("from" to "main/guestbook", "id" to id, "slot" to "main", "edge" to (id == "line"), "version" to "$id $lines $letters".hashCode().toString(), "blocks" to blocks)
        val same = claims ?: brand.takeIf { "shell=$it" in has }
        claims = null
        val around = arrayOf(
            "shell" to if (same != null) obj("same" to true, "version" to same) else obj("kind" to "desk", "brand" to brand, "home" to "home", "shown" to "shown", "version" to brand),
            "nav" to listOf(obj("from" to "main/guestbook", "id" to "book", "label" to "Guest book", "to" to "home"), obj("from" to "main/guestbook", "id" to "line", "label" to "Lines", "to" to "line", "badge" to "${lines.size}")),
        )
        if (at == "nowhere") return obj(*around, "screen" to obj("name" to null, "title" to null), "panels" to listOf<Any>())
        if (at.startsWith("line/")) return obj(*around, "screen" to obj("name" to "line", "title" to "Line ${at.drop(5)}", "gap" to 24, "padding" to 0), "panels" to listOf(panel("line", obj("text" to "a line"))))
        return obj(*around, "screen" to obj("name" to "home", "title" to "Guest book"), "panels" to listOf(
            panel("signing", obj("action" to sign), obj("action" to look)), panel("ink", obj("choice" to obj("name" to "colour"))),
            panel("letters", obj("text" to letters)), panel("lines", obj("items" to lines.map { obj("title" to it, "remove" to strike(it)) })),
        ))
    }

    // ---- a node that is cut off -----------------------------------------------------------------------

    private fun keep(asks: Asked): Reply {
        if (asks.method == "DELETE") return reply(503, error("This needs a connection", "code" to "OFFLINE"))
        val (status, said) = if (asks.path == "lines") 202 to obj("pending" to true, "id" to asks.key) else change(asks)
        if (outbox.none { it["id"] == asks.key }) outbox += mapOf("id" to asks.key, "path" to asks.path, "body" to asks.body, "session" to asks.session, "state" to "pending")
        return joined(status, said, asks, "x-appd-pending" to asks.key, "x-appd-offline" to "true")
    }
    /** There is a connection again: everything that waited is sent. */
    fun back() {
        node = false
        outbox = outbox.map {
            if (it["state"] != "pending") return@map it
            val (status, answer) = change(Asked("POST", it["path"] as String, it["body"] as JsonElement, it["id"] as String, null, null, null))
            it + mapOf("state" to if (status < 300) "applied" else "refused", "status" to status, "answer" to answer)
        }
    }
    private fun told(about: String): JsonElement {
        val count = { state: String -> outbox.count { it["state"] == state } }
        return obj("link" to if (node) "down" else "up", "components" to listOf("main/desk 1.0.0"), "outbox" to obj("pending" to count("pending"), "applied" to count("applied"), "refused" to count("refused")))
    }

    // ---- what is said on the socket ---------------------------------------------------------------------

    private var socket = Channel<JsonElement>(Channel.UNLIMITED)
    override fun hear(request: Request): Flow<JsonElement> {
        socket = Channel(Channel.UNLIMITED)
        say(obj("watch" to "w1"))
        return socket.consumeAsFlow()
    }
    fun say(what: JsonElement) { socket.trySend(what) }

    companion object {
        fun button(label: String, method: String, path: String, body: JsonElement? = null, vararg more: Pair<String, Any?>) =
            jsonOf(mapOf("label" to label, "method" to method, "path" to path) + (if (body == null) emptyMap() else mapOf("body" to body)) + more)
        val sign = button("Sign", "POST", "lines", obj("by" to obj("name" to asks("name")), "ink" to asks("ink/colour"), "desk" to "one"), "done" to "Thank you, {name}")
        val look = button("Sign and read it", "POST", "lines", obj("by" to obj("name" to asks("name"))), "go" to "line/{n}")
        fun letter(letter: String) = button(letter, "POST", "letters", obj("letter" to letter), "each" to true)
        val enter = button("Come in", "POST", "enter", obj("pin" to asks("pin")), "session" to "token")
        val leave = button("Go", "POST", "enter", null, "session" to "nobody")
        val search = button("Search", "QUERY", "found?from=1", obj("word" to asks("word")), "done" to "{n} found")
        val find = button("Find", "GET", "found?from=1", obj("word" to asks("word"), "none" to null), "done" to "{n} found")
        fun strike(name: String) = button("Strike out", "DELETE", "lines/$name")
        val long = button("Write to all", "POST", "letters", obj("letter" to "A"), "aside" to true)
    }
}

internal fun obj(vararg entries: Pair<String, Any?>): JsonElement = jsonOf(mapOf(*entries))
internal fun asks(name: String) = obj("\$value" to name)

/** What stands in for Android. What is on its disk outlives the app; what is not there yet goes with it. */
internal class Pocket(private val disk: MutableMap<String, String> = mutableMapOf(), private val safe: MutableMap<String, String> = mutableMapOf()) : Device {
    private val memory = disk.toMutableMap()
    override fun get(name: String) = memory[name]
    override fun set(name: String, value: String?) { if (value == null) memory -= name else memory[name] = value }
    override val names get() = memory.keys.toSet()
    private val secrets = safe.toMutableMap()
    /** Whether the Keystore does what it is asked to. */
    var seals = true
    override fun secret(name: String) = secrets[name]
    override fun secret(name: String, value: String?) { if (value == null) secrets -= name else secrets[name] = value }
    private val writes = Mutex()
    /** One after the other, as a disk does it: whoever asked first is done with it first. */
    override suspend fun written() = writes.withLock { delay(1); disk.clear(); disk += memory; if (seals) { safe.clear(); safe += secrets }; seals }
    /** What is on the disk, which goes into a backup, and what doesn't. */
    val kept: Map<String, String> get() = disk
    val sealed: Map<String, String> get() = safe
    /** The app is killed, and there is another one. */
    fun killed() = Pocket(disk, safe)

    override var development = false
    override var cut = false
    override val inView = MutableStateFlow(true)
    /** The node that the app carries. It takes a moment to start. */
    var carried: Node? = null
    override suspend fun carry(origin: String, app: String, scopes: String, peers: String, named: String): Node? { delay(1); return carried }
    var tell: ((Double, Double) -> Unit)? = null
    override fun locate(tell: (Double, Double) -> Unit) { this.tell = tell }
    override fun still() { tell = null }
}

/** The time that whoever waits for an answer has, which goes by when a test says so. */
internal class Clock {
    private var now = Duration.ZERO
    var asked = 0
        private set
    suspend fun goesBy(time: Duration) { val until = now + time; asked += 1; while (now < until) delay(1) }
    /** And then whoever has something to say has said it. */
    suspend fun passes(time: Duration) { now += time; delay(20) }
}

/**
 * A phone that has the guest book open. What its app keeps outlives the app: `again` is the app killed and opened again.
 * `patience`: for how long it is asked again while nobody answers. Long, unless a test is about giving up: a computer that has
 * much to do stands still for a moment now and then.
 */
internal class Phone(private val main: CoroutineScope, private val node: Boolean = false, private val patience: Duration = 20.seconds, device: Pocket = Pocket()) {
    val host = Host(); val clock = Clock()
    var device = device
        private set
    var app = open()
        private set
    private val shows = mutableListOf<Job>()

    fun again() {
        shows.forEach { it.cancel() }
        device = device.killed()
        app = open()
    }
    private fun open() = AppdApp(host, Pace(patience = patience, goesBy = clock::goesBy, wait = 10.milliseconds, look = 10.milliseconds, poll = 60.seconds, together = 5.milliseconds, stayed = 30.milliseconds), device, main).also { it.begin(site(node), keyed = node) }

    /** Collects a screen's view, as a composable does while it is there. */
    fun draws(screen: Screen, each: (Screen.View) -> Unit = {}): Job = main.launch { screen.view.collect { each(it) } }.also { shows += it }

    suspend fun shows(place: Place = app.view.value.home): Pair<Screen, Job> {
        val screen = app.screen(place); val drawn = draws(screen)
        // Until it is there, and is read once more because by now this device hears of changes.
        until { screen.shown && host.reads.any { it.watch != null } }
        screen.refresh()
        return screen to drawn
    }

    companion object {
        fun site(node: Boolean = false, kind: String = "desk") = "http://host/library/main/".let { Site(it, it, kind, if (node) Node(it, "http://host/_edge/nodes/here") else null) }
    }
}

internal fun Screen.panel(name: String) = view.value.panels.first { it.name == name }
internal fun Screen.action(said: JsonElement, panel: String = "signing") = panel(panel).action(said)
internal val Screen.state get() = view.value.state
internal val Screen.lines get() = view.value.panels.firstOrNull { it.name == "lines" }?.pieces?.get(0)?.get("items")?.list?.map { it["title"].text } ?: emptyList()
internal val Screen.letters get() = view.value.panels.firstOrNull { it.name == "letters" }?.pieces?.get(0)?.get("text")?.text ?: ""

/** Waits until something is so, for a moment that is long for a computer. */
internal suspend fun until(what: () -> Boolean) = withTimeoutOrNull(5.seconds) { while (!what()) delay(1) }

/** As Android's main thread does it: what is started there begins at once, unless something else that was is still at it. */
private class Main(private val loop: CoroutineDispatcher) : CoroutineDispatcher() {
    private val thread = Thread.currentThread()
    override fun isDispatchNeeded(context: CoroutineContext) = Thread.currentThread() !== thread
    override fun dispatch(context: CoroutineContext, block: Runnable) = loop.dispatch(context, block)
}

/** Runs a test where an app runs: on one thread. What never comes fails it. */
internal fun onMain(test: suspend CoroutineScope.() -> Unit) = runBlocking {
    var broke: Throwable? = null
    val main = CoroutineScope(Main(coroutineContext[ContinuationInterceptor] as CoroutineDispatcher) + SupervisorJob() + CoroutineExceptionHandler { _, why -> broke = broke ?: why })
    try { withTimeout(30.seconds) { main.test() } } finally { main.cancel() }
    broke?.let { throw it }
    Unit
}

internal val Phone.waits get() = app.view.value.notice?.what == Notice.What.Waiting
