package us.nimbusxr.appd.blocks

import androidx.compose.runtime.Composable
import androidx.compose.runtime.IntState
import androidx.compose.ui.Modifier
import androidx.compose.ui.layout.FirstBaseline
import androidx.compose.ui.layout.IntrinsicMeasurable
import androidx.compose.ui.layout.IntrinsicMeasureScope
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.layout.Measurable
import androidx.compose.ui.layout.MeasurePolicy
import androidx.compose.ui.layout.MeasureResult
import androidx.compose.ui.layout.MeasureScope
import androidx.compose.ui.layout.Placeable
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.dp
import us.nimbusxr.appd.get
import us.nimbusxr.appd.number
import kotlin.math.max
import kotlin.math.min
import kotlin.math.roundToInt
import kotlinx.serialization.json.JsonElement

/** What a block says of its place among the others around it. `sized`: it has a size of its own, as a line has. */
internal class Spot(val style: Style, val sized: Boolean) {
    /** Whether it is as tall, or as wide, as its place where the others are aligned like this. */
    fun tall(align: String) = !sized && style.height == null && (style.alignSelf ?: align) == "stretch"
    fun wide(align: String) = !sized && style.width == null && style.share == null && (style.alignSelf ?: align) == "stretch"
    /** The least and the most it may be given of what is left, in a row and in a column. */
    val across get() = range(style.minWidth, style.maxWidth, style.margin.wide)
    val down get() = range(style.minHeight, style.maxHeight, style.margin.tall)
    private fun range(least: Double?, most: Double?, margins: Double) = max(0.0, (least ?: 0.0) + margins).let { it..max(it, (most ?: Double.POSITIVE_INFINITY) + margins) }
    override fun equals(other: Any?) = other is Spot && style == other.style && sized == other.sized
    override fun hashCode() = style.hashCode()
}

/** How wide this one is in so much room, with its margins, where it says that as a share. */
internal fun Density.share(one: IntrinsicMeasurable, room: Int): Int? {
    val spot = one.parentData as? Spot ?: return null; val share = spot.style.share ?: return null; val most = spot.across.endInclusive
    return ((room * share).roundToInt() + spot.style.margin.wide.dp.roundToPx()).coerceIn(spot.across.start.dp.roundToPx(), if (most.isInfinite()) Int.MAX_VALUE else most.dp.roundToPx())
}

internal sealed interface Rule {
    data object Row : Rule
    data object Column : Rule
    data object Layers : Rule
    /** In so many columns, or where `minColumn` is said in as many as fit, each at least that wide, but no fewer than so many. A number that is none counts as not said. */
    data class Grid(val columns: Int?, val minColumn: Double? = null) : Rule {
        constructor(grid: JsonElement) : this(grid["columns"].number?.toInt(), grid["minColumn"].number)
        val fewest = max(1, columns ?: 1); val least = minColumn?.takeIf { it > 0 }
        fun beside(room: Double, gap: Double) = max(fewest, least?.let { ((room + gap) / (it + gap)).toInt() } ?: 1)
    }
    /** One beside the other, in the columns of a table. */
    data class Cells(val columns: Columns, val row: String) : Rule
    /** One thing, which has a size of its own, or this one. */
    data class One(val wide: Double? = null, val tall: Double? = null) : Rule
}

/**
 * The box of a block and how what is in it is placed: CSS's flexbox, and its grid. Compose's rows and columns do not let one give
 * way that is too wide, and stretch nobody. Whoever is placed is as wide as it is told: a block that is stretched is given its size.
 * `sight`: of a row that scrolls, how much of it is in sight, which it is not told by who measures it.
 */
@Composable
internal fun Arrange(rule: Rule, style: Style, modifier: Modifier = Modifier, letters: String = "", begins: ((List<Int>) -> Unit)? = null, sight: IntState? = null, content: @Composable () -> Unit) = Layout(content, modifier, Arranged(rule, style, letters, begins, sight))

/** `begins` is told where each of them begins, along the way they stand. */
internal data class Arranged(val rule: Rule, val style: Style, val letters: String = "", val begins: ((List<Int>) -> Unit)? = null, val sight: IntState? = null) : MeasurePolicy {
    private fun Density.px(length: Double) = length.dp.roundToPx()
    private fun Density.wide(value: Int) = value.coerceAtMost(style.maxWidth?.let { px(it) } ?: Int.MAX_VALUE).coerceAtLeast(style.minWidth?.let { px(it) } ?: 0)
    private fun Density.tall(value: Int) = value.coerceAtMost(style.maxHeight?.let { px(it) } ?: Int.MAX_VALUE).coerceAtLeast(style.minHeight?.let { px(it) } ?: 0)
    /** Compose moves to the middle of its place whatever is not as large as it was told to be. So nobody is told what it says it is not. */
    private fun MeasureScope.measured(one: Measurable, told: Constraints): Placeable {
        val spot = one.spot ?: return one.measure(told); val said = spot.style
        fun may(value: Int, own: Double?, margins: Double, range: ClosedFloatingPointRange<Double>): Int {
            val least = if (own == null) range.start else (own + margins).coerceIn(range); val most = if (own == null) range.endInclusive else least
            return value.coerceIn(px(least), if (most.isInfinite()) Constraints.Infinity else px(most))
        }
        val wide = { value: Int -> may(value, said.width, said.margin.wide, spot.across) }; val tall = { value: Int -> may(value, said.height, said.margin.tall, spot.down) }
        return one.measure(Constraints(wide(told.minWidth), wide(told.maxWidth), tall(told.minHeight), tall(told.maxHeight)))
    }
    private fun Density.insetWide() = px(style.padding.wide + 2 * style.borderWidth)
    private fun Density.insetTall() = px(style.padding.tall + 2 * style.borderWidth)
    private val IntrinsicMeasurable.spot get() = parentData as? Spot

    /** How much larger than high, where it says so or what is drawn has a shape of its own. */
    private val ratio: Double? get() {
        if (style.aspectRatio != null) return style.aspectRatio
        val own = rule as? Rule.One ?: return null
        return if (own.wide != null && own.tall != null && own.tall > 0) own.wide / own.tall else null
    }

    override fun MeasureScope.measure(measurables: List<Measurable>, constraints: Constraints): MeasureResult {
        val x = insetWide(); val y = insetTall(); val ratio = ratio
        var width = style.width?.let { px(it) } ?: constraints.maxWidth.takeIf { constraints.hasFixedWidth }
        var height = style.height?.let { px(it) } ?: constraints.maxHeight.takeIf { constraints.hasFixedHeight }
        if (ratio != null && width != null && height == null) height = (width / ratio).roundToInt()
        if (ratio != null && height != null && width == null) width = (height * ratio).roundToInt()
        val across = wide(width ?: min(natural(measurables, inSight()) + x, constraints.maxWidth))
        // What is in something that has to be higher than they are is told so: it may be as high, or have a share of it.
        if (height == null && style.minHeight != null && maxIntrinsicHeight(measurables, across) <= px(style.minHeight)) height = px(style.minHeight)
        val placed = place(measurables, max(0, across - x), height?.let { max(0, tall(it) - y) }, y)
        begins?.invoke(placed.all.map { if (rule is Rule.Row) it.x else it.y })
        val down = tall(height ?: (placed.tall + y))
        val left = px(style.padding.left + style.borderWidth); val top = px(style.padding.top + style.borderWidth)
        return layout(across, down, if (placed.baseline == null) emptyMap() else mapOf(FirstBaseline to placed.baseline + top)) {
            // What is placed by an edge goes by the edge of the box, not by the padding in it.
            for (one in placed.all) one.what.placeRelative(one.x + if (one.free) 0 else left, one.y + if (one.free) 0 else top)
        }
    }

    // How large it would be: rows ask that of what is in them before they give it its place.
    override fun IntrinsicMeasureScope.maxIntrinsicWidth(measurables: List<IntrinsicMeasurable>, height: Int): Int {
        val high = style.height; val ratio = ratio
        return wide(style.width?.let { px(it) } ?: if (high != null && ratio != null) px(high * ratio) else natural(measurables) + insetWide())
    }
    override fun IntrinsicMeasureScope.minIntrinsicWidth(measurables: List<IntrinsicMeasurable>, height: Int): Int = wide(style.width?.let { px(it) } ?: insetWide())
    override fun IntrinsicMeasureScope.minIntrinsicHeight(measurables: List<IntrinsicMeasurable>, width: Int): Int = maxIntrinsicHeight(measurables, width)
    override fun IntrinsicMeasureScope.maxIntrinsicHeight(measurables: List<IntrinsicMeasurable>, width: Int): Int {
        style.height?.let { return tall(px(it)) }
        val across = wide(style.width?.let { px(it) } ?: width.takeIf { it != Constraints.Infinity } ?: (natural(measurables, inSight()) + insetWide()))
        ratio?.let { return tall((across / it).roundToInt()) }
        val room = max(0, across - insetWide()); val gap = px(style.gap)
        fun rows(heights: List<Int>) = heights.sum() + gap * max(0, heights.size - 1)
        val inside = when (rule) {
            is Rule.Row, is Rule.Cells -> rows(lines(measurables, room).map { line -> line.maxOfOrNull { (at, wide) -> measurables[at].maxIntrinsicHeight(wide) } ?: 0 })
            is Rule.Column -> rows(measurables.map { high(it, room) })
            is Rule.Layers -> measurables.filter { it.spot?.style?.free != true }.maxOfOrNull { high(it, room) } ?: 0
            is Rule.Grid -> columns(room).let { n -> rows(measurables.chunked(n).map { line -> line.maxOf { high(it, max(0, (room - gap * (n - 1)) / n)) } }) }
            is Rule.One -> measurables.firstOrNull()?.maxIntrinsicHeight(room) ?: 0
        }
        return tall(inside + insetTall())
    }

    /** How high it is in so much room, or in its share of that. */
    private fun Density.high(one: IntrinsicMeasurable, room: Int) = one.maxIntrinsicHeight(share(one, room) ?: room)
    /** What a share of a row that scrolls is a share of, once it is known. */
    private fun Density.inSight() = sight?.intValue?.takeIf { it > 0 }?.let { max(0, it - insetWide()) }

    /**
     * How wide what is in it would be if there were all the room in the world. Whoever is a share of its place is as wide there as if it did not say so, as CSS
     * has it: else a row would be wider for what is as wide as the row. Only where it is known what is in sight of it, is it a share of that.
     */
    private fun Density.natural(all: List<IntrinsicMeasurable>, sight: Int? = null): Int {
        val gaps = px(style.gap) * max(0, all.size - 1); val wide = { it: IntrinsicMeasurable -> sight?.let { room -> share(it, room) } ?: it.maxIntrinsicWidth(Constraints.Infinity) }
        return when (rule) {
            is Rule.Row -> all.sumOf(wide) + gaps
            is Rule.Cells -> rule.columns.shown.sumOf { px(rule.columns.widths[it]) } + gaps
            is Rule.Column -> all.maxOfOrNull(wide) ?: 0
            is Rule.Layers -> all.filter { it.spot?.style?.free != true }.maxOfOrNull(wide) ?: 0
            is Rule.Grid -> ((rule.least?.let { px(it) } ?: all.maxOfOrNull(wide) ?: 0) + px(style.gap)) * rule.fewest - px(style.gap)
            is Rule.One -> rule.wide?.let { px(it) } ?: all.firstOrNull()?.let(wide) ?: 0
        }
    }
    private fun Density.columns(room: Int) = (rule as Rule.Grid).beside(room.toDp().value.toDouble(), style.gap)

    private class Put(val what: Placeable, val x: Int, val y: Int, val free: Boolean = false)
    private class Placed(val all: List<Put>, val tall: Int, val baseline: Int? = null)

    /** Where each of them is. `tall`: how tall it is altogether, where that is known. */
    private fun MeasureScope.place(all: List<Measurable>, room: Int, tall: Int?, inset: Int): Placed = when (rule) {
        is Rule.Row -> row(all, room, tall)
        is Rule.Cells -> cells(all, room, tall, rule)
        is Rule.Column -> column(all, room, tall)
        is Rule.Layers -> layers(all, room, tall, inset)
        is Rule.Grid -> grid(all, room)
        is Rule.One -> one(all, room, tall, rule)
    }
    private val Placeable.base get() = this[FirstBaseline].takeIf { it >= 0 }

    // ---- one beside the other -------------------------------------------------------------------

    /** Which of them stand in each line, and how wide each is there. */
    private fun Density.lines(all: List<IntrinsicMeasurable>, room: Int): List<List<Pair<Int, Int>>> {
        if (rule is Rule.Cells) return listOf(widths(all, room, rule).mapIndexed { at, it -> at to px(it) })
        val gap = px(style.gap); val whole = if (sight == null) room else inSight()
        val natural = all.map { one -> one.spot?.takeIf { it.style.flex != null }?.let { px(it.across.start) } ?: whole?.let { share(one, it) } ?: one.maxIntrinsicWidth(Constraints.Infinity) }
        val lines = mutableListOf(mutableListOf<Int>()); var used = 0
        for (at in all.indices) {
            if (style.wraps && lines.last().isNotEmpty() && used + gap + natural[at] > room) { lines += mutableListOf<Int>(); used = 0 }
            used += natural[at] + if (lines.last().isEmpty()) 0 else gap
            lines.last() += at
        }
        return lines.map { line ->
            val left = room - line.sumOf { natural[it] } - gap * max(0, line.size - 1); val sharing = line.filter { all[it].spot?.style?.flex != null }
            val shares = sharing.zip(shared(left + sharing.sumOf { natural[it] }, sharing.map { all[it].spot!! }) { it.across }).toMap()
            // Too wide: whoever has no width of its own gives way, as much as it has.
            val have = line.filter { all[it].spot?.style?.width == null }.sumOf { natural[it] }
            line.map { at ->
                val said = all[at].spot?.style
                at to when {
                    at in shares && left > 0 -> shares.getValue(at)
                    left < 0 && said?.width == null && have > 0 -> max(0, (natural[at] * (1 + left.toDouble() / have)).toInt())
                    else -> natural[at]
                }
            }
        }
    }

    private fun MeasureScope.row(all: List<Measurable>, room: Int, tall: Int?): Placed {
        val gap = px(style.gap); val lines = lines(all, room); val put = mutableListOf<Put>(); var down = 0; var first: Int? = null
        for (line in lines) {
            // Nothing can be measured twice: how tall the tallest is, is asked before any of them is told to be as tall.
            val stretched = { at: Int -> all[at].spot?.tall(style.alignItems) == true }
            val around = tall?.takeIf { lines.size == 1 } ?: if (line.any { stretched(it.first) }) line.maxOf { (at, wide) -> all[at].maxIntrinsicHeight(wide) } else null
            val measured = line.map { (at, wide) -> measured(all[at], if (around != null && stretched(at)) Constraints.fixed(wide, around) else Constraints.fixedWidth(wide)) }
            val height = around ?: measured.maxOfOrNull { it.height } ?: 0; val base = measured.maxOfOrNull { it.base ?: 0 } ?: 0
            var (x, apart) = justified(room - measured.sumOf { it.width }, line.size, gap)
            measured.forEachIndexed { at, one ->
                val align = all[line[at].first].spot?.style?.alignSelf ?: style.alignItems
                val y = if (align == "baseline") base - (one.base ?: 0) else offset(align, height - one.height)
                if (first == null) first = one.base?.plus(y)
                put += Put(one, x, down + y)
                x += one.width + apart
            }
            down += height + gap
        }
        return Placed(put, max(0, down - gap), first)
    }

    private fun Density.own(one: IntrinsicMeasurable) = one.maxIntrinsicWidth(Constraints.Infinity).toDp().value.toDouble()
    private fun Density.widths(all: List<IntrinsicMeasurable>, room: Int, rule: Rule.Cells) = rule.columns.alone(all.take(rule.columns.shown.size).map { own(it) }, room.toDp().value - style.gap * max(0, all.size - 1))

    private fun MeasureScope.cells(all: List<Measurable>, room: Int, tall: Int?, rule: Rule.Cells): Placed {
        val gap = px(style.gap); val cells = all.zip(rule.columns.shown)
        rule.columns.measures.note(rule.row, cells.associate { (one, column) -> column to own(one) }, room.toDp().value.toDouble()); val widths = widths(all, room, rule)
        val measured = cells.mapIndexed { at, (one, _) -> one.measure(share(one, px(widths[at]))?.let { Constraints.fixedWidth(it) } ?: Constraints(maxWidth = px(widths[at]))) }
        val height = tall ?: measured.maxOfOrNull { it.height } ?: 0; val base = measured.maxOfOrNull { it.base ?: 0 } ?: 0; var x = 0
        return Placed(measured.mapIndexed { at, one ->
            val (cell, column) = cells[at]; val align = cell.spot?.style?.alignSelf ?: style.alignCells; val wide = px(widths[at])
            Put(one, x + offset(rule.columns.align[column], wide - one.width), if (align == "baseline") base - (one.base ?: 0) else offset(align, height - one.height)).also { x += wide + gap }
        }, height)
    }

    private fun MeasureScope.column(all: List<Measurable>, room: Int, tall: Int?): Placed {
        val gap = px(style.gap); val sharing = all.indices.filter { all[it].spot?.style?.flex != null }; val gaps = gap * max(0, all.size - 1)
        val across = { one: Measurable -> (share(one, room) ?: room.takeIf { one.spot?.wide(style.alignItems) == true })?.let { Constraints.fixedWidth(it) } ?: Constraints(maxWidth = room) }
        val measured = arrayOfNulls<Placeable>(all.size)
        all.forEachIndexed { at, one -> if (tall == null || one.spot?.style?.flex == null) measured[at] = measured(one, across(one)) }
        if (tall != null) shared(tall - gaps - measured.sumOf { it?.height ?: 0 }, sharing.map { all[it].spot!! }) { it.down }.forEachIndexed { n, it ->
            measured[sharing[n]] = measured(all[sharing[n]], across(all[sharing[n]]).copy(minHeight = it, maxHeight = it))
        }
        val there = measured.filterNotNull(); val used = there.sumOf { it.height }; var first: Int? = null
        var (y, apart) = if (tall == null) 0 to gap else justified(tall - used, all.size, gap)
        return Placed(there.mapIndexed { at, one ->
            if (first == null) first = one.base?.plus(y)
            Put(one, offset(all[at].spot?.style?.alignSelf ?: style.alignItems, room - one.width), y).also { y += one.height + apart }
        }, used + gaps, first)
    }

    private fun Density.shared(there: Int, who: List<Spot>, may: (Spot) -> ClosedFloatingPointRange<Double>) =
        shared(there.toDp().value.toDouble(), who.map { it.style.flex!! to may(it) }).map { (it * density).toInt() }

    /** Where the first of them is, and how far apart they are. `left`: what they leave of the room without any gap. */
    private fun justified(left: Int, count: Int, gap: Int): Pair<Int, Int> {
        val rest = left - gap * max(0, count - 1); val free = max(0, rest)
        return when {
            style.justifyContent == "center" -> rest / 2 to gap
            style.justifyContent == "end" -> rest to gap
            style.justifyContent == "space-between" && count > 1 -> 0 to gap + free / (count - 1)
            style.justifyContent == "space-around" && count > 0 -> free / count / 2 to gap + free / count
            style.justifyContent == "space-evenly" -> free / (count + 1) to gap + free / (count + 1)
            else -> 0 to gap
        }
    }
    private fun offset(align: String?, left: Int) = when (align) { "center" -> left / 2; "end" -> left; else -> 0 }

    // ---- one over the other, in columns, or alone -------------------------------------------------

    private fun MeasureScope.layers(all: List<Measurable>, room: Int, tall: Int?, inset: Int): Placed {
        val height = tall ?: all.filter { it.spot?.style?.free != true }.maxOfOrNull { high(it, room) } ?: 0
        val over = room + insetWide(); val down = height + inset
        return Placed(all.map { one ->
            val said = one.spot?.style ?: Style.None
            if (said.free) {
                val left = said.left?.let { px(it) }; val right = said.right?.let { px(it) }; val top = said.top?.let { px(it) }; val bottom = said.bottom?.let { px(it) }
                val own = share(one, over); val most = own ?: max(0, over - (left ?: 0) - (right ?: 0))
                val high = if (top != null && bottom != null && said.height == null) max(0, down - top - bottom) else null
                val it = measured(one, Constraints(if (own != null || (left != null && right != null && said.width == null)) most else 0, most, high ?: 0, high ?: Constraints.Infinity))
                val x = left ?: if (right != null) over - right - it.width else offset(said.justifySelf, over - it.width)
                Put(it, x, top ?: if (bottom != null) down - bottom - it.height else offset(said.alignSelf, down - it.height), free = true)
            } else {
                // One that says nothing of its place is as large as all of it.
                val own = share(one, room); val wide = said.width == null && (said.justifySelf ?: "stretch") == "stretch"; val align = said.alignSelf ?: style.alignItems; val high = said.height == null && align == "stretch"
                val it = measured(one, Constraints(own ?: if (wide) room else 0, own ?: room, if (high) height else 0, if (high) height else Constraints.Infinity))
                Put(it, offset(said.justifySelf, room - it.width), offset(align, height - it.height))
            }
        }, height)
    }

    private fun MeasureScope.grid(all: List<Measurable>, room: Int): Placed {
        val gap = px(style.gap); val n = columns(room); val one = max(0, (room - gap * (n - 1)) / n); var y = 0
        val put = all.chunked(n).flatMap { line ->
            val height = line.maxOf { high(it, one) }
            line.mapIndexed { at, it -> Put(measured(it, Constraints.fixed(share(it, one) ?: one, height)), at * (one + gap), y) }.also { y += height + gap }
        }
        return Placed(put, max(0, y - gap))
    }

    private fun MeasureScope.one(all: List<Measurable>, room: Int, tall: Int?, own: Rule.One): Placed {
        val high = tall ?: own.tall?.let { px(it) }; val it = all.firstOrNull() ?: return Placed(emptyList(), high ?: 0)
        if (own.tall != null) return Placed(listOf(Put(it.measure(Constraints.fixed(room, high!!)), 0, 0)), high)
        val measured = it.measure(Constraints(maxWidth = room, maxHeight = tall ?: Constraints.Infinity))
        return Placed(listOf(Put(measured, offset(letters, room - measured.width), 0)), measured.height, measured.base)
    }
}

/**
 * What there is, shared out by `flex`. Who may not have so little, or so much, has what it may, and the others share the rest: as CSS
 * has it, first those of the two that are more out.
 */
internal fun shared(there: Double, who: List<Pair<Double, ClosedFloatingPointRange<Double>>>): List<Double> {
    val given = who.map { it.second.start }.toMutableList(); var open = who.indices.toList(); var left = there
    while (open.isNotEmpty()) {
        val shares = open.sumOf { who[it].first }
        val wished = open.map { if (shares > 0) max(0.0, left) * who[it].first / shares else 0.0 }; val held = open.mapIndexed { n, at -> wished[n].coerceIn(who[at].second) }
        val over = held.sum() - wished.sum()
        val done = open.indices.filter { over == 0.0 || if (over > 0) held[it] > wished[it] else held[it] < wished[it] }
        for (n in done) { given[open[n]] = held[n]; left -= held[n] }
        open = open.filterIndexed { n, _ -> n !in done }
    }
    return given
}
