/**
 * A starter package of building blocks: a button that looks like one, a sheet, a carousel. Each is a function over `appd.blocks` and no more
 * than that, so any app draws them as they are, and a team that wants its own look writes its own, or copies one of these and changes it.
 *
 * ```
 * import pieces.blocks.button
 *
 * button("Borrow", post("/loans", obj("book" to "emma")))
 * ```
 *
 * The colours are words of the application's theme: `ink`, `soft`, `paper`, `line`, `accent`, `onAccent`, and `danger` for what was refused
 * and what takes something away.
 */
package pieces.blocks

import appd.blocks.*
import kotlinx.serialization.json.JsonObject
import kotlin.math.floor
import kotlin.math.max

/** What is said first, in large letters. */
fun title(words: String) = title(text(words))
/** The same, of what somebody chose or typed: `title(chosen("name"))`. */
fun title(chosen: JsonObject) = title(text(chosen))
private fun title(words: Block) = words.role(Role.Heading).style(Style(textStyle = TextStyle.Title))

/** Something to press, which looks like it: `button("Borrow", post("/loans", obj("book" to "emma")))`. */
fun button(label: String, press: Press) = button(text(label).press(press))
/** The same, for one that goes to a screen, `button("Emma", to("book", "id" to "emma"))`, or does what an `action` does. */
fun button(label: String, press: JsonObject) = button(text(label).press(press))
private fun button(pressed: Block) = pressed
    .role(Role.Button)
    .style(Style(textStyle = TextStyle.Headline, color = "onAccent", background = "accent", paddingX = 18.0, paddingY = 11.0, borderRadius = 12.0, alignSelf = Align.Start))
    .on(StateName.Pressed, Style(opacity = 0.8))
    .on(StateName.Sending, Style(opacity = 0.5))
    .transition(120.0)

/** Something to type, what it is called above it, and below it why it was refused: `field("to", "Reader")`, or
 *  `field("mail", "E-mail", InputKind.Email, "ada@example.org")`. */
fun field(name: String, label: String, kind: InputKind? = null, placeholder: String? = null) = column(
    text(label).role(Role.None).style(Style(textStyle = TextStyle.Caption, color = "soft")),
    input(name, kind, placeholder)
        .label(label)
        .style(Style(padding = 12.0, borderRadius = 12.0, borderWidth = 1.0, borderColor = "line"))
        .on(StateName.Focused, Style(borderColor = "accent"))
        .on(StateName.Refused, Style(borderColor = "danger")),
    refusal(name).style(Style(textStyle = TextStyle.Caption, color = "danger")),
).style(Style(gap = 6.0))

/** A sheet that comes up from the lower edge of the screen, over everything else, and is dragged down again. It is there while the value [name] is
 *  less than 1: `button("Lend it", put("lend", 0))` opens it, and `put("lend", 1)` closes it. */
fun sheet(name: String, label: String, children: List<Block>): Block {
    val handle = row().style(Style(width = points(40), height = 5.0, borderRadius = 3.0, background = "line", alignSelf = Align.Center))
    val sheet = column(listOf(handle) + children)
        .style(Style(flex = 1.0, maxWidth = 560.0, padding = 20.0, paddingTop = 10.0, paddingBottom = 32.0, gap = 16.0, borderRadius = 28.0, background = "paper", boxShadow = shadow(-6.0)))
        .drag(Drag(y = Dragged(name = name, ofSize = true, stops = listOf(stop(0.0, ""), stop(1.0, "Close")))))
        .follow(Follow(translateY = along(name)))
    return over(
        dark().follow(Follow(opacity = between(name, listOf(0.0, 1.0), listOf(0.45, 0.0)))),
        row(sheet).style(Style(alignSelf = Align.End, justifyContent = Align.Center)),
        close = put(name, 1),
    ).label(label).value(name, 1).show(below(name, 1.0))
}
fun sheet(name: String, label: String, vararg children: Block) = sheet(name, label, children.toList())

/** A question in the middle of the screen, over everything else. It is there while the value [name] is `true`: `button("Remove it",
 *  put("sure", true))` opens it, and `put("sure", false)` closes it. */
fun dialog(name: String, label: String, children: List<Block>): Block {
    val dialog = column(children).style(Style(alignSelf = Align.Center, justifySelf = Align.Center, maxWidth = 420.0, margin = 24.0, padding = 24.0, gap = 16.0, borderRadius = 24.0, background = "paper", boxShadow = shadow(6.0)))
    return over(dark().style(Style(opacity = 0.45)), dialog, close = put(name, false)).label(label).show(equals(name, true)).transition(150.0)
}
fun dialog(name: String, label: String, vararg children: Block) = dialog(name, label, children.toList())

private fun dark() = row().role(Role.None).style(Style(background = "#000000"))
private fun shadow(y: Double) = Shadow(y = y, blur = 30.0, color = "#00000033")
/** Where what is dragged comes to rest, and what it is to go there, if that is to be a button too. */
private fun stop(at: Double, label: String, press: Press? = null) = Stop(at, label.ifEmpty { null }, press)
/** It goes with the number of that name, counted in the block's own size. */
private fun along(name: String) = Followed(name, ofSize = true)
private fun between(name: String, from: List<Double>, to: List<Double>) = Followed(name, from = from, to = to)

/** One beside the other, each so wide: `points(264)`, or `percent(80)` of the row. It stops at each. What is all in sight is as large as it is, and
 *  what is only coming in is smaller and fainter. Dots below say how far one is: the first at the beginning, the last at the end. Where all of them
 *  are in sight at once there are none. */
fun carousel(name: String, width: Width, children: List<Block>): Block {
    val far = 1.0 / (max(children.size, 2) - 1)
    val dots = children.indices.map { n ->
        val from = (n - 0.5) * far
        val to = (n + 0.5) * far
        row().style(Style(width = points(8), height = 8.0, borderRadius = 4.0, background = "ink"))
            .follow(Follow(opacity = between(name, listOf(from, from, to, to), listOf(0.25, 1.0, 1.0, 0.25))))
    }
    // (A place around each that does not grow smaller: that is where it stops.)
    fun coming(to: Double) = between("block/sight", listOf(0.0, 1.0), listOf(1.0, to))
    val all = children.map { column(column(it).follow(Follow(scale = coming(0.92), opacity = coming(0.6)))).style(Style(width = width)) }
    return column(
        scroll(Direction.Row, all, name = name, ofAll = true, snap = true).style(Style(gap = 12.0)),
        row(dots).role(Role.None).style(Style(gap = 8.0, justifyContent = Align.Center)).show(atLeast(name, 0.0)),
    ).style(Style(gap = 12.0))
}
fun carousel(name: String, width: Width, vararg children: Block) = carousel(name, width, children.toList())

/** A block that is swiped away to the left. What lies under it says so, [label], and from half of the way on that letting go does it. Where the press
 *  is refused, the block comes back. For whoever has no finger on it a button that does the same comes into its upper corner, where the mouse is, or
 *  the focus of the keys. */
fun swiped(name: String, block: Block, label: String, press: Press): Block {
    // (So far beside the block the button is otherwise, cut off, where a finger does not get at it.)
    val beside = 240.0
    val under = row(text(label).role(Role.None).style(Style(color = "paper", fontWeight = 600.0, opacity = 0.6)).on(below(name, -0.5), Style(opacity = 1.0, scale = 1.08)).transition(120.0))
    // (It is called what the stop is called, or there would be two buttons for one thing.)
    val instead = button(label, press).style(Style(top = 10.0, right = 10.0, maxWidth = beside - 20, fontSize = 15.0, paddingX = 14.0, paddingY = 8.0, background = "danger", color = "paper"))
    val there = Style(marginRight = 0.0, paddingRight = 0.0)
    val both = layers(block, instead).style(Style(marginRight = -beside, paddingRight = beside)).on(StateName.Hover, there).on(StateName.Focused, there).transition(200.0)
    return layers(
        under.style(Style(justifyContent = Align.End, alignItems = Align.Center, paddingX = 20.0, borderRadius = 24.0, background = "danger"))
            .follow(Follow(opacity = between(name, listOf(-0.02, 0.0), listOf(1.0, 0.0)))),
        // (What lies under it is not seen through it.)
        column(both).style(Style(background = "paper", overflow = Overflow.Hidden))
            .drag(Drag(x = Dragged(name = name, ofSize = true, stops = listOf(stop(0.0, ""), stop(-1.0, label, press)))))
            .follow(Follow(translateX = along(name))),
    ).style(Style(overflow = Overflow.Hidden))
}

/** A title that stays at the upper edge while the screen is scrolled, and is smaller there. Its panel goes to the edge: `edge = true`. */
fun heading(words: String) = heading(title(words))
/** The same, of what somebody chose or typed: `heading(chosen("name"))`. */
fun heading(chosen: JsonObject) = heading(title(chosen))
private fun heading(title: Block): Block {
    // (It becomes smaller around its middle, and so it moves by half of what it loses.)
    val scrolled = listOf(0.0, 72.0)
    return column(title.style(Style(textStyle = TextStyle.LargeTitle, width = points(300)))
        .follow(Follow(scale = between("screen/top", scrolled, listOf(1.0, 0.6)), translateX = between("screen/top", scrolled, listOf(0.0, -60.0)))))
        .sticky()
        .style(Style(top = -56.0, height = 112.0, justifyContent = Align.End, padding = 16.0, background = "paper"))
}

/** A line through these numbers, from edge to edge, that one slides along: what stands above it is what the one under the finger is called.
 *  `chart("month", "How often it was lent", listOf("3 in May" to 3.0, "5 in June" to 5.0))`. */
fun chart(name: String, label: String, points: List<Pair<String, Double>>): Block {
    val last = (max(points.size, 2) - 1).toDouble()
    val most = points.fold(1.0) { most, (_, n) -> max(most, n) }
    fun half(i: Int, by: Double) = (i + by) / last
    val line = points.withIndex().joinToString("L") { (i, point) -> "${tenths(i * 300.0 / last)} ${tenths(96.0 - point.second / most * 88.0)}" }
    val words = points.mapIndexed { i, (says) -> text(says).role(Role.None).style(Style(justifySelf = Align.End)).show(atLeast(name, half(i, -0.5)).copy(below = half(i, 0.5))) }
    val stops = points.mapIndexed { i, (says) -> stop(half(i, 0.0), says) }
    return column(
        row(text(label).style(Style(textStyle = TextStyle.Headline, flex = 1.0)), layers(*words.toTypedArray())),
        layers(
            path("M$line", listOf(0, 0, 300, 100), Fit.Fill).style(Style(stroke = "accent", strokeWidth = 1.5)),
            row(row().style(Style(width = points(2), borderRadius = 1.0, background = "ink"))).follow(Follow(translateX = along(name))),
        )
            .label(label)
            .value(name, 1)
            // (The line is in a row as wide as all of it, which stands out where that is moved. And a finger a little beside the chart is on its first
            // or last point.)
            .style(Style(height = 140.0, overflow = Overflow.Hidden, marginX = -8.0, paddingX = 8.0))
            .drag(Drag(x = Dragged(name = name, ofSize = true, jump = true, stops = stops.ifEmpty { null }))),
    ).style(Style(gap = 12.0))
}

/** With one digit behind the point, which Kotlin has no word for here: the nearer one, or of two as near the even one. Nothing in it is rounded on the
 *  way, as `n * 10` would be. */
private fun tenths(n: Double): String {
    val down = floor(n * 10).toLong()
    val half = 2 * down + 1 // of a twentieth
    val over = (n * 16 - half) + n * 4
    val all = if (over > 0 || over == 0.0 && down % 2 == 1L) down + 1 else down
    return "${all / 10}.${all % 10}"
}
