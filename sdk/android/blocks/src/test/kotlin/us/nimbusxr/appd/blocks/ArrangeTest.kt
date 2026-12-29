package us.nimbusxr.appd.blocks

import androidx.compose.foundation.ScrollState
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.snapshots.Snapshot
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.graphics.GraphicsLayerScope
import androidx.compose.ui.layout.AlignmentLine
import androidx.compose.ui.layout.IntrinsicMeasurable
import androidx.compose.ui.layout.IntrinsicMeasureScope
import androidx.compose.ui.layout.Measurable
import androidx.compose.ui.layout.MeasureResult
import androidx.compose.ui.layout.MeasureScope
import androidx.compose.ui.layout.Placeable
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.IntSize
import androidx.compose.ui.unit.LayoutDirection
import us.nimbusxr.appd.get
import us.nimbusxr.appd.json
import us.nimbusxr.appd.list
import us.nimbusxr.appd.number
import us.nimbusxr.appd.text
import kotlinx.serialization.json.JsonObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import java.io.File
import kotlin.math.max
import kotlin.math.min

/** Where blocks are, without a screen: what is measured here stands in for what Compose would make of them, one pixel for each point. */
class ArrangeTest {
    @Test fun `of many rows those are drawn that are in sight, and the headings that stay above them`() {
        assertEquals((0..3).toList(), drawn(0..3, listOf(0, 40), 60))
        assertEquals(listOf(0, 40, 50, 51, 52), drawn(50..52, listOf(0, 40, 55), 60))
        // There are fewer now than there were.
        assertEquals(listOf(0, 9), drawn(50..52, listOf(0), 10))
    }

    @Test fun `a width can be a share, as in a browser`() {
        val said = json(File("../../schemas/widths.json").readText())["cases"].list
        assertTrue(said.size > 10)
        for (one in said) {
            val panel = one["panel"].number!!.toInt(); val at = mutableMapOf<String, String>()
            val column = Laid(Arranged(Rule.Column, Style.None), Block.all(one["blocks"].list, listOf()).map { drawn(it) })
            // Twice, for what was in sight the first time may make no difference the next.
            repeat(2) { at.clear(); column.measure(Constraints.fixedWidth(panel)); column.at(0, 0, at) }
            assertEquals(one["name"].text, (one["at"] as JsonObject).mapValues { it.value.text }, at)
        }
    }
    @Test fun `asking how large a row would like to be changes nothing about what is in sight`() {
        val sight = mutableIntStateOf(0); val row = Told(Tells(sight), Piece("a", 40, 10))
        row.measure(Constraints(maxWidth = 300))
        assertEquals(listOf(40, 40, 10, 10), listOf(row.minIntrinsicWidth(100), row.maxIntrinsicWidth(100), row.minIntrinsicHeight(100), row.maxIntrinsicHeight(100)))
        assertEquals(300, sight.intValue)
    }

    @Test fun `a row that is laid out has no reason to be laid out again`() {
        val scroll = Scrolling(ScrollState(0), true); val row = Laid(Arranged(Rule.Row, Style.None, begins = { scroll.laidOut() }), listOf(Piece("a", 40, 10), Piece("b", 40, 10)))
        var times = 0; val read = mutableSetOf<Any>(); val written = mutableSetOf<Any>()
        // (As Compose does it: whatever read something while it was laid out is laid out again once that is another.)
        do { read.clear(); written.clear(); Snapshot.observe({ read += it }, { written += it }) { row.measure(Constraints(maxWidth = 300)) }; times++ } while (times < 10 && read.any { it in written })
        assertEquals(1, times)
        assertTrue("those that go by how much of them is in sight are told", written.isNotEmpty())
    }

    /** What `BlockView`, `Scroll` and `TableView` make of a block, as far as it says where something is. */
    private fun drawn(block: Block, columns: Columns? = null): Part {
        val style = (block.json["style"] as? JsonObject)?.let(::Style) ?: Style.None
        val own = if (block.kind == Kind.Table) Columns.of(block.it["columns"].list, Measures.Known(), 0.0, Measures()) else null; val inside = block.children.map { drawn(it, own) }
        val made = when (block.kind) {
            Kind.Row -> Laid(Arranged(if (columns != null) Rule.Cells(columns, block.id) else Rule.Row, style), inside)
            Kind.Column, Kind.Table -> Laid(Arranged(Rule.Column, style), inside)
            Kind.Layers -> Laid(Arranged(Rule.Layers, style), inside)
            Kind.Grid -> Laid(Arranged(Rule.Grid(block.it), style), inside)
            Kind.Scroll -> mutableIntStateOf(0).let { Laid(Arranged(Rule.One(), style.bare), listOf(Told(Tells(it), Scrolled(Laid(Arranged(Rule.Row, style.inside, sight = it), inside))))) }
            else -> block.it["says"].let { Laid(Arranged(Rule.One(), style), listOf(Piece(it["name"].text, it["wide"].number!!.toInt(), it["tall"].number!!.toInt()))) }
        }
        return (if (style.margin == Edges.None) made else Beside(style.margin, made)).also { it.parentData = Spot(style, sized = false) }
    }

    private object Scope : MeasureScope {
        override val density = 1f
        override val fontScale = 1f
        override val layoutDirection = LayoutDirection.Ltr
    }
    /** What Compose measures and gives its place. */
    private abstract class Part : Placeable(), Measurable {
        override var parentData: Any? = null
        var x = 0; var y = 0
        protected abstract fun sized(constraints: Constraints): IntSize
        override fun measure(constraints: Constraints): Placeable { measuredSize = sized(constraints); measurementConstraints = constraints; return this }
        override fun placeAt(position: IntOffset, zIndex: Float, layerBlock: (GraphicsLayerScope.() -> Unit)?) { x = position.x; y = position.y }
        override fun get(alignmentLine: AlignmentLine) = AlignmentLine.Unspecified
        abstract fun at(x: Int, y: Int, all: MutableMap<String, String>)
    }
    private class Piece(val name: String, val wide: Int, val tall: Int) : Part() {
        override fun sized(constraints: Constraints) = IntSize(wide, tall)
        override fun at(x: Int, y: Int, all: MutableMap<String, String>) { all[name] = "$x $y $width $height" }
        override fun minIntrinsicWidth(height: Int) = wide
        override fun maxIntrinsicWidth(height: Int) = wide
        override fun minIntrinsicHeight(width: Int) = tall
        override fun maxIntrinsicHeight(width: Int) = tall
    }
    private abstract class Around(val inside: List<Part>) : Part() {
        abstract fun MeasureScope.does(constraints: Constraints): MeasureResult
        override fun sized(constraints: Constraints) = Scope.does(constraints).let { it.placeChildren(); IntSize(it.width, it.height) }
        override fun at(x: Int, y: Int, all: MutableMap<String, String>) { for (one in inside) one.at(x + one.x, y + one.y, all) }
    }
    private class Laid(val rule: Arranged, inside: List<Part>) : Around(inside) {
        override fun MeasureScope.does(constraints: Constraints) = with(rule) { measure(inside, constraints) }
        override fun minIntrinsicWidth(height: Int) = with(rule) { Scope.minIntrinsicWidth(inside, height) }
        override fun maxIntrinsicWidth(height: Int) = with(rule) { Scope.maxIntrinsicWidth(inside, height) }
        override fun minIntrinsicHeight(width: Int) = with(rule) { Scope.minIntrinsicHeight(inside, width) }
        override fun maxIntrinsicHeight(width: Int) = with(rule) { Scope.maxIntrinsicHeight(inside, width) }
    }
    private class Told(val tells: Tells, val one: Part) : Around(listOf(one)) {
        override fun MeasureScope.does(constraints: Constraints) = with(tells) { measure(one, constraints) }
        override fun minIntrinsicWidth(height: Int) = with(tells) { Scope.minIntrinsicWidth(one, height) }
        override fun maxIntrinsicWidth(height: Int) = with(tells) { Scope.maxIntrinsicWidth(one, height) }
        override fun minIntrinsicHeight(width: Int) = with(tells) { Scope.minIntrinsicHeight(one, width) }
        override fun maxIntrinsicHeight(width: Int) = with(tells) { Scope.maxIntrinsicHeight(one, width) }
    }
    /** As `horizontalScroll`: those in it have all the room in the world. */
    private class Scrolled(val row: Part) : Around(listOf(row)) {
        override fun MeasureScope.does(constraints: Constraints) = row.measure(constraints.copy(maxWidth = Constraints.Infinity)).let { layout(min(it.width, constraints.maxWidth), it.height) { it.place(0, 0) } }
        override fun minIntrinsicWidth(height: Int) = row.minIntrinsicWidth(height)
        override fun maxIntrinsicWidth(height: Int) = row.maxIntrinsicWidth(height)
        override fun minIntrinsicHeight(width: Int) = row.minIntrinsicHeight(Constraints.Infinity)
        override fun maxIntrinsicHeight(width: Int) = row.maxIntrinsicHeight(Constraints.Infinity)
    }
    /** As `margin`. */
    private class Beside(val edges: Edges, val one: Part) : Around(listOf(one)) {
        private val wide = edges.wide.toInt(); private val tall = edges.tall.toInt()
        override fun MeasureScope.does(constraints: Constraints): MeasureResult {
            val it = one.measure(Constraints(max(0, constraints.minWidth - wide), if (constraints.hasBoundedWidth) max(0, constraints.maxWidth - wide) else Constraints.Infinity, max(0, constraints.minHeight - tall), if (constraints.hasBoundedHeight) max(0, constraints.maxHeight - tall) else Constraints.Infinity))
            return layout(it.width + wide, it.height + tall) { it.place(edges.left.toInt(), edges.top.toInt()) }
        }
        override fun minIntrinsicWidth(height: Int) = one.minIntrinsicWidth(height) + wide
        override fun maxIntrinsicWidth(height: Int) = one.maxIntrinsicWidth(height) + wide
        override fun minIntrinsicHeight(width: Int) = one.minIntrinsicHeight(max(0, width - wide)) + tall
        override fun maxIntrinsicHeight(width: Int) = one.maxIntrinsicHeight(max(0, width - wide)) + tall
    }

    @Test fun somebodyReadsTheFirstThatBeginsInViewOrTheInnermostThatGoesOnThere() {
        fun at(top: Int, bottom: Int, left: Int = 0, right: Int = 300) = Rect(left.toFloat(), top.toFloat(), right.toFloat(), bottom.toFloat())
        // A list in which the second row has two in it, and under it two beside each other.
        val all = listOf(at(0, 200), at(0, 50), at(50, 110), at(60, 70), at(70, 110), at(110, 160), at(200, 250, 150), at(200, 250, 0, 150))
        assertEquals(listOf(0, 1, 2, 3, 4, 5, 0, 7, null), listOf(0, 10, 50, 65, 75, 150, 170, 200, 250).map { read(all, it.toFloat()) })
        assertEquals("rows of no height are passed over", 1, read(listOf(at(10, 10), at(10, 20)), 5f))
    }
    @Test fun whoeverIsFurtherDownHasTheSameRowsDrawnWhereverTheseAreNow() {
        val was = listOf("a", "b", "c", "d")
        assertEquals(2, later(was, listOf("x", "y") + was, 2)); assertEquals(-1, later(was, was.drop(1), 2)); assertEquals(0, later(was, was + "x", 2))
        assertEquals("the next one, where that is gone", 1, later(was, listOf("x", "y", "a", "b", "d"), 2)); assertEquals(0, later(was, listOf("x"), 2))
    }
}
