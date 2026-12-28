package us.nimbusxr.appd

import kotlinx.serialization.ExperimentalSerializationApi
import kotlinx.serialization.KSerializer
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.booleanOrNull
import kotlinx.serialization.json.doubleOrNull
import kotlinx.serialization.serializer
import kotlinx.serialization.serializerOrNull
import java.net.URLEncoder
import java.time.temporal.TemporalAccessor
import java.util.Date
import kotlin.time.Instant

// A screen is read as the JSON it is, with no types of any business in here. What is not there is
// null, empty or no, and never an error: a piece that says less than another is still drawn.

/** What `text` says as JSON; null if it is none. */
fun json(text: String): JsonElement = runCatching { Json.parseToJsonElement(text) }.getOrDefault(JsonNull)

fun JsonElement.at(path: String): JsonElement = path.split(".").fold(this) { at, name -> (at as? JsonObject)?.get(name) ?: JsonNull }

/** The value of one property. */
operator fun JsonElement.get(name: String): JsonElement = (this as? JsonObject)?.get(name) ?: JsonNull

/** Whether an object has the property at all: `"session": null` says something that no `session` does not. */
fun JsonElement.has(name: String): Boolean = (this as? JsonObject)?.containsKey(name) == true

val JsonElement.list: List<JsonElement> get() = (this as? JsonArray) ?: emptyList()
val JsonElement.isNull: Boolean get() = this is JsonNull
val JsonElement.isTrue: Boolean get() = (this as? JsonPrimitive)?.takeIf { !it.isString }?.booleanOrNull == true
val JsonElement.number: Double? get() = (this as? JsonPrimitive)?.takeIf { !it.isString }?.doubleOrNull

/** The value as a person reads it. */
val JsonElement.text: String
    get() {
        val it = this as? JsonPrimitive ?: return ""
        if (it is JsonNull) return ""
        val number = number
        return if (number != null && number % 1.0 == 0.0 && kotlin.math.abs(number) < 1e15) number.toLong().toString() else it.content
    }

/** Where a piece leads: `it["to"].place`. null if it leads nowhere. */
val JsonElement.place: Place? get() = text.takeIf { it.isNotEmpty() }?.let { Place(it) }

/** The same as a type of the app's own, or an exception that says what does not fit. */
inline fun <reified T> JsonElement.read(): T = Lenient.decodeFromJsonElement(serializer<T>(), this)

/** A component may be newer than the app: what it says besides is passed over, and what may be left out may be null as well. */
@OptIn(ExperimentalSerializationApi::class)
@PublishedApi internal val Lenient = Json { ignoreUnknownKeys = true; explicitNulls = false }

/** A value of the app's as JSON: a text, a number, yes or no, a date, a list or a map of such, and any `@Serializable` type. */
internal fun jsonOf(value: Any?): JsonElement = when (value) {
    null -> JsonNull
    is JsonElement -> value
    is String -> JsonPrimitive(value)
    is Number -> if (value.toDouble().isFinite()) JsonPrimitive(value) else JsonNull
    is Boolean -> JsonPrimitive(value)
    is Place -> JsonPrimitive(value.address)
    is Map<*, *> -> JsonObject(value.entries.associate { (name, one) -> name.toString() to jsonOf(one) })
    is Iterable<*> -> JsonArray(value.map(::jsonOf))
    is Array<*> -> JsonArray(value.map(::jsonOf))
    is Date -> JsonPrimitive(value.toInstant().toString())
    is TemporalAccessor, is Instant -> JsonPrimitive(value.toString())
    else -> jsonOf(value, requireNotNull(serializerOrNull(value.javaClass)) { "${value.javaClass.name} can be handed over once it is @Serializable" })
}

/** With what is as its type has it by itself: "days = 7" is what somebody means who leaves it at that. */
@OptIn(ExperimentalSerializationApi::class)
private val Whole = Json(Lenient) { encodeDefaults = true }
@PublishedApi internal fun <T> jsonOf(value: T, by: KSerializer<T>): JsonElement = Whole.encodeToJsonElement(by, value)

/** The same however its names were put in order: what is sent twice is written the same twice. */
internal fun JsonElement.written(): String = sorted().toString()
private fun JsonElement.sorted(): JsonElement = when (this) {
    is JsonObject -> JsonObject(entries.sortedBy { it.key }.associate { it.key to it.value.sorted() })
    is JsonArray -> JsonArray(map { it.sorted() })
    else -> this
}

/** As one part of an address, or as one value in it: "a b/c" is "a%20b%2Fc". */
internal val String.inAddress: String get() = URLEncoder.encode(this, "UTF-8").replace("+", "%20").replace("*", "%2A").replace("%7E", "~")
/** What a part of an address says. One that is not written as in an address is what it is: "50% off". */
internal val String.outOfAddress: String
    get() = runCatching {
        require('%' !in replace(Escaped, ""))
        replace(Escaped) { it.value.replace("%", "").hexToByteArray().decodeToString(throwOnInvalidSequence = true) }
    }.getOrDefault(this)
private val Escaped = Regex("(?:%[0-9A-Fa-f]{2})+")

// ---- what is sent ---------------------------------------------------------------------------------

/** The name of the input whose value goes here: `{ "$value": "reader" }`. */
internal val JsonElement.asked: String? get() = this["\$value"].let { it as? JsonPrimitive }?.takeIf { it.isString }?.content

/** The names of the inputs whose values go somewhere in here. */
internal val JsonElement.asks: List<String>
    get() = asked?.let(::listOf) ?: when (this) {
        is JsonObject -> values.flatMap { it.asks }
        is JsonArray -> flatMap { it.asks }
        else -> emptyList()
    }.distinct().sorted()

/**
 * A body as it is sent: each place in it filled with what was handed over for its name, or else with what was put on
 * the screen, or else with nothing; and what was handed over and has no place, under its own name.
 */
internal fun JsonElement.filled(values: Map<String, JsonElement>, put: (String) -> JsonElement?): JsonElement {
    val placed = mutableSetOf<String>()
    fun fill(value: JsonElement): JsonElement {
        value.asked?.let { name -> placed += name; return values[name] ?: put(name) ?: JsonNull }
        return when (value) {
            is JsonObject -> JsonObject(value.mapValues { fill(it.value) })
            is JsonArray -> JsonArray(value.map(::fill))
            else -> value
        }
    }
    val body = fill(this); val more = values - placed
    return if (body is JsonObject) JsonObject(more + body) else if (isNull) JsonObject(more) else body
}

/**
 * The address of a GET: what is handed over is in it, a text as it is and anything else as JSON. What is null
 * is left out. (A tool's is written the same way: framework/core/src/tools.rs.)
 */
internal fun JsonElement.asking(path: String): String {
    val query = (this as? JsonObject).orEmpty().filterValues { !it.isNull }.toSortedMap().map { (name, value) ->
        "${name.inAddress}=${(if (value is JsonPrimitive && value.isString) value.content else value.written()).inAddress}"
    }
    return if (query.isEmpty()) path else path + (if ('?' in path) "&" else "?") + query.joinToString("&")
}

/**
 * A part of the body ("due", "reader.email", "copies.0") by the name of the input that filled it, "dueBack". Of an input that is
 * more than one value it is the part of that: "reader.email". One that no input filled is called what it is.
 */
internal fun JsonElement.input(part: String): String {
    val steps = part.split("."); var at = this
    for ((i, step) in steps.withIndex()) {
        at.asked?.let { return (listOf(it) + steps.drop(i)).joinToString(".") }
        at = if (at is JsonArray) step.toIntOrNull()?.let(at::getOrNull) ?: JsonNull else at[step]
    }
    return at.asked ?: part
}

/** A description's words with the answer's values in them: "{book} is lent". */
internal fun JsonElement.says(words: String): String = Regex("""\{([\w.]+)\}""").replace(words) { at(it.groupValues[1]).text }
