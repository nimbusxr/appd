package us.nimbusxr.appd.blocks

import android.provider.Settings
import androidx.compose.animation.core.CubicBezierEasing
import androidx.compose.animation.core.TweenSpec
import androidx.compose.animation.core.tween
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.RememberObserver
import androidx.compose.runtime.State
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.listSaver
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshots.Snapshot
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalFocusManager
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import us.nimbusxr.appd.AppdApp
import us.nimbusxr.appd.Names
import us.nimbusxr.appd.Outcome
import us.nimbusxr.appd.Panel
import us.nimbusxr.appd.get
import us.nimbusxr.appd.isNull
import us.nimbusxr.appd.json
import us.nimbusxr.appd.list
import us.nimbusxr.appd.number
import us.nimbusxr.appd.place
import us.nimbusxr.appd.text
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.CoroutineStart
import kotlinx.coroutines.MainScope
import kotlinx.coroutines.launch
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive

/**
 * Draws what a component made of blocks: rows, columns and layers, letters, pictures and lines, and what can be typed or pressed,
 * in Compose. When its component says something else, that is there a moment later, and the app is the one it was.
 *
 *     if (piece.has("blocks")) Blocks(piece["blocks"], panel, app, pieces = mapOf("scanner" to { CameraScanner(it) })) else …
 *
 * Nothing scrolls but what a component says does: a page is put into a `verticalScroll`. Where something leads, `app.onGo` is told,
 * as everywhere. `pieces`: what the app draws its own way, by the name a component calls it (`Piece`). `theme`: the
 * application's colours, if they are not the shell's. A screen whose panels are all made of blocks is drawn by `BlockScreen`.
 */
@Composable
fun Blocks(blocks: JsonElement, panel: Panel, app: AppdApp, modifier: Modifier = Modifier, theme: Theme? = null, pieces: Map<String, @Composable (Piece) -> Unit> = emptyMap()) {
    val view = app.view.collectAsStateWithLifecycle().value; val shell = view.shell
    val own = theme ?: remember(shell.accent, shell.theme) { Theme(shell.theme, shell.accent) }
    ForWhoever(view.who) { Drawn(blocks, panel, app, own, shell.media, pieces, view.away, view.asked, modifier) }
}

/**
 * Somebody else begins with nothing that was typed, chosen, opened or asked for before. (Counted from here on: when Android has ended the
 * app in the meantime, `who` begins at nought again, and what was typed is found all the same.)
 */
@Composable
internal fun ForWhoever(who: Int, drawn: @Composable () -> Unit) {
    val first = remember { who }
    key(who - first) { drawn() }
}

/** Blocks that nobody sent, for a preview: what is put or typed there is seen, and nothing is sent. */
@Composable
fun Blocks(preview: JsonElement, modifier: Modifier = Modifier, theme: Theme = remember { Theme() }, pieces: Map<String, @Composable (Piece) -> Unit> = emptyMap()) =
    Drawn(preview, null, null, theme, "", pieces, false, false, modifier)

@Composable
private fun Drawn(said: JsonElement, panel: Panel?, app: AppdApp?, theme: Theme, media: String, pieces: Map<String, @Composable (Piece) -> Unit>, away: Boolean, asked: Boolean, modifier: Modifier) {
    val focus = LocalFocusManager.current; val context = LocalContext.current
    // What was typed is there again when the phone is turned, or when Android has ended the app in the meantime.
    val entries = rememberSaveable(saver = Entries.Kept) { Entries() }
    val stage = remember { Stage(entries) }
    stage.app = app; stage.pieces = pieces; stage.media = media; stage.focus = { focus.clearFocus() }
    val scope = rememberCoroutineScope()
    stage.motion.begins = { scope.launch { stage.motion.goesOn() } }
    if (stage.theme != theme) stage.theme = theme
    if (stage.asked != asked) stage.asked = asked
    if (stage.panel !== panel) stage.panel = panel
    remember(panel) { Heeds(stage, panel) }
    entries.stand(panel?.signed.orEmpty())
    val blocks = stage.take(said)
    DisposableEffect(stage) { stage.drawn = true; onDispose { stage.drawn = false } }
    // Whoever wants less to move has set the length of the system's animations to nothing.
    val still = remember { Settings.Global.getFloat(context.contentResolver, Settings.Global.ANIMATOR_DURATION_SCALE, 1f) == 0f }
    stage.motion.still = still
    BoxWithConstraints(if (stage.goesByTop) modifier.tellsTop(stage) else modifier) {
        val around = Around(stage, isSystemInDarkTheme(), maxWidth.value.toDouble(), still, away)
        Arrange(Rule.Column, Style.None, Modifier.fillMaxWidth()) { for (block in blocks) key(block.id) { BlockView(block, Within(), around) } }
    }
}

/** Hears of what is put on the screen for as long as the panel is drawn: from before its blocks begin with what their component says. */
private class Heeds(stage: Stage, panel: Panel?) : RememberObserver {
    private val ends = stage.heeds(panel)
    override fun onRemembered() = Unit
    override fun onForgotten() { ends?.close() }
    override fun onAbandoned() { ends?.close() }
}

/** What all the blocks of a panel have together: what was typed, chosen and put, and what a press leads to. */
internal class Stage(val entries: Entries) {
    var theme by mutableStateOf(Theme())
    /** Another one as soon as one of its buttons is doing differently. */
    var panel by mutableStateOf<Panel?>(null)
    var app: AppdApp? = null
    /** Somebody is being asked something, by the app or by the device: what is to lie over the screen waits until that is answered. */
    var asked by mutableStateOf(false)
    var media = ""
    var pieces: Map<String, @Composable (Piece) -> Unit> = emptyMap()
    /** The pieces that cannot be here, by name. */
    var gone by mutableStateOf(emptySet<String>())
    /** Nobody types any more: on the screen, and in what lies over it. */
    var focus: () -> Unit = {}
    var focusOver: (() -> Unit)? = null
    /** What goes along with a finger, or with how far something was scrolled. */
    val motion = Motion(this)
    /** What can be dragged, by the name of its number, whether it is there now or not. */
    val drags = mutableMapOf<String, Dragged>()
    /** Something goes by how far the screen itself was scrolled. */
    var goesByTop = false
        private set
    /** The phone may be turned before there is an outcome, or somebody goes on: what was begun is waited for all the same. It begins at once. */
    var launch: (suspend CoroutineScope.() -> Unit) -> Unit = { MainScope().launch(start = CoroutineStart.UNDISPATCHED, block = it) }
    private var said: JsonElement? = null
    private var blocks: List<Block> = emptyList()
    /** The requests that these blocks make, and the inputs of which one of them says why they were refused. */
    private val requests = mutableListOf<JsonElement>()
    private val explained = mutableSetOf<String>()
    /** What a style comes to, once for all blocks that say the same. */
    val looks = mutableMapOf<JsonObject, Style>()
    /** The blocks that pieces drew inside themselves. */
    private var inside: List<Block> = emptyList()

    /** What its component says now. What is as it was stays the same object. */
    fun take(said: JsonElement): List<Block> {
        if (said === this.said) return blocks
        this.said = said
        blocks = Block.all(said.list, blocks)
        requests.clear(); explained.clear(); drags.clear(); goesByTop = false
        if (looks.size > 500) looks.clear()
        begin(blocks + inside)
        return blocks
    }
    /** A block that a piece draws inside itself. */
    fun take(inside: JsonElement, was: Block?): Block {
        val now = Block.of(inside, "inside", was)
        if (now !== was) { this.inside = this.inside.filter { it !== was } + now; begin(listOf(now), more = true) }
        return now
    }
    /**
     * The values that a component begins with, and the requests it may make: of all blocks, also of those that nobody sees yet. An input that
     * says no value has the one that is said for its name, beside it or around it. `more`: these come to what is there, and take back nothing that was said.
     */
    fun begin(blocks: List<Block>, more: Boolean = false) {
        val first = mutableMapOf<String, JsonElement>()
        for (block in blocks) begin(block.json, first)
        for ((name, value) in first) if (!more || !value.isNull) entries.begin(name, value, entries.panel)
    }
    private fun begin(block: JsonElement, first: MutableMap<String, JsonElement>) {
        if (block !is JsonObject) return
        fun asks(press: JsonElement) { if (!press["path"].isNull) requests += press }
        first += (block["values"] as? JsonObject).orEmpty()
        for ((word, said) in block) when (word) {
            "press", "hold" -> asks(said)
            "on" -> (said as? JsonObject)?.values?.forEach(::asks)
            "drag" -> for (one in Dragged.all(said)) { drags[one.name] = one; one.stops.forEach { asks(it.press) } }
            "show" -> goesByTop = goesByTop || said["\$value"].text == Motion.TOP
            "follow" -> goesByTop = goesByTop || Follower.all(said).any { it.name == Motion.TOP }
            "states" -> goesByTop = goesByTop || said.list.any { it["\$value"].text == Motion.TOP }
            "fallback" -> begin(said, first)
            else -> {
                val kind = Kind.of(word) ?: continue
                if (kind.takes) {
                    val name = said["name"].text
                    if (name !in first || !said["value"].isNull) first[name] = said["value"]
                    if (said["kind"].text in Secret) entries.secret += name
                } else if (kind == Kind.Text) said["\$refusal"].let { if (!it.isNull) explained += it.text }
                else for (child in said[kind.holds].list) begin(child, first)
            }
        }
    }

    fun press(said: JsonElement) = launch { does(said) }
    /**
     * Whether it is still there: its component says it, and its panel is on a screen. What a finger holds, or a piece of the app's own
     * looks for, is let go of when it goes.
     */
    fun has(block: Block) = drawn && (blocks + inside).any { it.has(block.mark) }
    /** Whoever drew the panel has it on a screen. */
    var drawn = true
    /** Somebody held a finger on it, for as long as it takes. */
    fun hold(block: Block) { if (has(block)) press(block.hold) }
    /**
     * Does what a press says: a request, a place to go to, or only another value on the screen. Where it names a reason to ask for
     * this device's owner, nothing of it is done without their yes. Whether it was done, or is kept: false where it was refused, or
     * nobody could be asked.
     */
    suspend fun does(said: JsonElement): Boolean {
        val app = app; val panel = panel
        // (What is signed asks by itself, and for the sentence first.)
        if (!said["owner"].isNull && said["sign"].isNull && app != null && !app.isOwner(said["owner"].text)) return false
        for ((name, value) in (said["put"] as? JsonObject).orEmpty()) if (!motion.goes(name, value)) entries.put(name, value, panel)
        said["to"].place?.let { app?.onGo?.invoke(it) }
        if (said["path"].isNull || panel == null) return true
        // Whoever presses a button has finished typing: the keyboard is not left over what the button brings.
        (focusOver ?: focus)()
        val action = panel.action(said)
        val given = action.asks.mapNotNull { name -> entries.known(name)?.let { name to it } }.toMap()
        when (val outcome = action.press(given).await()) {
            // A question leaves what was typed for it.
            is Outcome.Done, is Outcome.Kept -> if (!action.looks) given.forEach { (name, value) -> entries.finish(name, value, panel) }
            is Outcome.Refused -> { panel.explained(outcome, explained); return false }
            is Outcome.Unreachable -> return false
        }
        return true
    }
    /** Hears what else is put on the screen, until that is closed: under a name of this panel, or of another that something here goes by. */
    fun heeds(panel: Names?): AutoCloseable? {
        entries.panel = panel
        return panel?.heeds { at -> entries.isNews(at)?.let { (name, now) -> if (entries.isOthers(name) || !motion.goes(name, now)) entries.hears(name, now) } }
    }
    /** What a piece is told: what its component says, and directly in it the value of a name, and this device's word on what it did. */
    fun told(says: JsonElement): JsonElement = if (says !is JsonObject) says else JsonObject(says.mapValues { (_, one) ->
        if (!one["\$value"].isNull) entries.value(one["\$value"].text) else if (!one["\$slip"].isNull) JsonPrimitive(panel?.handed(one["\$slip"].text)?.slip) else one
    })
    /** There is no answer to it yet. */
    fun isSending(said: JsonElement) = !said["path"].isNull && panel?.action(said)?.sending == true
    /** It puts what is there already: of several to choose from, this one is chosen. */
    fun isChosen(said: JsonElement) = (said["put"] as? JsonObject).orEmpty().let { put -> put.isNotEmpty() && put.all { (name, value) -> entries.holds(name, Condition.Value(equals = value)) } }
    /** Why what is in this input was refused, until what asked for it is pressed again. */
    fun refusal(name: String): String? = panel?.let { panel -> requests.firstNotNullOfOrNull { panel.action(it).outcome?.fields?.get(name) } }
}

private val Secret = setOf("password", "pin")

/** 2 and 2.0 are the same. */
internal fun same(a: JsonElement, b: JsonElement) = a == b || (a.number != null && a.number == b.number)

/**
 * What is typed, chosen and put on a panel, by name. Each is watched for itself: another value draws only the blocks that go by it.
 *
 * A name is this panel's own. "loan/back" is `back` in the panel `loan`, on the same screen: the screen has it, and says when it is another.
 */
internal class Entries {
    private class Entry {
        /** A `Double` while it moves: on every frame it is another. */
        private var kept by mutableStateOf<Any>(JsonNull)
        /** Where it is not kept here: how far something is scrolled. */
        var source by mutableStateOf<(() -> Double?)?>(null)
        var value: JsonElement
            get() = source?.let { from -> from()?.let { JsonPrimitive(it) } ?: JsonNull } ?: when (val it = kept) { is Double -> JsonPrimitive(it); else -> it as JsonElement }
            set(now) { kept = now }
        var number: Double?
            get() = source.let { from -> if (from != null) from() else when (val it = kept) { is Double -> it; else -> (it as JsonElement).number } }
            set(now) { kept = now ?: JsonNull }
        /**
         * Whether something is so of it. Who asks that is told when the answer is another, and not each time the value is: of 24 texts,
         * one for each month under a finger, two are drawn anew when it comes to the next.
         */
        private val answers = mutableMapOf<Condition.Value, State<Boolean>>()
        fun holds(asked: Condition.Value) = answers.getOrPut(asked) { derivedStateOf { asked.holds(value) } }.value
        /** What its component gave it to begin with. */
        var given: JsonElement = JsonNull
        /** Typed, and so done with once something was done with it. What was chosen stays. */
        var typed = false
        /** What stood here before this device put something there itself. While that is so nobody else changes it, and no request takes it along. */
        var before: JsonElement? = null
        /** Another panel had put this here before a component said what it is to begin with. */
        var left = false
    }
    private val all = mutableMapOf<String, Entry>()
    /** What is written down nowhere, not even until the phone is turned. */
    val secret = mutableSetOf<String>()
    /** Where somebody is typing. */
    var typing by mutableStateOf<String?>(null)

    /** The panel these are of. Without one, in a preview, every name is its own. */
    var panel: Names? = null
        set(now) { field = now; begins = now?.let { "${it.name}/" }; for ((name, one) in all) if (isOthers(name)) one.value = now?.given(name) ?: JsonNull }
    private var begins: String? = null
    /** This panel is putting something on the screen just now. */
    private var putting = false

    /** A name as it is called here: "loan/back" is `back` in the panel `loan` itself. */
    private fun called(name: String) = begins?.let { name.removePrefix(it) } ?: name
    fun isOthers(name: String) = begins != null && name != Motion.TOP && '/' in name
    private fun entry(said: String): Entry = called(said).let { name ->
        all.getOrPut(name) { Entry().also { one -> if (isOthers(name)) panel?.given(name)?.let { one.value = it; one.left = true } } }
    }
    /**
     * What now stands under a name of the screen, if anything here goes by it and has something else. Not where this device put something
     * itself: that is there as long as it `stand`s.
     */
    fun isNews(at: String): Pair<String, JsonElement>? {
        val name = called(at); val had = all[name]
        if (panel == null || name == Motion.TOP || (had == null && name == at)) return null
        if (name != at && (putting || had?.before != null)) return null
        val now = panel?.given(name) ?: JsonNull
        return if (now == had.let { Snapshot.withoutReadObservation { it?.value } ?: JsonNull }) null else name to now
    }
    fun hears(name: String, now: JsonElement) = entry(name).let { it.left = it.left || it.given.isNull; it.typed = false; it.value = now }
    fun value(name: String): JsonElement = entry(name).value
    fun number(name: String): Double? = entry(name).number
    /** The same, for whoever does not go by it: they are not told when it is another. */
    fun quietly(name: String): Double? = Snapshot.withoutReadObservation { all[called(name)]?.number }
    fun holds(name: String, asked: Condition.Value) = entry(name).holds(asked)
    /** It moves, and is on its way. */
    fun put(name: String, at: Double) { entry(name).number = at }
    /** It is how far something is scrolled, as long as that is there. */
    fun goesBy(name: String, source: (() -> Double?)?) { entry(name).source = source }
    /** What it was about is not there any more: it is what its component gave it. */
    fun forget(name: String, panel: Names?) = put(name, all[called(name)]?.given ?: JsonNull, panel)
    /** What a request takes along of it. (Of another panel's it asks the screen, which knows what is for nobody to take along.) */
    fun known(name: String): JsonElement? = if (isOthers(called(name))) null else all[called(name)]?.takeIf { it.before == null }?.value?.takeIf { !it.isNull }
    /** This stands there because the device put it there, and nothing else does: whatever else it had put there is as it was before. */
    fun stand(texts: Map<String, String>) {
        for ((name, entry) in all) if (name !in texts) entry.before?.let { entry.before = null; entry.value = it }
        for ((name, text) in texts) entry(name).let { entry ->
            if (entry.before == null) entry.before = Snapshot.withoutReadObservation { entry.value }
            entry.value = JsonPrimitive(text)
        }
    }

    /** It has that until somebody says something else. Another one later is taken over, but not where somebody is typing. */
    fun begin(name: String, value: JsonElement, panel: Names?) {
        val entry = entry(name)
        if (value == entry.given || typing == name) return
        entry.given = value
        if (entry.left) entry.left = false else put(name, value, panel)
    }
    fun put(said: String, value: JsonElement, panel: Names?, typed: Boolean = false) {
        val name = called(said); val entry = entry(name)
        if (entry.before != null) { entry.before = value; return }
        // (What is another panel's stands here as soon as the screen says so: not at all where this device has put something there.)
        if (!isOthers(name)) { entry.typed = typed; entry.value = value }
        // For the other panels, which know it as "this panel/name".
        putting = true
        try { panel?.put(name, value.takeIf { !it.isNull }) } finally { putting = false }
    }
    /** Something was done with it: a field is empty again, unless something else was typed there since. */
    fun finish(name: String, value: JsonElement, panel: Names?) { all[called(name)]?.let { if (it.typed && it.value == value) put(name, JsonNull, panel) } }

    companion object {
        val Kept = listSaver<Entries, String>(
            { it.all.filterKeys { name -> name !in it.secret && !it.isOthers(name) }.flatMap { (name, one) -> listOf(name, (one.before ?: one.value).toString(), one.given.toString(), one.typed.toString()) } },
            { said -> Entries().apply { for ((name, value, given, typed) in said.chunked(4)) all[name] = Entry().also { it.value = json(value); it.given = json(given); it.typed = typed.toBoolean() } } },
        )
    }
}

/** What a block is drawn by besides what it says: the device, the person's settings, and the panel. */
@Immutable
internal data class Around(val stage: Stage, val dark: Boolean, /** How wide the panel is. */ val room: Double, /** The person wants less to move. */ val still: Boolean, /** There is no connection. */ val away: Boolean) {
    fun holds(it: Condition, block: Block, within: Within): Boolean {
        if (it.unknown) return false
        val so = when (it.state) {
            Condition.State.Pressed -> within.pressed
            Condition.State.Disabled -> within.disabled
            Condition.State.Sending -> within.sending
            Condition.State.Hover -> within.hovered
            Condition.State.Focused -> within.focused
            Condition.State.Refused -> block.inputs.any { stage.refusal(it) != null }
            Condition.State.Away -> away
            null -> true
        }
        if (!so) return false
        if (it.name != null && !stage.entries.holds(it.name, it.value)) return false
        return (it.minWidth == null || room >= it.minWidth) && (it.maxWidth == null || room <= it.maxWidth)
    }
    /** Its style as it is now. */
    fun style(block: Block, within: Within): Style {
        var holding = 0
        block.states.take(31).forEachIndexed { at, (condition, _) -> if (holds(condition, block, within)) holding = holding or (1 shl at) }
        return block.style(holding, stage.looks)
    }
    /** As CSS's `ease`. */
    fun <T> motion(milliseconds: Int?): TweenSpec<T> = tween(if (still) 0 else milliseconds ?: 0, easing = Ease)
    private companion object { val Ease = CubicBezierEasing(0.25f, 0.1f, 0.25f, 1f) }
}

/** What a block has from those around it: how its letters look, and how the button is doing that it is in, or is. */
@Immutable
internal data class Within(
    val letters: Letters = Letters(), val pressed: Boolean = false, val disabled: Boolean = false, val sending: Boolean = false, val hovered: Boolean = false,
    /** The keys of a keyboard are at it, or at something in it. Only where a block says what it looks like then. */ val focused: Boolean = false,
    /** The scroll that it is in, if it is in something that scrolls. */
    val scroll: Scrolling? = null,
    /** It stays where it is on the glass, wherever the page goes: it is at the edge, or lies over the page. */
    val glued: Boolean = false,
    /** It is a row of a table. */
    val columns: Columns? = null,
    /** It is in something that lies over the screen, and seen through as far as nothing in it is painted; and it reaches these edges, of which the device keeps a part. */
    val over: Boolean = false, val rim: Rim = Rim.None,
    /** What there is to do, by name, for whoever does not drag what this is in; and whether it is in something that is heard as one, a button. */
    val stops: List<Pair<Dragged, Dragged.Stop>> = emptyList(), val heard: Boolean = false,
    /** It is in a button that has a name of its own: its words are not heard besides, and what can be done in it is. */ val named: Boolean = false,
) {
    /** For one that is in a block which does not keep that room itself: those that reach the same edge do. */
    fun handing(kind: Kind, style: Style, one: Block, first: Boolean, last: Boolean): Within {
        if (rim == Rim.None) return this
        val align = one.json["style"]["alignSelf"].text.ifEmpty { style.alignItems }
        return copy(rim = when (kind) {
            Kind.Row, Kind.Layers -> Rim(rim.top && (align == "stretch" || align == "start"), rim.bottom && (align == "stretch" || align == "end"))
            Kind.Column -> Rim(rim.top && first, rim.bottom && last)
            else -> Rim.None
        })
    }
}
/** The edges of the screen that a block reaches. */
internal data class Rim(val top: Boolean = false, val bottom: Boolean = false) { companion object { val None = Rim() } }
