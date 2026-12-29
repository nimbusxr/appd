package us.nimbusxr.appd

import android.app.Activity
import android.util.Log
import kotlinx.coroutines.CoroutineStart
import kotlinx.coroutines.ExperimentalForInheritanceCoroutinesApi
import kotlinx.coroutines.Job
import kotlinx.coroutines.currentCoroutineContext
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.FlowCollector
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.isActive
import kotlinx.coroutines.launch
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.serializer
import java.util.Locale
import kotlin.math.roundToInt
import kotlin.time.Duration.Companion.seconds

/** What stands on a screen by name, as one of its panels calls it: "colour" is its own, and "ink/colour" is `colour` in the panel `ink`. */
interface Names {
    /** The panel's, as its component gave it: what a value that is put on the screen is kept under. */
    val name: String
    fun put(name: String, value: Any?)
    /** What stands there: what this device put there itself, or whatever was put there last. null: nothing. */
    fun given(name: String): JsonElement?
    /**
     * Hear of whatever is put on this screen, by its name with the panel's before it, until what this returns is closed: and first of what
     * other panels have put under a name of this one. (Not of what this device put on it itself, which is `Panel.signed`.)
     */
    fun heeds(changed: (String) -> Unit): AutoCloseable
}

/**
 * One part of a screen: whose it is, where it goes, and the pieces it is made of. It is another one as soon as something in
 * it changes, one of its buttons too, and the same one otherwise: whatever is given one is drawn again for this panel only.
 */
class Panel internal constructor(internal val said: JsonElement, internal val screen: Screen) : Names {
    /** The panel among all the screen's panels: "<scope>/<component>#<its id>". */
    val id = id(said)
    /** Its id as its component gave it: what a value that is put on the screen is kept under. */
    override val name = said["id"].text
    val from = said["from"].text
    val team = said["team"].text
    val slot = said["slot"].text
    val title = said["title"].text
    val version = said["version"].text
    val pieces = said["blocks"].list
    /** Its component could not describe it just now: it is asked again in a moment. */
    val failed = said["failed"].isTrue
    /** It goes to the edge of the screen, whatever room the others have around them (`Screen.View.padding`). */
    val edge = said["edge"].isTrue
    /** Which application it is of, of those that were opened. */
    internal val opened = screen.app.view.value.opened
    /**
     * What this device put on it under these names: what it signed (`"sign"` of a button says where), and what the other device said to it. It
     * is gone when its time is over.
     */
    val signed: Map<String, String> = screen.own.texts("$name/")
    /** For whom it was made (`AppdApp.View.who`). In front of somebody else, nothing on it does anything any more. */
    internal val who = screen.app.view.value.who

    /**
     * What follows in a list of this panel's that said there is more: its component is asked with what it said to go on with, and the
     * pieces it answers are returned, the next `more` among them. null where nobody can be asked now.
     */
    suspend fun more(values: JsonElement): List<JsonElement>? = screen.ask("GET", screen.asking(this, values))?.takeIf { it.ok }?.answer?.list

    /** A button of this panel's, as it is now. */
    fun action(said: JsonElement): Action {
        val now = screen.doing(said, this).now; val some = { text: String -> text.ifEmpty { null } }
        now.button?.let { if (it.json == said && it.panel?.who == who) return it }
        return Action(said["label"].text, some(said["name"].text), some(said["style"].text), now.sending, now.underway, now.outcome, said, this).also { now.button = it }
    }

    /** The same, where a piece was read into a type of the app's own: `panel.action(loan.extend)`. */
    inline fun <reified T : Any> action(said: T): Action = action(jsonOf(said, serializer<T>()))

    /**
     * A piece as a type of the app's own: `panel.read<Loan>(piece["loan"])?.let { LoanView(it) }`. A component may be newer than
     * the app: what does not fit the type costs that one piece, and the log says which and why.
     */
    inline fun <reified T> read(said: JsonElement): T? = try { said.read<T>() } catch (why: RuntimeException) { unread(T::class.java.name, why); null }
    @PublishedApi internal fun unread(type: String, why: Exception) { Log.e("appd", "$name: not a $type: ${why.message}") }

    /**
     * Puts a value on the screen, for a button that asks for it and is not handed it: one in another panel asks for
     * "<this panel>/<name>". null takes it off again. Nothing is drawn anew for it.
     */
    override fun put(name: String, value: Any?) { if (who == screen.app.view.value.who) screen.put(value?.let(::jsonOf), name, this) }
    override fun given(name: String): JsonElement? = screen.given(name, this)
    override fun heeds(changed: (String) -> Unit): AutoCloseable = screen.heeds(this, changed)

    /**
     * Where a view shows at these inputs what was wrong with them (`outcome.fields`), the notice of `app.view` need not say it once
     * more. It says what none of them does, so that nothing of a refusal is lost.
     */
    fun explained(refused: Outcome.Refused, at: Set<String>) {
        val told = screen.app.view.value.notice
        if (refused.fields.isEmpty() || told?.what != Notice.What.Refused || told.said != refused.said.orEmpty()) return
        when (val left = refused.left(at)) { null -> screen.app.told(); refused.said -> {}; else -> screen.app.tell(Notice.What.Refused, left) }
    }

    /** How often its screen was read: what was asked for beside it (`more`) may be another way since the last time. */
    val reads: StateFlow<Int> get() = screen.reads

    // ---- what one device hands another ------------------------------------------------------------
    // With no connection between them: a person's own device signs it, and one of the operator's reads it. What comes back is signed
    // too. Both are checked by the nodes, not here.

    /** What this device knows of something that was handed to it, by the id of what was agreed to. It may be nothing yet: the panel is another one when it is more. */
    fun handed(id: String): Handed = screen.handed(id, this)
    /** Something was read, with a camera or in any other way. True: another device handed it over, and this one reads it. It is for no component. */
    fun takes(text: String): Boolean = Handed.isOne(text).also { if (it) screen.app.scope.launch { screen.app.read(text, screen) } }

    /**
     * What was scanned (or typed in its place) goes where what asked for it says: `{ to }`, to a screen, or
     * `{ method, path, body }`, with that request as `code`.
     */
    fun scanned(code: String, asked: JsonElement) {
        val app = screen.app; val said = code.trim(); val to = asked["to"].place
        when {
            takes(code) -> Unit
            said.isEmpty() -> Unit
            to != null -> app.onGo?.invoke(app.to(to, mapOf("code" to said)))
            asked["path"].text.isEmpty() -> app.tell(Notice.What.Unread)
            else -> action(asked).press(mapOf("code" to said))
        }
    }

    /**
     * Shows who this device's person is, for the one request the offer names: once whoever holds the device has shown it that
     * they are its owner. `reason` is what they are told it is for.
     */
    suspend fun show(offer: JsonElement, reason: String, activity: Activity): Showing? {
        val app = screen.app
        val talk = app.talk
        if (!app.isOwner(reason, app.owner ?: Owner.ask(activity))) return null
        val code = screen.ask("POST", "_present", JsonObject(mapOf("for" to offer["for"], "records" to offer["records"])))
        if (code == null || !code.ok) { if (talk === app.talk) app.tell(Notice.What.Refused, code?.answer?.get("error")?.get("message")?.text ?: ""); return null }
        val minutes = ((code.answer["expires"].number ?: 0.0) - (code.answer["made"].number ?: 0.0)) / 60_000
        return Showing(code.answer["id"].text, offer, this, code.answer["code"].text, minutes.roundToInt())
    }

    /** The last slip given for an offer to show, if there is one. */
    suspend fun slip(offer: JsonElement): JsonElement? =
        screen.ask("GET", "_present")?.takeIf { it.ok }?.answer?.get("presentations")?.list?.firstOrNull { it["for"] == offer["for"] && !it["slip"].isNull }?.get("slip")

    /** The slip to give for what was shown here, once something was done for it. */
    suspend fun slip(shown: String): String = screen.ask("GET", "_shown/$shown")?.takeIf { it.ok }?.answer?.get("slip")?.get("code")?.text.orEmpty()

    override fun toString() = "Panel($id $version)"

    internal companion object { fun id(said: JsonElement) = "${said["from"].text}#${said["id"].text}" }
}

/**
 * What is at a place: the panels that components put there, as they are now.
 *
 *     @Composable fun ScreenView(screen: Screen) {
 *         val now by screen.view.collectAsStateWithLifecycle()
 *         LazyColumn { items(now.panels, { it.id }) { PanelView(it) } }
 *     }
 */
class Screen internal constructor(internal val app: AppdApp, /** Its address under the shell's own, which is "". */ internal val at: String) {
    enum class State {
        /** Nothing is known of it yet. */
        Opening,
        Here,
        /** No screen is at this place. */
        Missing,
        /** It needs a connection, or a part of it does: the panels are those that are here without one. */
        Away,
    }

    data class View(
        val title: String = "", val panels: List<Panel> = emptyList(), val state: State = State.Opening,
        /** How much room its owner wants between its panels, and around all of them. null: whoever draws decides. */
        val gap: Double? = null, val padding: Double? = null,
    )

    private val now = MutableStateFlow(View())

    /**
     * What is on it, as it is now. It is shown for as long as somebody collects this: then it asks what is on it, and hears when
     * something of it changes. What was there before is there at once.
     */
    val view: StateFlow<View> = Shown()

    internal val reads = MutableStateFlow(0)

    /** Where it is. */
    val place: Place get() = if (at.isEmpty()) app.view.value.home else Place(at)

    /** What the origin calls it among those that are shown. */
    internal var name = ""
    /** It is not what it was: it is read again as soon as that can be. */
    internal var stale = false
    /** How often the person has left it; and whether they are on it, as far as is known: it is shown, or was when the app went out of view. */
    internal var visit = 0
        private set
    internal var stays = false
        private set
    private var showing = 0
    private var leaving: Job? = null

    /** The read that is under way, whether another is to follow it, and the last one that counted. */
    private var reading: Job? = null
    private var again = false
    private var last = 0
    /** What failed on the way is asked for again: in a second, then less often, up to every fifteen. */
    private var retrying: Job? = null
    private var tries = 0

    private val doings = mutableMapOf<Doing.Key, Doing>()
    private val values = mutableMapOf<String, JsonElement>()
    /** Of these, what one panel put under a name of another, by that name: it is the other's to begin with, whenever that one is drawn. */
    private val left = mutableSetOf<String>()
    private var heeding = listOf<(String) -> Unit>()
    /** What this device put there itself, by panel and name. */
    internal val own = Own(app.scope) { names -> atOnce { next.panels.filter { panel -> names.any { it.startsWith("${panel.name}/") } }.forEach { touched += it.id } }; names.forEach(::heard) }
    /** What was handed to this device and is spoken of here, by its id, and on which panels; and the buttons here for which another device may have answered something, also before the app was opened again. */
    private val speaks = mutableMapOf<String, MutableSet<String>>()
    private val mayCome = mutableMapOf<Doing.Key, Pair<Panel, JsonElement>>()
    private var hearing: Job? = null
    private val renewals = mutableMapOf<String, Job>()
    /** What a panel follows the device for, and the position last sent to it. */
    internal var following: JsonElement? = null
        private set
    private var sent: Pair<Double, Double>? = null
    private var telling = false

    // ---- one update ---------------------------------------------------------------------------

    private var next = View()
    /** The panels in which a button is another than before. */
    private val touched = mutableSetOf<String>()
    private var changing = 0

    /** Whatever changes in here is one update of what shows it. */
    internal fun <T> atOnce(change: () -> T): T {
        changing += 1
        try { return change() } finally {
            changing -= 1
            if (changing == 0) {
                if (touched.isNotEmpty()) next = next.copy(panels = next.panels.map { if (it.id in touched) Panel(it.said, this) else it })
                touched.clear()
                now.value = next
            }
        }
    }

    // ---- while it is shown ----------------------------------------------------------------------

    @OptIn(ExperimentalForInheritanceCoroutinesApi::class)
    private inner class Shown : StateFlow<View> by now {
        override suspend fun collect(collector: FlowCollector<View>): Nothing {
            app.scope.launch { began() }
            try { now.collect(collector) } finally { app.scope.launch { ended() } }
        }
    }
    internal val shown get() = this in app.shown

    private fun began() {
        showing += 1
        // Several may draw something of it: it is asked for once.
        if (showing > 1) return
        stays = true
        leaving?.cancel()
        app.began(this)
        load()
    }

    private fun ended() {
        showing -= 1
        if (showing > 0) return
        leaving = app.scope.launch {
            // What is drawn anew somewhere else, a moment later, was never gone.
            delay(app.pace.together)
            app.ended(this@Screen)
            retrying?.cancel()
            renew(emptyList())
            // A phone that is turned draws everything anew, and so does an app that comes back: nobody has left then.
            if (!app.device.inView.value) { app.device.inView.first { it }; delay(app.pace.stayed) }
            visit += 1
            stays = false
            app.left(this@Screen)
            atOnce { doings.values.forEach { it.left() } }
        }
    }

    /** Asks what is on it now: for whoever pulls it down, or goes where they are already. */
    suspend fun refresh() {
        load()
        reading?.join()
    }

    /** Somebody else is here now, or nobody: what the one before was shown is not for them. */
    internal fun forget() {
        reading?.cancel()
        retrying?.cancel()
        renew(emptyList())
        reading = null; following = null; sent = null; tries = 0
        values.clear(); left.clear(); speaks.clear(); mayCome.clear()
        atOnce { own.forget(); next = View(); forgetPresses() }
    }
    internal fun forgetPresses() = atOnce { doings.values.forEach { it.forget() } }

    // ---- asking ---------------------------------------------------------------------------------

    /**
     * The address it is asked for at: the shell's own, or one below it. Asked for as data, it is what the screen is made of.
     * What is here of it already is not sent again.
     */
    internal val asks: String get() = asks(next.panels)
    /** The same for whoever is here once somebody has signed in, with the property of the answer that has their session: nothing of it is here yet for them. */
    internal fun asks(session: String): String? = if (session.matches(Regex("[A-Za-z0-9_.-]+"))) "$session ${asks(emptyList())}" else null
    private fun asks(having: List<Panel>): String {
        val here = mutableMapOf<String, String>()
        val has = listOf("shell" to app.view.value.shell.version).filter { (_, version) -> version.isNotEmpty() } + having.map { it.id to it.version }
        if (has.isNotEmpty()) here["have"] = has.joinToString("|") { (name, version) -> "$name=$version" }
        app.position?.let { (lat, lng) -> here["lat"] = "%.6f".format(Locale.ROOT, lat); here["lng"] = "%.6f".format(Locale.ROOT, lng) }
        return jsonOf(here).asking(address)
    }
    private val address: String get() = app.view.value.shell.kind.inAddress.let { if (at.isEmpty()) it else "$it/$at" }
    internal fun asking(panel: Panel, more: JsonElement) = jsonOf(mapOf("panel" to panel.name, "part" to "blocks", "more" to more)).asking(address)

    /** On the screen of what somebody's own node showed, everything is asked on the strength of it. */
    internal val presented: String? get() = Place(at).parts.takeIf { it.size > 1 && it[0] == app.view.value.shell.shown }?.drop(1)?.joinToString("/")

    /** Asks something else from here. null where nobody answered, or somebody else is here by now. */
    internal suspend fun ask(method: String, path: String, body: JsonElement? = null): Answer? {
        val talk = app.talk ?: return null
        val answer = (talk.ask(talk.request(method, path, body, presented = presented)) as? Talk.Heard.Said)?.answer
        if (answer == null || talk !== app.talk) return null
        app.answered(answer, talk, changed = !onlyLooks(method))
        return answer
    }

    /** Asks the shell what the screen is made of now. One read of it at a time: one asked for while it is under way happens right after it. */
    internal fun load() {
        if (reading != null) { again = true; return }
        val job = app.scope.launch(start = CoroutineStart.LAZY) { read() }
        reading = job
        job.start()
    }

    private suspend fun read() {
        do {
            again = false
            val talk = app.talk ?: break
            stale = false
            val read = app.tick(); val presented = presented
            val heard = talk.ask(talk.request("GET", asks, watch = app.noted(this, read), presented = presented))
            if (talk !== app.talk) { again = true; continue }
            // An address no screen is at is answered too, with a screen that has no name.
            if (heard is Talk.Heard.Said) {
                val answer = heard.answer
                app.answered(answer, talk)
                if (answer.ok || answer.status == 404 && !answer.answer["screen"].isNull) {
                    take(answer.answer, read, talk, answer.alone)
                    // It said that somebody else is here now, and it is read for them.
                    if (!currentCoroutineContext().isActive) return
                    // Only now is it known that this is the screen of what a device showed, on whose strength it is asked.
                    if (this.presented != presented) again = true
                    continue
                }
            } else {
                app.unreached()
                if (next.state == State.Opening) atOnce { next = next.copy(state = State.Away) }
            }
            retry()
        } while (again)
        reading = null
    }

    private fun retry() {
        retrying?.cancel()
        if (!shown) return
        val wait = Pace.again(minOf(1 shl minOf(tries, 4), 15).seconds)
        tries += 1
        retrying = app.scope.launch { delay(wait); load() }
    }

    /**
     * The screen as it was at one read. False where that says nothing any more: a later one is here, or it rests on panels
     * that are not. Then it is asked for once more.
     */
    internal fun take(view: JsonElement, read: Int, talk: Talk, alone: Boolean): Boolean {
        if (read <= last || talk !== app.talk) { load(); return false }
        val held = next.panels.associateBy { it.id }; val panels = mutableListOf<Panel>()
        for (said in view["panels"].list) {
            val had = held[Panel.id(said)]
            panels += when {
                !said["same"].isTrue -> if (had?.said == said) had else Panel(said, this)
                // "The same as you have": and if it is not had after all, everything is asked for again.
                else -> had ?: run { atOnce { next = next.copy(panels = emptyList()) }; load(); return false }
            }
        }
        // What is left out because this device is cut off stays if it is on the screen already: it is not gone.
        var without = false
        for (id in view["screen"]["away"].list.map { it.text }) {
            val had = held[id]
            if (had == null) without = true else panels.add(minOf(next.panels.indexOf(had), panels.size), had)
        }
        last = read
        reads.value += 1
        atOnce {
            val state = if (view["screen"]["name"].text.isEmpty()) State.Missing else if (without) State.Away else State.Here
            next = View(view["screen"]["title"].text, panels, state, view["screen"]["gap"].number, view["screen"]["padding"].number)
            doings.values.forEach { it.caughtUp(read) }
        }
        prune()
        speaks.keys.forEach { app.hands.ask(it, this) }
        answers()
        app.hear(view, read, talk, alone)
        // (It said that somebody else is here now: it is read for them.)
        if (talk !== app.talk) return false
        if (panels.any { it.failed }) retry() else { retrying?.cancel(); tries = 0 }
        val pieces = panels.flatMap { it.pieces }; val follows = pieces.firstOrNull { it.has("follow") }?.get("follow")
        if (follows?.get("path") != following?.get("path")) { following = follows; sent = null }
        if (shown) {
            app.locate()
            report()
            renew(pieces.filter { it.has("renew") }.map { it["renew"] })
        }
        return true
    }

    // ---- what is asked for while it is shown ----------------------------------------------------
    // Each address on its own, at once and then as often as its panel says. That something came of it
    // the watch says, as of any change.
    private fun renew(wanted: List<JsonElement>) {
        val now = wanted.associateBy { "${it["method"].text} ${it["path"].text}" }
        for (key in renewals.keys - now.keys) renewals.remove(key)?.cancel()
        for ((key, what) in now) if (key !in renewals) renewals[key] = app.scope.launch {
            while (isActive) {
                ask(what["method"].text, what["path"].text, JsonObject(emptyMap()))
                delay(maxOf(what["every"].number ?: 10.0, 2.0).seconds)
            }
        }
    }

    /** Tells the panel that follows the device where it is. */
    internal fun report() {
        val to = following ?: return; val at = app.position ?: return
        if (!shown || telling || sent == at) return
        telling = true
        app.scope.launch {
            val near = { degrees: Double -> JsonPrimitive(Math.round(degrees * 1e6) / 1e6) }
            val said = try { ask(to["method"].text.ifEmpty { "POST" }, to["path"].text, JsonObject(mapOf("lat" to near(at.first), "lng" to near(at.second)))) } finally { telling = false }
            if (said?.ok != true || following?.get("path") != to["path"]) return@launch
            sent = at
            load()
            report()
        }
    }

    // ---- its buttons, and what is put on it for them ----------------------------------------------

    internal fun doing(action: JsonElement, panel: Panel): Doing = Doing.Key(action, panel).let { key ->
        doings.getOrPut(key) {
            if (!action["sign"]["came"].isNull) { mayCome[key] = panel to action; answers() }
            Doing { atOnce { touched += panel.id } }
        }
    }

    /**
     * Buttons come and go with what is on the screen (an entry of a list has some of its own): those that are gone are let go
     * of, once they are many.
     */
    private fun prune() {
        if (doings.size <= 400) return
        val here = mutableSetOf<Doing.Key>()
        fun look(json: JsonElement, panel: Panel) {
            when (json) {
                is JsonObject -> { if ("path" in json) here += Doing.Key(json, panel); json.values.forEach { look(it, panel) } }
                is JsonArray -> json.forEach { look(it, panel) }
                else -> Unit
            }
        }
        for (panel in next.panels) panel.pieces.forEach { look(it, panel) }
        doings.entries.removeAll { (key, doing) -> doing.now == Doing.Now() && key !in here }
        mayCome.keys.retainAll(here)
    }

    private fun slot(name: String, panel: Panel) = if ("/" in name) name else "${panel.name}/$name"
    internal fun put(value: JsonElement?, name: String, panel: Panel) {
        val at = slot(name, panel)
        if (value == null) values -= at else values[at] = value
        if (at.startsWith("${panel.name}/")) left -= at else left += at
        heard(at)
    }
    internal fun given(name: String, panel: Panel): JsonElement? = slot(name, panel).let { at -> own.text(at)?.let(::JsonPrimitive) ?: values[at] }
    internal fun heeds(panel: Panel, changed: (String) -> Unit): AutoCloseable {
        val begins = "${panel.name}/"
        val one = { at: String -> if (!own.has(at) || !at.startsWith(begins)) changed(at) }
        heeding += one
        left.filter { it.startsWith(begins) }.forEach(one)
        return AutoCloseable { heeding -= one }
    }
    private fun heard(at: String) = heeding.forEach { it(at) }
    /** What a request may take along of what stands under a name: nothing that this device put there itself. */
    internal fun put(name: String, panel: Panel): JsonElement? = slot(name, panel).let { if (own.has(it)) null else values[it] }

    // ---- what this device signed, and was handed --------------------------------------------------

    internal fun signed(panel: Panel, made: JsonElement, into: String, came: String?) =
        own.signed(made["code"].text, made["id"].text, left(made["expires"].number), slot(into, panel), came?.let { slot(it, panel) })
    internal fun handed(id: String, panel: Panel): Handed { speaks.getOrPut(id) { mutableSetOf() } += panel.id; return app.hands.of(id, this) }
    internal fun speaks(id: String) { speaks[id]?.let { panels -> atOnce { touched += panels } } }

    /** What the other device said to something that was signed for one of these buttons, also before the app was opened again. */
    private fun answers() {
        if (!app.view.value.keyed || mayCome.isEmpty() || hearing != null) return
        val who = app.view.value.who
        hearing = app.scope.launch(start = CoroutineStart.LAZY) {
            val said = try { ask("GET", "_present") } finally { hearing = null }
            if (said?.ok != true || who != app.view.value.who) return@launch
            for ((panel, action) in mayCome.values.toList()) {
                val asks = app.purpose(action, if (action["body"].isNull) null else action["body"].filled(emptyMap()) { put(it, panel) })
                val one = said.answer["presentations"].list.firstOrNull { it["for"] == asks && !it["slip"].isNull } ?: continue
                own.came(one["slip"]["says"].text, one["id"].text, slot(action["sign"]["came"].text, panel))
            }
        }.also { it.start() }
    }
}
