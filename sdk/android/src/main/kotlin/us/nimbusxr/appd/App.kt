package us.nimbusxr.appd

import android.content.Context
import android.net.Uri
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Deferred
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.async
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import kotlinx.coroutines.withTimeoutOrNull
import kotlinx.coroutines.yield
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.serializer
import okhttp3.HttpUrl
import okhttp3.HttpUrl.Companion.toHttpUrlOrNull
import okhttp3.Request
import java.lang.ref.WeakReference
import kotlin.math.abs
import kotlin.time.Duration
import kotlin.time.Duration.Companion.milliseconds
import kotlin.time.Duration.Companion.seconds

// The appd SDK for Android: what an app needs to be the face of an application. It draws nothing and
// says nothing in words.
//
// The application's components own its addresses and its screens. This asks them what is at an
// address, keeps that as it is now, and sends what a person presses, as them, once. A screen comes
// as panels, and a panel as pieces: an object with one key that says what it is (`{ "table": … }`).
// Which pieces there are is between the application's components and whatever draws them; here
// they are only passed on. What is understood in them is what a person can do:
//
//   an action   { method, path, body?, done?, go?, session?, each?, aside? }   `panel.action(…)`, to press
//   a place     a string, "book/42"                             `it["to"].place`, to open; `app.to(…)` fills in what it leaves open
//   an input    { "$value": name } in an action's body          what is handed over with a press
//   follow      { path }        while shown, where the device is goes to that address
//   renew       { path, every } while shown, that address is asked every so many seconds
//
// The app has the rest: which screens are open and how one gets back, what is typed, and what moves.
//
//   class Library : Application() { val appd by lazy { AppdApp(this) } }
//
//   @Composable fun Library(app: AppdApp) {
//       val view by app.view.collectAsStateWithLifecycle()
//       var places by rememberSaveable(view.opened) { mutableStateOf(emptyList<Place>()) }
//       DisposableEffect(app) { app.onGo = { places += it }; onDispose { app.onGo = null } }
//       BackHandler(places.isNotEmpty()) { places = places.dropLast(1) }
//       ScreenView(app.screen(places.lastOrNull() ?: view.start))
//   }

/** What the shell says of itself: the brand, where pictures are, whether it wants to know where the device is. */
data class Shell(
    val kind: String = "", val brand: String = "",
    /** The application's mark (a picture, as a `data:` address) and its colour, when it gave them. */
    val mark: String = "", val accent: String = "",
    /** Its other colours, and how its letters look, by the words that building blocks have for them; null where it says nothing. */
    val theme: JsonElement = JsonNull,
    val tagline: String = "", val media: String = "", val place: Boolean = false,
    /** The screen everyone signs in on first, where the shell is only for people who have. null where anyone may look around. */
    val signIn: Place? = null,
    /** The screen at the shell's own address, and the one for what somebody's device showed here. */
    internal val home: String = "", internal val shown: String = "",
    /** What the shell calls all of this together. Whoever says that they have it is not sent it again; empty where it says none. */
    internal val version: String = "",
)

/** How the device is doing with the origin. */
data class Link(
    /** The origin cannot be reached, or has yet to hear what was done here without it: this device answers by itself. */
    val down: Boolean = false,
    /** What this device needs to go on by itself is on it: if it is cut off now, these screens still open. */
    val ready: Boolean = false,
    /** How much was done here and is still to be sent; and was sent and could not be applied. */
    val waiting: Int = 0, val unapplied: Int = 0,
)

/** Something to tell the person. `said` is the application's own wording, when it gave one. */
class Notice(val what: What, val said: String) {
    /**
     * `Waiting`: something was pressed three seconds ago, and has no answer yet. It goes with the answer: show it until then,
     * however long that is. The last four: not the address of a screen; this device has no lock; whoever holds it is not its owner; this app has no way to ask for the
     * owner (`AppdApp.owner`).
     */
    enum class What { Done, Refused, Kept, Unreachable, Read, Unread, Waiting, NotAnAddress, Unlocked, NotOwner, Unasked }

    /** Whether something did not happen. */
    val refused: Boolean get() = what !in setOf(What.Done, What.Kept, What.Read, What.Waiting)
}

/** What this device's person is showing someone: the piece that offered it, and the code. */
class Showing internal constructor(val id: String, val offer: JsonElement, val panel: Panel, /** What to hold up for the other device. */ val code: String, val minutes: Int)

/**
 * An application, as this device has it: what its shell says, the ways in, its screens, and what is pressed on them.
 *
 * It knows no component and no business. A panel a team installs is here a moment later, with no release of this app.
 *
 * It is one for as long as the app runs, whichever way up it is held, and is used on the main thread.
 */
class AppdApp internal constructor(private val wire: Wire, internal val pace: Pace, internal val device: Device, internal val scope: CoroutineScope) {
    data class View(
        /** The shell's address: what a browser would open, like https://host/library/main/desk. null until something is opened. */
        val address: String? = null,
        val shell: Shell = Shell(),
        val ways: List<Way> = emptyList(),
        /** What the shell is being just now, when a component says so: "At the desk · …". */
        val mode: String = "",
        val link: Link = Link(),
        /** The last thing to tell the person, for an app that has one place for that. */
        val notice: Notice? = null,
        /** Whether there is a node to show and to read with: the app's own, or the one it was opened through. */
        val keyed: Boolean = false,
        /** Something shown follows where the device is: whoever draws asks the person for it, and calls `placed`. */
        val wantsPlace: Boolean = false,
        /** How many slips were read: what shows them asks again when there is another. */
        val slips: Int = 0,
        /** Another number each time somebody signs in or out: what was typed before was somebody else's, and the app drops it. */
        val who: Int = 0,
        /** Somebody is being asked something, by the app or by the device: nothing comes to lie over that. */
        val asked: Boolean = false,
        /** Another number each time an application is opened: the places somebody was at in the one before are not in this one. */
        val opened: Int = 0,
        internal val below: Place = Place(""), internal val lost: Boolean = false,
    ) {
        /** There is no connection: what is asked reaches nobody but this device. Its node says so, or else that a screen could not be read. */
        val away: Boolean get() = link.down || lost
        /** The top of the application. */
        val home: Place get() = Place(shell.home)
        /** Where the application was opened: at its top, unless the address said more. */
        val start: Place get() = if (below.parts.isEmpty()) home else below
    }

    private val now = MutableStateFlow(View())
    val view: StateFlow<View> = now.asStateFlow()

    /** Where something leads that was done or read here: the app opens that place as it opens others. */
    var onGo: ((Place) -> Unit)? = null

    internal var talk: Talk? = null
        private set
    private var changes: Changes? = null

    /** Those that are shown now, the last one to be so at the end; those that somebody still has; and the last few there were, so that going back to one shows it at once. */
    internal val shown = mutableListOf<Screen>()
    private val screens = mutableMapOf<String, WeakReference<Screen>>()
    private val recent = ArrayDeque<Screen>()
    internal val hands = Hands(this)

    /** Counts what is asked for of screens: of two answers, the one asked for later is how it is. */
    private var clock = 0
    private var heard = 0
    /** What the origin calls this device's watch, while it listens. */
    private var watch = ""
    private var living: Job? = null
    private var pending: Job? = null
    internal var position: Pair<Double, Double>? = null
        private set

    /** The application whose shell is [at] that address, "https://library.example/library/main/desk"; where an app says none, the one it opened last, if there was one. */
    constructor(context: Context, at: String? = null) : this(Network(), Pace(), Android(context.applicationContext), CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate)) {
        (at ?: device["address"])?.let { open(it) }
    }

    init { scope.launch { takeOver() } }

    // ---- which application ----------------------------------------------------------------------

    /**
     * A link goes to a screen of what the app shows already, by its whole address:
     * `appd-screen://open?at=https://host/library/main/desk/book/42`. It may come from anybody,
     * in a message, on a page or from another app, so it says nothing else: not which server is asked,
     * nor as whom. What the app opens first is for the app to say (`open(address)`), or for whoever holds it.
     * The place is the app's to show; null if it is not one here.
     *
     * Where a domain says that its pages are this app's, a link of the web comes in here as well, and is that address itself.
     *
     * In an app that is being developed (built to be debugged) a link opens any shell, which is how a script
     * starts from where it needs to (unless it says &as=released: then it is taken as anywhere else). It
     * may say whose session it is (&session=…), and which port the app's node listens on (&edge=…), for a
     * script that cuts it off. A device of the operator's names the scopes it works for
     * (&scopes=north,main), and is one once they have enrolled it; the name they gave it where
     * there are several (&node=…), and the other devices it can reach with no network in between
     * (&peers=http://…/_mesh/{node},…).
     */
    fun open(link: Uri): Place? = follow(link.toString())
    internal fun follow(link: String): Place? {
        val said = "http://link/?${link.substringAfter('?', "").substringBefore('#')}".toHttpUrlOrNull()
        val web = link.startsWith("https://") || link.startsWith("http://")
        val at = if (web) link else said?.queryParameter("at") ?: ""
        if (web || !device.development || said?.queryParameter("as") == "released") return place(at) ?: run { tell(Notice.What.NotAnAddress); null }
        said?.queryParameter("edge")?.toIntOrNull()?.let { Node.port = it }
        return open(at, said?.queryParameter("session"), said?.queryParameter("scopes"), said?.queryParameter("peers"), said?.queryParameter("node"))
    }

    /** The place at a whole address ("https://host/library/main/desk/book/42"), if it is one of what is open. */
    fun place(address: String): Place? {
        val to = address.trim().toHttpUrlOrNull() ?: return null; val shell = now.value.address?.toHttpUrlOrNull() ?: return null
        val here = parts(shell); val there = parts(to)
        if (to.scheme != shell.scheme || to.host != shell.host || to.port != shell.port || there.take(here.size) != here || there.any { it == "." || it == ".." }) return null
        return if (there.size == here.size) now.value.home else Place.of(there.drop(here.size))
    }
    private fun parts(url: HttpUrl) = Place(url.encodedPath).parts

    /** Opens an application by the address of its shell, or of a screen below it. Returns the place that is. */
    fun open(address: String, session: String? = null, scopes: String? = null, peers: String? = null, node: String? = null): Place? {
        val url = address.trim().toHttpUrlOrNull(); var parts = url?.let(::parts).orEmpty()
        // An address may name a node that is already there ("/@desk-1/library/north/desk"):
        // one the operator enrolled, which this device talks to as it is.
        val at = parts.firstOrNull()?.takeIf { it.startsWith("@") }?.let { parts = parts.drop(1); "$it/" } ?: ""
        if (url == null || parts.size < 3) { tell(Notice.What.NotAnAddress); return null }
        val origin = "${url.scheme}://${url.host}${if (url.port == HttpUrl.defaultPort(url.scheme)) "" else ":${url.port}"}"
        val (app, scoped, kind) = parts
        val home = "$origin/$at$app/$scoped/"
        // Which of the two its node is, a device of the operator's remembers from the link that set it
        // up. The port it listens on is kept too: the others reach it there, so started again, it
        // listens where it did.
        scopes?.let { device["scopes:$home"] = it }
        peers?.let { device["peers:$home"] = it }
        node?.let { device["node:$home"] = it }
        Node.port?.let { device["port:$home"] = it.toString() } ?: run { Node.port = device["port:$home"]?.toIntOrNull() }
        val site = Site(home, home, kind, null)
        device["address"] = site.shell
        session?.let { keep(it, site) }
        begin(site, Place.of(parts.drop(3)), keyed = at.isNotEmpty(), talks = at.isNotEmpty())
        if (at.isEmpty()) {
            val mine = now.value.opened
            scope.launch {
                // The app carries a node of its own for the application, and talks to that: the same
                // requests, answered through the origin while it can be reached, and by the
                // components embedded on this device when it cannot.
                val carried = device.carry(origin, app, device["scopes:$home"] ?: "", device["peers:$home"] ?: "", device["node:$home"] ?: "")
                if (mine != now.value.opened) return@launch
                if (carried != null) now.update { it.copy(keyed = true) }
                talk(Site(carried?.let { "${it.base}$app/$scoped/" } ?: home, home, kind, carried))
            }
        }
        return now.value.start
    }

    /** Shows that one from here on. What waited to be sent to the one before is not sent. `talks`: it can be asked at once. */
    internal fun begin(site: Site, below: Place = Place(""), keyed: Boolean = false, talks: Boolean = true) {
        end()
        now.update { it.copy(address = site.shell, shell = Shell(kind = site.kind), below = below, keyed = keyed) }
        if (talks) talk(site)
    }
    private fun talk(site: Site) {
        talk = Talk(site, device.secret(site.shell) ?: device["session:${site.shell}"] ?: "", wire, pace, device)
        changes = site.node?.let { Changes(it, wire, pace, scope) { talk?.changes() } }
        live()
        shown.toList().forEach { it.load() }
        returned()
    }

    fun close() {
        end()
        device["address"] = null
    }

    private fun end() {
        talk?.let(::stop)
        changes?.forget()
        stopLiving()
        talk = null; changes = null
        now.update { View(who = it.who, slips = it.slips, opened = it.opened + 1) }
        all().forEach { it.forget() }
    }

    private fun keep(session: String, site: Site) {
        device.secret(site.shell, session.ifEmpty { null })
        device["session:${site.shell}"] = null
    }
    /** Earlier versions of this kept a session among the app's settings. It is taken over once, and whoever is signed in stays so. */
    private suspend fun takeOver() {
        val before = device.names.filter { it.startsWith("session:") }
        for (name in before) device.secret(name.removePrefix("session:"), device[name])
        if (before.isNotEmpty() && device.written()) for (name in before) device[name] = null
    }

    /** Asks as somebody else from here on, or as nobody. What the one before had pressed is not sent any more, and what was said to them is gone. */
    private fun become(session: String) {
        val was = talk ?: return
        if (session == was.session) return
        stop(was)
        was.keys.forget()
        changes?.forget()
        all().forEach { it.forgetPresses() }
        hands.forget()
        told()
        keep(session, was.site)
        talk = Talk(was.site, session, wire, pace, device)
    }

    /** Nothing of whoever was here is there any more. The ways in stay, or the app would jump: without what they say of somebody. */
    private fun forget() {
        now.update { it.copy(who = it.who + 1, mode = "", ways = it.ways.map { way -> way.copy(badge = "") }) }
        all().forEach { it.forget() }
    }

    private fun stop(talk: Talk) {
        val all = talk.aside + talk.line + talk.looking + talk.away
        talk.aside.clear(); talk.line.clear(); talk.looking.clear(); talk.away.clear()
        all.forEach { it.giveUp() }
    }

    // ---- its screens ------------------------------------------------------------------------------

    /** The screen at a place: the same object for the same place. */
    fun screen(place: Place): Screen {
        val at = if (place == now.value.home) "" else place.address
        val screen = screens[at]?.get() ?: Screen(this, at)
        if (recent.lastOrNull() !== screen) {
            recent -= screen
            recent += screen
            if (recent.size > 40) recent.removeFirst()
            screens.values.removeAll { it.get() == null }
            screens[at] = WeakReference(screen)
        }
        return screen
    }
    /** More is known of what was agreed to under this id: whatever speaks of it is drawn again. */
    internal fun speaks(id: String) = all().forEach { it.speaks(id) }
    internal fun all() = screens.values.mapNotNull { it.get() }

    /**
     * The place that something leads to which leaves parts of it open, "book/{id}": each is that property of what is given. So a
     * list says once where its rows lead, also those that come later in an answer: `app.to(way, row)`.
     */
    fun to(way: Place, values: Map<String, Any?>): Place = way.filled(jsonOf(values))
    /** The same with a piece, or a `@Serializable` type of the app's own. */
    inline fun <reified T : Any> to(way: Place, values: T): Place = filled(way, jsonOf(values, serializer<T>()))
    @PublishedApi internal fun filled(way: Place, values: JsonElement) = way.filled(values)

    /** Somebody shows a screen, or nobody does any more. While one is shown, this listens for what changes. */
    internal fun began(screen: Screen) {
        if (screen in shown) return
        // What the origin calls it: another name than the others that are shown. The next one shown in its place takes it over.
        val taken = shown.map { it.name }
        screen.name = generateSequence(1) { it + 1 }.map { "s$it" }.first { it !in taken }
        shown += screen
        live()
    }
    internal fun ended(screen: Screen) {
        shown -= screen
        if (shown.isEmpty()) stopLiving()
        locate()
    }
    /** The person has gone on: whoever only wanted to look does not any more. */
    internal fun left(screen: Screen) {
        for (press in talk?.looking.orEmpty().filter { it.screen === screen }) {
            talk?.over(press)
            press.giveUp()
        }
    }
    private fun live() {
        val site = talk?.site ?: return
        if (living == null && shown.isNotEmpty()) living = scope.launch { launch { listen(site) }; launch { poll() } }
    }
    private fun stopLiving() {
        living?.cancel()
        living = null
        watch = ""
    }

    internal fun tick(): Int { clock += 1; return clock }
    /** What reads a screen is noted: this device hears when something of it changes. */
    internal fun noted(screen: Screen, read: Int): String? = if (watch.isEmpty() || !screen.shown) null else "$watch/${screen.name};n=$read"

    /** What a read of a screen says of the application around it. `talk`: as whom it was asked. `alone`: this device said it by itself. */
    internal fun hear(view: JsonElement, read: Int, talk: Talk, alone: Boolean) {
        if (read <= heard) return
        heard = read
        val told = view["shell"]; val nav = view["nav"].list
        val same = told["same"].isTrue
        // (It has become another since this was asked for: the next read says what is here now.)
        if (same && told["version"].text != now.value.shell.version) shown.toList().forEach { it.load() }
        now.update {
            it.copy(
                shell = if (same) it.shell else Shell(told["kind"].text, told["brand"].text, told["mark"].text, told["accent"].text, told["theme"], told["tagline"].text, told["media"].text, told["place"].isTrue, told["signIn"].place, told["home"].text, told["shown"].text, told["version"].text),
                ways = nav.map { way -> Way("${way["from"].text}#${way["id"].text}", way["from"].text, way["team"].text, way["label"].text, way["icon"].text, Place(way["to"].text), way["badge"].text) },
                mode = nav.map { way -> way["mode"].text }.firstOrNull { mode -> mode.isNotEmpty() } ?: "",
            )
        }
        locate()
        // The shell hands out a session only when the request came with none it knows: take it. Was there one, it is over, and so is
        // whatever is here of whoever's that was. But a device that is cut off may only not know whose it is.
        val handed = view["session"]["token"].text
        if (handed.isNotEmpty() && handed != talk.session && (!alone || talk.session.isEmpty())) {
            become(handed)
            if (talk.session.isEmpty()) shown.toList().forEach { it.load() } else {
                forget()
                scope.launch { talk.site.node?.leave(wire); shown.toList().forEach { it.load() } }
            }
        }
    }

    // ---- what is pressed ----------------------------------------------------------------------------

    /** One press after another, for the whole application: a button in one panel may rest on what another did. */
    internal fun press(action: JsonElement, panel: Panel, values: Map<String, JsonElement>): Deferred<Outcome> {
        val talk = talk; val screen = panel.screen
        // The panel may be one of another application, which somebody has just left, or one that was somebody else's: a finger was on it still.
        if (talk == null || panel.opened != now.value.opened || panel.who != now.value.who) return CompletableDeferred(Outcome.Unreachable())
        // What another device handed over is for this one to read, and not for a component.
        (action["body"].asks + values.keys).firstNotNullOfOrNull { name -> (values[name] ?: screen.put(name, panel))?.text?.takeIf(Handed::isOne) }?.let { text ->
            return scope.async { read(text, screen); Outcome.Done() }
        }
        val signs = !action["sign"].isNull; val looks = signs || onlyLooks(action["method"].text); val leads = if (looks) null else Visit.of(action["visit"])
        // Nothing is sent for what cannot be done here to its end.
        if (leads != null && visits == null) { tell(Notice.What.Unasked); return CompletableDeferred(unvisited) }
        // (What somebody came back with only the device says.)
        val given = if (leads == null) values else values - leads.came
        val body = if (action.has("body") || given.isNotEmpty()) action["body"].filled(given) { if (it == leads?.came) jsonOf(mapOf("\$value" to it)) else screen.put(it, panel) } else null
        val doing = screen.doing(action, panel)
        // Pressed again meanwhile it is still that one change, which is what somebody means who pays and is impatient. With
        // something else pressed there since it is another: small, large, and small again ends with small.
        val before = (if (looks) talk.looking else talk.away + talk.aside + talk.line).lastOrNull { it.action["path"] == action["path"] }
        val same = before?.takeIf { !action["each"].isTrue && it.doing === doing && it.body == body }
        val known = leads != null && !leads.asksFirst
        val press = same ?: screen.atOnce { Press(action, body, doing, panel, leads, visits?.back.orEmpty()).also { (if (looks) talk.looking else if (known) talk.away else talk.line) += it } }
        // (What is signed is done here, once the person has agreed.)
        if (same == null && !signs) slows(press)
        if (same != null) Unit
        else if (looks) press.looks = scope.launch { if (signs) sign(press, talk) else look(press, talk) }
        else if (known) leaves(press, leads.leads(visits!!.back), talk)
        else works(talk)
        // One for each: whoever does not want to wait any more takes nothing from the others.
        return scope.async { press.outcome.await() }
    }

    private fun works(talk: Talk) {
        if (talk.working) return
        talk.working = true
        scope.launch { work(talk) }
    }

    /** Whoever pressed it goes to an address outside. When they are back it is sent, with what they came back with. */
    private fun leaves(press: Press, way: Visit.Leads, talk: Talk) {
        talk.over(press)
        talk.away += press
        rests(press)
        val no = { what: Notice.What?, outcome: Outcome -> talk.over(press); press.end(outcome); if (what != null) tell(what) }
        val visits = visits
        if (visits == null || way !is Visit.Leads.To) return no(Notice.What.Refused, unvisited)
        // From where there is no connection nobody is sent into nothing, away from what they have here.
        if (now.value.away || device.cut) return no(Notice.What.Unreachable, Outcome.Unreachable())
        val note = "visit:${talk.site.shell}"
        device.secret(note, jsonOf(mapOf("at" to System.currentTimeMillis(), "whose" to talk.session.takeLast(8), "place" to press.screen.at, "from" to press.panel.from, "panel" to press.panel.name, "action" to press.action, "body" to press.body)).toString())
        scope.launch {
            val at = visits.open(way.address)
            device.secret(note, null)
            if (!talk.has(press)) return@launch
            val came = at?.let { Visit.brought(it, visits.back) } ?: return@launch no(null, unvisited)
            talk.over(press)
            comes(press, came, talk)
        }
    }
    private fun comes(press: Press, came: JsonElement, talk: Talk) {
        press.came = came; press.went = true; press.key = null
        slows(press)
        talk.line += press
        works(talk)
    }
    /** Somebody is back whose app was ended meanwhile: what they had pressed is sent now, on the screen where they had pressed it. */
    private fun returned() {
        val talk = talk ?: return; val visits = visits ?: return; val name = "visit:${talk.site.shell}"
        val note = json(device.secret(name) ?: return)
        // (Nobody was ended: they are there still.)
        if (talk.away.isNotEmpty()) return
        device.secret(name, null)
        val came = visits.came()?.let { Visit.brought(it, visits.back) }
        if (came == null || note["whose"].text != talk.session.takeLast(8) || System.currentTimeMillis() - (note["at"].number ?: 0.0) > Visit.AWAY) return
        scope.launch {
            val screen = screen(Place(note["place"].text))
            if (!drawn(screen)) { onGo?.invoke(screen.place); drawn(screen) }
            if (talk !== this@AppdApp.talk) return@launch
            val panel = Panel(jsonOf(mapOf("from" to note["from"], "id" to note["panel"])), screen); val action = note["action"]
            comes(screen.atOnce { Press(action, note["body"].takeIf { !it.isNull }, screen.doing(action, panel), panel, Visit.of(action["visit"]), visits.back) }, came, talk)
        }
    }
    private suspend fun drawn(screen: Screen) = withTimeoutOrNull(2.seconds) { while (!screen.stays) delay(pace.together) } != null

    /** What somebody waits for and was told so. */
    private val late = mutableSetOf<Press>()
    /**
     * Whoever pressed it is told if it takes longer than a moment: from when they pressed it, or are back from outside, whatever it waits for.
     * Where this device knows that it has no connection it says so, which is more. (Nobody waits for what is done aside.)
     */
    private fun slows(press: Press) {
        if (press.action["aside"].isTrue) return
        press.late = scope.launch {
            pace.goesBy(pace.late)
            if (now.value.away || press.outcome.isCompleted) return@launch
            late += press
            tell(Notice.What.Waiting)
        }
        press.outcome.invokeOnCompletion { rests(press) }
    }
    /** Nobody waits for it now. */
    private fun rests(press: Press) {
        press.late?.cancel()
        if (late.remove(press) && late.isEmpty() && now.value.notice?.what == Notice.What.Waiting) told()
    }
    /** This device knows of no connection now, and says so: that takes the place of what was said to whoever waits, and stays the last of the two. */
    private fun cutOff() {
        talk?.let { it.line + it.aside + it.looking }.orEmpty().forEach { it.late?.cancel() }
        late.clear()
        if (now.value.notice?.what == Notice.What.Waiting) told()
    }

    /** One that only looks changes nothing: it waits for nobody, nobody waits for it, and no screen is another for it. */
    private suspend fun look(press: Press, talk: Talk) {
        val action = press.action; val method = action["method"].text; val path = action["path"].text; val presented = press.screen.presented
        val request = if (method == "GET") talk.request(method, (press.body ?: JsonNull).asking(path), presented = presented)
            else talk.request(method, path, press.body ?: JsonObject(emptyMap()), presented = presented)
        val heard = talk.ask(request, again = true)
        if (!talk.has(press)) return
        if (heard !is Talk.Heard.Said) return unanswered(talk, press, (heard as Talk.Heard.Nobody).said, alone = true)
        talk.over(press)
        answered(heard.answer, talk)
        val outcome = outcome(action, heard.answer.status, heard.answer.answer); val there = press.there
        press.end(outcome)
        tell(outcome)
        if (there) (outcome as? Outcome.Done)?.go?.let { onGo?.invoke(it) }
    }

    private suspend fun work(talk: Talk) {
        // What is pressed in the same moment is in line behind it then.
        yield()
        while (true) {
            val next = talk.line.firstOrNull() ?: break
            // Nothing rests on what is done aside, which its component says: nobody waits until it is.
            if (next.action["aside"].isTrue && !next.action.has("session")) {
                talk.over(next)
                talk.aside += next
                scope.launch {
                    send(next, talk, aside = true)
                    // The screens are asked for again when it is over, and once no other waits.
                    shown.forEach { it.stale = true }
                    catchUp()
                }
                // It goes first all the same.
                yield()
            } else {
                val all = talk.joined()
                if (all.size > 1) send(all, talk) else send(next, talk)
            }
        }
        talk.working = false
        catchUp()
    }

    /** Sends what waits, in one request (framework/core/src/together.rs, ADR 141): appd does one after the other, and says of each what came of it. */
    private suspend fun send(all: List<Press>, talk: Talk) {
        val first = all[0]
        for (one in all) { key(one, talk); if (!talk.has(first)) return }
        val from = first.screen.takeIf { it.shown } ?: shown.lastOrNull(); val read = tick()
        val on = from?.takeIf { all.size == talk.line.size && all.last().action["go"].text.isEmpty() }
        val asks = all.mapNotNull { talk.request(it.action["method"].text, it.action["path"].text, it.body, presented = it.screen.presented, key = it.key) }
        // (A component that did not say what to ask for: whoever pressed that hears so by itself.)
        if (asks.size < all.size) return all.forEach { it.alone = true }
        val request = talk.together(asks, on?.asks, on?.let { noted(it, read) }, first.screen.presented)
        val heard = talk.ask(request, again = true)
        if (!talk.has(first)) return
        if (heard !is Talk.Heard.Said) return unanswered(talk, first, (heard as Talk.Heard.Nobody).said, alone = false)
        val answers = heard.answer.answer["answers"] as? JsonArray
        if (answers == null) {
            // Nobody there takes several at once, or not these: nothing of it was done, and each goes by itself.
            all.forEach { it.alone = true }
            // (An appd that knows nothing of it takes it for an address where nothing is.)
            if (heard.answer.status == 404) talk.apart = true
            return
        }
        answered(heard.answer, talk, changed = true)
        // The screen shows what came of all of them. What has no answer was not begun, and goes in the next request.
        val done = all.zip(answers.map(::Answer)); val then = heard.answer.answer["then"]
        val go = done.any { (one, its) -> its.ok && one.there && onGo != null && one.action["go"].text.isNotEmpty() }
        (on ?: first.screen).atOnce {
            val seen = !then.isNull && !go && on?.take(then, read, talk, heard.answer.alone) == true
            for ((at, one) in done.withIndex()) {
                val (press, its) = one
                if (!talk.has(press)) return@atOnce
                if (its.away) return@atOnce unanswered(talk, press, its.answer["error"]["message"].text.ifEmpty { null }, alone = false)
                came(press, its, asks[at], talk, null, read, seen = seen && on === press.screen)
            }
            if (!seen && !go) on?.load()
        }
    }

    /**
     * The key of a press, which it keeps from now on. Each press of a key on the screen is another change. What starts a session may
     * hold a password: no trace of it is written down.
     */
    private suspend fun key(press: Press, talk: Talk, body: JsonElement? = press.sends): String {
        val action = press.action; val each = action["each"].isTrue
        return press.key ?: talk.keys.give(action["method"].text, action["path"].text, talk.session, body, each, write = !action.has("session") && !each, others = talk.line.mapNotNull { it.key }).also { press.key = it }
    }

    /** Sends one and says what came of it: to whoever waits, at the button, and in the notice. */
    private suspend fun send(press: Press, talk: Talk, aside: Boolean = false) {
        val action = press.action; val method = action["method"].text; val path = action["path"].text; val sessions = action.has("session")
        // A request that starts or ends a session says which session it replaces.
        val body = if (sessions) (press.sends ?: JsonNull).filled(mapOf("session" to JsonPrimitive(talk.session))) { null } else press.sends
        // Whoever is led somewhere else by the answer comes back first.
        val asks = press.leads != null && !press.went
        val key = key(press, talk, body)
        if (!talk.has(press)) return
        // The screen as it is afterwards comes with the answer; if others wait behind it, the last one of them brings it.
        // One that leads somewhere else has no use for it; and what is done aside may be older than what others brought.
        // Where the answer says who somebody is from now on, it is theirs.
        val last = !aside && talk.line.size == 1; val from = press.screen.takeIf { it.shown } ?: shown.lastOrNull()
        val on = from?.takeIf { last && !asks && action["go"].text.isEmpty() }; val read = tick()
        val theirs = if (sessions) on?.asks(action["session"].text) else null
        val request = talk.request(method, path, body, on?.asks.takeIf { !sessions }, on?.takeIf { !sessions || theirs != null }?.let { noted(it, read) }, press.screen.presented, key, theirs)
        val heard = talk.ask(request, again = true)
        // It was ended meanwhile: somebody signed out, or another application was opened.
        if (!talk.has(press)) return
        if (heard !is Talk.Heard.Said) return unanswered(talk, press, (heard as Talk.Heard.Nobody).said, alone = aside)
        val answer = heard.answer
        answered(answer, talk, changed = true)
        val way = if (asks && answer.ok && !answer.kept) press.leads!!.leads(press.came["at"].text, answer.answer) else Visit.Leads.Nowhere
        if (way != Visit.Leads.Nowhere) { talk.keys.over(key); return leaves(press, way, talk) }
        if (!sessions || !answer.ok || answer.kept) return came(press, answer, request, talk, from?.takeIf { last }, read)
        talk.keys.over(key)
        val outcome = outcome(action, answer.status, answer.answer)
        val named = action["session"].text; val next = if (named.isEmpty()) "" else answer.answer[named].text
        if (talk.session.isNotEmpty() && next != talk.session) talk.site.node?.leave(wire)
        if (!talk.has(press)) return
        talk.over(press)
        become(next)
        val leaves = finish(press, outcome, null, JsonNull, read, talk)
        forget()
        val has = on != null && !answer.then.isNull && this.talk?.let { on.take(answer.then, read, it, answer.alone) } == true
        // (A node hears who is here by what they ask it. That is little, for all of it is there.)
        shown.toList().forEach { if (!(leaves && it === press.screen) && !(has && it === on && talk.site.node == null)) it.load() }
        press.outcome.complete(outcome)
    }

    /** One has its answer. `on`: the screen that comes with it. `seen`: the screen that it was pressed on shows what came of it already. */
    private fun came(press: Press, answer: Answer, request: Request?, talk: Talk, on: Screen?, read: Int, seen: Boolean = false) {
        val action = press.action; val key = press.key.orEmpty(); val changes = changes
        talk.over(press)
        talk.keys.over(key, answer.kept || answer.answer.isUnknown)
        if (answer.kept) {
            keep(press, answer, request, key, talk)
            if (on != null) { if (answer.then.isNull) on.load() else on.take(answer.then, read, talk, answer.alone) }
            return
        }
        val change = answer.pending?.takeIf { answer.ok && changes != null }?.let { id -> Change(id) { changes!!.settled(id, action) } }
        val outcome = outcome(action, answer.status, answer.answer, change)
        finish(press, outcome, on, answer.then, read, talk, seen, answer.alone)
        press.outcome.complete(outcome)
    }

    /** What came of a press, and the screen as it is now, in one update of whatever shows them. Says whether it leads somewhere else. */
    private fun finish(press: Press, outcome: Outcome, on: Screen?, then: JsonElement, read: Int, talk: Talk, had: Boolean = false, alone: Boolean = false): Boolean {
        val go = (outcome as? Outcome.Done)?.go?.takeIf { press.there && onGo != null }
        // Where it leads somewhere else, the screen that is left does not change under whoever leaves it.
        val seen = press.screen.atOnce {
            (go == null && !then.isNull && on?.take(then, read, talk, alone) == true).also { press.doing.came(press.number, outcome, had || it && on === press.screen, clock, press.there) }
        }
        tell(outcome)
        if (go != null) {
            onGo?.invoke(go)
            // Whatever has only opened over it, a sheet say, leaves it there to be seen.
            scope.launch { delay(pace.stayed); if (press.there && press.screen.shown) press.screen.load() }
        } else if (!seen) on?.load()
        return go != null
    }

    /** Nobody answered: nobody knows whether it was done, and what waits behind it may rest on it. `alone`: nobody waits for it. */
    private fun unanswered(talk: Talk, press: Press, said: String?, alone: Boolean) {
        val behind = if (alone) emptyList() else talk.line.filter { it !== press }
        talk.over(press); talk.line -= behind.toSet()
        press.end(Outcome.Unreachable(said))
        behind.forEach { it.end(Outcome.Unreachable()) }
        tell(Notice.What.Unreachable, said ?: "")
        // Something may have been done all the same, by this one or by those before it.
        if (!alone) shown.toList().forEach { it.load() }
    }

    /** A node keeps it until the origin can be reached. What the origin makes of it, the button says once that is known. */
    private fun keep(press: Press, answer: Answer, request: Request?, key: String, talk: Talk) {
        val action = press.action; val id = answer.pending ?: answer.answer["id"].text; val changes = changes; val decided = CompletableDeferred<Outcome>()
        val change = Change(id) { decided.await() }
        press.end(Outcome.Kept(change))
        tell(Notice.What.Kept)
        scope.launch {
            // A node on another machine says what it keeps to nobody: there the same is asked for again, which does nothing twice.
            var came = changes?.settled(id, action) ?: ask(request, action, talk)
            // (Hours later nobody is sent anywhere. Pressed again it begins anew.)
            if (!press.went && came is Outcome.Done && press.leads?.leads("", came.answer).let { it != null && it != Visit.Leads.Nowhere }) came = Outcome.Unreachable()
            if (talk === this@AppdApp.talk) {
                // (Where only that is said of it that nobody knows how far it got, it is still this change.)
                if ((came as? Outcome.Unreachable)?.said == null) talk.keys.over(key)
                press.doing.decided(press.number, came, clock, press.screen.stays)
                if (press.screen.stays) {
                    tell(came)
                    val go = (came as? Outcome.Done)?.go
                    if (go != null && press.there) onGo?.invoke(go) else if (press.screen.shown) press.screen.load()
                }
            }
            decided.complete(came)
        }
    }
    private suspend fun ask(request: Request?, action: JsonElement, talk: Talk): Outcome {
        val again = request?.newBuilder()?.removeHeader("x-then")?.removeHeader("x-then-as")?.removeHeader("x-watch")?.build()
        while (talk === this.talk) {
            delay(pace.look)
            val answer = (talk.ask(again) as? Talk.Heard.Said)?.answer
            if (answer != null && !answer.kept) return outcome(action, answer.status, answer.answer)
        }
        return Outcome.Unreachable()
    }

    // ---- what is told ---------------------------------------------------------------------------------

    /**
     * How this app takes somebody to an address outside and back, for a button that leads to one (`"visit"`: to pay, to sign a paper). The app hands it
     * over, as it does `owner`: `app.visits = Visits.window(activity)`, or a way of its own. While there is none, nothing of such a button is done.
     */
    var visits: Visits? = null
        set(value) { field = value; returned() }
    private val unvisited = Outcome.Refused(why = "visit", status = 0)

    /**
     * How this app asks the person whether they agree to a sentence, before this device signs something for them (`"sign"` of a button): over
     * everything else there is on the screen. The app hands it over, as it does `owner`. While there is none, nothing is signed.
     */
    var agree: (suspend (sentence: String) -> Boolean)? = null

    /** Asks that. Only a yes is one, and only of whoever is still here. */
    internal suspend fun agrees(sentence: String): Boolean {
        val agree = agree ?: run { tell(Notice.What.Unasked); return false }
        val was = now.value.who
        return asks { agree(sentence) } && was == now.value.who
    }
    private suspend fun <T> asks(question: suspend () -> T): T {
        now.update { it.copy(asked = true) }
        try { return question() } finally { now.update { it.copy(asked = false) } }
    }

    /**
     * How this app asks whoever holds the device to show that it is theirs. The app hands it over (`app.owner = Owner.ask(activity)`,
     * or its own way). Without it, what needs the owner is not done.
     */
    var owner: (suspend (reason: String) -> Owner.Answer)? = null

    /**
     * Whether it is their device, as `owner` says. If not, the notice says why. It protects somebody whose phone lies there
     * unlocked, and proves nothing to a component.
     */
    suspend fun isOwner(reason: String): Boolean = isOwner(reason, owner)
    internal suspend fun isOwner(reason: String, owner: (suspend (String) -> Owner.Answer)?): Boolean {
        val was = now.value.who; val says = owner?.let { asks { it(reason) } } ?: Owner.Answer.None
        // It was asked for somebody who is not here any more.
        if (was != now.value.who) return false
        when (says) {
            Owner.Answer.Yes -> return true
            Owner.Answer.No -> tell(Notice.What.NotOwner)
            Owner.Answer.NoLock -> tell(Notice.What.Unlocked)
            Owner.Answer.None -> tell(Notice.What.Unasked)
        }
        return false
    }

    internal fun tell(what: Notice.What, said: String = "") = now.update { it.copy(notice = Notice(what, said)) }
    private fun tell(outcome: Outcome) = when (outcome) {
        is Outcome.Done ->
            if (outcome.said != null) tell(Notice.What.Done, outcome.said)
            // It went well: what is still said of what went wrong before is over.
            else if (now.value.notice?.what in setOf(Notice.What.Refused, Notice.What.Unreachable)) told() else Unit
        is Outcome.Refused -> tell(Notice.What.Refused, outcome.said ?: "")
        is Outcome.Unreachable -> tell(Notice.What.Unreachable, outcome.said ?: "")
        is Outcome.Kept -> tell(Notice.What.Kept)
    }
    /** It was told: nothing more is to be said of it. */
    fun told() = now.update { it.copy(notice = null) }

    internal fun read() {
        now.update { it.copy(slips = it.slips + 1) }
        tell(Notice.What.Read)
    }

    // ---- hearing when what is shown has changed --------------------------------------------------------

    private suspend fun listen(site: Site) {
        var wait = Duration.ZERO
        while (true) {
            if (wait > Duration.ZERO) delay(Pace.again(wait))
            val request = Request.Builder().url("${site.base}_watch".toHttpUrlOrNull() ?: return)
            if (site.node != null) Node.say(request)
            var heard = false
            wire.hear(request.build()).collect { told ->
                if (told.has("watch")) {
                    watch = told["watch"].text; heard = true
                    shown.toList().forEach { it.load() }
                } else {
                    val names = if (told.has("changed")) told["changed"].list.map { it.text } else null
                    for (screen in shown) if (names == null || screen.name in names) screen.stale = true
                    soon()
                }
            }
            watch = ""
            wait = if (heard) 500.milliseconds else minOf(maxOf(wait, 500.milliseconds) * 2, 8.seconds)
        }
    }

    /** A read a moment from now: several things changing at once are one read. */
    private fun soon() {
        pending?.cancel()
        pending = scope.launch { delay(pace.together); catchUp() }
    }
    /** Reads those that are not as they were; not while something is being sent, whose answer brings the screen. */
    private fun catchUp() { if (talk?.line?.isEmpty() == true) shown.filter { it.stale }.forEach { it.load() } }

    /** Without a watch (it could not be opened, or it broke), the app asks now and then. */
    private suspend fun poll() {
        while (true) {
            delay(pace.poll)
            check()
            if (watch.isEmpty()) shown.toList().forEach { it.load() }
        }
    }

    /** The node says when it answered by itself. After anything that may have changed what is waiting, it is asked how it is doing. */
    internal fun answered(answer: Answer, talk: Talk, changed: Boolean = false) {
        if (now.value.lost) now.update { it.copy(lost = false) }
        val link = now.value.link
        if (talk.site.node != null && (changed || answer.alone != link.down || link.waiting > 0)) scope.launch { check() }
    }

    /** Nobody answered when a screen was read. It is read again until somebody does. */
    internal fun unreached() { if (!now.value.lost) { now.update { it.copy(lost = true) }; cutOff() } }

    /** Asks the node whether it can reach the origin and what is waiting to be sent. */
    private suspend fun check() {
        val site = talk?.site ?: return; val told = site.node?.told(wire) ?: return
        if (talk?.site !== site) return
        val count = { name: String -> told["outbox"][name].number?.toInt() ?: 0 }
        // Whether it could go on without the origin: this shell, and what it had to catch up with, are here.
        val ready = !told["behind"].isTrue && told["components"].list.any { it.text.startsWith("${site.named} ") }
        val was = now.value.link; val link = Link(told["link"].text == "down", ready, count("pending"), count("refused") + count("held"))
        now.update { it.copy(link = link) }
        if (link.down && !was.down) cutOff()
        // Back in reach: what is shown may have been this device's guess.
        if (was.down && !link.down) shown.toList().forEach { it.load() }
    }

    // ---- where the device is, for shells and panels that want to know -------------------------------------

    internal fun locate() {
        val wanted = now.value.shell.place || shown.any { it.following != null }
        now.update { it.copy(wantsPlace = wanted) }
        if (wanted && shown.isNotEmpty()) device.locate(::moved) else device.still()
    }
    /** The person was asked whether the app may know where the device is. */
    fun placed() = locate()

    private fun moved(lat: Double, lng: Double) {
        position?.let { if (abs(lat - it.first) <= 0.000015 && abs(lng - it.second) <= 0.000015) return }
        position = lat to lng
        for (screen in shown.toList()) {
            if (now.value.shell.place) screen.stale = true
            screen.report()
        }
        if (now.value.shell.place) soon()
    }
}
