package us.nimbusxr.appd

import android.content.Context
import us.nimbusxr.appd.visit.Visiting
import kotlinx.coroutines.suspendCancellableCoroutine
import kotlinx.serialization.json.JsonElement
import java.net.URLDecoder
import kotlin.coroutines.resume

// A press that takes somebody to an address outside, where they do something that only they can do there: pay, put their name under a
// paper, let something else of theirs be used, say who they are. What they come back with goes into the press.
//
//   { "method": "POST", "path": "/fees", "body": { "loan": "l-7", "came": { "$value": "came" } }, "visit": { "to": "{address}", "came": "came" } }
//
// Where the address is known they leave at once, and the press is sent once they are back. Where only an answer has it (`{address}`) the press
// is sent first, and once more when they are back. Android may end the app meanwhile: so what was pressed is written down until then.

/**
 * How this app takes somebody to an address outside and back, for a button that leads to one. The app hands it over: `app.visits = Visits.window(activity)`,
 * or a way of its own.
 *
 * @param back Where they come back to: an address of the app's own. Whoever sends people back wants to know it beforehand, letter for letter.
 * @param came To which address somebody came back whose app had been ended meanwhile, said once.
 * @param open Says to which address they came back, or null where they closed it.
 */
class Visits(val back: String, internal val came: () -> String? = { null }, internal val open: suspend (to: String) -> String?) {
    companion object {
        /**
         * A tab of the browser over the app, in which people are signed in as they are there. This app sees nothing of what they do in it. They come back to
         * "<the app's id>:/back", which the SDK's own manifest says is this app's. An app that names another, or whose id has a capital or an underscore in it (no
         * address begins like that), says so in its own: with an `intent-filter` for `us.nimbusxr.appd.visit.VisitActivity`.
         */
        fun window(context: Context, back: String = "${context.packageName}:/back") = Visits(back, Visiting::came) { to ->
            suspendCancellableCoroutine { over -> Visiting.open(context, to) { at -> if (over.isActive) over.resume(at) } }
        }
    }
}

/** What a component says of such a press. */
internal class Visit private constructor(val to: String, val came: String) {
    sealed interface Leads {
        data class To(val address: String) : Leads
        /** The answer has no such address, so there is nowhere to go. */
        data object Nowhere : Leads
        /** It is none that a device opens. */
        data object No : Leads
    }

    /** Has only the answer the address? */
    val asksFirst get() = Names.findAll(to).any { it.groupValues[1] != KNOWN }

    /** Where it leads. (The cases: sdk/schemas/visits.json.) */
    fun leads(back: String, answer: JsonElement? = null): Leads {
        var none = false
        val it = Names.replace(to) { name ->
            val said = if (name.groupValues[1] == KNOWN) back else answer?.at(name.groupValues[1])?.text.orEmpty()
            if (said.isEmpty()) none = true
            if (name.value == to && name.groupValues[1] != KNOWN) said else said.inAddress
        }
        return if (none) Leads.Nowhere else if (opens(it)) Leads.To(it) else Leads.No
    }

    companion object {
        private val Names = Regex("""\{([\w.]+)\}""")
        private const val KNOWN = "back"
        /** So long somebody may be away where the app was ended meanwhile, in milliseconds. After that, what they had pressed is over. */
        const val AWAY = 3_600_000L

        fun of(said: JsonElement) = if (said.isNull) null else Visit(said["to"].text, said["came"].text)

        /** A page, encrypted on its way unless it is this machine's own, and none that looks like another's. */
        private fun opens(to: String): Boolean {
            val (scheme, at) = Regex("""^(https?)://([^/?#]+)""", RegexOption.IGNORE_CASE).find(to)?.destructured ?: return false
            if (!to.all { it in '!'..'~' } || '\\' in to || '@' in at) return false
            val name = at.replace(Regex(""":\d*$"""), "").lowercase()
            return scheme.equals("https", ignoreCase = true) || name in setOf("localhost", "127.0.0.1", "[::1]") || name.endsWith(".localhost")
        }

        /** What somebody came back with, or null where that is no coming back. */
        fun brought(address: String, back: String): JsonElement? {
            val all = address.substringBefore('#'); val said = mutableMapOf<String, String>()
            for (one in all.substringAfter('?', "").split("&")) {
                val name = plain(one.substringBefore('='))
                if (name.isNotEmpty() && name !in said) said[name] = plain(one.substringAfter('=', ""))
            }
            return if (all.substringBefore('?') == back && said.isNotEmpty()) jsonOf(mapOf("at" to back, "said" to said)) else null
        }
        private fun plain(part: String) = runCatching { URLDecoder.decode(part, "UTF-8") }.getOrDefault(part)
    }
}
