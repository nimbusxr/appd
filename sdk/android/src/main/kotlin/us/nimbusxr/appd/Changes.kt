package us.nimbusxr.appd

import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.serialization.json.JsonElement

/** What a node keeps, or did by itself, until the origin has decided. It is asked about as long as somebody waits. */
internal class Changes(
    private val node: Node, private val wire: Wire, private val pace: Pace, private val scope: CoroutineScope,
    /** What whoever is here now did through the node, and what became of each. */
    private val theirs: suspend () -> List<JsonElement>?,
) {
    private class Open(val action: JsonElement) { val decided = CompletableDeferred<Outcome>() }
    private val open = mutableMapOf<String, Open>()
    /** How many of each kind the node had when that was last read: it is read again when that is another number. */
    private var seen: JsonElement? = null
    private var looking = false

    /** What became of one, once it is decided. */
    suspend fun settled(id: String, action: JsonElement): Outcome {
        open[id]?.let { return it.decided.await() }
        val one = Open(action)
        open[id] = one
        seen = null
        if (!looking) { looking = true; scope.launch { look() } }
        return one.decided.await()
    }

    /** Somebody else is here now, or nobody: what becomes of them is nobody's here to know. The node sends them all the same. */
    fun forget() {
        val all = open.values.toList()
        open.clear()
        all.forEach { it.decided.complete(Outcome.Unreachable()) }
    }

    private suspend fun look() {
        while (open.isNotEmpty()) {
            // One that is asked about from here on may not be in this list yet.
            val asked = open.toMap(); val now = node.told(wire)?.get("outbox")
            val all = if (now == null || now == seen) null else theirs()
            if (all != null) {
                if (open.size == asked.size) seen = now
                val list = all.associateBy { it["id"].text }
                for ((id, one) in asked) {
                    val what = list[id]; val state = what?.get("state")?.text; val status = what?.get("status")?.number?.toInt() ?: 0
                    if (state == "pending" || state == "held") continue
                    open -= id
                    one.decided.complete(if (what == null) Outcome.Unreachable() else outcome(one.action, if (state == "refused") maxOf(status, 400) else 200, what["answer"]))
                }
            }
            if (open.isNotEmpty()) delay(pace.look)
        }
        looking = false
    }
}
