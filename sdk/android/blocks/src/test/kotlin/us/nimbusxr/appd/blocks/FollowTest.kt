package us.nimbusxr.appd.blocks

import androidx.compose.runtime.AbstractApplier
import androidx.compose.runtime.BroadcastFrameClock
import androidx.compose.runtime.Composition
import androidx.compose.runtime.Recomposer
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshots.Snapshot
import androidx.compose.runtime.snapshots.SnapshotStateObserver
import us.nimbusxr.appd.isNull
import us.nimbusxr.appd.json
import us.nimbusxr.appd.text
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.CoroutineStart
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.cancel
import kotlinx.coroutines.launch
import kotlinx.serialization.json.JsonObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/** What goes along with a finger. The finger and the time are the test's: nothing here waits. */
class FollowTest {
    /** A stage with these blocks, whose dragged ones are there and so many points wide. */
    private fun stage(said: String, size: Double = 100.0, there: Boolean = true) = Stage(Entries()).apply {
        launch = { CoroutineScope(Dispatchers.Unconfined).launch(start = CoroutineStart.UNDISPATCHED, block = it) }
        motion.time = { 0.0 }
        take(json("[$said]"))
        if (there) for (one in drags.values) motion.begins(one) { if (one.ofSize) size else 1.0 }
    }
    private fun Stage.at(name: String) = entries.quietly(name) ?: Double.NaN
    private fun Stage.put(name: String, value: Number) = press(json("""{ "put": { "$name": $value } }"""))
    /** Lets the time go by that a block takes to its place, in frames, and says where it was on each. */
    private fun Stage.ends(name: String): List<Double> { val seen = mutableListOf<Double>(); var now = 8.0; while (motion.step(now) && now < 5000) { seen += at(name); now += 8 }; return seen }
    /** A loan that is given back once it was pulled by its whole width. */
    private fun loan(press: String = """{ "put": { "given": "emma" } }""") =
        """{ "column": {}, "drag": { "x": { "name": "emma", "ofSize": true, "stops": [{ "at": 0 }, { "at": -1, "label": "Give it back", "press": $press }] } } }"""

    // ---- whose it is -----------------------------------------------------------------------------

    private class Nowhere : AbstractApplier<Unit>(Unit) {
        override fun insertTopDown(index: Int, instance: Unit) {}
        override fun insertBottomUp(index: Int, instance: Unit) {}
        override fun remove(index: Int, count: Int) {}
        override fun move(from: Int, to: Int, count: Int) {}
        override fun onClear() {}
    }
    @Test fun `what was typed, chosen or opened is not there for whoever signs in next`() {
        val frames = BroadcastFrameClock(); val composer = Recomposer(Dispatchers.Unconfined + frames); val scope = CoroutineScope(Dispatchers.Unconfined + frames)
        scope.launch(start = CoroutineStart.UNDISPATCHED) { composer.runRecomposeAndApplyChanges() }
        // (They were not the first to use this app.)
        var who by mutableStateOf(3); var said by mutableStateOf("one"); var drawn: Pair<String, Entries>? = null
        fun next() { Snapshot.sendApplyNotifications(); frames.sendFrame(0) }
        Composition(Nowhere(), composer).setContent { val now = said; ForWhoever(who) { drawn = now to rememberSaveable(saver = Entries.Kept) { Entries() } } }
        val ada = drawn!!.second
        ada.put("note", json("\"of Ada\""), null, typed = true); ada.put("sheet", json("0"), null)
        said = "two"; next()
        assertEquals("two" to ada, drawn)
        who = 4; next()
        assertTrue(drawn.second !== ada)
        assertTrue(drawn.second.value("note").isNull && drawn.second.value("sheet").isNull)
        composer.cancel(); scope.cancel()
    }

    // ---- what is said ----------------------------------------------------------------------------

    @Test fun `an input has what its component said for it, until somebody types`() {
        val field = """"input": { "name": "title" }"""
        for (says in listOf("""{ $field, "values": { "title": "Emma" } }""", """{ "column": { "children": [{ $field }] }, "values": { "title": "Emma" } }""", """{ "input": { "name": "title", "value": "Emma" } }""")) {
            val stage = Stage(Entries())
            fun title() = stage.entries.value("title").text
            stage.take(json("[$says]"))
            assertEquals(says, "Emma", title())
            stage.entries.put("title", json("\"Emma, or\""), null, typed = true)
            stage.take(json("""[{ "column": { "children": [$says, { "text": { "value": "Something else is new" } }] } }]"""))
            assertEquals("what was typed stays: $says", "Emma, or", title())
            stage.take(json("[${says.replace("Emma", "Persuasion")}]"))
            assertEquals("its component says something else: $says", "Persuasion", title())
            stage.take(json("[{ $field }]"))
            assertEquals("its component says nothing any more: $says", "", title())
        }
    }
    @Test fun `straight from point to point, and held at the ends`() {
        val line = Follower.all(json("""{ "opacity": { "${'$'}value": "n", "from": [-1, 0, 2], "to": [0, 1, 0.5] } }""")).single()
        assertEquals(listOf(0.0, 0.0, 0.5, 1.0, 0.75, 0.5, 0.5), listOf(-5.0, -1.0, -0.5, 0.0, 1.0, 2.0, 9.0).map(line::along))
        val itself = Follower.all(json("""{ "translateX": { "${'$'}value": "n", "ofSize": true } }""")).single()
        assertEquals(-0.3, itself.along(-0.3), 0.0)
        assertTrue(itself.share)
        // At a point that is there twice it jumps.
        val jumps = Follower.all(json("""{ "scale": { "${'$'}value": "n", "from": [0, 1, 1, 2], "to": [1, 1, 2, 2] } }""")).single()
        assertEquals(listOf(1.0, 2.0), listOf(0.99, 1.0).map(jumps::along))
    }

    @Test fun `how much of it is in sight`() {
        // One of 200 that begins at 1000, where 500 are in sight: it comes in from 500 on, all of it is there from 700 to 1000, and at 1200 it is gone.
        assertEquals(listOf(1.0, 1.0, 0.5, 0.0, 0.0, 0.0, -0.25, -1.0, -1.0), listOf(0, 500, 600, 700, 850, 1000, 1050, 1200, 5000).map { inSight(it - 1000.0, 200.0, 500.0) + 0.0 })
        // One that is larger than its place is all there while it fills it.
        assertEquals(listOf(0.8, 0.5, 0.0, 0.0, -0.5, -1.0), listOf(600, 750, 1000, 1500, 1750, 2000).map { inSight(it - 1000.0, 1000.0, 500.0) + 0.0 })
        assertEquals(listOf(0.0, 0.0), listOf(inSight(0.0, 200.0, 0.0), inSight(0.0, 0.0, 500.0)))
    }

    @Test fun `of many that go by a number, those hear of it that come to something else`() {
        val stage = stage("""{ "column": {} }"""); val told = mutableSetOf<Int>(); val observer = SnapshotStateObserver { it() }
        val cards = (0 until 200).map { at -> Follower.all(json("""{ "scale": { "${'$'}value": "row", "from": [${at - 1}, $at, ${at + 1}], "to": [0.9, 1, 0.9] } }""")).come(stage.motion::now) }
        stage.entries.put("row", 0.0); Snapshot.sendApplyNotifications(); observer.start()
        cards.forEachIndexed { at, words -> observer.observeReads(at, { told += it }) { words.forEach { (_, now) -> now.value } } }
        stage.entries.put("row", 0.5); Snapshot.sendApplyNotifications(); observer.stop()
        assertEquals(setOf(0, 1), told)
    }

    @Test fun `outside of a scroll all of it is in sight`() {
        val stage = stage("""{ "column": {} }"""); val line = Follower.all(json("""{ "scale": { "${'$'}value": "block/sight", "from": [0, 1], "to": [1, 0.92] } }""")).single()
        assertEquals(1.0, stage.motion.now(line), 0.0)
        stage.motion.still = true
        assertEquals(1.0, stage.motion.now(line), 0.0)
    }

    @Test fun `where nothing is to scroll there is no number`() {
        val entries = Entries(); var at: Double? = null
        entries.goesBy("new") { at }
        assertNull(entries.number("new"))
        assertTrue(entries.value("new").isNull)
        assertFalse(Condition.Value(atLeast = 0.0).holds(entries.value("new")))
        at = 0.0
        assertTrue(Condition.Value(atLeast = 0.0).holds(entries.value("new")))
    }

    @Test fun `it stops at one that begins, or at the end`() {
        val begins = listOf(0, 222, 444, 666, 888)
        assertEquals(listOf(0, 0, 222, 444, 500, 500), listOf(0f, 100f, 120f, 460f, 480f, 9000f).map { Snaps.nearest(begins, it, 500) })
        assertNull(Snaps.nearest(emptyList(), 5f, 9))
    }

    @Test fun `what was chosen in a piece stays when something was done with it`() {
        val stage = Stage(Entries()); val block = stage.take(json("""[{ "piece": { "name": "scene", "says": {} } }]""")).single(); val left = json("\"left\"")
        Piece("scene", block, Within(), Around(stage, false, 300.0, false, false)).happened("pressed", mapOf("box" to left))
        stage.entries.finish("box", left, null)
        assertEquals(left, stage.entries.value("box"))
        // (And what was typed is gone, as ever.)
        stage.entries.put("note", left, null, typed = true); stage.entries.finish("note", left, null)
        assertTrue(stage.entries.value("note").isNull)
    }

    @Test fun `what is held, or found by a piece, does nothing once it is gone`() {
        fun row(says: String) = """{ "column": { "children": [{ "key": "row", "row": {}, "label": "$says", "hold": { "put": { "held": "$says" } } }] } }"""
        fun piece(says: String) = """{ "text": {}, "fallback": { "piece": { "name": "scene", "says": { "of": "$says" } } } }"""
        for (goes in listOf<Stage.() -> Unit>({ take(json("[]")) }, { drawn = false })) {
            val stage = Stage(Entries()); val (rows, over) = stage.take(json("[${row("one")}, ${piece("one")}]")); val row = rows.children.single()
            val found = Piece("scene", over.fallback!!, Within(), Around(stage, false, 300.0, false, false))
            // It is the same one while its component says something else of it.
            stage.take(json("[${row("two")}, ${piece("two")}]")); stage.hold(row); found.happened("found", mapOf("code" to json("\"first\"")))
            assertEquals(listOf("one", "first"), listOf("held", "code").map { stage.entries.value(it).text })
            stage.entries.put("held", json("\"\""), null)
            stage.goes(); stage.hold(row); found.happened("found", mapOf("code" to json("\"second\"")))
            assertEquals(listOf("", "first"), listOf("held", "code").map { stage.entries.value(it).text })
        }
    }

    @Test fun `what cannot be followed is left out`() {
        val value = "\"\$value\": \"n\""
        for (wrong in listOf(
            """{ "width": { $value } }""", """{ "scale": 2 }""", """{ "scale": { $value, "from": [0, 1], "to": [0] } }""", """{ "scale": { $value, "from": [1, 0], "to": [0, 1] } }""",
            """{ "scale": { $value, "from": [0], "to": [0] } }""", """{ "scale": { $value, "from": [0, 1] } }""",
        )) assertEquals(wrong, emptyList<Follower>(), Follower.all(json(wrong)))
    }

    @Test fun `a drag goes as far as its stops, or as it is told`() {
        val (x, y) = Dragged.all(json("""{ "x": { "name": "a", "stops": [{ "at": 1 }, { "at": -1 }] }, "y": { "name": "b", "min": 0 } }"""))
        assertEquals(listOf("a" to true, "b" to false), listOf(x, y).map { it.name to it.across })
        assertEquals(listOf(-1.0, 0.5, 1.0), listOf(-7.0, 0.5, 7.0).map(x::within))
        assertEquals(listOf(0.0, 700.0), listOf(-7.0, 700.0).map(y::within))
        assertNull(y.nearest(3.0))
        assertEquals("without a name nobody could go by it", emptyList<Dragged>(), Dragged.all(json("""{ "x": { "stops": [] } }""")))
    }

    // ---- let go ----------------------------------------------------------------------------------

    @Test fun `pulled a little it goes back, and nothing is done`() {
        val stage = stage(loan()); val says = stage.drags.getValue("emma")
        assertEquals(0.0, stage.at("emma"), 0.0)
        assertEquals(0.0, stage.motion.takes("emma"), 0.0)
        stage.motion.moves(says, -0.3)
        assertEquals(-0.3, stage.at("emma"), 0.0)
        stage.motion.rests(says)
        val way = stage.ends("emma")
        assertTrue("it takes a moment, and less than half a second: ${way.size}", way.size in 10..60)
        assertEquals(way.sorted(), way)
        assertEquals(0.0, stage.at("emma"), 0.0)
        assertNull(stage.entries.known("given"))
    }

    @Test fun `pulled farther, or thrown, it is done`() {
        for ((pulled, speed) in listOf(-0.6 to 0.0, -0.2 to -0.004)) {
            val stage = stage(loan()); val says = stage.drags.getValue("emma")
            stage.motion.takes("emma")
            stage.motion.moves(says, pulled)
            stage.motion.rests(says, speed = speed)
            assertNull("not before it is there", stage.entries.known("given"))
            assertTrue("it does not go beyond where it is to be", stage.ends("emma").all { it >= -1 })
            assertEquals(-1.0, stage.at("emma"), 0.0)
            assertEquals("emma", stage.entries.known("given")?.text)
        }
    }

    @Test fun `whoever does not drag chooses a stop by its name`() {
        val stage = stage(loan()); val offered = Block.all(listOf(json(loan())), emptyList()).single().stops
        assertEquals("one without a label is nothing to choose", listOf("Give it back"), offered.map { (_, stop) -> stop.label })
        val (says, stop) = offered.single()
        stage.motion.goes(says, stop)
        assertNull("not before it is there", stage.entries.known("given"))
        stage.ends("emma")
        assertEquals(-1.0, stage.at("emma"), 0.0)
        assertEquals("emma", stage.entries.known("given")?.text)
    }

    @Test fun `a finger catches what is on its way`() {
        val stage = stage(loan()); val says = stage.drags.getValue("emma")
        stage.motion.moves(says, -0.4)
        stage.motion.rests(says)
        stage.motion.step(60.0)
        val caught = stage.at("emma")
        assertTrue(caught > -0.4 && caught < 0)
        assertTrue(stage.motion.stops("emma"))
        assertFalse(stage.motion.step(500.0))
        assertEquals(caught, stage.at("emma"), 0.0)
        assertFalse(stage.motion.stops("emma"))
    }

    @Test fun `whoever wants less to move sees it there at once`() {
        val stage = stage(loan()); val says = stage.drags.getValue("emma")
        stage.motion.still = true
        stage.motion.moves(says, -0.4)
        stage.motion.rests(says)
        assertEquals(0.0, stage.at("emma"), 0.0)
        assertFalse(stage.motion.step(8.0))
    }

    @Test fun `it is not there any more, and neither is its number`() {
        val stage = stage(loan()); val says = stage.drags.getValue("emma")
        stage.motion.moves(says, -1.0)
        stage.motion.ends("emma")
        assertNull(stage.entries.quietly("emma"))
        stage.motion.begins(says) { 100.0 }
        assertEquals(0.0, stage.at("emma"), 0.0)
    }

    // ---- put -------------------------------------------------------------------------------------

    private val open = """{ "${'$'}value": "sheet", "below": 1 }"""
    private val page = """{ "column": { "children": [{ "column": {}, "drag": { "y": { "name": "sheet", "ofSize": true, "stops": [{ "at": 0 }, { "at": 1 }] } }, "show": $open }] }, "values": { "sheet": 1 } }"""

    @Test fun `a sheet comes up, and goes down, when it is put`() {
        val stage = stage(page, there = false); val says = stage.drags.getValue("sheet"); val shown = Condition(json(open)).value
        assertFalse(stage.entries.holds("sheet", shown))
        stage.put("sheet", 0)
        // It is to be seen from now on, and is still all but where it was.
        assertTrue(stage.entries.holds("sheet", shown))
        assertEquals(0.999, stage.at("sheet"), 0.0)
        stage.motion.begins(says) { 400.0 }
        val way = stage.ends("sheet")
        assertTrue(way.size > 10)
        assertEquals(way.sortedDescending(), way)
        assertEquals(0.0, stage.at("sheet"), 0.0)
        stage.put("sheet", 1)
        assertEquals("it runs there", 0.0, stage.at("sheet"), 0.0)
        stage.ends("sheet")
        assertEquals(1.0, stage.at("sheet"), 0.0)
        assertFalse(stage.entries.holds("sheet", shown))
    }

    @Test fun `it is just there for whoever wants less to move`() {
        val stage = stage(page, there = false)
        stage.motion.still = true
        stage.put("sheet", 0)
        assertEquals(0.0, stage.at("sheet"), 0.0)
    }

    @Test fun `what is scrolled goes there, and says itself how far it is`() {
        val stage = stage("""{ "scroll": { "name": "new", "children": [] } }"""); var at = 40.0
        stage.entries.goesBy("new") { at }
        stage.motion.begins("new") { at = it }
        assertTrue(stage.entries.holds("new", Condition.Value(below = 50.0)))
        stage.put("new", 276)
        assertEquals(276.0, stage.at("new"), 0.0)
        stage.entries.goesBy("new", null)
        stage.motion.ends("new")
        assertNull(stage.entries.quietly("new"))
    }

    // ---- who is told ------------------------------------------------------------------------------

    @Test fun `only who sees something else is drawn anew`() {
        val entries = Entries(); val months = (0..<24).map { Condition.Value(atLeast = it / 24.0, below = (it + 1) / 24.0) }
        entries.put("month", 0.01)
        assertEquals(listOf(0), months.indices.filter { entries.holds("month", months[it]) })
        // What Compose does for whoever draws something: it is told when what it read is another.
        val told = mutableListOf<Int>(); val drawn = SnapshotStateObserver { it() }
        drawn.start()
        for (at in months.indices) drawn.observeReads(at, { told += it }) { entries.holds("month", months[at]) }
        entries.put("month", 0.04); Snapshot.sendApplyNotifications()
        assertEquals(emptyList<Int>(), told)
        entries.put("month", 0.05); Snapshot.sendApplyNotifications()
        assertEquals(listOf(0, 1), told.sorted())
        drawn.stop()
        assertEquals(listOf(1), months.indices.filter { entries.holds("month", months[it]) })
    }

    @Test fun `the room at the edge is kept by the one that reaches it`() {
        val row = { of: String -> Style(json(of) as JsonObject) }; val both = Within(rim = Rim(top = true, bottom = true))
        fun handed(kind: Kind, style: String, child: String, first: Boolean, last: Boolean) = Block.all(listOf(json(child)), emptyList()).single().let { both.handing(kind, row(style), it, first, last).rim }
        assertEquals(Rim(bottom = true), handed(Kind.Layers, "{}", """{ "column": {}, "style": { "alignSelf": "end" } }""", first = true, last = true))
        assertEquals(Rim(top = true, bottom = true), handed(Kind.Row, "{}", """{ "column": {} }""", first = false, last = false))
        assertEquals(Rim(bottom = true), handed(Kind.Column, "{}", """{ "column": {} }""", first = false, last = true))
        assertEquals(Rim.None, handed(Kind.Grid, "{}", """{ "column": {} }""", first = true, last = true))
        assertFalse(row("{}").keeps(Kind.Row))
        assertTrue(row("""{ "background": "paper" }""").keeps(Kind.Row) && row("""{ "padding": 4 }""").keeps(Kind.Column) && row("{}").keeps(Kind.Scroll))
    }
}
