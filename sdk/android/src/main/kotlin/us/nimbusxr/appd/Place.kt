package us.nimbusxr.appd

import kotlinx.serialization.KSerializer
import kotlinx.serialization.Serializable
import kotlinx.serialization.descriptors.PrimitiveKind
import kotlinx.serialization.descriptors.PrimitiveSerialDescriptor
import kotlinx.serialization.encoding.Decoder
import kotlinx.serialization.encoding.Encoder
import kotlinx.serialization.json.JsonElement

/**
 * Where a screen is. An app opens it (`app.screen(place)`), compares it, and keeps it: in the list of places somebody went
 * to, which `rememberSaveable` takes as it is. What it says is for the application's components, which own their addresses
 * and change them when they like: so it cannot be read here, and nobody makes one up. One comes from a piece
 * (`it["to"].place`, or `Place(loan.to)` where the piece was read into a type), from the top of the application
 * (`view.home`), from a way in, or from a link.
 */
@Serializable(Place.Written::class)
@JvmInline
value class Place private constructor(
    /** As it stands in an address: "book/42", "shelf/a%20b". The shell's own is "", or the name of the screen that is there. */
    internal val address: String,
) : java.io.Serializable {
    override fun toString() = "Place"

    internal val parts: List<String> get() = parts(address)

    /** With what it leaves open filled in: "book/{id}" is "book/42" then. What is filled in is one part of it, whatever that says. */
    internal fun filled(values: JsonElement) = of(parts.map(values::says))

    /** Whether this is that place, or one below it: "loans/7" is below "loans". */
    internal fun within(other: Place) = address == other.address || address.startsWith("${other.address}/")

    companion object {
        /** From what a component wrote: "shelf/a b" and "shelf/a%20b" are one place. */
        operator fun invoke(address: String): Place = of(parts(address))
        /** From what each of its parts says. */
        internal fun of(parts: List<String>) = Place(parts.filter { it.isNotEmpty() }.joinToString("/") { it.inAddress })
        private fun parts(address: String) = address.split("/").filter { it.isNotEmpty() }.map { it.outOfAddress }
    }

    internal object Written : KSerializer<Place> {
        override val descriptor = PrimitiveSerialDescriptor("us.nimbusxr.appd.Place", PrimitiveKind.STRING)
        override fun serialize(encoder: Encoder, value: Place) = encoder.encodeString(value.address)
        override fun deserialize(decoder: Decoder) = invoke(decoder.decodeString())
    }
}

/** One way in: a destination a component put in the shell's navigation. */
data class Way(val id: String, val from: String, val team: String, val label: String, val icon: String, val to: Place, val badge: String) {
    /** What it is called aloud, and by a test: "Loans (2)". */
    val name: String get() = if (badge.isEmpty()) label else "$label ($badge)"

    /** Whether that place is this way in, or one below it: to mark the one somebody is on. */
    fun holds(place: Place): Boolean = place.within(to)
}
