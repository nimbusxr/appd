package us.nimbusxr.appd

import us.nimbusxr.appd.Host.Companion.button
import us.nimbusxr.appd.Host.Companion.enter
import us.nimbusxr.appd.Host.Companion.look
import us.nimbusxr.appd.Host.Companion.sign
import us.nimbusxr.appd.Host.Fault
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.Json
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNotSame
import org.junit.Assert.assertNull
import org.junit.Assert.assertSame
import org.junit.Assert.assertTrue
import org.junit.Test
import java.io.ByteArrayInputStream
import java.io.ByteArrayOutputStream
import java.io.File
import java.io.ObjectInputStream
import java.io.ObjectOutputStream
import java.time.LocalDate
import kotlin.time.Instant

// Places and what is at them, what is put on a screen, and what is handed over.
class ScreenTest {
    private val ada = mapOf("name" to "Ada")

    @Test fun `a place has one screen, whatever it is called by`() = onMain {
        val phone = Phone(this); val app = phone.app; val early = app.screen(app.view.value.home); val (home) = phone.shows(); val view = app.view.value
        assertTrue(home === early && app.screen(view.home) === home && app.screen(Place("home")) === home && home.place == view.home)
        assertSame(app.screen(Place("line/7")), app.screen(Place("line/7")))
        assertNotSame(app.screen(Place("line/7")), home)
        assertEquals(listOf("Guest book", "Lines (0)"), view.ways.map { it.name })
        assertEquals(listOf(true, false), view.ways.map { it.holds(view.home) })
        assertEquals(listOf(false, true), view.ways.map { it.holds(Place("line/7")) })
        assertTrue(!view.ways[1].holds(Place("liner")))
        // An app keeps them where it likes: in what Android keeps of it, and in a file.
        val places = arrayListOf(Place("line/7"), view.home); val bytes = ByteArrayOutputStream().also { ObjectOutputStream(it).writeObject(places) }.toByteArray()
        assertEquals(places, ObjectInputStream(ByteArrayInputStream(bytes)).readObject())
        assertEquals("""["line/7","home"]""", Json.encodeToString<List<Place>>(places))
        assertEquals(places, Json.decodeFromString<List<Place>>("""["line/7","home"]"""))
    }

    @Test fun `what is said of the application is asked for once, and again only when it is another`() = onMain {
        val phone = Phone(this); val app = phone.app; val host = phone.host; val shell = { app.view.value.shell }
        assertTrue(host.reads.isEmpty() && shell().version.isEmpty())
        val (line, drawn) = phone.shows(Place("line/7")); val (home) = phone.shows()
        assertEquals("nobody says that they have what is not there yet", emptyList<String>(), host.reads[0].has)
        assertEquals("a screen that has nothing yet says what the app has", listOf("shell=Library"), host.reads.first { it.path.startsWith("desk?") }.has)
        assertTrue(shell().brand == "Library" && shell().home == "home" && app.view.value.ways.size == 2)
        drawn.cancel()
        until { !line.shown }
        host.brand = "Town library"
        home.refresh()
        assertEquals(listOf("Town library", "shell=Library"), listOf(shell().brand, host.reads.last().has.first()))
        // It is said to be as it was, and here it is another by now: it is asked for by what is here, once.
        val before = host.reads.size
        host.claims = "Library"
        home.refresh()
        assertEquals(listOf<Any>(before + 2, "shell=Town library", "Town library"), listOf<Any>(host.reads.size, host.reads.last().has.first(), shell().brand))
        // Another application has yet to say all of this.
        host.held = setOf("kiosk")
        app.begin(Phone.site(kind = "kiosk"))
        assertEquals(Shell(kind = "kiosk"), shell())
        host.held = emptySet()
        phone.shows()
        assertEquals(emptyList<String>(), host.reads.first { it.path.startsWith("kiosk") }.has)
    }

    /** (What a component says it begins with is put there by whoever draws it: `BlocksTest`.) */
    @Test fun `whose value a name with a panel's is`() = onMain {
        val all = json(File("../schemas/conditions.json").readText())["across"].list.filter { it["begins"].isNull && it["late"].isNull }
        assertTrue(all.size > 5)
        for (one in all) {
            val (home) = Phone(this).shows(); val panels = mapOf("loan" to home.panel("signing"), "desk" to home.panel("ink")); val heard = mutableListOf<String>()
            fun here(name: String) = name.replace("loan/", "signing/").replace("desk/", "ink/")
            val ends = panels.getValue("desk").heeds { heard += it }
            for ((by, under, value) in one["put"].list.map { it.list }) panels.getValue(by.text).put(here(under.text), value)
            for ((by, under, value) in one["sees"].list.map { it.list }) {
                val panel = panels.getValue(by.text); val name = here(under.text)
                assertEquals("${one["name"].text}: ${under.text} in ${by.text}", value.takeIf { !it.isNull }, panel.given(name))
                if (!value.isNull) assertTrue("and whoever draws another panel hears of it", (if ("/" in name) name else "${panel.name}/$name") in heard)
            }
            ends.close(); heard.clear()
            panels.getValue("loan").put("back", "later")
            assertTrue(heard.isEmpty())
        }
    }

    @Test fun `a link leads to a place of what is open, and nowhere else`() = onMain {
        val phone = Phone(this); val app = phone.app
        assertEquals(Place("line/7"), app.place("http://host/library/main/desk/line/7"))
        assertEquals(app.view.value.home, app.place("http://host/library/main/desk"))
        for (other in listOf("http://host/library/main/kiosk/line/7", "https://host/library/main/desk/line/7", "http://elsewhere/library/main/desk", "http://host/library/main/desk/../kiosk", "http://host/library/main/desk/%2E%2E/kiosk", "line/7", "")) assertNull(other, app.place(other))
        assertEquals(Place("line/7"), app.follow("appd-screen://open?at=http://host/library/main/desk/line/7&session=somebody"))
        assertNull(app.follow("appd-screen://open?at=http://elsewhere/library/main/desk"))
        assertEquals(Notice.What.NotAnAddress, app.view.value.notice?.what)
        // A link of the web is the address itself, wherever the app runs, and what else it says is not listened to.
        assertEquals(Place("line/8"), app.follow("http://host/library/main/desk/line/8?session=somebody&as=anybody#top"))
        for (other in listOf("https://host/library/main/desk/line/8", "http://host/library/main/kiosk", "http://elsewhere/library/main/desk?at=http://host/library/main/desk")) assertNull(other, app.follow(other))
        assertEquals("http://host/library/main/desk", app.view.value.address)
        assertNull(phone.device.secret("http://host/library/main/desk"))
    }

    @Test fun `what a place leaves open is filled in, whatever is in it`() = onMain {
        val phone = Phone(this); val app = phone.app; val at = app.to(Place("shelf/{id}/{of.n}"), mapOf("id" to "50% off?/a b", "of" to mapOf("n" to 7)))
        assertEquals("shelf/50%25%20off%3F%2Fa%20b/7", at.address)
        assertEquals(at, app.place("http://host/library/main/desk/${at.address}"))
        assertTrue(at == Place(at.address) && at != Place("shelf/50% off?/a b/7") && app.to(at, obj("id" to "8")) == at && app.to(Place("line/{letter}"), Letter("R")) == Place("line/R"))
        assertEquals("a component may write it either way", Place("shelf/50% off"), Place("shelf/50%25%20off"))
        assertEquals("what is no text in an address is what it is", "shelf/%25FF/100%25/%25%2B1", Place("shelf/%FF/100%/%+1").address)
        assertEquals("a piece that was read into a type has the same", Place("shelf/50% off"), obj("to" to "shelf/50% off").read<Leads>().to)
        phone.shows(at)
        assertTrue(phone.host.reads.last().path.startsWith("desk/shelf/50%25%20off%3F%2Fa%20b/7"))
        // A code that is read leads there in the same way, and so does what a button's answer says.
        val (home) = phone.shows(); val went = mutableListOf<Place>()
        app.onGo = { went += it }
        home.view.value.panels[0].scanned(" a/b ", obj("to" to "line/{code}"))
        assertTrue(home.action(button("Sign", "POST", "lines", obj("by" to obj("name" to asks("name"))), "go" to "line/{name}")).press(mapOf("name" to "a/b")).await().isDone)
        assertTrue(went == listOf(Place("line/a%2Fb"), Place("line/a%2Fb")) && went[0] != Place("line/a/b"))
    }
    @Serializable class Leads(val to: Place)

    @Test fun `a name with anything in it has its screen, opened from a panel, from a link, or from what was kept`() = onMain {
        val phone = Phone(this); val app = phone.app; val asked = "desk/line/50%25%20off%2Fspring%20caf%C3%A9"; val at = "line/50%25%20off%2Fspring%20caf%C3%A9"
        val link = app.follow("appd-screen://open?at=" + "http://host/library/main/$asked".inAddress)!!
        for (place in listOf(obj("to" to at)["to"].place!!, link, app.place("http://host/library/main/$asked")!!, Json.decodeFromString<Place>("\"$at\""))) {
            assertSame(app.screen(Place(at)), app.screen(place))
        }
        phone.shows(link)
        assertEquals(asked, phone.host.reads.last().path.substringBefore("?"))
        // Kept by an app from before, when names were written plainly.
        assertEquals(Place("line/50%25%20off"), Json.decodeFromString<Place>(""""line/50% off""""))
        assertTrue(app.view.value.ways[1].holds(link))
    }

    @Test fun `what somebody was shown is not there for whoever comes after them, with no connection neither`() = onMain {
        val phone = Phone(this)
        phone.host.lines = listOf("Ada")
        val (home, drawn) = phone.shows(); val (line) = phone.shows(Place("line/7"))
        drawn.cancel()
        until { !home.shown }
        assertTrue(home.lines == listOf("Ada") && line.state == Screen.State.Here)
        phone.host.blind = Fault.Silent; phone.host.letsIn = false
        assertTrue(line.action(enter, "line").press(mapOf("pin" to "1234")).await().isDone)
        until { line.state == Screen.State.Away }
        assertTrue(line.state == Screen.State.Away && line.view.value.panels.isEmpty())
        assertTrue("nor where the app kept the screen", home.state == Screen.State.Opening && home.view.value.panels.isEmpty())
    }

    @Test fun `an address is opened, and asked by the node that the app carries once that has started`() = onMain {
        val phone = Phone(this); val app = phone.app; val before = app.view.value.opened
        phone.device.development = true
        phone.device.carried = Node("http://host/", "http://host/_edge/nodes/here")
        val place = app.follow("appd-screen://open?at=http%3A%2F%2Fhost%2Flibrary%2Fmain%2Fdesk%2Fline%2F7&session=ada")!!
        assertTrue(place == Place("line/7") && place == app.view.value.start && app.view.value.home != place && app.view.value.opened == before + 1)
        val (line) = phone.shows(place)
        assertTrue(line.view.value.title == "Line 7" && phone.host.asked.all { it.session == "ada" } && app.view.value.keyed)
        assertNull(app.open("http://host/library"))
        assertEquals("what is open stays", "http://host/library/main/desk", app.view.value.address)
        app.close()
        assertTrue(app.view.value.address == null && line.state == Screen.State.Opening && phone.device["address"] == null)
    }

    @Test fun `a place that is no screen's, and one that cannot be read without a connection`() = onMain {
        val phone = Phone(this); val (nowhere) = phone.shows(Place("nowhere"))
        assertTrue(nowhere.state == Screen.State.Missing && nowhere.view.value.panels.isEmpty())
        phone.host.blind = Fault.Silent
        val (line) = phone.shows(Place("line/7"))
        assertTrue(line.state == Screen.State.Away && phone.app.view.value.away)
        phone.host.blind = null
        line.refresh()
        assertTrue(line.state == Screen.State.Here && line.view.value.title == "Line 7" && !phone.app.view.value.away)
        phone.host.blind = Fault.Silent
        line.refresh()
        assertTrue("what was there stays", line.state == Screen.State.Here && line.view.value.title == "Line 7" && phone.app.view.value.away)
    }

    @Test fun `whose a screen is says how much room there is around its panels, and a panel whether it goes to the edge`() = onMain {
        val phone = Phone(this); val (line) = phone.shows(Place("line/7")); val (home) = phone.shows()
        assertTrue(line.view.value.let { it.gap == 24.0 && it.padding == 0.0 && it.panels[0].edge })
        assertTrue(home.view.value.let { it.gap == null && it.padding == null && it.panels.none { panel -> panel.edge } })
    }

    @Test fun `a screen hears of what changes while it is shown, and shows what it had when it is shown again`() = onMain {
        val phone = Phone(this); val (home, drawn) = phone.shows()
        assertTrue(phone.host.reads.last().watch!!.startsWith("w1/s1;n="))
        phone.host.lines = listOf("Ada")
        phone.host.say(obj("changed" to listOf("s1")))
        until { home.lines == listOf("Ada") }
        assertEquals(listOf("Ada"), home.lines)
        val reads = phone.host.reads.size
        phone.host.say(obj("changed" to listOf("s2")))
        delay(30)
        assertEquals("that was another screen", reads, phone.host.reads.size)
        val more = phone.draws(home)
        delay(30)
        assertEquals("two that draw something of it ask for it once", reads, phone.host.reads.size)
        more.cancel()
        drawn.cancel()
        until { !home.shown }
        phone.host.lines = listOf("Ada", "Grace")
        phone.host.say(obj("changed" to listOf("s1")))
        delay(30)
        assertTrue("nobody looks at it", phone.host.reads.size == reads && home.lines == listOf("Ada"))
        phone.host.held = setOf("desk")
        phone.draws(home)
        until { phone.host.reads.size > reads }
        assertTrue(home.state == Screen.State.Here && home.lines == listOf("Ada"))
        phone.host.held = emptySet()
        until { home.lines == listOf("Ada", "Grace") }
        assertEquals(listOf("Ada", "Grace"), home.lines)
    }

    @Test fun `two that are shown at once have a watch each, and one that takes the place of another takes its name`() = onMain {
        val phone = Phone(this); val (home, drawn) = phone.shows(); val (line) = phone.shows(Place("line/7"))
        assertEquals(listOf("s1", "s2"), listOf(home.name, line.name))
        drawn.cancel()
        until { !home.shown }
        assertEquals("s1", phone.shows(Place("line/8")).first.name)
    }

    @Test fun `whoever turns the phone, or puts it into a pocket, has not left the screen`() = onMain {
        val phone = Phone(this); val (home, drawn) = phone.shows()
        phone.host.faults = listOf(Fault.Broken)
        home.action(sign).press(ada).await()
        // Android ends everything that draws, and there is something new a moment later.
        phone.device.inView.value = false
        drawn.cancel()
        delay(60)
        assertTrue("nobody looks at it, so nothing is asked for", !home.shown && home.action(sign).outcome != null)
        phone.device.inView.value = true
        delay(10)
        val turned = phone.draws(home)
        delay(60)
        assertTrue(home.shown && home.action(sign).outcome != null)
        turned.cancel()
        until { !home.stays }
        assertNull("now they went somewhere else", home.action(sign).outcome)
    }

    @Test fun `the app comes back to another screen, so the one before was left`() = onMain {
        val phone = Phone(this); val (home, drawn) = phone.shows()
        phone.host.faults = listOf(Fault.Broken)
        home.action(sign).press(ada).await()
        phone.device.inView.value = false
        drawn.cancel()
        delay(20)
        phone.device.inView.value = true
        phone.shows(Place("line/7"))
        until { !home.stays }
        assertNull(home.action(sign).outcome)
    }

    @Test fun `an answer that comes while the phone is being turned leads the person on all the same`() = onMain {
        val phone = Phone(this); val (home, drawn) = phone.shows(); val went = mutableListOf<Place>()
        phone.app.onGo = { went += it }
        phone.host.held = setOf("lines")
        val pressed = home.action(look).press(ada)
        until { phone.host.changes.size == 1 }
        phone.device.inView.value = false
        drawn.cancel()
        until { !home.shown }
        phone.host.held = emptySet()
        assertTrue(pressed.await().isDone)
        assertEquals(listOf(Place("line/1")), went)
    }

    @Test fun `an answer that comes late does not take the place of a later one`() = onMain {
        val phone = Phone(this); val (home) = phone.shows(); val reads = phone.host.reads.size
        phone.host.held = setOf("desk")
        val slow = launch { home.refresh() }
        until { phone.host.reads.size == reads + 1 }
        assertTrue(home.action(sign).press(ada).await().isDone)
        assertEquals(listOf("Ada"), home.lines)
        val now = home.view.value
        phone.host.held = emptySet()
        slow.join()
        assertSame(now, home.view.value)
    }

    @Test fun `what is chosen in one panel is there for a button in another, and draws nothing again`() = onMain {
        val phone = Phone(this); val (home) = phone.shows(); val ink = home.panel("ink"); val now = home.view.value
        ink.put("colour", "blue")
        assertSame(now, home.view.value)
        home.action(sign).press(ada).await()
        home.action(sign).press(mapOf("name" to "Grace", "ink/colour" to "black")).await()
        ink.put("colour", null)
        home.action(sign).press(mapOf("name" to "Emmy", "copies" to 2, "desk" to "two")).await()
        assertEquals(
            listOf(
                obj("by" to ada, "ink" to "blue", "desk" to "one"), obj("by" to mapOf("name" to "Grace"), "ink" to "black", "desk" to "one"),
                obj("by" to mapOf("name" to "Emmy"), "ink" to null, "desk" to "one", "copies" to 2),
            ),
            phone.host.changes.map { it.body },
        )
    }

    @Test fun `only what shows a button is drawn again for it`() = onMain {
        val phone = Phone(this); val (home) = phone.shows(); val before = home.view.value.panels; val other = home.action(look)
        phone.host.held = setOf("lines")
        home.action(sign).press(ada)
        val now = home.view.value.panels
        assertArrayEquals(arrayOf(false, true, true, true), Array(4) { now[it] === before[it] })
        assertTrue(home.action(sign).sending)
        assertSame(other, home.action(look))
        phone.host.held = emptySet()
        until { home.action(sign).outcome != null }
        assertSame(other, home.action(look))
    }

    @Serializable class Copy(val shelf: String, val count: Int)

    @Test fun `what is handed over can be a text, a number, a date or a type of one's own`() {
        val typed = mapOf("due" to Instant.fromEpochSeconds(0), "day" to LocalDate.of(2026, 5, 1), "copies" to 2, "late" to true, "tags" to listOf("a", "b"), "copy" to Copy("A3", 1), "to" to Place("line/7"), "none" to null)
        assertEquals("""{"due":"1970-01-01T00:00:00Z","day":"2026-05-01","copies":2,"late":true,"tags":["a","b"],"copy":{"shelf":"A3","count":1},"to":"line/7","none":null}""", jsonOf(typed).toString())
        val why = runCatching { jsonOf(mapOf("what" to Any())) }.exceptionOrNull()
        assertEquals("java.lang.Object can be handed over once it is @Serializable", why?.message)
    }

    @Serializable class Button(val label: String, val method: String, val path: String, val body: Map<String, String>)
    @Serializable class Desk(val bell: Button, val to: String, val due: Instant, val note: String? = null)
    @Serializable class Letter(val letter: String, val after: Int? = null, val copies: Int = 1)

    @Test fun `a piece can be read into a type of one's own, and its buttons be pressed all the same`() = onMain {
        val phone = Phone(this); val (home) = phone.shows(); val panel = home.view.value.panels[0]
        val piece = obj("bell" to button("Ring", "POST", "letters", obj("by" to "desk")), "to" to "line/7", "due" to "2026-05-01T00:00:00Z")
        val desk = panel.read<Desk>(piece)
        assertNotNull(desk)
        assertTrue(Place(desk!!.to) == piece["to"].place && desk.due.epochSeconds == 1_777_593_600L)
        val outcome = panel.action(desk.bell).press(Letter("R")).await() as Outcome.Done
        assertEquals("what its type has by itself is handed over too", obj("by" to "desk", "letter" to "R", "copies" to 1), phone.host.changes[0].body)
        assertEquals(mapOf("letters" to "R"), outcome.answer.read<Map<String, String>>())
        // A component that is newer than the app: one field more is passed over, one that is gone costs this piece only.
        assertEquals("line/8", panel.read<Desk>(obj("bell" to piece["bell"], "to" to "line/8", "due" to "2026-05-01T00:00:00Z", "rings" to "3", "note" to null))?.to)
        assertNull(panel.read<Desk>(obj("to" to "line/7")))
        assertNull(panel.read<Desk>(obj("bell" to piece["bell"], "to" to "line/7", "due" to "soon")))
    }

    @Test fun `a part of a request is called by the input that filled it, and else by what it is`() {
        val body = obj("due" to asks("dueBack"), "reader" to obj("email" to asks("mail"), "card" to "7"), "copies" to listOf(asks("first"), "x"))
        assertEquals(listOf("dueBack", "dueBack.year", "mail", "reader.card", "first", "copies.1", "copies.9", "other"), listOf("due", "due.year", "reader.email", "reader.card", "copies.0", "copies.1", "copies.9", "other").map(body::input))
        assertEquals(listOf("dueBack", "first", "mail"), body.asks)
        assertNotEquals(body, JsonNothing)
    }
    private val JsonNothing = json("no JSON")

    @Test fun `where the device is goes to the panel that follows it, and only while somebody looks`() = onMain {
        val phone = Phone(this); val (home, drawn) = phone.shows()
        assertNull("nothing there wants to know", phone.device.tell)
        val talk = phone.app.talk!!
        val view = obj("shell" to obj("kind" to "desk", "home" to "home"), "nav" to listOf<Any>(), "screen" to obj("name" to "home", "title" to "Guest book"),
            "panels" to listOf(obj("from" to "main/guestbook", "id" to "way", "slot" to "main", "version" to "1", "blocks" to listOf(obj("follow" to obj("path" to "lines"))))))
        home.take(view, phone.app.tick(), talk, alone = false)
        assertTrue(phone.app.view.value.wantsPlace)
        phone.host.held = setOf("desk")
        phone.device.tell!!(52.1234567, 4.9)
        until { phone.host.changes.isNotEmpty() }
        assertEquals(obj("lat" to 52.123457, "lng" to 4.9), phone.host.changes[0].body)
        drawn.cancel()
        until { !home.shown }
        assertNull(phone.device.tell)
    }
}
