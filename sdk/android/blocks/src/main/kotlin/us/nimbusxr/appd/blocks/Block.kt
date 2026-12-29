package us.nimbusxr.appd.blocks

import us.nimbusxr.appd.get
import us.nimbusxr.appd.isNull
import us.nimbusxr.appd.isTrue
import us.nimbusxr.appd.list
import us.nimbusxr.appd.number
import us.nimbusxr.appd.place
import us.nimbusxr.appd.text
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive

internal enum class Kind(val word: String?) {
    Row("row"), Column("column"), Layers("layers"), Grid("grid"), Scroll("scroll"), Table("table"),
    /** It lies over the whole screen. */
    Over("over"),
    Text("text"), Image("image"), Path("path"),
    Input("input"), Switch("switch"), Slider("slider"), Choice("choice"),
    /** An app's own piece, by its name. */
    Piece("piece"),
    /** A block that was invented after this app was built. */
    Unknown(null);

    /** Where it says what is in it. */
    val holds get() = if (this == Table) "rows" else "children"
    /** Something is typed or chosen in it. */
    val takes get() = this == Input || this == Switch || this == Slider || this == Choice

    companion object {
        private val words = entries.filter { it.word != null }.associateBy { it.word }
        fun of(word: String): Kind? = words[word]
    }
}

/**
 * One block as its component said it, and those in it, read once: Compose asks for them many times. It is the same object as
 * before where nothing in it is another, however often a component says it again, and then nothing of it is drawn anew.
 */
internal class Block private constructor(val json: JsonElement, val id: String, was: Block?) {
    /** The same for as long as it is there, however often its component says something else of it. */
    val mark: Any = was?.mark ?: Any()
    /** Its component gave it a name, by which it is known wherever it stands. */
    val isKeyed get() = !id.startsWith("#") && id != "fallback"
    val kind = (json as? JsonObject)?.entries?.firstNotNullOfOrNull { (word, said) -> Kind.of(word)?.takeIf { !said.isNull } } ?: Kind.Unknown
    /** What is said under its name. */
    val it: JsonElement = kind.word?.let { json[it] } ?: JsonNull
    private var made: List<Block>? = null
    private var before: List<Block> = was?.let { it.made ?: it.before }.orEmpty()
    /** Read when somebody asks for them: of a long list that is what is in sight. */
    val children: List<Block> get() = made ?: all(it[kind.holds].list, before).also { made = it; before = emptyList() }
    /** What is drawn where the app has nothing for it. */
    val fallback: Block? = json["fallback"].takeIf { !it.isNull }?.let { of(it, "fallback", was?.fallback) }
    /**
     * How it looks while something is so. What is pressed looks pressed at once, also where its component says nothing of that: it is fainter until there is an
     * answer. (Not where each press counts: nobody waits for the last one there.)
     */
    val states: List<Pair<Condition, JsonElement>> = json["states"].list.map { Condition(it) to it["style"] }.let { all ->
        val sends = !json["press"]["path"].isNull && !json["press"]["each"].isTrue && json["style"]["opacity"].number == null && all.none { it.first.state == Condition.State.Sending }
        if (sends) listOf(Sent) + all else all
    }
    val show: Condition? = json["show"].takeIf { !it.isNull }?.let(::Condition)
    val press = does(json["press"])
    val hold = does(json["hold"])
    /** What of it goes by a number on the screen, and which numbers say how far somebody dragged it. */
    val follow: List<Follower> = Follower.all(json["follow"])
    val drag: List<Dragged> = Dragged.all(json["drag"])
    /** It stays at the upper edge as long as what it is in is in sight. */
    val sticky = json["sticky"].isTrue
    /** What is done when something happens in a piece, by what the piece calls it. */
    val on: Map<String, JsonElement> = if (kind == Kind.Piece) (json["on"] as? JsonObject).orEmpty().mapValues { does(it.value) }.filterValues { !it.isNull } else emptyMap()
    /** How long it takes until a change of it is there, in milliseconds. */
    val motion: Int? = json["transition"].number?.toInt()
    /** What a button is called stands beside the block, or with what it does. */
    val label = listOf(json["label"], press["name"], press["label"]).map { it.text }.firstOrNull { it.isNotEmpty() }.orEmpty()
    val role = json["role"].text
    val drawing: Drawing? = if (kind == Kind.Path) was?.takeIf { it.it == this.it }?.drawing ?: Drawing(it) else null
    /** What is typed or chosen in it is called that. */
    val name: String? = if (kind.takes) it["name"].text else null
    /** It says why what is in that input was refused, and is not there as long as nothing is to be said. */
    val explains: String? = it["\$refusal"].takeIf { kind == Kind.Text && !it.isNull }?.text
    /** It says the sentence that somebody said yes to on their own device, and is not there while this one does not know it. */
    val agreed: String? = it["\$agreed"].takeIf { kind == Kind.Text && !it.isNull }?.text
    /** It is a piece, and is told what stands under a name, or a slip. */
    val fills = kind == Kind.Piece && (it["says"] as? JsonObject)?.values?.any { one -> !one["\$value"].isNull || !one["\$slip"].isNull } == true
    /** Whether somebody can do something with it, or in it: they have to get at that by itself. Asked only where a group has a name. */
    val acts: Boolean by lazy(LazyThreadSafetyMode.NONE) { role != "none" && (!press.isNull || !hold.isNull || kind.takes || kind == Kind.Piece || drag.isNotEmpty() || children.any { it.acts } || fallback?.acts == true) }
    /** Whether one of several to choose from is in it. */
    val offers: Boolean by lazy(LazyThreadSafetyMode.NONE) { role == "radio" || children.any { it.offers } }
    /** It is a button, and in it are others, or something to type in. */
    val hasOthers: Boolean get() = !press.isNull && name == null && children.any { it.acts }
    /** The inputs that are in it, for whether somebody is typing there. */
    val inputs: Set<String> by lazy(LazyThreadSafetyMode.NONE) { setOfNotNull(name) + children.flatMap { it.inputs } }
    /** Whether that one is it, or in it, however deep. */
    fun has(mark: Any): Boolean = this.mark === mark || children.any { it.has(mark) } || fallback?.has(mark) == true
    /** So many that only those are drawn that are in sight. */
    val isLong get() = it[kind.holds].list.size > 40
    private val styles = mutableMapOf<Int, Style>()

    /** Its style while these of its states hold, one bit for each. Later ones win. `known`: those of all blocks, for many say the same. */
    fun style(holding: Int, known: MutableMap<JsonObject, Style> = mutableMapOf()): Style = styles.getOrPut(holding) {
        var all = json["style"] as? JsonObject ?: Style.None.all
        if (holding != 0) all = JsonObject(all.toMutableMap().also { states.forEachIndexed { at, one -> if (holding and (1 shl at) != 0) it += (one.second as? JsonObject).orEmpty() } })
        known.getOrPut(all) { Style(all) }
    }

    companion object {
        /** One that leads to a screen that is not there says nothing: that is no press. */
        fun does(said: JsonElement) = if (said["path"].isNull && said["put"].isNull && said["to"].place == null) JsonNull else said

        private val Sent = Condition(JsonObject(mapOf("state" to JsonPrimitive("sending")))) to JsonObject(mapOf("opacity" to JsonPrimitive(0.6)))

        /** `was`: what was in its place before. */
        fun of(json: JsonElement, id: String, was: Block?): Block = if (was != null && was.id == id && (was.json === json || was.json == json)) was else Block(json, id, was?.takeIf { it.id == id })

        fun all(list: List<JsonElement>, was: List<Block>): List<Block> {
            val before = was.associateBy { it.id }; val taken = mutableSetOf<String>()
            return list.mapIndexed { at, one ->
                val key = one["key"].text; val id = if (key.isEmpty() || !taken.add(key)) "#$at" else key
                of(one, id, before[id])
            }
        }
    }
}

/**
 * What must be so for something to be there, or to look as it says: how a block is doing, what a value on the screen is, how much
 * room the panel has. Where several are said, all of them.
 */
internal class Condition(said: JsonElement) {
    enum class State { Pressed, Hover, Focused, Disabled, Sending, Refused, Away }
    val state: State? = said["state"].text.takeIf { it.isNotEmpty() }?.let { word -> State.entries.firstOrNull { it.name.lowercase() == word } }
    val name: String? = said["\$value"].takeIf { !it.isNull }?.text
    /** What a value on the screen must be: all that is said of these. Compared with nothing, it is not so. */
    data class Value(val equals: JsonElement? = null, val atLeast: Double? = null, val below: Double? = null) {
        fun holds(value: JsonElement): Boolean = when {
            equals != null && !same(value, equals) -> false
            atLeast != null && (value.number ?: Double.NEGATIVE_INFINITY) < atLeast -> false
            below != null && (value.number ?: Double.POSITIVE_INFINITY) >= below -> false
            else -> this != Nothing
        }
        private companion object { val Nothing = Value() }
    }
    val value = Value(said["equals"].takeIf { !it.isNull }, said["atLeast"].number, said["below"].number)
    val minWidth: Double? = said["minWidth"].number
    val maxWidth: Double? = said["maxWidth"].number
    /** It says something that this app does not know, or nothing: it never holds. */
    val unknown = (said as? JsonObject).orEmpty().filterValues { !it.isNull }.keys.let { words ->
        words.any { it !in Words } || (state == null && "state" in words) || (state == null && name == null && minWidth == null && maxWidth == null)
    }
    private companion object { val Words = setOf("state", "\$value", "equals", "atLeast", "below", "minWidth", "maxWidth", "style") }
}
