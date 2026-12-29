package us.nimbusxr.appd.blocks

import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.layout.AlignmentLine
import androidx.compose.ui.layout.LayoutCoordinates
import androidx.compose.ui.semantics.SemanticsModifier
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.unit.IntSize
import androidx.compose.ui.unit.toSize
import us.nimbusxr.appd.Names
import us.nimbusxr.appd.isNull
import us.nimbusxr.appd.json
import us.nimbusxr.appd.get
import us.nimbusxr.appd.list
import us.nimbusxr.appd.number
import us.nimbusxr.appd.text
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotSame
import org.junit.Assert.assertNull
import org.junit.Assert.assertSame
import org.junit.Assert.assertTrue
import org.junit.Test
import java.io.File
import java.time.Instant
import java.time.ZoneId
import java.time.format.DateTimeFormatter
import java.util.Locale

class BlocksTest {
    private fun block(said: String, was: Block? = null) = Block.all(listOf(json(said)), listOfNotNull(was)).single()

    @Test fun `what a condition says of a value on the screen`() {
        val said = json(File("../../schemas/conditions.json").readText())["cases"].list
        assertTrue(said.size > 10)
        for (one in said) for (so in listOf(true, false)) for (it in one[if (so) "holds" else "not"].list) assertEquals("${one["name"].text}: $it", so, Condition(one["condition"]).value.holds(it))
    }

    @Test fun `how faint a block is while what was pressed on it is on its way`() {
        val said = json(File("../../schemas/conditions.json").readText())["sending"].list
        assertTrue(said.size > 5)
        for (one in said) {
            val says = listOf(one["block"]["style"]) + Block.all(listOf(one["block"]), emptyList()).single().states.filter { it.first.state == Condition.State.Sending }.map { it.second }
            assertEquals(one["name"].text, one["opacity"].number, says.mapNotNull { it["opacity"].number }.lastOrNull())
        }
    }

    /** Two panels on a screen, which keeps what was put there: what a real one does is `ScreenTest`'s. */
    private class Made(override val name: String, private val all: MutableMap<String, JsonElement>, private val heeding: MutableList<(String) -> Unit>) : Names {
        private fun at(name: String) = if ("/" in name) name else "${this.name}/$name"
        override fun put(name: String, value: Any?) { if (value == null) all -= at(name) else all[at(name)] = value as JsonElement; heeding.toList().forEach { it(at(name)) } }
        override fun given(name: String) = all[at(name)]
        override fun heeds(changed: (String) -> Unit): AutoCloseable { heeding += changed; all.keys.filter { it.startsWith("$name/") }.forEach(changed); return AutoCloseable { heeding -= changed } }
    }

    @Test fun `whose value a name with a panel's is, where blocks go by it`() {
        val said = json(File("../../schemas/conditions.json").readText())["across"].list
        assertTrue(said.size > 10)
        for (one in said) {
            val all = mutableMapOf<String, JsonElement>(); val heeding = mutableListOf<(String) -> Unit>()
            val panels = listOf("loan", "desk").associateWith { Made(it, all, heeding) }; val stages = panels.mapValues { Stage(Entries()) }
            fun drawn(name: String) { stages.getValue(name).apply { heeds(panels[name]); take(json("""[{ "column": { "children": [] }, "values": ${one["begins"][name].takeIf { !it.isNull } ?: "{}"} }]""")) } }
            fun sees(panel: String, name: String) = stages.getValue(panel).entries.value(name)
            // (Whoever draws them has asked for what they go by before anything is put there.)
            for (name in panels.keys) if (one["late"].text != name) { drawn(name); one["sees"].list.filter { it.list[0].text == name }.forEach { sees(name, it.list[1].text) } }
            for ((panel, name, value) in one["put"].list.map { it.list }) stages.getValue(panel.text).entries.put(name.text, value, panels[panel.text])
            if (!one["late"].isNull) drawn(one["late"].text)
            for ((panel, name, value) in one["sees"].list.map { it.list }) {
                assertEquals("${one["name"].text}: ${name.text} in ${panel.text}", value, sees(panel.text, name.text))
                if (!value.isNull) assertTrue(one["name"].text, stages.getValue(panel.text).entries.holds(name.text, Condition.Value(equals = value)))
            }
        }
    }

    @Test fun `what an input has after somebody typed`() {
        val said = json(File("../../schemas/typed.json").readText())["cases"].list
        assertTrue(said.size > 10)
        for (one in said) {
            val has = one["typed"].list.fold(JsonNull as JsonElement) { was, words -> read(words.text, one["kind"].text, was) }
            assertTrue("${one["name"].text}: $has", same(one["is"], has)); assertEquals(one["name"].text, one["is"].text, has.text)
        }
    }

    @Test fun `a day has its year only where that is not this one`() {
        val said = json(File("../../schemas/days.json").readText())["cases"].list
        assertTrue(said.size > 10)
        for (one in said) {
            val at = { name: String -> Instant.parse(one[name].text).toEpochMilli() }
            val it = json(if (one["date"].isNull) """{ "time": ${at("time")} }""" else """{ "date": "${one["date"].text}" }""")
            val (day, year) = briefly(it, at("now"), ZoneId.of(one["zone"].text))!!
            // (The words are Android's own, which no test without a device has: here it is the day, and whether its year is said.)
            assertEquals(one["name"].text, one["is"].text, DateTimeFormatter.ofPattern(if (year) "MMM d, y" else "MMM d", Locale.US).format(day))
        }
    }

    @Test fun `what is as it was stays the same object`() {
        val row = { second: String -> """{ "row": { "children": [{ "text": { "value": "one" } }, { "text": { "value": "$second" } }] } }""" }
        val before = block(row("two")); val drawn = before.children; val after = block(row("three"), before)
        assertSame(before, block(row("two"), before))
        assertNotSame(before, after)
        assertSame(drawn[0], after.children[0])
        assertNotSame(drawn[1], after.children[1])
    }

    @Test fun `what somebody saw is the same object, also when nobody looked in between`() {
        val list = { last: String -> """{ "column": { "children": [{ "text": { "value": "one" } }, { "text": { "value": "$last" } }] } }""" }
        val first = block(list("two")); val seen = first.children[0]
        val after = block(list("four"), block(list("three"), first))
        assertSame(seen, after.children[0])
        assertEquals("four", after.children[1].it["value"].text)
    }

    @Test fun `a group that has a name keeps the buttons and the fields in it, and is heard as one where there are none`() {
        val said = { inside: String, more: String -> block("""{ "row": { "children": [{ "text": { "value": "Or" } }, { "column": { "children": [$inside] } }] }, "label": "Ways to find a book"$more }""").heard(false) as SemanticsModifier }
        val button = """{ "text": { "value": "Scan it" }, "press": { "to": "scan" } }"""; val field = """{ "input": { "name": "number" } }"""; val words = """{ "text": { "value": "Ask" } }"""
        for (one in listOf(button, field)) assertFalse(said(one, "").semanticsConfiguration.isClearingSemantics)
        for (one in listOf(words, button.dropLast(1) + """, "role": "none" }""")) assertTrue(said(one, "").semanticsConfiguration.isClearingSemantics)
        // One that is a button itself is heard as one, and what can be pressed or typed in it is heard as well.
        assertTrue(said(words, """, "press": { "to": "ways" }""").semanticsConfiguration.isClearingSemantics)
        for (one in listOf(button, field)) assertFalse(said(one, """, "press": { "to": "ways" }""").semanticsConfiguration.isClearingSemantics)
        assertTrue((block(words).heard(true, true) as SemanticsModifier).semanticsConfiguration.isClearingSemantics); assertFalse((block(button).heard(true, true) as? SemanticsModifier)?.semanticsConfiguration?.isClearingSemantics ?: false)
        assertEquals(listOf("Ways to find a book"), said(button, "").semanticsConfiguration[SemanticsProperties.ContentDescription])
        // With several to choose one of, whoever hears the screen is told how many there are.
        for ((one, several) in listOf(button to false, button.dropLast(1) + """, "role": "radio" }""" to true)) assertEquals(several, SemanticsProperties.SelectableGroup in said(one, "").semanticsConfiguration)
    }

    @Test fun `the same look is worked out once`() {
        val looks = mutableMapOf<JsonObject, Style>(); val said = """{ "text": {}, "style": { "color": "ink", "fontSize": 20 }, "states": [{ "state": "pressed", "style": { "fontSize": 21 } }] }"""
        val one = block(said); val other = block(said)
        assertSame(one.style(0, looks), other.style(0, looks))
        assertSame(one.style(1, looks), other.style(1, looks))
        assertEquals(listOf(20.0, 21.0), listOf(one.style(0, looks).fontSize, one.style(1, looks).fontSize))
    }

    @Test fun `the narrower word counts more, and the later style`() {
        val it = block("""{ "text": {}, "style": { "paddingLeft": 1, "padding": 5, "paddingX": 3 }, "states": [{ "state": "pressed", "equals": null, "style": { "padding": 9 } }, { "state": "glowing", "style": { "padding": 7 } }] }""")
        assertEquals(Edges(1.0, 5.0, 3.0, 5.0), it.style(0).padding)
        assertEquals(Edges(1.0, 9.0, 3.0, 9.0), it.style(1).padding)
        assertEquals(listOf(false, true), it.states.map { it.first.unknown })
    }

    @Test fun `a block looks otherwise while the keys are at it, whatever is in it`() {
        val it = block("""{ "row": {}, "style": { "marginRight": -240 }, "states": [{ "state": "focused", "style": { "marginRight": 0 } }] }"""); val around = Around(Stage(Entries()), false, 300.0, false, false)
        assertEquals(listOf(-240.0, 0.0), listOf(false, true).map { there -> around.style(it, Within(focused = there)).margin.right })
    }

    @Test fun `what nobody knows is a block with nothing in it`() {
        val it = block("""{ "hologram": {}, "fallback": { "text": { "value": "here" } } }""")
        assertEquals(Kind.Unknown, it.kind)
        assertEquals(Kind.Text, it.fallback?.kind)
    }

    @Test fun `a press that leads nowhere is none`() {
        assertTrue(block("""{ "text": {}, "press": {} }""").press.isNull)
        assertTrue(block("""{ "text": {}, "press": { "to": null, "body": null } }""").press.isNull)
        assertTrue(!block("""{ "text": {}, "press": { "put": { "stars": 1 } } }""").press.isNull)
    }

    @Test fun `letters on the accent can be read`() {
        assertEquals(Color.White, Theme(json("""{ "accent": "#1d4ed8" }""")).color("onAccent", false))
        assertEquals(Color.Black, Theme(json("""{ "accent": "#7ea2ff" }""")).color("onAccent", false))
        assertEquals(Color.Red, Theme(json("""{ "accent": "#000000", "onAccent": "#ff0000" }""")).color("onAccent", true))
    }

    @Test fun `the theme has letters under a word, and what is said beside it counts more`() {
        val theme = Theme(json("""{ "textStyle": { "title": { "fontFamily": "serif", "fontSize": 26 } } }"""))
        val it = Letters().with(block("""{ "text": {}, "style": { "textStyle": "title", "fontWeight": 700 } }""").style(0), theme)
        assertEquals(listOf(26.0, 700, "serif"), listOf(it.size, it.weight, it.family))
        assertEquals(24.0, Letters().with(block("""{ "text": {}, "style": { "textStyle": "title" } }""").style(0), Theme()).size, 0.0)
    }

    @Test fun `a table gives up the column with the highest rank first`() {
        val said = json("""[{}, { "rank": 1 }, { "rank": 2, "align": "end" }]""").list
        fun shown(room: Double) = Columns.of(said, Measures.Known(listOf(100.0, 80.0, 60.0), room), 10.0, Measures())
        assertEquals(listOf(0, 1, 2), shown(260.0).shown)
        assertEquals(listOf(0, 1), shown(259.0).shown)
        assertEquals(listOf(0), shown(120.0).shown)
        // What is left is shared by all of them.
        assertEquals(listOf(110.0, 90.0, 70.0), shown(290.0).widths)
    }

    @Test fun `a day is the same day everywhere`() {
        val zone = java.util.TimeZone.getDefault()
        try {
            val said = listOf("Pacific/Auckland", "America/Los_Angeles").map { java.util.TimeZone.setDefault(java.util.TimeZone.getTimeZone(it)); day("2027-01-07") }
            assertEquals(1, said.toSet().size); assertTrue(said[0], "7" in said[0].replace("2027", ""))
        } finally { java.util.TimeZone.setDefault(zone) }
        assertEquals(listOf("", ""), listOf(day("2027-01-07T00:00:00Z"), day("7.1.2027")))
    }

    /** Rows r1, r2… as a component says them, and one of them with a word of its own. */
    private fun rows(numbers: IntRange, marked: Int = 0) = numbers.map { json("""{ "key": "r$it", "text": { "value": "${if (it == marked) "Marked" else "Row"}" } }""") }
    private fun keys(parts: Parts) = parts.rows.map { it["key"].text }
    private fun after(row: Int) = json("""{ "after": $row }""")
    private fun answer(blocks: List<JsonElement>, more: JsonElement = JsonNull) = listOf(JsonObject(mapOf("blocks" to JsonArray(blocks), "more" to more)))

    @Test fun `what somebody sees of a list is asked for again when something changed`() {
        val list = Parts(); list.begin(rows(1..3), after(3))
        for ((from, more) in listOf(4 to after(6), 7 to after(9))) list.came(answer(rows(from..from + 2), more), list.wanted(emptySet(), true)!!)
        assertEquals((1..9).map { "r$it" }, keys(list))
        assertNull("nothing changed, nothing is asked", list.wanted(setOf("r5", "r6"), false))

        list.changed()
        val second = list.wanted(setOf("r5", "r6"), false)!!
        assertEquals("one part is in sight", after(3), second.ask)
        list.came(answer(rows(4..6, marked = 5), after(6)), second)
        assertEquals(rows(1..9, marked = 5), list.rows)
        assertNull("what is out of sight waits", list.wanted(setOf("r5"), false))
        list.came(answer(rows(7..9).filterIndexed { at, _ -> at != 1 }), list.wanted(setOf("r8"), false)!!)
        assertEquals("one that is gone is gone", listOf("r1", "r2", "r3", "r4", "r5", "r6", "r7", "r9"), keys(list))
        assertTrue(list.more.isNull)
    }

    @Test fun `a list leaves nothing out when a row comes in`() {
        val list = Parts(); list.begin(rows(2..4), after(4))
        list.came(answer(rows(5..7), after(7)), list.wanted(emptySet(), true)!!)
        list.begin(rows(1..3), after(3))
        assertEquals("the one that was the last of the first is the first of the next", (1..7).map { "r$it" }, keys(list))
        assertEquals("and that is asked for from where it begins now", after(3), list.wanted(setOf("r6"), false)?.ask)
        list.begin(rows(1..2), JsonNull)
        assertEquals("nothing follows any more", listOf("r1", "r2"), keys(list))
        list.begin(rows(20..22), after(22))
        assertEquals("another list", listOf("r20", "r21", "r22"), keys(list))
    }

    @Test fun `a table is as high at once as it will be`() {
        val columns = Columns.of(listOf(json("{}"), json("{}")), Measures.Known(), 10.0, Measures())
        assertEquals(listOf(60.0, 40.0), columns.alone(listOf(50.0, 30.0), 100.0))
        assertEquals(listOf(70.0, 30.0), columns.alone(listOf(150.0, 30.0), 100.0))
    }

    @Test fun `the first row of a table stays where the table says so`() {
        val rows = """"rows": [{ "key": "names", "row": {} }, { "key": "emma", "row": {} }]"""
        assertEquals("names", block("""{ "table": { "header": true, $rows } }""").header?.id)
        assertNull(block("""{ "table": { $rows } }""").header)
        assertNull(block("""{ "table": { "header": true, "rows": [] } }""").header)
    }
    @Test fun `what stays goes along with the page, and no farther than what it is in`() {
        // A row of 40 at the top of a table of 1000, on a page that shows 500 of it and begins at 100.
        fun by(table: Int, top: Int = 0, bar: Int = 0) = down(Placed(40, 0, Placed(1000, table, Placed(500, 100, null))), top, bar)
        assertEquals("not scrolled that far", 0, by(50))
        assertEquals("it stands at the edge", 300, by(-300))
        assertEquals("so far from the edge", 312, by(-300, top = 12))
        assertEquals("below the clock", 320, by(-300, bar = 120))
        assertEquals("the table ends", 960, by(-980))
    }
    /** So high, so far down in what it is in. */
    private class Placed(high: Int, private val y: Int, private val inside: Placed?) : LayoutCoordinates {
        private val top: Float get() = y + (inside?.top ?: 0f)
        override val size = IntSize(300, high)
        override val providedAlignmentLines = emptySet<AlignmentLine>()
        override val parentLayoutCoordinates get() = inside
        override val parentCoordinates get() = inside
        override val isAttached = true
        override fun windowToLocal(relativeToWindow: Offset) = relativeToWindow - Offset(0f, top)
        override fun localToWindow(relativeToLocal: Offset) = relativeToLocal + Offset(0f, top)
        override fun localToRoot(relativeToLocal: Offset) = localToWindow(relativeToLocal)
        override fun localPositionOf(sourceCoordinates: LayoutCoordinates, relativeToSource: Offset) = windowToLocal(sourceCoordinates.localToWindow(relativeToSource))
        override fun localPositionOf(sourceCoordinates: LayoutCoordinates, relativeToSource: Offset, includeMotionFrameOfReference: Boolean) = localPositionOf(sourceCoordinates, relativeToSource)
        override fun localBoundingBoxOf(sourceCoordinates: LayoutCoordinates, clipBounds: Boolean) = Rect(localPositionOf(sourceCoordinates, Offset.Zero), sourceCoordinates.size.toSize())
        override fun get(alignmentLine: AlignmentLine) = AlignmentLine.Unspecified
    }

    @Test fun `who may not have so little takes it from the others`() {
        val any = 0.0..1000.0
        assertEquals(listOf(100.0, 200.0), shared(300.0, listOf(1.0 to any, 2.0 to any)))
        assertEquals(listOf(200.0, 50.0, 50.0), shared(300.0, listOf(1.0 to 200.0..1000.0, 1.0 to any, 1.0 to any)))
        assertEquals(listOf(40.0, 260.0), shared(300.0, listOf(1.0 to 0.0..40.0, 1.0 to any)))
        assertEquals("more than there is", listOf(80.0, 80.0), shared(100.0, listOf(1.0 to 80.0..1000.0, 1.0 to 80.0..1000.0)))
    }
}
