package us.nimbusxr.appd

import us.nimbusxr.appd.Host.Companion.button
import us.nimbusxr.appd.Host.Companion.enter
import us.nimbusxr.appd.Host.Companion.find
import us.nimbusxr.appd.Host.Companion.leave
import us.nimbusxr.appd.Host.Companion.letter
import us.nimbusxr.appd.Host.Companion.long
import us.nimbusxr.appd.Host.Companion.look
import us.nimbusxr.appd.Host.Companion.search
import us.nimbusxr.appd.Host.Companion.sign
import us.nimbusxr.appd.Host.Companion.strike
import us.nimbusxr.appd.Host.Fault
import kotlinx.coroutines.async
import kotlinx.coroutines.awaitAll
import kotlinx.coroutines.delay
import kotlinx.serialization.json.JsonNull
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertSame
import org.junit.Assert.assertTrue
import org.junit.Test
import kotlin.time.Duration.Companion.milliseconds
import kotlin.time.Duration.Companion.seconds

// What somebody hears of what they pressed, in each case there is.
class PressTest {
    private val ada = mapOf("name" to "Ada")
    private val grace = mapOf("name" to "Grace")

    @Test fun `a button is what the component said, and can be pressed`() = onMain {
        val phone = Phone(this); val (home) = phone.shows(); val button = home.action(sign)
        assertEquals(listOf("Sign", null, listOf("ink/colour", "name"), false), listOf(button.label, button.name, button.asks, button.each))
        assertTrue(!button.sending && !button.underway && button.outcome == null)
        assertSame("the same one, as long as nothing in it changes", button, home.action(sign))
        assertTrue(home.action(letter("A"), "letters").each)
        assertEquals("one for a preview does nothing", Outcome.Unreachable(), Action("By hand", outcome = Outcome.Refused("No")).press().await())
    }

    @Test fun `done, and the words, the answer and the new screen come in one update, in one request`() = onMain {
        val phone = Phone(this); val (home) = phone.shows(); val before = phone.host.asked.size; val seen = mutableListOf<String>()
        phone.draws(home) { seen += "${it.panels[0].action(sign).run { "$sending $underway ${outcome?.said}" }} ${home.lines}" }
        val pressed = home.action(sign).press(ada)
        assertTrue(home.action(sign).sending && home.action(sign).underway)
        val done = pressed.await() as Outcome.Done
        assertEquals(listOf("Thank you, Ada", 1.0, null, null), listOf(done.said, done.answer["n"].number, done.go, done.change))
        until { seen.size == 3 }
        assertEquals(listOf("false false null []", "true true null []", "false false Thank you, Ada [Ada]"), seen)
        assertEquals("Thank you, Ada", phone.app.view.value.notice?.said)
        assertEquals(before + 1, phone.host.changes.size + phone.host.reads.size)
        assertTrue(phone.host.changes[0].then!!.startsWith("desk?have=") && Regex("[0-9a-f]{32}").matches(phone.host.changes[0].key))
    }

    @Test fun `done, and it leads somewhere, so the app takes the person there`() = onMain {
        val phone = Phone(this); val (home, drawn) = phone.shows(); val went = mutableListOf<Place>()
        phone.app.onGo = { went += it; drawn.cancel() }
        val done = home.action(look).press(ada).await() as Outcome.Done
        assertEquals(Place("line/1"), done.go)
        assertEquals(listOf(Place("line/1")), went)
        assertEquals("the screen that is left does not change under whoever leaves it", emptyList<String>(), home.lines)
        assertNull(phone.host.changes[0].then)
    }

    @Test fun `what is done aside waits for its turn, and nobody waits for it`() = onMain {
        val phone = Phone(this); val (home) = phone.shows()
        phone.host.held = setOf("letters")
        val first = home.action(sign).press(ada); val all = home.action(long).press(); val again = home.action(long).press(); val next = home.action(sign).press(grace)
        assertTrue(first.await().isDone)
        assertTrue("it is sent while the long one is under way", next.await().isDone)
        assertTrue(home.lines == listOf("Ada", "Grace") && home.action(long).sending && home.letters.isEmpty())
        val reads = phone.host.reads.size
        phone.host.held = setOf("desk")
        val outcome = all.await()
        assertTrue(outcome.isDone)
        assertEquals(outcome, again.await())
        assertTrue("it brings no screen, which could be older than what others brought", !home.action(long).sending && home.action(long).underway)
        phone.host.held = emptySet()
        until { !home.action(long).underway }
        assertTrue(home.letters == "A" && phone.host.reads.size == reads + 1)
        assertEquals(listOf("lines", "letters", "lines"), phone.host.changes.map { it.path })
        assertNull(phone.host.changes[1].then)
    }

    @Test fun `nobody answers what is done aside, and nothing else ends with it`() = onMain {
        val phone = Phone(this); val (home) = phone.shows()
        phone.host.faults = listOf(Fault.Offline)
        phone.host.held = setOf("lines")
        val all = home.action(long).press(); val next = home.action(sign).press(grace)
        assertEquals(Outcome.Unreachable("This needs a connection"), all.await())
        assertTrue(home.action(sign).sending)
        phone.host.held = emptySet()
        assertTrue(next.await().isDone)
        until { !home.action(sign).underway }
        assertEquals(listOf("Grace"), home.lines)
    }

    @Test fun `refused, with the reason, a word for it, and what is wrong with each input, by the input's name`() = onMain {
        val phone = Phone(this); val (home) = phone.shows()
        phone.host.lines = listOf("Grace")
        val outcome = home.action(sign).press(mapOf("name" to "A")).await()
        assertEquals(Outcome.Refused("Nobody is called that", "short", mapOf("name" to "At least two letters", "place" to "Not here"), 422), outcome)
        assertTrue(home.action(sign).outcome == outcome && !home.action(sign).underway && phone.app.view.value.notice?.what == Notice.What.Refused)
        assertEquals("the screen as it is now came with it, as somebody else was quicker", listOf("Grace"), home.lines)
        home.action(sign).press(ada)
        assertNull("pressed again, what was said of the last time is gone", home.action(sign).outcome)
        until { "Ada" in home.lines }
        assertNotEquals(phone.host.changes[0].key, phone.host.changes[1].key)
    }

    @Test fun `what takes longer than three seconds says so, until it is answered, and what does not, says nothing`() = onMain {
        val phone = Phone(this); val (home) = phone.shows()
        phone.host.held = setOf("lines")
        val first = home.action(sign).press(ada)
        until { phone.clock.asked == 1 }
        phone.clock.passes(2900.milliseconds)
        assertTrue(!phone.waits && home.action(sign).sending)
        phone.host.held = emptySet()
        assertTrue(first.await().isDone)
        phone.clock.passes(5.seconds)
        assertFalse(phone.waits)
        phone.host.held = setOf("lines")
        val second = home.action(sign).press(mapOf("name" to "Grace"))
        until { phone.clock.asked == 2 }
        phone.clock.passes(2900.milliseconds)
        assertFalse(phone.waits)
        phone.clock.passes(200.milliseconds)
        assertTrue(phone.waits)
        phone.host.held = emptySet()
        assertTrue(second.await().isDone)
        assertFalse("it goes with the answer", phone.waits)
    }

    @Test fun `the three seconds begin with the press, also where it waits for one before it, and it is said until the last is answered`() = onMain {
        val phone = Phone(this); val (home) = phone.shows()
        phone.host.held = setOf("lines", "letters")
        val first = home.action(sign).press(ada)
        until { phone.host.changes.size == 1 && phone.clock.asked == 1 }
        phone.clock.passes(2.seconds)
        val second = home.action(letter("A"), "letters").press()
        until { phone.clock.asked == 2 }
        phone.clock.passes(1100.milliseconds)
        assertTrue(phone.waits)
        phone.host.held = setOf("letters")
        assertTrue(first.await().isDone)
        phone.clock.passes(1800.milliseconds)
        assertTrue("it was sent 1.8 seconds ago, and pressed 2.9 seconds ago", !phone.waits && phone.host.changes.size == 2)
        phone.clock.passes(200.milliseconds)
        assertTrue(phone.waits)
        phone.host.held = emptySet()
        assertTrue(second.await().isDone)
        assertFalse(phone.waits)
    }

    @Test fun `it is never said of what nobody waits for`() = onMain {
        val phone = Phone(this); val (home) = phone.shows(); val long = button("Write to all", "POST", "letters", obj("letter" to "A"), "aside" to true)
        phone.host.held = setOf("letters")
        val all = home.action(long).press()
        until { phone.host.changes.size == 1 }
        phone.clock.passes(4.seconds)
        assertTrue(phone.clock.asked == 0 && phone.app.view.value.notice == null)
        phone.host.held = emptySet()
        assertTrue(all.await().isDone)
    }

    @Test fun `where the device knows that there is no connection it says that, and not that it takes a moment longer`() = onMain {
        val phone = Phone(this, node = true); val (home) = phone.shows()
        phone.host.held = setOf("lines", "letters")
        val first = home.action(sign).press(ada)
        until { phone.host.changes.size == 1 && phone.clock.asked == 1 }
        phone.clock.passes(1.seconds)
        val second = home.action(letter("A"), "letters").press()
        until { phone.clock.asked == 2 }
        phone.clock.passes(2100.milliseconds)
        assertTrue(phone.waits)
        phone.host.node = true; phone.host.alone = true
        home.refresh()
        until { phone.app.view.value.link.down }
        assertTrue(phone.app.view.value.link.down && !phone.waits)
        phone.clock.passes(5.seconds)
        assertFalse("neither of the one nor of the other", phone.waits)
        phone.host.held = emptySet()
        assertTrue(first.await() is Outcome.Kept)
        assertEquals(Notice.What.Kept, phone.app.view.value.notice?.what)
        second.await()
    }

    @Test fun `whatever did it died over it, and nobody knows how far it got, which is said, and no refusal, and it is not sent again by itself`() = onMain {
        val phone = Phone(this); val (home) = phone.shows(); val said = "How far it got is not known"
        phone.host.faults = listOf(Fault.Unknown)
        assertEquals(Outcome.Unreachable(said), home.action(sign).press(ada).await())
        assertTrue(home.action(sign).outcome == Outcome.Unreachable(said) && !home.action(sign).underway)
        val notice = phone.app.view.value.notice; assertEquals(listOf(Notice.What.Unreachable, said), listOf(notice?.what, notice?.said))
        delay(100)
        assertEquals(1, phone.host.changes.size)
        assertTrue("pressed again it is that change", home.action(sign).press(ada).await().isDone)
        assertEquals(phone.host.changes[0].key, phone.host.changes[1].key)
    }

    @Test fun `a component that breaks down has answered, and pressed again it is another change`() = onMain {
        val phone = Phone(this); val (home) = phone.shows()
        phone.host.faults = listOf(Fault.Broken)
        assertEquals(Outcome.Refused("It broke down", status = 502), home.action(sign).press(ada).await())
        assertTrue(home.action(sign).press(ada).await().isDone)
        assertNotEquals(phone.host.changes[0].key, phone.host.changes[1].key)
    }

    @Test fun `kept, and whoever pressed hears so at once, and later what the origin decided`() {
        for (name in listOf("Ada", "A")) onMain {
            val phone = Phone(this, node = true); val (home) = phone.shows()
            phone.host.node = true
            val change = (home.action(sign).press(mapOf("name" to name)).await() as Outcome.Kept).change
            assertTrue(change.id == phone.host.changes[0].key && !home.action(sign).sending && home.action(sign).underway && phone.app.view.value.notice?.what == Notice.What.Kept)
            until { phone.app.view.value.link.waiting == 1 }
            assertTrue(phone.app.view.value.link.down && phone.app.view.value.link.waiting == 1)
            phone.host.back()
            val settled = change.settled()
            assertEquals(name == "Ada", settled.isDone)
            assertEquals(if (name == "Ada") null else "At least two letters", settled.fields["name"])
            until { !home.action(sign).underway }
            assertEquals(settled, home.action(sign).outcome)
            assertEquals(if (name == "Ada") listOf("Ada") else emptyList(), home.lines)
        }
    }

    @Test fun `done on this device alone, and what the origin makes of it is asked for when somebody wants to know`() = onMain {
        val phone = Phone(this, node = true); val (home) = phone.shows()
        phone.host.node = true
        val change = home.action(letter("A"), "letters").press().await().change!!
        assertEquals("A", home.letters)
        phone.host.back()
        assertTrue(change.settled().isDone)
        phone.host.later = 2
        assertTrue("the node could not say it yet, and was asked again", change.settled().isDone)
        phone.host.listing = 404
        assertEquals("the node says nothing of that", Outcome.Unreachable(), change.settled())
        phone.host.listing = 200; phone.host.outbox = emptyList()
        assertEquals("nothing is known of it any more", Outcome.Unreachable(), change.settled())
    }

    @Test fun `what became of a change is told to whoever made it, and to nobody who comes after them`() = onMain {
        val phone = Phone(this, node = true); val (home) = phone.shows()
        assertTrue(home.action(enter).press(mapOf("pin" to "1234")).await().isDone)
        phone.host.node = true
        val change = home.action(letter("A"), "letters").press().await().change!!
        phone.host.back()
        assertTrue(change.settled().isDone && phone.host.asked.last { it.path == "_changes" }.session == "ada")
        phone.app.tell(Notice.What.Done, "For Ada")
        assertTrue(home.action(leave).press().await().isDone)
        assertEquals(Outcome.Unreachable(), change.settled())
        assertNull(phone.app.view.value.notice)
    }

    @Test fun `nobody answers, so nobody knows whether it was done, and pressed again it is still that one change`() = onMain {
        val phone = Phone(this, patience = 500.milliseconds); val (home) = phone.shows()
        phone.host.faults = listOf(Fault.SilentOnceDone) + List(100) { Fault.Silent }
        assertEquals(Outcome.Unreachable(), home.action(sign).press(ada).await())
        assertTrue("it was asked for again, as the same change", phone.host.changes.size > 1 && phone.host.changes.map { it.key }.toSet().size == 1)
        assertTrue(home.action(sign).outcome == Outcome.Unreachable() && !home.action(sign).underway && phone.app.view.value.notice?.what == Notice.What.Unreachable)
        phone.host.faults = emptyList()
        assertTrue(home.action(sign).press(ada).await().isDone)
        assertTrue(phone.host.lines == listOf("Ada") && phone.host.changes.map { it.key }.toSet().size == 1)
        assertTrue(home.action(sign).press(ada).await().isDone)
        assertEquals("it was answered, so from now on it is another", listOf("Ada", "Ada"), phone.host.lines)
    }

    @Test fun `this device knows that it has no connection, or cannot do it alone, and that is said at once`() {
        for ((fault, said) in listOf(Fault.Silent to null, Fault.Offline to "This needs a connection")) onMain {
            val phone = Phone(this); val (home) = phone.shows()
            phone.device.cut = true
            phone.host.faults = listOf(fault)
            phone.host.held = setOf("lines")
            val first = home.action(sign).press(ada)
            until { phone.host.changes.size == 1 }
            val behind = home.action(letter("A"), "letters").press()
            phone.host.held = emptySet()
            assertEquals(Outcome.Unreachable(said), first.await())
            assertEquals(Outcome.Unreachable(), behind.await())
            assertEquals("what waited behind it was never sent", 1, phone.host.changes.size)
            home.action(sign).press(ada).await()
            assertEquals(phone.host.changes[0].key, phone.host.changes[1].key)
        }
    }

    @Test fun `somebody else answers in its place, which is as if nobody had`() {
        for (status in listOf(200, 403, 503)) onMain {
            val phone = Phone(this); val (home) = phone.shows()
            phone.host.faults = List(2) { Fault.Stranger(status) }
            assertTrue("it was asked for again", home.action(sign).press(ada).await().isDone)
            assertTrue(phone.host.changes.size == 3 && phone.host.changes.map { it.key }.toSet().size == 1 && phone.host.lines == listOf("Ada"))
        }
    }

    @Test fun `somebody else answers all the time, so nobody knows whether it was done, and what was there stays`() {
        for (status in listOf(200, 403, 503)) onMain {
            val phone = Phone(this, patience = 500.milliseconds)
            phone.host.lines = listOf("Ada")
            val (home) = phone.shows()
            phone.host.faults = List(200) { Fault.Stranger(status) }
            phone.host.blind = Fault.Stranger(status)
            assertEquals(Outcome.Unreachable(), home.action(sign).press(grace).await())
            assertTrue("what was there stays", home.lines == listOf("Ada") && home.state == Screen.State.Here)
            val key = phone.host.changes.last().key
            phone.host.faults = emptyList(); phone.host.blind = null
            assertTrue(home.action(sign).press(grace).await().isDone)
            assertEquals(key, phone.host.changes.last().key)
        }
    }

    @Test fun `what went wrong is not said any longer once something went well, also where that has no words of its own`() = onMain {
        val phone = Phone(this, patience = 500.milliseconds); val (home) = phone.shows()
        assertEquals("Nobody is called that", home.action(sign).press(mapOf("name" to "A")).await().said)
        assertNull(home.action(letter("A"), "letters").press().await().said)
        assertNull(phone.app.view.value.notice)
        phone.host.faults = listOf(Fault.Offline)
        home.action(sign).press(ada).await()
        assertEquals(Notice.What.Unreachable, phone.app.view.value.notice?.what)
        assertTrue(home.action(letter("B"), "letters").press().await().isDone)
        assertNull(phone.app.view.value.notice)
    }

    @Test fun `whoever has to do it is not there yet, so it is asked for again`() = onMain {
        val phone = Phone(this); val (home) = phone.shows()
        phone.host.faults = listOf(Fault.Again)
        assertTrue(home.action(letter("A"), "letters").press().await().isDone)
        assertTrue(phone.host.letters == "A" && phone.host.changes.size == 2 && phone.app.view.value.notice == null)
    }

    @Test fun `pressed again before there is an outcome it is one change, with other values it is another, and comes after it`() = onMain {
        val phone = Phone(this); val (home) = phone.shows(); val button = home.action(sign)
        val outcomes = listOf(button.press(ada), button.press(ada), home.action(sign).press(grace)).awaitAll()
        assertEquals(listOf("Ada", "Ada", "Grace"), outcomes.map { (it as Outcome.Done).answer["name"].text })
        assertTrue(phone.host.lines == listOf("Ada", "Grace") && phone.host.changes.size == 2)
        assertTrue(phone.host.lists.single().then != null && home.lines == listOf("Ada", "Grace"))
    }

    @Test fun `whoever changes their mind and back has what they pressed last, also with no connection`() = onMain {
        val phone = Phone(this, node = true); val (home) = phone.shows(); val names = listOf("Ada", "Grace", "Ada")
        assertTrue(names.map { home.action(sign).press(mapOf("name" to it)) }.awaitAll().all { it.isDone })
        assertTrue(phone.host.lines == names && home.lines == names)
        assertTrue(listOf(sign, look, sign).map { home.action(it).press(mapOf("name" to "Emmy")) }.awaitAll().all { it.isDone })
        assertEquals("another button at the same address is something else too", names + List(3) { "Emmy" }, phone.host.lines)
        phone.host.node = true; phone.host.lines = emptyList()
        for (name in names) assertNotNull(home.action(sign).press(mapOf("name" to name)).await().change)
        assertTrue(phone.host.changes.takeLast(3).map { it.key }.toSet().size == 3 && home.action(sign).underway)
        assertEquals("that one waits already", phone.host.outbox[2]["id"], home.action(sign).press(ada).await().change?.id)
        phone.host.back()
        until { !home.action(sign).underway }
        assertTrue(phone.host.lines == names && home.lines == names && home.action(sign).outcome?.said == "Thank you, Ada")
        phone.host.node = true
        home.action(sign).press(ada).await()
        assertEquals("it was decided: from now on it is another", 4, phone.host.outbox.size)
    }

    @Test fun `a button says what came of its last press, though one before it is answered later`() = onMain {
        val phone = Phone(this, node = true); val (home) = phone.shows(); val long = button("Write to all", "POST", "letters", obj("letter" to asks("letter")), "aside" to true)
        phone.host.waits = { it.body["letter"].text == "A" }
        val first = home.action(long).press(mapOf("letter" to "A")); val last = home.action(long).press(mapOf("letter" to "B"))
        val outcome = last.await()
        assertTrue(outcome.isDone && home.action(long).outcome == outcome && home.action(long).sending)
        phone.host.waits = { false }
        assertNotEquals("whoever made that one hears what came of that one", outcome, first.await())
        assertTrue(home.action(long).outcome == outcome && !home.action(long).sending)
        // The same where this device keeps one, and the next is done before the origin has heard of it.
        phone.host.node = true
        val change = (home.action(sign).press(mapOf("name" to "A")).await() as Outcome.Kept).change
        phone.host.node = false
        val signed = home.action(sign).press(grace).await()
        assertTrue(signed.isDone && home.action(sign).outcome == signed && home.action(sign).underway)
        phone.host.back()
        assertEquals("short", change.settled().why)
        until { !home.action(sign).underway }
        assertTrue(!home.action(sign).underway && home.action(sign).outcome == signed)
    }

    @Test fun `what only looks has what is handed over in its address, waits for nobody and changes nothing`() = onMain {
        val phone = Phone(this); val (home) = phone.shows(); val reads = phone.host.reads.size
        phone.host.lines = listOf("Ada", "Grace")
        phone.host.held = setOf("lines")
        phone.host.waits = { "a%20b" in it.path }
        val signed = home.action(sign).press(mapOf("name" to "Emmy")); val asks = mapOf("word" to "a b&c+ü", "in" to listOf("x", "y"), "n" to 7)
        val first = home.action(find).press(asks); val same = home.action(find).press(asks); val last = home.action(find).press(mapOf("word" to "Ad"))
        val outcome = last.await() as Outcome.Done
        assertEquals(listOf(listOf("Ada"), "1 found", "1 found"), listOf(outcome.answer["lines"].list.map { it.text }, outcome.said, phone.app.view.value.notice?.said))
        assertEquals(listOf("found?from=1&in=%5B%22x%22%2C%22y%22%5D&n=7&word=a%20b%26c%2B%C3%BC", "found?from=1&word=Ad"), phone.host.looks.map { it.path })
        assertTrue(phone.host.looks.all { it.body is JsonNull && it.key.isEmpty() && it.then == null && it.watch == null })
        assertTrue("one of the two is still looking, and nobody waited for the change", home.action(find).sending && home.action(sign).sending)
        phone.host.waits = { false }
        assertEquals("0 found", first.await().said)
        assertEquals(first.await(), same.await())
        assertTrue("it was answered first, and pressed last", home.action(find).outcome == outcome && !home.action(find).underway)
        assertEquals(mapOf("word" to "At least one letter"), home.action(find).press(mapOf("word" to "")).await().fields)
        delay(20)
        assertEquals("no screen is asked for again", reads, phone.host.reads.size)
        phone.host.held = emptySet()
        assertTrue(signed.await().isDone)
        assertTrue(home.lines == listOf("Ada", "Grace", "Emmy") && phone.host.reads.size == reads)
    }

    @Test fun `what only looks with a body has what is handed over in that, and nothing of it in its address`() = onMain {
        val phone = Phone(this); val (home) = phone.shows(); val reads = phone.host.reads.size
        phone.host.lines = listOf("Ada", "Grace")
        phone.host.held = setOf("lines")
        val signed = home.action(sign).press(mapOf("name" to "Emmy")); val long = "a".repeat(200_000)
        assertEquals("1 found", home.action(search).press(mapOf("word" to "Ad")).await().said)
        assertEquals("0 found", home.action(search).press(mapOf("word" to long)).await().said)
        assertEquals(mapOf("word" to "At least one letter"), home.action(search).press(mapOf("word" to "")).await().fields)
        assertEquals(listOf("Ad", long, ""), phone.host.looks.map { it.body["word"].text })
        assertTrue(home.action(search).looks && !home.action(sign).looks)
        assertTrue(phone.host.looks.all { it.method == "QUERY" && it.path == "found?from=1" && it.key.isEmpty() && it.then == null && it.watch == null })
        assertTrue("nobody waited for the change, and no screen is asked for again", home.action(sign).sending && phone.host.reads.size == reads)
        phone.host.held = emptySet()
        assertTrue(signed.await().isDone)
    }

    @Test fun `what only looks is given up when the person leaves the screen, and when somebody else is there`() = onMain {
        val phone = Phone(this); val (home, drawn) = phone.shows()
        phone.host.held = setOf("found")
        val left = home.action(find).press(mapOf("word" to "A"))
        until { phone.host.looks.size == 1 }
        phone.device.inView.value = false
        drawn.cancel()
        delay(60)
        phone.device.inView.value = true
        val turned = phone.draws(home)
        delay(60)
        assertTrue("whoever turns the phone still wants to know", home.action(find).sending && phone.host.given.isEmpty())
        turned.cancel()
        assertEquals(Outcome.Unreachable(), left.await())
        until { phone.host.given.isNotEmpty() }
        assertTrue(phone.host.given.map { it.path } == listOf("found?from=1&word=A") && phone.app.view.value.notice == null)
        phone.shows()
        assertTrue(!home.action(find).underway && home.action(find).outcome == null)
        val hers = home.action(find).press(mapOf("word" to "A"))
        until { phone.host.looks.size == 2 }
        assertTrue(home.action(enter).press(mapOf("pin" to "1234")).await().isDone)
        assertEquals(Outcome.Unreachable(), hers.await())
        until { phone.host.given.count { it.path.startsWith("found") } == 2 }
        assertTrue(phone.host.given.count { it.path.startsWith("found") } == 2 && home.action(find).outcome == null)
    }

    @Test fun `ten quick presses happen in their order, the first goes out at once, and the others together, with the screen`() = onMain {
        val phone = Phone(this); val (home) = phone.shows(); val before = phone.host.asked.size; val press = { it: Char -> home.action(letter("$it"), "letters").press() }
        phone.host.held = setOf("letters")
        val first = press('A')
        until { phone.host.changes.size == 1 }
        val others = "BCABCABCA".map(press)
        phone.host.held = emptySet()
        assertTrue((listOf(first) + others).awaitAll().all { it.isDone })
        assertTrue(phone.host.letters == "ABCABCABCA" && home.letters == "ABCABCABCA")
        assertTrue(phone.host.lists.single().let { it.all.size == 9 && it.then != null })
        assertEquals("and nothing else was asked for", before + 10, phone.host.asked.size)
        assertEquals(10, phone.host.changes.map { it.key }.toSet().size)
        assertTrue(!home.action(letter("A"), "letters").underway)
    }

    @Test fun `one of several is refused, so whoever pressed that hears it, and the others are done`() = onMain {
        val phone = Phone(this); val (home) = phone.shows(); val button = home.action(sign)
        val (first, second, third) = listOf(ada, mapOf("name" to "A"), grace).map { button.press(it) }.awaitAll()
        assertTrue(first.isDone && (second as Outcome.Refused).fields["name"] == "At least two letters" && third.isDone)
        assertTrue(phone.host.lists.size == 1 && phone.host.lines == listOf("Ada", "Grace") && home.lines == listOf("Ada", "Grace") && !home.action(sign).underway)
    }

    @Test fun `what was not begun goes out in the next request, under the key it had`() = onMain {
        val phone = Phone(this); val (home) = phone.shows()
        phone.host.most = 2
        assertTrue("ABCDE".map { home.action(letter("$it"), "letters").press() }.awaitAll().all { it.isDone })
        assertTrue(phone.host.letters == "ABCDE" && home.letters == "ABCDE")
        assertEquals(listOf(5, 3), phone.host.lists.map { it.all.size })
        assertEquals(phone.host.lists[0].all.drop(2).map { it.key }, phone.host.lists[1].all.map { it.key })
        assertEquals(5, phone.host.changes.map { it.key }.toSet().size)
    }

    @Test fun `an older host gets the same ones one by one, under the same keys, and never several again`() = onMain {
        val phone = Phone(this); val (home) = phone.shows()
        phone.host.older = true
        repeat(2) { assertTrue("ABC".map { home.action(letter("$it"), "letters").press() }.awaitAll().all { it.isDone }) }
        assertTrue(phone.host.letters == "ABCABC" && home.letters == "ABCABC")
        assertEquals(phone.host.lists.single().all.map { it.key }, phone.host.changes.take(3).map { it.key })
        assertEquals(listOf(false, false, true, false, false, true), phone.host.changes.map { it.then != null })
    }

    @Test fun `nobody answers several though they were done, and each pressed again is still that change`() {
        val names = listOf(ada, grace); val both = listOf("Ada", "Grace")
        // The first time it is only the answer that is lost, and it is asked for again by itself.
        onMain {
            val phone = Phone(this); val (home) = phone.shows()
            phone.host.faults = listOf(Host.Fault.SilentOnceDone)
            assertTrue(names.map { home.action(sign).press(it) }.awaitAll().all { it.isDone })
            assertEquals(both, phone.host.lines)
            assertEquals(phone.host.lists[0].all.map { it.key }, phone.host.lists[1].all.map { it.key })
        }
        onMain {
            val phone = Phone(this); val (home) = phone.shows()
            phone.host.faults = listOf(Host.Fault.SilentOnceDone)
            phone.device.cut = true
            assertTrue(names.map { home.action(sign).press(it) }.awaitAll().all { it is Outcome.Unreachable })
            phone.again()
            val (after) = phone.shows()
            assertTrue(names.map { after.action(sign).press(it) }.awaitAll().all { it.isDone })
            assertEquals(both, phone.host.lines)
            assertTrue(names.map { after.action(sign).press(it) }.awaitAll().all { it.isDone })
            assertEquals("they were answered, so from now on they are others", both + both, phone.host.lines)
        }
    }

    @Test fun `something cannot be done with no connection, and what was pressed after it is not sent any more`() = onMain {
        val phone = Phone(this); val (home) = phone.shows()
        phone.host.faults = listOf(Host.Fault.Offline)
        val (first, second, third) = "ABC".map { home.action(letter("$it"), "letters").press() }.awaitAll()
        assertTrue(first.isDone && (second as Outcome.Unreachable).said == "This needs a connection" && (third as Outcome.Unreachable).said == null)
        until { home.letters == "A" }
        assertTrue(phone.host.letters == "A" && home.letters == "A")
    }

    @Test fun `what is being removed is under way until a screen without it is there`() = onMain {
        val phone = Phone(this)
        phone.host.lines = listOf("Ada", "Grace")
        val (home) = phone.shows()
        phone.host.waits = { it.method == "GET" }
        // (Something waits behind it, so no screen comes with its answer.)
        val gone = home.action(strike("Ada"), "lines").press(); home.action(long).press()
        assertTrue(gone.await().isDone)
        val now = home.action(strike("Ada"), "lines")
        assertTrue(!now.sending && now.underway && home.lines == listOf("Ada", "Grace"))
        phone.host.waits = { false }
        until { home.lines == listOf("Grace") }
        assertTrue(!home.action(strike("Ada"), "lines").underway && home.lines == listOf("Grace"))
    }

    @Test fun `the person goes on meanwhile, so whoever waits hears it, nobody is led anywhere, and the new screen stays`() = onMain {
        val phone = Phone(this); val (home, drawn) = phone.shows(); val went = mutableListOf<Place>()
        phone.app.onGo = { went += it }
        phone.host.held = setOf("lines")
        val first = home.action(look).press(ada); val second = home.action(sign).press(grace)
        val (line) = phone.shows(Place("line/7"))
        drawn.cancel()
        until { !home.shown }
        phone.host.held = emptySet()
        assertTrue(first.await().isDone)
        assertEquals("Thank you, Grace", second.await().said)
        assertTrue(went.isEmpty() && line.view.value.title == "Line 7" && home.view.value.title == "Guest book")
        assertTrue("and it is gone from the button", home.action(look).outcome == null && home.action(sign).outcome == null)
        phone.shows()
        until { home.lines == listOf("Ada", "Grace") }
        assertEquals("going back, it is the same screen, and as it is by then", listOf("Ada", "Grace"), home.lines)
    }

    @Test fun `the app is killed before the answer, and the same press is the same change, whose key was on the disk before it was sent`() = onMain {
        val phone = Phone(this); val (home) = phone.shows(); var there = false
        phone.host.arrives = { there = phone.device.kept.values.any { phone.host.changes[0].key in it } }
        phone.host.held = setOf("lines")
        home.action(sign).press(ada)
        until { phone.host.changes.size == 1 }
        assertTrue(there)
        phone.again()
        phone.host.held = emptySet()
        until { phone.host.lines == listOf("Ada") }
        val (after) = phone.shows()
        assertTrue(after !== home && after.action(sign).press(ada).await().isDone)
        assertTrue(phone.host.lines == listOf("Ada") && phone.host.changes.map { it.key }.toSet().size == 1)
    }

    @Test fun `the app is killed after it was kept, and it is sent all the same, and pressed again it is still that one`() = onMain {
        val phone = Phone(this, node = true); val (home) = phone.shows()
        phone.host.node = true
        home.action(sign).press(ada).await()
        phone.again()
        val (after) = phone.shows()
        assertTrue(after.action(sign).press(ada).await() is Outcome.Kept)
        until { phone.app.view.value.link.waiting == 1 }
        assertEquals(1, phone.app.view.value.link.waiting)
        phone.host.back()
        assertEquals(listOf("Ada"), phone.host.lines)
    }

    @Test fun `of a key, and of what signs somebody in, nothing is written down`() = onMain {
        val phone = Phone(this); val (home) = phone.shows()
        phone.device.cut = true
        phone.host.faults = List(2) { Fault.Silent }
        home.action(letter("A"), "letters").press().await()
        home.action(enter).press(mapOf("pin" to "1234")).await()
        assertTrue(phone.device.kept.keys.none { it.startsWith("unanswered:") })
        phone.again()
        val (after) = phone.shows()
        after.action(letter("A"), "letters").press().await()
        after.action(enter).press(mapOf("pin" to "1234")).await()
        assertEquals(4, phone.host.changes.map { it.key }.toSet().size)
    }

    @Test fun `somebody signs in, so what waits is not sent, and what was shown and pressed before is gone`() = onMain {
        val phone = Phone(this); val (home) = phone.shows()
        assertEquals(0, phone.app.view.value.who)
        val come = home.action(enter).press(mapOf("pin" to "1234")); val late = home.action(sign).press(ada)
        assertTrue(come.await().isDone)
        assertEquals(Outcome.Unreachable(), late.await())
        assertTrue(phone.host.lines.isEmpty() && phone.host.changes.size == 1 && phone.app.view.value.who == 1)
        assertEquals(obj("pin" to "1234", "session" to ""), phone.host.changes[0].body)
        until { home.state == Screen.State.Here }
        assertTrue(phone.host.asked.last().session == "ada" && home.action(sign).outcome == null)
        assertTrue("whoever is here now can press it", home.action(sign).press(ada).await().isDone)
    }

    @Test fun `whoever signs in has their screen with the answer that let them in, and nothing more is asked for it`() = onMain {
        for (node in listOf(false, true)) {
            val phone = Phone(this, node = node); val (home) = phone.shows(); val before = phone.host.asked.size
            phone.host.lines = listOf("Grace")
            assertTrue(home.action(enter).press(mapOf("pin" to "1234")).await().isDone)
            assertTrue("it is there as soon as they are", home.state == Screen.State.Here && home.lines == listOf("Grace") && phone.app.view.value.who == 1)
            assertTrue(phone.host.asked[before].then == null && phone.host.asked[before].theirs!!.startsWith("token desk"))
            assertFalse("of what the one before had, nothing is said to be here", "main/" in phone.host.asked[before].theirs!!)
            // A machine that carries the application is asked once more, so that it knows who is there.
            if (node) until { phone.host.asked.size == before + 2 } else delay(30.milliseconds)
            assertEquals(listOf(null, "ada").take(if (node) 2 else 1), phone.host.asked.drop(before).map { it.session })
            assertTrue(home.action(sign).press(ada).await().isDone && phone.host.changes.last().session == "ada")
            until { home.lines == listOf("Grace", "Ada") }
        }
    }

    @Test fun `an older host says only who somebody is, and then their screen is asked for, and one that refuses lets nobody in`() = onMain {
        val phone = Phone(this); val (home) = phone.shows()
        phone.host.letsIn = false
        phone.host.held = setOf("desk")
        assertTrue(home.action(enter).press(mapOf("pin" to "1234")).await().isDone)
        assertTrue(home.state == Screen.State.Opening && phone.app.view.value.who == 1)
        phone.host.held = emptySet()
        until { home.state == Screen.State.Here }
        assertEquals("ada", phone.host.reads.last().session)
        phone.host.letsIn = true
        assertFalse(home.action(button("Come in", "POST", "nowhere", null, "session" to "token")).press().await().isDone)
        assertTrue(phone.app.view.value.who == 1 && home.state == Screen.State.Here)
        assertTrue(home.action(button("Come in", "POST", "enter", null, "session" to "clé")).press().await().isDone)
        assertNull("no header takes that name", phone.host.changes.last().theirs)
    }

    @Test fun `somebody else is here before what another pressed is answered, and they are told nothing of it, nor to wait`() = onMain {
        val phone = Phone(this, node = true); val (home) = phone.shows(); val went = mutableListOf<Place>()
        val all = { letter: String -> button("Write to all", "POST", "letters", obj("letter" to letter), "aside" to true, "done" to "Ada wrote", "go" to "line/7") }
        phone.app.onGo = { went += it }
        assertTrue(home.action(enter).press(mapOf("pin" to "1234")).await().isDone)
        until { home.state == Screen.State.Here }
        phone.host.held = setOf("letters", "desk")
        val first = home.action(all("A")).press(); val second = home.action(all("B")).press()
        until { phone.host.changes.size == 3 }
        assertTrue(home.action(leave).press().await().isDone)
        assertEquals("nor how many lines there are for Ada", listOf("Guest book", "Lines"), phone.app.view.value.ways.map { it.name })
        assertTrue(home.state == Screen.State.Opening && home.view.value.title.isEmpty())
        phone.host.held = setOf("letters")
        until { home.state == Screen.State.Here }
        // The first of them is to be asked for again, in more than a moment, and the second is done.
        phone.host.moment = 2; phone.host.faults = listOf(Fault.Again)
        phone.host.held = emptySet()
        until { phone.host.letters.isNotEmpty() }
        delay(30.milliseconds)
        assertTrue(phone.host.letters.length == 1 && phone.app.view.value.notice == null && went.isEmpty())
        assertEquals(listOf(Outcome.Unreachable(), Outcome.Unreachable()), listOf(first, second).awaitAll())
        assertTrue(home.action(all("A")).outcome == null && !home.action(all("B")).underway)
    }

    @Test fun `a button that was drawn for somebody else does nothing any more, nor does what is put on the screen from there`() = onMain {
        val phone = Phone(this); val (home) = phone.shows()
        assertTrue(home.action(enter).press(mapOf("pin" to "1234")).await().isDone)
        until { home.state == Screen.State.Here }
        val theirs = home.action(sign); val ink = home.panel("ink")
        assertTrue(home.action(leave).press().await().isDone)
        until { home.state == Screen.State.Here }
        ink.put("colour", "red")
        val before = phone.host.changes.size
        assertEquals(Outcome.Unreachable(), theirs.press(ada).await())
        assertTrue(phone.host.changes.size == before && home.action(sign).outcome == null)
        assertTrue(home.action(sign).press(grace).await().isDone)
        assertEquals(JsonNull, phone.host.changes.last().body["ink"])
    }

    @Test fun `the device's owner says yes once somebody else is here, and that is no yes for them`() = onMain {
        val phone = Phone(this); val (home) = phone.shows()
        assertTrue(home.action(enter).press(mapOf("pin" to "1234")).await().isDone)
        phone.app.owner = { Owner.Answer.Yes }
        assertTrue(phone.app.isOwner("To lend it"))
        phone.app.owner = { if (home.action(leave).press().await().isDone) Owner.Answer.Yes else Owner.Answer.No }
        assertTrue(!phone.app.isOwner("To lend it") && phone.app.view.value.who == 2 && phone.app.view.value.notice == null)
    }

    @Test fun `nobody says yes for the device's owner, and there is a notice of why`() = onMain {
        val phone = Phone(this); phone.shows()
        val notice = { phone.app.view.value.notice?.what }
        assertTrue(!phone.app.isOwner("To lend it") && notice() == Notice.What.Unasked)
        phone.app.owner = { Owner.Answer.None }
        assertTrue(!phone.app.isOwner("To lend it") && notice() == Notice.What.Unasked)
        phone.app.owner = { Owner.Answer.NoLock }
        assertTrue(!phone.app.isOwner("To lend it") && notice() == Notice.What.Unlocked)
        phone.app.owner = { Owner.Answer.No }
        assertTrue(!phone.app.isOwner("To lend it") && notice() == Notice.What.NotOwner)
    }

    @Test fun `a session is over and the shell hands out another, so nothing of whoever's it was is there any more`() = onMain {
        val phone = Phone(this, node = true); val (home) = phone.shows()
        assertTrue(home.action(enter).press(mapOf("pin" to "1234")).await().isDone)
        until { home.state == Screen.State.Here }
        val (line, drawn) = phone.shows(Place("line/7"))
        drawn.cancel()
        until { !line.shown }
        home.panel("ink").put("colour", "red")
        phone.app.tell(Notice.What.Done, "For Ada")
        phone.host.over = "ada"; phone.host.hands = "guest"
        home.refresh()
        until { phone.host.reads.last().session == "guest" && home.state == Screen.State.Here }
        assertTrue(phone.app.view.value.who == 2 && phone.app.view.value.notice == null && phone.host.left == 1)
        assertTrue(line.state == Screen.State.Opening && line.view.value.panels.isEmpty())
        assertTrue(home.action(sign).press(grace).await().isDone)
        assertEquals("what was chosen before is not sent in another's name", JsonNull, phone.host.changes.last().body["ink"])
    }

    @Test fun `a device that is cut off, and does not know whose session it is, puts nobody new in their place`() = onMain {
        val phone = Phone(this, node = true); val (home) = phone.shows()
        assertTrue(home.action(enter).press(mapOf("pin" to "1234")).await().isDone)
        until { home.state == Screen.State.Here }
        val who = phone.app.view.value.who
        phone.host.over = "ada"; phone.host.hands = "guest"; phone.host.alone = true
        home.refresh(); home.refresh()
        assertTrue(phone.host.reads.last().session == "ada" && phone.app.view.value.who == who && phone.host.left == 0)
        phone.host.alone = false
        home.refresh()
        until { phone.host.reads.last().session == "guest" && home.state == Screen.State.Here }
        assertTrue("the origin says that it is over", phone.app.view.value.who == who + 1 && phone.host.left == 1)
    }

    @Test fun `what this device keeps is not a button's any more once somebody else is here`() {
        for (signs in listOf(true, false)) onMain {
            val phone = Phone(this, node = true); val (home) = phone.shows()
            phone.host.node = true
            val change = (home.action(sign).press(ada).await() as Outcome.Kept).change
            phone.host.node = false
            if (signs) assertTrue(home.action(enter).press(mapOf("pin" to "1234")).await().isDone)
            else { phone.host.hands = "guest"; home.refresh() }
            assertEquals(Outcome.Unreachable(), change.settled())
            until { home.state == Screen.State.Here }
            assertEquals(if (signs) "ada" else "guest", phone.host.asked.last().session)
            assertTrue(!home.action(sign).underway && home.action(sign).outcome == null)
        }
    }

    @Test fun `what a component forgot to say how to ask for is not sent, and costs that press only`() = onMain {
        val phone = Phone(this); val (home) = phone.shows()
        assertEquals(Outcome.Unreachable(), home.action(obj("label" to "Nothing", "path" to "lines")).press(ada).await())
        assertTrue(phone.host.changes.isEmpty() && home.action(sign).press(ada).await().isDone)
    }

    @Test fun `memory is wanted back when it runs short or the app may be ended, and not when it is merely out of sight`() {
        // As Android numbers them (ComponentCallbacks2): it runs low, it reaches its limit, it is in the background.
        assertEquals(listOf(10, 15, 40, 60, 80), listOf(5, 10, 15, 20, 40, 60, 80).filter(EdgeHost::wants))
    }

    @Test fun `another application is opened, so what waits for the one before is not sent, and not in the way`() = onMain {
        val phone = Phone(this); val (home) = phone.shows(); val letters = home.panel("letters")
        phone.host.held = setOf("lines")
        val first = home.action(sign).press(ada)
        until { phone.host.changes.size == 1 }
        val second = letters.action(letter("A")).press()
        phone.host.held = setOf("lines", "kiosk")
        phone.app.begin(Phone.site(kind = "kiosk"))
        assertEquals(listOf(Outcome.Unreachable(), Outcome.Unreachable()), listOf(first, second).awaitAll())
        assertTrue(home.view.value.panels.isEmpty() && home.state == Screen.State.Opening)
        assertEquals("a button of the one before does nothing any more", Outcome.Unreachable(), letters.action(letter("A")).press().await())
        phone.host.held = emptySet()
        assertSame("whatever draws the top of the one before draws that of this one", home, phone.app.screen(phone.app.view.value.home))
        until { home.state == Screen.State.Here }
        assertTrue(home.action(letter("B"), "letters").press().await().isDone)
        assertEquals("B", phone.host.letters)
    }

    @Test fun `whoever does not want to wait any more takes nothing from the others`() = onMain {
        val phone = Phone(this); val (home) = phone.shows()
        phone.host.held = setOf("lines")
        val first = home.action(sign).press(ada); val second = async { home.action(sign).press(ada).await() }
        first.cancel()
        phone.host.held = emptySet()
        assertTrue(second.await().isDone)
        assertFalse(home.action(sign).sending)
    }
}
