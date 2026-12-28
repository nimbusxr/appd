// Takes more than its share, as `greedy` does, of what only a component in a language like Kotlin has:
// what it makes is not in its memory but on a heap that the engine keeps for it. It asks for ever more
// of that in one request, or keeps a little of every request for good.
import appd.*
import kotlin.wasm.ExperimentalWasmInterop
import kotlin.wasm.WasmExport

private val kept = ArrayList<LongArray>()
private fun megabyte() = LongArray(131_072)

private fun forever(): Nothing {
    val mine = ArrayList<LongArray>()
    while (true) {
        repeat(16) { mine += megabyte() }
        now() // Whoever else asks it for the same has a turn, and what this one has stays.
    }
}

@OptIn(ExperimentalWasmInterop::class)
@WasmExport("appd_handle")
fun run() = component { r ->
    when (r.target) {
        "Fine" -> respond(200, obj("fine" to true, "looks" to entity("looks", "all", "another")))
        "Memory" -> forever()
        "Keeps" -> { repeat(4) { kept += megabyte() }; respond(200, obj("keeps" to true)) }
        "entity:looks" -> { state["n"] = state["n"].int + 1; state["n"].int }
        else -> unknown(r)
    }
}

fun main() {}
