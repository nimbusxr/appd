package us.nimbusxr.appd

import us.nimbusxr.appd.Host.Companion.button
import us.nimbusxr.appd.Host.Companion.enter
import us.nimbusxr.appd.Host.Companion.sign
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.delay
import kotlinx.serialization.json.JsonNull
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import java.io.File
import kotlin.time.Duration.Companion.milliseconds
import kotlin.time.Duration.Companion.seconds

// A press that takes somebody to an address outside, and what they come back with.
class VisitTest {
    private val cases = json(File("../schemas/visits.json").readText())
    private val paper = button("Sign the paper", "POST", "papers", obj("line" to asks("line"), "came" to asks("came")), "go" to "line/{n}", "visit" to obj("to" to "https://sign.example/start?return={back}", "came" to "came"))
    private val fee = button("Pay the fee", "POST", "fees", obj("came" to asks("came")), "done" to "Paid", "visit" to obj("to" to "{address}", "came" to "came"))
    private val pass = button("Show a pass", "POST", "enter", obj("came" to asks("came")), "session" to "token", "visit" to obj("to" to "https://pass.example/", "came" to "came"))
    private val ada = mapOf("line" to "Ada")
    private val back = obj("at" to "library:/back", "said" to obj("paid" to "yes")); private val home = obj("at" to "library:/back")
    /** Where somebody was led. */
    private val went = mutableListOf<String>()

    /** A phone whose person comes back to this address, or closes it. */
    private suspend fun CoroutineScope.phone(comes: suspend () -> String? = { "library:/back?paid=yes" }): Pair<Phone, Screen> {
        val phone = Phone(this); val (home) = phone.shows()
        phone.app.visits = Visits("library:/back") { went += it; comes() }
        return phone to home
    }

    @Test fun `where it leads - the cases that all SDKs share`() {
        assertTrue(cases["leads"].list.size > 20)
        for (one in cases["leads"].list) {
            val name = one["name"].text; val visit = Visit.of(obj("to" to one["to"], "came" to "came"))!!
            assertEquals(name, one["asks"].isTrue, visit.asksFirst)
            assertEquals(name, one["is"].let { if (it.isNull) Visit.Leads.Nowhere else if (it.text == "no") Visit.Leads.No else Visit.Leads.To(it.text) }, visit.leads(one["back"].text, one["answer"]))
        }
    }

    @Test fun `what they came back with - the cases that all SDKs share`() {
        for (one in cases["came"].list) assertEquals(one["name"].text, one["is"], Visit.brought(one["address"].text, one["back"].text) ?: JsonNull)
    }

    @Test fun `the address is known - nobody is asked for anything before they leave, and it is sent once they are back`() = onMain {
        val answer = CompletableDeferred<String?>(); val (phone, home) = phone { answer.await() }; val before = phone.host.asked.size
        val goes = mutableListOf<Place>(); phone.app.onGo = { goes += it }
        val pressed = home.action(paper).press(ada)
        until { went.isNotEmpty() }
        assertEquals(listOf("https://sign.example/start?return=library%3A%2Fback"), went)
        assertEquals(before, phone.host.asked.size)
        assertTrue(home.action(paper).sending)
        // Pressed again meanwhile it is still that one.
        home.action(paper).press(ada)
        answer.complete("library:/back?paid=yes")
        assertTrue(pressed.await().isDone)
        assertEquals(listOf(obj("line" to "Ada", "came" to back)), phone.host.changes.map { it.body })
        assertEquals(listOf(Place("line/7")) to 1, goes to went.size)
    }

    @Test fun `only the answer has the address - one press asks for it, takes them there and is sent once more`() = onMain {
        val (phone, home) = phone()
        phone.host.fee = "https://pay.example/c/7"
        val done = home.action(fee).press().await() as Outcome.Done
        assertEquals("Paid" to listOf("https://pay.example/c/7"), done.said to went)
        val (first, second) = phone.host.changes
        assertEquals(listOf(obj("came" to this@VisitTest.home), obj("came" to back)), listOf(first.body, second.body))
        assertNotEquals(first.key, second.key)
        // The screen comes with the last answer.
        assertNull(first.then); assertNotNull(second.then)
    }

    @Test fun `whoever is outside waits for nothing here - three seconds count until they leave, and anew once they are back`() = onMain {
        val answer = CompletableDeferred<String?>(); val (phone, home) = phone { answer.await() }
        phone.host.fee = "https://pay.example/c/7"; phone.host.held = setOf("fees")
        val pressed = home.action(fee).press()
        until { phone.clock.asked == 1 }
        phone.clock.passes(3100.milliseconds)
        assertTrue("nobody says where to yet", phone.waits)
        phone.host.held = emptySet()
        until { went.isNotEmpty() }
        assertFalse(phone.waits)
        phone.clock.passes(60.seconds)
        assertFalse(phone.waits)
        phone.host.held = setOf("fees")
        answer.complete("library:/back?paid=yes")
        until { phone.clock.asked == 2 && phone.host.changes.size == 2 }
        phone.clock.passes(2900.milliseconds)
        assertFalse(phone.waits)
        phone.clock.passes(200.milliseconds)
        assertTrue(phone.waits)
        phone.host.held = emptySet()
        assertTrue(pressed.await().isDone)
        assertEquals(Notice.What.Done, phone.app.view.value.notice?.what)
    }

    @Test fun `an answer without an address - there was nothing to do outside, and it is done`() = onMain {
        val (phone, home) = phone()
        assertTrue(home.action(fee).press().await().isDone)
        assertEquals(0 to 1, went.size to phone.host.changes.size)
    }

    @Test fun `they closed it - nothing was pressed, nothing is said, and the button is as it was`() = onMain {
        val (phone, home) = phone { null }
        assertEquals(Outcome.Refused(why = "visit", status = 0), home.action(paper).press(ada).await())
        assertEquals(1 to 0, went.size to phone.host.changes.size)
        assertNull(phone.app.view.value.notice)
        assertFalse(home.action(paper).underway)
        assertNull(phone.device.secret("visit:http://host/library/main/desk"))
    }

    @Test fun `whoever is somebody else by the time they are back has pressed nothing`() = onMain {
        val answer = CompletableDeferred<String?>(); val (phone, home) = phone { answer.await() }
        val pressed = home.action(paper).press(ada)
        until { went.isNotEmpty() }
        home.action(enter).press(mapOf("pin" to "1")).await()
        answer.complete("library:/back?paid=yes")
        assertFalse(pressed.await().isDone)
        assertEquals(listOf("enter"), phone.host.changes.map { it.path })
    }

    @Test fun `who they are from then on may be what they came back with`() = onMain {
        val (phone, home) = phone()
        assertTrue(home.action(pass).press().await().isDone)
        assertEquals(listOf(obj("came" to back, "session" to "")), phone.host.changes.map { it.body })
        assertTrue(home.state == Screen.State.Here && phone.app.view.value.who == 1)
        assertTrue(home.action(sign).press(mapOf("name" to "Ada")).await().isDone && phone.host.changes.last().session == "ada")
    }

    @Test fun `without a connection nobody is led away from what they have`() = onMain {
        val (phone, home) = phone()
        phone.device.cut = true
        assertEquals(Outcome.Unreachable(), home.action(paper).press(ada).await())
        assertEquals(0 to Notice.What.Unreachable, went.size to phone.app.view.value.notice?.what)
    }

    @Test fun `an address that is no page is not opened, and without a way to open one nothing is sent`() = onMain {
        val (phone, home) = phone()
        phone.host.fee = "tel:911"
        assertEquals(Outcome.Refused(why = "visit", status = 0), home.action(fee).press().await())
        assertEquals(Triple(0, Notice.What.Refused, 1), Triple(went.size, phone.app.view.value.notice?.what, phone.host.changes.size))
        phone.app.visits = null
        assertEquals("visit", home.action(fee).press().await().why)
        assertEquals(Notice.What.Unasked to 1, phone.app.view.value.notice?.what to phone.host.changes.size)
    }

    @Test fun `what somebody types under that name is not what they came back with`() = onMain {
        val (phone, home) = phone()
        home.panel("signing").put("came", obj("said" to obj("paid" to "typed")))
        home.action(paper).press(ada + ("came" to obj("said" to obj("paid" to "handed over")))).await()
        assertEquals(listOf(obj("line" to "Ada", "came" to back)), phone.host.changes.map { it.body })
    }

    /** They leave, Android ends the app, and somebody opens it again: with this address, if they came back to it. */
    private suspend fun CoroutineScope.ended(address: String?, meanwhile: (Phone) -> Unit = {}): Pair<Phone, MutableList<Place>> {
        val (phone, home) = phone { CompletableDeferred<String?>().await() }
        home.action(paper).press(ada)
        until { went.isNotEmpty() }
        phone.device.written()
        phone.again()
        meanwhile(phone)
        val goes = mutableListOf<Place>(); phone.app.onGo = { goes += it }
        phone.draws(phone.app.screen(phone.app.view.value.home))
        phone.app.visits = Visits("library:/back", { address }) { null }
        return phone to goes
    }

    @Test fun `Android ended the app meanwhile - what they had pressed is sent when they are back`() = onMain {
        val (phone, goes) = ended("library:/back?paid=yes")
        until { goes.isNotEmpty() }
        assertEquals(listOf(obj("line" to "Ada", "came" to back)) to listOf(Place("line/7")), phone.host.changes.map { it.body } to goes)
        // And once.
        phone.app.visits = Visits("library:/back", { "library:/back?paid=yes" }) { null }
        delay(50)
        assertEquals(1, phone.host.changes.size)
    }

    @Test fun `it had ended the app, and they closed it, or an hour has gone by - nothing is sent`() = onMain {
        val (phone) = ended(null)
        delay(50)
        assertTrue(phone.host.changes.isEmpty())
        assertNull(phone.device.secret("visit:http://host/library/main/desk"))
        went.clear()
        val (later) = ended("library:/back?paid=yes") { it.device.secret("visit:http://host/library/main/desk")!!.let { note -> it.device.secret("visit:http://host/library/main/desk", note.replace(Regex(""""at":\d+,"""), """"at":1,""")) } }
        delay(50)
        assertTrue(later.host.changes.isEmpty())
    }
}
