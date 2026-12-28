package us.nimbusxr.appd.scene

import us.nimbusxr.appd.isNull
import us.nimbusxr.appd.number
import us.nimbusxr.appd.text
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject

/** As the view reads it: maps, lists, numbers and texts. */
internal fun plain(said: JsonElement): Any? = when (said) {
    is JsonObject -> said.mapValues { plain(it.value) }
    is JsonArray -> said.map(::plain)
    else -> said.number ?: said.takeIf { !it.isNull }?.text
}
