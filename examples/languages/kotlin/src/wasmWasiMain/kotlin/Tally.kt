// A component in Kotlin, with the SDK: its collections, its clock and its dice.
@file:OptIn(ExperimentalWasmInterop::class, ExperimentalTime::class)

import appd.*
import kotlin.random.Random
import kotlin.time.Clock
import kotlin.time.ExperimentalTime
import kotlin.wasm.ExperimentalWasmInterop
import kotlin.wasm.WasmExport

@WasmExport("appd_handle")
fun run() = component { r ->
    when (r.target) {
        "entity:tally" -> {
            if (r.method == "add") state["n"] = state["n"].int + 1
            state["n"].int
        }
        "Add" -> tally(r, "add", 201)
        "Get" -> tally(r, "get", 200)
        else -> unknown(r)
    }
}

private fun tally(r: Request, method: String, status: Int): Any {
    val id = r.http.param("id")
    val count = entity("tally", id, method)
    println("$method $id")
    return respond(status, obj("language" to "kotlin", "id" to id, "count" to count, "at" to Clock.System.now().toEpochMilliseconds(), "dice" to Random.nextInt(1, 7)))
}

fun main() {}
