package us.nimbusxr.appd

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** What of an app goes into a device's backup, and what comes of it on another one. (The Keystore itself is only on a device.) */
class SealedTest {
    private val desk = "http://host/library/main/desk"
    /** As whom the app asks for its screen. */
    private suspend fun Phone.asks(): String? {
        val had = host.reads.size
        shows()
        return host.reads.drop(had).last().session
    }

    @Test fun `whoever signs in stays signed in when the app is closed, and nothing of the session is where a backup reaches`() = onMain {
        val phone = Phone(this); val (home) = phone.shows()
        home.action(Host.enter).press(mapOf("pin" to "1234")).await()
        phone.device.written()
        phone.again()
        assertEquals("ada", phone.asks())
        assertEquals(mapOf(desk to "ada"), phone.device.sealed)
        assertTrue("ada" !in phone.device.kept.toString())
        // They leave: it is gone from there as well.
        phone.app.screen(phone.app.view.value.home).action(Host.leave).press().await()
        phone.device.written()
        phone.again()
        assertNotEquals("ada", phone.asks())
        assertTrue(phone.device.sealed.isEmpty())
    }

    @Test fun `a session that an earlier version had among the settings is taken over once, and removed there`() = onMain {
        val before = mapOf("session:$desk" to "ada", "session:http://host/library/north/desk" to "ben", "address" to desk)
        val phone = Phone(this, device = Pocket(before.toMutableMap()))
        assertEquals("ada", phone.asks())
        phone.device.written()
        assertEquals(mapOf(desk to "ada", "http://host/library/north/desk" to "ben"), phone.device.sealed)
        assertEquals(mapOf("address" to desk), phone.device.kept)
        phone.again()
        assertEquals("ada", phone.asks())
    }

    @Test fun `where the Keystore keeps nothing it stays where it was, and is taken over the next time`() = onMain {
        val phone = Phone(this, device = Pocket(mutableMapOf("session:$desk" to "ada")).apply { seals = false })
        assertEquals("ada", phone.asks())
        phone.device.written()
        assertEquals(mapOf("session:$desk" to "ada"), phone.device.kept)
        phone.again()
        assertEquals("ada", phone.asks())
        phone.device.written()
        assertTrue(phone.device.kept.isEmpty() && phone.device.sealed == mapOf(desk to "ada"))
    }

    @Test fun `on another device nobody is signed in`() = onMain {
        val phone = Phone(this); val (home) = phone.shows()
        home.action(Host.enter).press(mapOf("pin" to "1234")).await()
        phone.device.written()
        // What is in the backup goes along, and the rest doesn't.
        assertNotEquals("ada", Phone(this, device = Pocket(phone.device.kept.toMutableMap())).asks())
    }
}
