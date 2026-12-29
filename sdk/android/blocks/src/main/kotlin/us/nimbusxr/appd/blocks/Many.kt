package us.nimbusxr.appd.blocks

import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.layout.LayoutCoordinates
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.layout.boundsInWindow
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.layout.positionInWindow
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.dp
import kotlin.math.max
import kotlin.math.min

/**
 * Many blocks below each other, or in the columns of a grid, of which only those are drawn that are in sight, or nearly. A `LazyColumn` does that where it is what
 * scrolls; here the page around it scrolls, of which this is a part. How tall those are that nobody has seen yet is taken from the others.
 */
@Composable
internal fun Many(blocks: List<Block>, gap: Double, /** How wide the panel is: until it is known how wide this is. */ room: Double, grid: Rule.Grid = Rule.Grid(1), /** Is told where each row begins. */ begins: ((List<Int>) -> Unit)? = null, draw: @Composable (Block) -> Unit) {
    val apart = Style.None.with("gap", gap)
    if (blocks.size <= Few) return Arrange(if (grid == Rule.Grid(1)) Rule.Column else grid, apart, Modifier.fillMaxWidth(), begins = begins) { for (block in blocks) key(block.id) { draw(block) } }
    var wide by remember { mutableStateOf(room) }; val dense = LocalDensity.current
    val beside = grid.beside(wide, gap)
    Rows(remember(blocks, beside) { blocks.chunked(beside) }, gap, begins, Modifier.onSizeChanged { wide = with(dense) { it.width.toDp() }.value.toDouble() }) { row ->
        if (beside == 1) draw(row[0]) else Arrange(Rule.Grid(beside), apart) { for (block in row) key(block.id) { draw(block) } }
    }
}

@Composable
private fun Rows(blocks: List<List<Block>>, gap: Double, begins: ((List<Int>) -> Unit)?, modifier: Modifier, draw: @Composable (List<Block>) -> Unit) {
    val heights = remember { mutableMapOf<String, Int>() }
    // At first as many as there is room for on the device, if each is as high as what can be touched.
    val first = LocalConfiguration.current.screenHeightDp / 48
    var window by remember { mutableStateOf(0..first) }
    fun usual() = if (heights.isEmpty()) 0 else heights.values.sum() / heights.size
    // Whoever is further down has the same ones drawn, wherever these are now.
    val sight = remember { Sighted(blocks) }
    if (sight.blocks !== blocks) {
        val by = if (sight.first > 0) later(sight.blocks.map { it[0].id }, blocks.map { it[0].id }, sight.first) else 0
        sight.blocks = blocks; if (by != 0) { sight.first = max(0, sight.first + by); window = max(0, window.first + by)..max(0, window.last + by) }
    }
    val sticky = remember(blocks) { blocks.indices.filter { at -> blocks[at].any { it.sticky } } }
    val drawn = drawn(window, sticky, blocks.size)
    Layout({ for (at in drawn) key(blocks[at][0].id) { draw(blocks[at]) } }, modifier.onGloballyPositioned { here ->
        // A few more on both sides, and never many at once: each is there before somebody comes to it.
        inSight(here, blocks, heights, usual())?.let { sight.first = it.first; if ((window.first > 0 && it.first < window.first + Ahead / 2) || (window.last < blocks.size - 1 && it.last > window.last - Ahead / 2)) window = max(0, it.first - Ahead)..it.last + Ahead }
    }) { measurables, constraints ->
        val space = gap.dp.roundToPx(); val wide = if (constraints.hasBoundedWidth) constraints.maxWidth else measurables.maxOfOrNull { it.maxIntrinsicWidth(Constraints.Infinity) } ?: 0
        val placed = measurables.map { it.measure(Constraints.fixedWidth(share(it, wide) ?: wide)) }
        placed.forEachIndexed { at, one -> heights[blocks[drawn[at]][0].id] = one.height + space }
        val usual = usual(); val from = IntArray(blocks.size + 1); for (at in blocks.indices) from[at + 1] = from[at] + (heights[blocks[at][0].id] ?: usual)
        begins?.invoke(from.dropLast(1))
        layout(wide, from.last() - space) { placed.forEachIndexed { at, one -> one.placeRelative(0, from[drawn[at]]) } }
    }
}
/** The rows as they were drawn last, and the first of them that was in sight. */
private class Sighted(var blocks: List<List<Block>>) { var first = 0 }
private const val Few = 40
private const val Ahead = 6

/** Which of them are drawn: those of the window, and what stays at the upper edge although one has scrolled past it. */
internal fun drawn(window: IntRange, sticky: List<Int>, all: Int): List<Int> {
    val from = window.first.coerceAtMost(all - 1)
    return sticky.filter { it < from } + (from..window.last.coerceAtMost(all - 1))
}

/** Which of them are in sight now. */
private fun inSight(here: LayoutCoordinates, blocks: List<List<Block>>, heights: Map<String, Int>, usual: Int): IntRange? {
    val seen = here.boundsInWindow(); val top = here.positionInWindow().y
    if (seen.isEmpty || usual == 0) return null
    var y = top; var first = -1
    for (at in blocks.indices) {
        val next = y + (heights[blocks[at][0].id] ?: usual)
        if (first < 0 && next > seen.top) first = at
        if (next >= seen.bottom) return max(0, first)..at
        y = next
    }
    return max(0, min(first, blocks.size - 1))..blocks.size - 1
}
