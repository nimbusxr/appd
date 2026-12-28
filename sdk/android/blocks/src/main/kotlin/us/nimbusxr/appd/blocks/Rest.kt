package us.nimbusxr.appd.blocks

import androidx.compose.animation.rememberSplineBasedDecay
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.MutableIntState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.layout.IntrinsicMeasurable
import androidx.compose.ui.layout.IntrinsicMeasureScope
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.layout.LayoutModifier
import androidx.compose.ui.layout.Measurable
import androidx.compose.ui.layout.MeasureResult
import androidx.compose.ui.layout.MeasureScope
import androidx.compose.ui.layout.findRootCoordinates
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.layout.onPlaced
import androidx.compose.ui.layout.positionInWindow
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import us.nimbusxr.appd.get
import us.nimbusxr.appd.isNull
import us.nimbusxr.appd.isTrue
import us.nimbusxr.appd.list
import us.nimbusxr.appd.text
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonNull

/** What can be scrolled, and goes on where its component said that there is more. */
@Composable
internal fun Scroll(block: Block, style: Style, around: Around, draw: @Composable (Block, Scrolling?) -> Unit) {
    val rest = remember { Rest(around.stage) }; val reads = around.stage.panel?.reads?.collectAsStateWithLifecycle()?.value ?: 0
    val all = rest.after(block, reads); val across = block.it["direction"].text == "row"
    val state = rememberScrollState(); val name = block.it["name"].text; val decay = rememberSplineBasedDecay<Float>()
    if (name.isNotEmpty()) Scrolled(name, state, block.it["ofSize"].isTrue, block.it["ofAll"].isTrue, around.stage)
    val snaps = if (block.it["snap"].isTrue) remember(state, decay, around.still) { Snaps(state, decay, around.still) } else null
    val inside = remember(state, across) { Scrolling(state, across) }.takeIf { across || !style.isAsHighAsItsContent }
    val begins: ((List<Int>) -> Unit)? = remember(snaps, inside) { if (snaps == null && inside == null) null else { all -> snaps?.begins = all; inside?.laidOut() } }
    // Where there is nothing to scroll, a finger is for what is around it.
    val moves = state.maxValue > 0
    // Nothing says how high it is: it is as high as what is in it, and the page around it scrolls.
    val sight = remember { mutableIntStateOf(0) }
    val scrolls = if (across) Modifier.then(Tells(sight)).horizontalScroll(state, moves, snaps) else if (style.isAsHighAsItsContent) Modifier else Modifier.verticalScroll(state, moves, snaps)
    Arrange(if (across) Rule.Row else Rule.Column, style.inside, if (inside != null) scrolls.onPlaced { inside.at = it } else scrolls, begins = begins.takeIf { across }, sight = sight.takeIf { across }) {
        val row: @Composable (Block) -> Unit = if (rest.goesOn) { one -> InSight(one, rest); draw(one, inside) } else { one -> draw(one, inside) }
        if (across) for (child in all) key(child.id) { row(child) } else Many(all, style.gap, around.room, begins = begins, draw = row)
        if (rest.isMore) End(all.size, across, rest)
    }
    LaunchedEffect(reads) { rest.ask() }
}

/**
 * Says how much of a row that scrolls is in sight: what scrolls offers those in it all the room in the world. Whoever only asks how large it would like to be
 * is answered without that: by itself Compose would measure it for that too, with no width, and what is in sight would change with every question.
 */
internal data class Tells(val sight: MutableIntState) : LayoutModifier {
    override fun MeasureScope.measure(measurable: Measurable, constraints: Constraints): MeasureResult {
        sight.intValue = if (constraints.hasBoundedWidth) constraints.maxWidth else 0
        return measurable.measure(constraints).let { layout(it.width, it.height) { it.place(0, 0) } }
    }
    override fun IntrinsicMeasureScope.minIntrinsicWidth(measurable: IntrinsicMeasurable, height: Int) = measurable.minIntrinsicWidth(height)
    override fun IntrinsicMeasureScope.maxIntrinsicWidth(measurable: IntrinsicMeasurable, height: Int) = measurable.maxIntrinsicWidth(height)
    override fun IntrinsicMeasureScope.minIntrinsicHeight(measurable: IntrinsicMeasurable, width: Int) = measurable.minIntrinsicHeight(width)
    override fun IntrinsicMeasureScope.maxIntrinsicHeight(measurable: IntrinsicMeasurable, width: Int) = measurable.maxIntrinsicHeight(width)
}

/** What is drawn of a list is what is in sight, or nearly: that is kept as it is now. */
@Composable
private fun InSight(one: Block, rest: Rest) {
    val scope = rememberCoroutineScope()
    DisposableEffect(one.id) { rest.seen += one.id; scope.launch { rest.ask() }; onDispose { rest.seen -= one.id } }
}

/** What follows is asked for when somebody is closer to the end than what they see at once, and again as long as nobody answers. */
@Composable
private fun End(count: Int, across: Boolean, rest: Rest) {
    var near by remember { mutableStateOf(false) }
    Layout({}, Modifier.onGloballyPositioned { here ->
        val all = here.findRootCoordinates().size; val at = here.positionInWindow()
        near = if (across) at.x < 2 * all.width else at.y < 2 * all.height
    }) { _, _ -> layout(1.dp.roundToPx(), 1.dp.roundToPx()) {} }
    LaunchedEffect(near, count) { while (near && rest.isMore) { rest.atEnd = true; if (!rest.ask()) delay(3000) } }
}

/**
 * A list that says there is more, with what came after it: the first part, which its component says with the screen, and those that
 * were asked for besides. When something changed, each part of which something is in sight is asked for again, and the others when
 * somebody comes to them. Which row is which goes by its `key`.
 */
internal class Parts {
    /** `ask`: what it was asked for with. `stale`: something changed since. */
    private class Part(var ask: JsonElement, var blocks: List<JsonElement>, var stale: Boolean = false)
    /** `at`: which part is asked for again; null is what follows them all. */
    data class Asked(val at: Int?, val ask: JsonElement)
    private var first = emptyList<JsonElement>(); private val parts = mutableListOf<Part>()
    var more: JsonElement = JsonNull
        private set

    /** All of it, each once: the first that says so is right. */
    val rows: List<JsonElement> get() { val had = mutableSetOf<String>(); return (first + parts.flatMap { it.blocks }).filter { it["key"].isNull || had.add(it["key"].text) } }
    val goesOn get() = !more.isNull || parts.isNotEmpty()

    /** Its component says it anew. Where none of the rows that are here is among the first, the list begins anew too. */
    fun begin(list: List<JsonElement>, more: JsonElement) {
        val there = keys(list)
        if (more.isNull || rows.none { it["key"].text in there }) { parts.clear(); this.more = more } else if (parts.isEmpty()) this.more = more else follow(0, left(first, list), more)
        first = list
    }
    /** The screen was read again. */
    fun changed() = parts.forEach { it.stale = true }

    /** What to ask for next: again what is in sight, or what follows for somebody at the end. */
    fun wanted(seen: Set<String>, atEnd: Boolean): Asked? {
        val at = parts.indexOfFirst { it.stale && keys(it.blocks).any(seen::contains) }
        return if (at >= 0) Asked(at, parts[at].ask) else if (atEnd && !more.isNull) Asked(null, more) else null
    }
    /** What was answered to that. Where it goes on somewhere else by now, it says nothing any more. */
    fun came(said: List<JsonElement>, to: Asked) {
        val blocks = said.flatMap { it["blocks"].list }; val next = said.firstOrNull { !it["more"].isNull }?.get("more") ?: JsonNull
        if (to.at == null) { if (to.ask == more) { parts += Part(to.ask, blocks); more = next }; return }
        val part = parts.getOrNull(to.at)?.takeIf { it.ask == to.ask } ?: return
        if (next.isNull) while (parts.size > to.at + 1) parts.removeAt(parts.lastIndex)
        if (to.at + 1 in parts.indices) follow(to.at + 1, left(part.blocks, blocks), next) else more = next
        part.blocks = blocks; part.stale = false
    }
    /** What stood at the end of the part before and is not in it any more is this one's, until that is asked for again. */
    private fun follow(at: Int, left: List<JsonElement>, ask: JsonElement) {
        parts[at].blocks = left + parts[at].blocks
        if (parts[at].ask != ask) { parts[at].ask = ask; parts[at].stale = true }
    }
    private fun left(was: List<JsonElement>, now: List<JsonElement>): List<JsonElement> { val there = keys(now); return was.drop(was.indexOfLast { it["key"].text in there } + 1) }
    private fun keys(blocks: List<JsonElement>) = blocks.filter { !it["key"].isNull }.mapTo(mutableSetOf()) { it["key"].text }
}

/** The parts of a list on the screen: what is in sight of it, and what is asked for. */
private class Rest(private val stage: Stage) {
    private var drawn by mutableIntStateOf(0)
    private val parts = Parts()
    private var block: Block? = null
    private var all: List<Block> = emptyList()
    private var asking = false
    private var reads = 0
    val seen = mutableSetOf<String>()
    var atEnd = false
    val isMore get() = !parts.more.isNull
    val goesOn get() = parts.goesOn

    fun after(list: Block, reads: Int): List<Block> {
        drawn
        if (reads != this.reads) { this.reads = reads; parts.changed() }
        if (list === block) return all
        parts.begin(list.children.map(Block::json), list.it["more"])
        block = list
        all = if (parts.goesOn) Block.all(parts.rows, all + list.children) else list.children
        return all
    }

    /** Asks for what is wanted, one after the other. Whether somebody answered; false too while that is under way. */
    suspend fun ask(): Boolean {
        if (asking) return false
        asking = true
        try {
            while (true) {
                val asked = parts.wanted(seen, atEnd) ?: return true
                // With no connection nothing comes. What is there stays, and is asked for again when something is heard of.
                val said = stage.panel?.more(asked.ask) ?: return false
                if (asked.at == null) atEnd = false
                parts.came(said, asked)
                val before = all.toSet()
                all = Block.all(parts.rows, all)
                stage.begin(all.filter { it !in before }, more = true)
                drawn++
            }
        } finally { asking = false }
    }
}
