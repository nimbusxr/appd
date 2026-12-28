package us.nimbusxr.appd

import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlin.time.Duration
import kotlin.time.Duration.Companion.milliseconds

// A press that the device signs instead of sending it, for somebody to hand to another device; and what another device handed to this one.
//
//   { "method": "POST", "path": "/returns", "body": …, "sign": { "agrees": "Hand back Emma at the main library", "into": "code" } }
//
// Who signs, and who checks it, is the device's own node: this is what an app does with that. It asks first (`AppdApp.agree`), has the node
// sign, and puts the text on the screen under the name that the component said. How that text gets to the other device is the application's.

/** What this device knows of something that was handed to it. */
data class Handed(
    /** The sentence that somebody said yes to on their own device. No component is told it. */
    val agrees: String? = null,
    /** This device's own word on what it did for them, once it did it: a text to hand back. */
    val slip: String? = null,
) {
    companion object {
        /** Is this something that one device handed another? It is for the device to read, and no component is sent it. */
        fun isOne(text: String) = text.trimStart().startsWith("APPD1:")
    }
}

/**
 * What stands on a screen because this device put it there, by its name: what it signed, and what the other one said to it. It can be
 * drawn. Nobody else changes it, and no request takes it along. `changed`: the names of which something is another.
 */
internal class Own(private val scope: CoroutineScope, private val changed: (Set<String>) -> Unit) {
    private class One(val id: String, val text: String, val came: String? = null, val over: Job? = null)
    private val all = mutableMapOf<String, One>()

    fun has(name: String) = name in all
    fun text(name: String) = all[name]?.text
    /** What stands under names that begin with this, without it. */
    fun texts(begins: String): Map<String, String> = all.filterKeys { it.startsWith(begins) }.entries.associate { (name, one) -> name.removePrefix(begins) to one.text }

    /** It was signed: the text stands there until its time is over. `came`: where the answer to it will stand; what stood there is of an earlier one. */
    fun signed(text: String, id: String, time: Duration, into: String, came: String?) {
        ends(into); came?.let(::ends)
        all[into] = One(id, text, came, scope.launch { delay(time); if (ends(into)) changed(setOf(into)) })
        changed(setOfNotNull(into, came))
    }
    /** The other device said this to it. True: it was signed here. */
    fun answered(id: String, says: String): Boolean {
        val (name, one) = all.entries.firstOrNull { it.value.id == id && it.value.over != null } ?: return false
        ends(name)
        one.came?.let { all[it] = One(id, says) }
        changed(setOfNotNull(name, one.came))
        return true
    }
    fun came(says: String, id: String, name: String) {
        if (has(name)) return
        all[name] = One(id, says)
        changed(setOf(name))
    }
    fun forget() {
        val names = all.keys.toSet()
        names.forEach(::ends)
        if (names.isNotEmpty()) changed(names)
    }
    private fun ends(name: String): Boolean = all.remove(name)?.also { it.over?.cancel() } != null
}

/** What was handed to this device, by the id of what was agreed to, for as long as the same person is here. */
internal class Hands(private val app: AppdApp) {
    private val known = mutableMapOf<String, Handed>()
    private val asked = mutableSetOf<String>()

    /** Asked for the first time, that is nothing, and whoever draws it is told when it is more. */
    fun of(id: String, screen: Screen): Handed {
        if (asked.add(id)) ask(id, screen)
        return known[id] ?: Handed()
    }
    /** Something may have been done with it since. */
    fun ask(id: String, screen: Screen) {
        // (Only a device that carries the application was handed anything.)
        if (!app.view.value.keyed) return
        val who = app.view.value.who
        app.scope.launch {
            val answer = screen.ask("GET", "_shown/${id.inAddress}")?.takeIf { it.ok }?.answer ?: return@launch
            if (who != app.view.value.who) return@launch
            val now = Handed(answer["agrees"].text.ifEmpty { null }, answer["slip"]["code"].text.ifEmpty { null })
            if (known.put(id, now) != now) app.speaks(id)
        }
    }
    fun forget() { known.clear(); asked.clear() }
}

/** The person is asked, and with their yes this device signs what the button says, in their name. Nothing is sent. */
internal suspend fun AppdApp.sign(press: Press, talk: Talk) {
    val action = press.action; val sign = action["sign"]; val into = sign["into"].text
    val no = { why: String -> talk.over(press); press.end(Outcome.Refused(why = why, status = 0)) }
    val agreed = agrees(sign["agrees"].text)
    if (!talk.has(press)) return
    if (!agreed) return no("agrees")
    if (!action["owner"].isNull) { val theirs = isOwner(action["owner"].text); if (!talk.has(press)) return; if (!theirs) return no("owner") }
    val asks = mapOf("for" to purpose(action, press.body), "agrees" to sign["agrees"], "holds" to sign["holds"], "records" to sign["records"]).filterValues { !it.isNull }
    val heard = talk.ask(talk.request("POST", "_present", JsonObject(asks)))
    if (!talk.has(press)) return
    talk.over(press)
    if (heard !is Talk.Heard.Said) {
        val said = (heard as Talk.Heard.Nobody).said
        press.end(Outcome.Unreachable(said))
        return tell(Notice.What.Unreachable, said ?: "")
    }
    val made = heard.answer.answer
    if (!heard.answer.ok) {
        // Why this device cannot, is said where the text would stand.
        val said = made["error"]["message"].text
        press.end(Outcome.Refused(said, made["error"]["why"].text.ifEmpty { null }, mapOf(into to said), heard.answer.status))
        return tell(Notice.What.Refused, said)
    }
    press.screen.signed(press.panel, made, into, sign["came"].text.ifEmpty { null })
    val outcome = outcome(action, heard.answer.status, JsonObject(listOf("id", "made", "expires").associateWith { made[it] })); val there = press.there
    press.end(outcome)
    outcome.said?.let { tell(Notice.What.Done, it) } ?: run { if (view.value.notice?.what in setOf(Notice.What.Refused, Notice.What.Unreachable)) told() }
    if (there) (outcome as? Outcome.Done)?.go?.let { onGo?.invoke(it) }
}

/** What the person agrees to: one request, in the scope that the screen is of. */
internal fun AppdApp.purpose(action: JsonElement, body: JsonElement?): JsonElement =
    JsonObject(mapOf("scope" to JsonPrimitive(talk?.site?.scope.orEmpty()), "method" to action["method"], "path" to JsonPrimitive("/" + action["path"].text.removePrefix("/")), "body" to (body ?: JsonNull)))

/** Something that another device handed over: this device reads it, checks it, and opens the application's screen for it. */
internal suspend fun AppdApp.read(text: String, screen: Screen) {
    val talk = talk; val one = screen.ask("POST", "_read", JsonObject(mapOf("code" to JsonPrimitive(text.trimStart()))))
    if (one == null || !one.ok) { if (talk === this.talk) tell(Notice.What.Unread, one?.answer?.get("error")?.get("message")?.text ?: ""); return }
    val id = one.answer["shown"]["id"].text; val shown = view.value.shell.shown
    if (id.isNotEmpty()) { if (shown.isEmpty()) tell(Notice.What.Unread) else onGo?.invoke(Place("$shown/$id")); return }
    // It answers something that was signed here: whoever holds this device sees that where they had pressed.
    val slip = one.answer["slip"]; val at = all().firstOrNull { it.own.answered(slip["consent"].text, slip["says"].text) }
    read()
    if (at != null && !at.shown) onGo?.invoke(at.place)
}

/** How long something is good for yet, by this device's clock, which it was signed with. */
internal fun left(expires: Double?): Duration = maxOf(0.0, (expires ?: 0.0) - System.currentTimeMillis()).milliseconds
