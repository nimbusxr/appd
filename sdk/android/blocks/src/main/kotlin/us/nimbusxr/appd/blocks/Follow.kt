package us.nimbusxr.appd.blocks

import androidx.compose.foundation.ScrollState
import androidx.compose.runtime.State
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.setValue
import androidx.compose.runtime.withFrameNanos
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.layout.LayoutCoordinates
import us.nimbusxr.appd.get
import us.nimbusxr.appd.isNull
import us.nimbusxr.appd.isTrue
import us.nimbusxr.appd.list
import us.nimbusxr.appd.number
import us.nimbusxr.appd.text
import kotlinx.coroutines.delay
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonPrimitive
import kotlin.math.abs
import kotlin.math.exp

// What goes along with a finger, and with how far somebody scrolled. A component says it beforehand, and it is done here on every
// frame: nobody is asked while the finger is down.
//
//   drag    how far somebody dragged a block is a number, under a name on the screen, and it comes to rest at one of its `stops`
//   scroll  so is how far a `scroll` was scrolled that has a `name`
//   sight   so is how much of a block is in sight of the scroll that it is in: that is known where it is drawn, and stands under no name
//   follow  where a block is, how large, how turned and how faint, by such a number: straight from one point to the next, held at the ends
//
// Only these five words can follow: they move what is drawn already, and lay nothing out again.

/** One word of a block that goes by a number. */
internal data class Follower(
    val word: Word, val name: String,
    /** The points, and what it is at each of them. Without any it is the number itself. */
    val from: List<Double>, val to: List<Double>,
    /** Of the block's own size, and not in points. */
    val share: Boolean,
) {
    enum class Word(val said: String) { TranslateX("translateX"), TranslateY("translateY"), Scale("scale"), Rotate("rotate"), Opacity("opacity") }

    /** Straight from one point to the next, and as at the first or the last one beyond them. */
    fun along(at: Double): Double {
        if (from.isEmpty()) return at
        if (at < from[0]) return to[0]
        val next = from.indexOfFirst { at < it }
        return if (next < 0) to.last() else to[next - 1] + (to[next] - to[next - 1]) * (at - from[next - 1]) / (from[next] - from[next - 1])
    }

    companion object {
        /** What a block says of this, and nothing that cannot be done: as many points as numbers, and the points in their order. */
        fun all(said: JsonElement): List<Follower> = if (said.isNull) emptyList() else Word.entries.mapNotNull { word ->
            val one = said[word.said]; val name = one["\$value"].text.ifEmpty { return@mapNotNull null }
            val share = one["ofSize"].isTrue && (word == Word.TranslateX || word == Word.TranslateY)
            if (one["from"].isNull && one["to"].isNull) return@mapNotNull Follower(word, name, emptyList(), emptyList(), share)
            val from = one["from"].list.mapNotNull { it.number }; val to = one["to"].list.mapNotNull { it.number }
            val right = from.size > 1 && from.size == one["from"].list.size && to.size == one["to"].list.size && from.size == to.size && from.zipWithNext().all { (a, b) -> a <= b }
            if (right) Follower(word, name, from, to, share) else null
        }
    }
}

/**
 * What each word comes to. Whoever reads that is told when it is another, and not each time the number is that it goes by: of 200 cards in a row
 * that is scrolled, or laid out again, two or three are drawn anew.
 */
internal fun List<Follower>.come(now: (Follower) -> Double): List<Pair<Follower, State<Double>>> = map { line -> line to derivedStateOf { now(line) } }

/** One way that a block can be dragged. */
internal data class Dragged(val name: String, val across: Boolean, val stops: List<Stop>, val ends: ClosedFloatingPointRange<Double>, val ofSize: Boolean, val jump: Boolean) {
    data class Stop(val at: Double, val label: String, val press: JsonElement)

    fun within(at: Double) = at.coerceIn(ends)
    fun nearest(at: Double): Stop? = stops.minByOrNull { abs(it.at - at) }

    companion object {
        fun all(said: JsonElement): List<Dragged> = if (said.isNull) emptyList() else listOf("x", "y").mapNotNull { way ->
            val one = said[way]; val name = one["name"].text.ifEmpty { return@mapNotNull null }
            val stops = one["stops"].list.mapNotNull { stop -> stop["at"].number?.let { Stop(it, stop["label"].text, Block.does(stop["press"])) } }.sortedBy { it.at }
            val least = one["min"].number ?: stops.firstOrNull()?.at ?: Double.NEGATIVE_INFINITY; val most = one["max"].number ?: stops.lastOrNull()?.at ?: Double.POSITIVE_INFINITY
            Dragged(name, way == "x", stops, least..maxOf(least, most), one["ofSize"].isTrue, one["jump"].isTrue)
        }
    }
}

/**
 * How much is in sight of one that is so long, where `past` of it is scrolled away and there is so much room: 0 while all of it is, or all that there is
 * room for, up to 1 as it comes in, and down to -1 as it goes on the other side.
 */
internal fun inSight(past: Double, long: Double, room: Double): Double {
    val part = minOf(long, room)
    if (part <= 0) return 0.0
    return if (past + room < part) ((part - past - room) / part).coerceAtMost(1.0) else ((long - part - past) / part).coerceIn(-1.0, 0.0)
}

/** What scrolls, for those in it that go by how much of them is in sight. */
internal class Scrolling(val state: ScrollState, val across: Boolean) {
    /** What is in it, all of it. */
    var at: LayoutCoordinates? = null
    /** How often that was laid out: then one may begin somewhere else. */
    private var laid by mutableIntStateOf(0)
    /** Counted beside it: what is read while a row is laid out has it laid out again once it is another, and so on each frame. */
    private var times = 0
    fun laidOut() { laid = ++times }
    val isLaid get() = laid > 0
}

/** How much of a block is in sight. It is worked out where the block is drawn, on each frame that it moves, and nothing is laid out for it. */
internal class Sight(private val scroll: Scrolling) {
    var at: LayoutCoordinates? = null

    fun now(): Double {
        val here = at?.takeIf { it.isAttached }; val all = scroll.at?.takeIf { it.isAttached }; val gone = scroll.state.value
        if (!scroll.isLaid || here == null || all == null) return 0.0
        val begins = all.localPositionOf(here, Offset.Zero)
        return if (scroll.across) inSight(gone - begins.x.toDouble(), here.size.width.toDouble(), scroll.state.viewportSize.toDouble()) else inSight(gone - begins.y.toDouble(), here.size.height.toDouble(), scroll.state.viewportSize.toDouble())
    }
}

/** How far things are dragged and scrolled, on their way or at rest. The numbers themselves are among what was typed and chosen. */
internal class Motion(private val stage: Stage) {
    private class Run(val from: Double, val to: Double, val speed: Double, val begun: Double, val over: () -> Unit)
    private class Grip(val says: Dragged, val unit: () -> Double)

    /** The person wants less to move. */
    var still = false
    /** What can be dragged and is there now, and how many points one of its number is. */
    private val grips = mutableMapOf<String, Grip>()
    /** What is scrolled, and how to scroll it to one of its number. */
    private val scrolls = mutableMapOf<String, (Double) -> Unit>()
    private val runs = mutableMapOf<String, Run>()
    /** Where each was when it last came to rest. */
    val rests = mutableStateMapOf<String, Double>()
    /** Under a finger. */
    private val held = mutableSetOf<String>()
    /** Where it goes as soon as it is there: a sheet that is opened comes up. */
    private val comes = mutableMapOf<String, Double>()

    /** In milliseconds. */
    var time: () -> Double = { System.nanoTime() / 1e6 }
    /** Has `goesOn` run where there are frames. */
    var begins: () -> Unit = {}
    private var isGoing = false
    /** Every frame, as long as something is on its way. */
    suspend fun goesOn() {
        if (isGoing) return
        isGoing = true
        try { while (runs.isNotEmpty()) withFrameNanos { step(it / 1e6) } } finally { isGoing = false }
    }

    private fun at(name: String) = stage.entries.quietly(name) ?: 0.0
    private fun put(name: String, at: Double) = stage.entries.put(name, at)
    /** It is at rest there: what other panels hear of it is only that. */
    private fun rested(name: String, at: Double) { rests[name] = at; stage.entries.put(name, JsonPrimitive(at), stage.panel) }

    /** What a word is now. Whoever wants less motion sees a block at one of its points and never between them, unless it is under their finger. */
    fun now(line: Follower): Double {
        // (Where nothing is scrolled all of a block is in sight, and for whoever wants less motion it is as if.)
        if (line.name == SIGHT) return line.along(0.0)
        val at = stage.entries.number(line.name) ?: 0.0
        if (!still || line.word == Follower.Word.Opacity || line.name in held) return line.along(at)
        return line.along(line.from.minByOrNull { abs(it - at) } ?: at)
    }

    // ---- what is there ---------------------------------------------------------------------------

    /** It can be dragged, from now on, or as it is said now. */
    fun begins(says: Dragged, unit: () -> Double) {
        val new = says.name !in grips
        grips[says.name] = Grip(says, unit)
        if (stage.entries.quietly(says.name) == null) put(says.name, says.within(0.0))
        comes.remove(says.name)?.let { return run(says, it) {} }
        if (new && says.name !in runs) rested(says.name, at(says.name))
    }
    fun begins(scroll: String, goes: (Double) -> Unit) { scrolls[scroll] = goes }
    /** It is not there any more, and neither is how far it was dragged: whoever comes under that name begins anew. */
    fun ends(name: String) {
        if (grips.remove(name) == null && scrolls.remove(name) == null) return
        runs.remove(name); rests.remove(name); held.remove(name)
        stage.entries.forget(name, stage.panel)
    }
    /** Said by a press: it goes there, and is seen to. False: nothing here has that name. */
    fun goes(name: String, value: JsonElement): Boolean {
        val to = value.number ?: return false
        grips[name]?.says?.let { says -> run(says, says.within(to)) { rested(name, says.within(to)) }; return true }
        scrolls[name]?.let { it(to); return true }
        // It is not there yet, but may come with this. (A little on its way: where it was, it is perhaps not to be seen.)
        val was = stage.entries.quietly(name)
        if (still || name !in stage.drags || was == null || was == to) return false
        put(name, was + (to - was) / 1000)
        comes[name] = to; rests[name] = to
        stage.launch { delay(500); if (comes.remove(name) != null) rested(name, to) }
        return true
    }

    // ---- a finger --------------------------------------------------------------------------------

    /** A finger came down on it: what was on its way stays there. Whether it was. */
    fun stops(name: String) = runs.remove(name) != null
    /** A finger has hold of it. Where it is. */
    fun takes(name: String): Double { runs.remove(name); held += name; return at(name) }
    fun moves(says: Dragged, to: Double) = put(says.name, says.within(to))
    /**
     * It is let go, as fast as that for each millisecond, and comes to rest at the stop where it would have got to. What that one
     * says is done. `back`: it was taken from under the finger, and goes to where it was.
     */
    fun rests(says: Dragged, at: Double? = null, speed: Double = 0.0, back: Boolean = false) {
        val now = at ?: at(says.name); val was = rests[says.name] ?: at(says.name)
        held -= says.name
        val stop = says.nearest(if (back) was else now + speed * 150)
        run(says, stop?.at ?: says.within(if (back) was else now + speed * 100), speed) { rested(says, stop, was) }
    }
    /** Somebody chose that stop who does not drag. */
    fun goes(says: Dragged, stop: Dragged.Stop) { val was = rests[says.name]; run(says, stop.at) { rested(says, stop, was) } }
    private fun rested(says: Dragged, stop: Dragged.Stop?, was: Double?) {
        rested(says.name, at(says.name))
        if (stop == null || stop.press.isNull || stop.at == was) return
        // Where that is refused, or reaches nobody, it goes back.
        stage.launch { if (!stage.does(stop.press) && says.name in grips && was != null) run(says, was) { rested(says.name, was) } }
    }

    // ---- on its way ------------------------------------------------------------------------------

    /** As a spring that does not swing, from as fast as it was: a third of a second. */
    private fun run(says: Dragged, to: Double, speed: Double = 0.0, over: () -> Unit) {
        val from = at(says.name)
        if (still || abs(to - from) * unit(says.name) < 0.5) { runs.remove(says.name); put(says.name, to); return over() }
        runs[says.name] = Run(from, to, speed, time(), over)
        begins()
    }
    private fun unit(name: String) = grips[name]?.unit?.invoke() ?: 1.0
    /** Where all of them are at that time. Whether any is still on its way. */
    fun step(now: Double): Boolean {
        for ((name, one) in runs.toList()) {
            val time = (now - one.begun).coerceAtLeast(0.0); val off = one.from - one.to; val left = (off + (one.speed + Stiff * off) * time) * exp(-Stiff * time)
            // (Thrown hard it would go beyond where it is to be: there it stops.)
            val done = abs(left) * unit(name) < 0.3 || left * off < 0
            if (done) runs.remove(name)
            put(name, if (done) one.to else one.to + left)
            if (done) one.over()
        }
        return runs.isNotEmpty()
    }

    companion object {
        /** How far the screen itself was scrolled, in points: the one name that nobody has to give. */
        const val TOP = "screen/top"
        /** How much of a block is in sight of the scroll that it is in: each has its own. */
        const val SIGHT = "block/sight"
        /** How hard the spring pulls that brings a block to where it rests, for each millisecond. */
        private const val Stiff = 0.018
    }
}
