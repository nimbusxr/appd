package us.nimbusxr.appd

import us.nimbusxr.appd.Host.Companion.button
import us.nimbusxr.appd.Host.Companion.enter
import us.nimbusxr.appd.Host.Companion.find
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.CoroutineScope
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

// A press that the device signs instead of sending it, and what one device hands another.
class SignedTest {
    private val sentence = "Strike out Ada in the guest book"
    private val strike = button("Strike out", "POST", "struck", obj("line" to asks("line")), "sign" to obj("agrees" to sentence, "holds" to "10m", "records" to listOf("main/line/1"), "into" to "code", "came" to "slip"))
    private val ada = mapOf("line" to "Ada")
    private val asked = mutableListOf<String>()

    /** A phone that carries the application, with somebody who says this to every question. */
    private suspend fun CoroutineScope.phone(says: suspend () -> Boolean = { true }): Pair<Phone, Screen> {
        val phone = Phone(this, node = true); val (home) = phone.shows()
        phone.app.agree = { asked += it; says() }
        return phone to home
    }

    @Test fun `nothing is signed without a yes, and nothing without a way to ask`() = onMain {
        val (phone, home) = phone { false }
        assertEquals(Outcome.Refused(why = "agrees", status = 0), home.action(strike).press(ada).await())
        assertEquals(listOf(sentence), asked)
        phone.app.agree = null
        assertFalse(home.action(strike).press(ada).await().isDone)
        assertEquals(Notice.What.Unasked, phone.app.view.value.notice?.what)
        assertTrue(phone.host.signed.isEmpty())
    }

    @Test fun `a yes has the device sign exactly this request, in the screen's own scope, and nothing is sent`() = onMain {
        val (phone, home) = phone(); val done = home.action(strike).press(ada).await() as Outcome.Done
        val request = obj("scope" to "main", "method" to "POST", "path" to "/struck", "body" to obj("line" to "Ada"))
        assertEquals(listOf(obj("for" to request, "agrees" to sentence, "holds" to "10m", "records" to listOf("main/line/1"))), phone.host.signed)
        assertEquals(mapOf("code" to "APPD1:1"), home.panel("signing").signed)
        assertTrue(done.answer["code"].isNull && phone.host.asked.none { it.path == "struck" })
        assertFalse("there is nothing to catch up with", home.action(strike).underway)
    }

    @Test fun `while somebody is asked, the app knows it, and what was asked is what is signed`() = onMain {
        val answer = CompletableDeferred<Boolean>(); val (phone, home) = phone { answer.await() }; val panel = home.panel("signing")
        panel.put("line", "Ada")
        val pressed = home.action(strike).press()
        until { asked.isNotEmpty() }
        assertTrue(phone.app.view.value.asked)
        panel.put("line", "Grace")
        answer.complete(true)
        assertTrue(pressed.await().isDone)
        assertFalse(phone.app.view.value.asked)
        assertEquals(obj("line" to "Ada"), phone.host.signed[0]["for"]["body"])
    }

    @Test fun `a yes of somebody who is not here any more signs nothing`() = onMain {
        val answer = CompletableDeferred<Boolean>(); val (phone, home) = phone { answer.await() }
        val pressed = home.action(strike).press(ada)
        until { asked.isNotEmpty() }
        home.action(enter).press(mapOf("pin" to "1")).await()
        answer.complete(true)
        assertFalse(pressed.await().isDone)
        assertTrue(phone.host.signed.isEmpty())
    }

    @Test fun `a device that cannot sign says why, for the field of that name`() = onMain {
        val (phone, home) = phone(); val why = "Only a device that carries the application can do this"
        phone.host.cannot = why
        val refused = home.action(strike).press(ada).await() as Outcome.Refused
        assertEquals(mapOf("code" to why), refused.fields)
        assertTrue(home.panel("signing").signed.isEmpty())
    }

    @Test fun `no request takes along what was signed`() = onMain {
        val (phone, home) = phone()
        home.panel("signing").put("code", "before")
        home.action(strike).press(ada).await()
        home.action(button("Tell", "POST", "letters", obj("own" to asks("code"), "same" to asks("signing/code"), "letter" to "A"))).press().await()
        assertEquals(obj("own" to null, "same" to null, "letter" to "A"), phone.host.changes.last { it.path == "letters" }.body)
    }

    @Test fun `it is gone when its time is over`() = onMain {
        val (phone, home) = phone()
        phone.host.holds = 300
        home.action(strike).press(ada).await()
        assertEquals(mapOf("code" to "APPD1:1"), home.panel("signing").signed)
        until { home.panel("signing").signed.isEmpty() }
        assertTrue(home.panel("signing").signed.isEmpty())
    }

    @Test fun `what the other device said to it stands where the component wants it, and after the app was opened again`() = onMain {
        val (phone, home) = phone()
        home.action(strike).press(ada).await()
        phone.host.answers("1", "Ada is struck out")
        assertTrue(home.panel("signing").takes("APPD1:SLIP"))
        until { phone.app.view.value.notice?.what == Notice.What.Read }
        assertEquals(mapOf("slip" to "Ada is struck out"), home.panel("signing").signed)
        // (Signed once more, and not answered: what was said to the first still holds.)
        home.action(strike).press(ada).await()
        phone.again()
        val (again) = phone.shows()
        again.panel("signing").put("line", "Ada")
        again.action(strike)
        until { again.panel("signing").signed.isNotEmpty() }
        assertEquals(mapOf("slip" to "Ada is struck out"), again.panel("signing").signed)
    }

    @Test fun `what another device handed over goes to this one, and never to a component`() = onMain {
        val (phone, home) = phone(); val went = mutableListOf<Place>()
        phone.app.onGo = { went += it }
        assertFalse(home.panel("signing").takes("30001000034427"))
        assertTrue(home.action(find).press(mapOf("word" to "  APPD1:THEIRS")).await().isDone)
        assertTrue(phone.host.looks.isEmpty())
        assertEquals(obj("code" to "APPD1:THEIRS"), phone.host.asked.last { it.path == "_read" }.body)
        assertEquals(listOf(Place("shown/7")), went)
    }

    @Test fun `the sentence is asked of this device alone, and is there when it is known`() = onMain {
        val (phone, home) = phone()
        until { home.panel("signing").handed("7").agrees != null }
        assertEquals(Handed(sentence), home.panel("signing").handed("7"))
        phone.host.did = true
        home.refresh()
        until { home.panel("signing").handed("7").slip != null }
        assertEquals("APPD1:DONE", home.panel("signing").handed("7").slip)
    }
}
