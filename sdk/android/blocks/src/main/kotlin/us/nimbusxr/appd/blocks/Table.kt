package us.nimbusxr.appd.blocks

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import us.nimbusxr.appd.get
import us.nimbusxr.appd.isTrue
import us.nimbusxr.appd.list
import us.nimbusxr.appd.number
import us.nimbusxr.appd.text
import kotlinx.serialization.json.JsonElement
import kotlin.math.max
import kotlin.math.min

/** Rows whose cells stand in columns, each as wide as the widest thing in it. */
@Composable
internal fun TableView(block: Block, style: Style, letters: Letters, within: Within, around: Around) {
    val measures = remember { Measures() }
    val gap = block.children.firstOrNull()?.let { around.style(it, within).gap } ?: 0.0
    val columns = Columns.of(block.it["columns"].list, measures.known, gap, measures)
    LaunchedEffect(block) { measures.keep(block.children.map { it.id }.toSet()) }
    val inner = within.copy(letters = letters, columns = columns); val row: @Composable (Block) -> Unit = { row -> BlockView(row, inner, around) }
    val header = block.header ?: return Many(block.children, style.gap, around.room, draw = row)
    // It is drawn however far somebody is down the others, of which only those in sight are.
    Arrange(Rule.Column, Style.None.with("gap", style.gap), Modifier.fillMaxWidth()) {
        val own = around.style(header, within); val paper = around.stage.theme.color("paper", around.dark)
        // What goes by under it is not seen through it.
        val ground = if (own.background != null || own.gradient != null || paper == null) Modifier else Modifier.background(paper)
        Arrange(Rule.Column, Style.None, Modifier.sticks(0.0).then(ground).fillMaxWidth()) { BlockView(header, inner.copy(glued = true), around) }
        Many(remember(block) { block.children.drop(1) }, style.gap, around.room, draw = row)
    }
}
/** The row of a table that stays in sight, if it says that one does. */
internal val Block.header: Block? get() = if (kind == Kind.Table && it["header"].isTrue) children.firstOrNull() else null

/** The columns of a table, as far as they are known. */
internal data class Columns(
    val widths: List<Double>, val align: List<String>,
    /** Which of them there is room for: the one with the highest `rank` goes first, one without stays. */
    val shown: List<Int>, val measures: Measures,
) {
    /** How wide each cell of one row is. Until the columns are known a row goes by its own: so it is as high at once as it will be. */
    fun alone(own: List<Double>, room: Double): List<Double> {
        if (widths.any { it > 0 }) return shown.take(own.size).map { widths[it] }
        return shared(own, room)
    }

    companion object {
        fun of(said: List<JsonElement>, known: Measures.Known, gap: Double, measures: Measures): Columns {
            val widest = said.indices.map { known.widest.getOrElse(it) { 0.0 } }.toMutableList(); val shown = said.indices.toMutableList()
            fun needs() = shown.sumOf { widest[it] } + gap * max(0, shown.size - 1)
            while (known.room > 0 && needs() > known.room + 0.5) shown -= shown.filter { said[it]["rank"].number != null }.maxByOrNull { said[it]["rank"].number!! } ?: break
            if (known.room > 0) for ((at, wide) in shown.zip(shared(shown.map { widest[it] }, known.room - gap * max(0, shown.size - 1)))) widest[at] = wide
            return Columns(widest, said.map { it["align"].text }, shown, measures)
        }

        /** What is left is shared by all of them. What is missing is taken from the widest, so that a narrow one keeps what it has, as in a browser. */
        fun shared(own: List<Double>, room: Double): List<Double> {
            val left = room - own.sum(); var rest = room; var most = 0.0
            if (left >= 0) return own.map { it + left / own.size }
            for ((at, one) in own.sorted().withIndex()) { most = max(0.0, rest) / (own.size - at); if (one > most) break; rest -= one }
            return own.map { min(it, most) }
        }
    }
}

/** What the rows found out while they were laid out: how wide the widest thing in each column is, and how much room a row has for all of them. */
internal class Measures {
    data class Known(val widest: List<Double> = emptyList(), val room: Double = 0.0)
    var known by mutableStateOf(Known())
        private set
    private val rows = mutableMapOf<String, MutableMap<Int, Double>>()

    fun note(row: String, cells: Map<Int, Double>, room: Double) {
        rows.getOrPut(row) { mutableMapOf() } += cells
        tell(room)
    }
    fun keep(ids: Set<String>) { if (rows.keys.retainAll(ids)) tell(known.room) }
    private fun tell(room: Double) {
        val now = Known((0..(rows.values.maxOfOrNull { it.keys.maxOrNull() ?: -1 } ?: -1)).map { at -> rows.values.maxOfOrNull { it[at] ?: 0.0 } ?: 0.0 }, room)
        if (now != known) known = now
    }
}
