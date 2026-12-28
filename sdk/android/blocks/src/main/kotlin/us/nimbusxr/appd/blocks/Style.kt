package us.nimbusxr.appd.blocks

import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.luminance
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.LineHeightStyle
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.unit.TextUnit
import androidx.compose.ui.unit.em
import androidx.compose.ui.unit.sp
import us.nimbusxr.appd.get
import us.nimbusxr.appd.isNull
import us.nimbusxr.appd.list
import us.nimbusxr.appd.number
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put

// The part of CSS that a component may use, with the meaning it has there.

/**
 * A colour as it was said: "#1b3a4b", with how much of it is seen ("#1b3a4b80"), a word of the theme, or one of these for light and
 * one for dark, "light-dark(#f6f3ec, #23211c)".
 */
internal data class Tint(private val light: One, private val dark: One) {
    data class One(val color: Color?, val word: String = "")

    /** Nothing is painted where nobody knows the word. */
    fun color(around: Around): Color = (if (around.dark) dark else light).let { it.color ?: around.stage.theme.color(it.word, around.dark) ?: Color.Transparent }
    /** The colour itself, for a theme, whose words do not go by other words. */
    fun plain(dark: Boolean): Color? = (if (dark) this.dark else light).color

    companion object {
        fun of(said: JsonElement): Tint? {
            val text = said.word ?: return null
            if (!text.startsWith("light-dark(") || !text.endsWith(")")) return one(text)?.let { Tint(it, it) }
            val both = text.removePrefix("light-dark(").dropLast(1).split(",").map { one(it.trim()) ?: return null }
            return if (both.size == 2) Tint(both[0], both[1]) else null
        }
        private fun one(text: String): One? {
            if (text == "transparent") return One(Color.Transparent)
            if (!text.startsWith("#")) return if (text.isNotEmpty() && text.all { it.isLetter() }) One(null, text) else null
            var digits = text.drop(1)
            if (digits.length == 3) digits = digits.map { "$it$it" }.joinToString("")
            if (digits.length == 6) digits += "ff"
            val all = digits.takeIf { it.length == 8 }?.toLongOrNull(16) ?: return null
            // Compose has the part that is seen in front.
            return One(Color((all shr 8) or ((all and 0xff) shl 24)))
        }
    }
}

private val JsonElement.word: String? get() = (this as? JsonPrimitive)?.takeIf { it.isString }?.content

/**
 * The application's words for colours and for letters: `{ "ink": "#111111", "paper": "light-dark(#ffffff, #141412)",
 * "textStyle": { "title": { "fontFamily": "serif", "fontSize": 26 } } }`, as a shell's configuration has them under `theme`, with its
 * `accent` beside. What it does not say is as it always is.
 */
class Theme(private val said: JsonElement = JsonNull, private val accent: String = "") {
    private val colors = (Colors + (if (accent.isEmpty()) emptyMap() else mapOf("accent" to JsonPrimitive(accent))) + (said as? JsonObject).orEmpty()).mapNotNull { (word, one) -> Tint.of(one)?.let { word to it } }.toMap()
    internal val letters: Map<String, Style> = (Letters.keys + (said["textStyle"] as? JsonObject).orEmpty().keys).associateWith { word ->
        Style(JsonObject(Letters[word].orEmpty() + (said["textStyle"][word] as? JsonObject).orEmpty()))
    }

    /** The colour it has for a word, none where it has none. `onAccent` is for letters on the accent, and follows from it where the application says nothing: black or white, whichever is read better there. */
    fun color(word: String, dark: Boolean): Color? = colors[word]?.plain(dark)
        ?: if (word == "onAccent") colors["accent"]?.plain(dark)?.let { if (it.luminance() > 0.179f) Color.Black else Color.White } else null

    override fun equals(other: Any?) = other is Theme && said == other.said && accent == other.accent
    override fun hashCode() = said.hashCode()

    private companion object {
        val Colors = mapOf(
            "ink" to "light-dark(#111111, #f4f3f0)", "soft" to "light-dark(#6a6a6a, #a3a09a)", "paper" to "light-dark(#ffffff, #141412)",
            "line" to "light-dark(#e8e6e3, #34322d)", "accent" to "light-dark(#1d4ed8, #7ea2ff)", "danger" to "light-dark(#c6362c, #ff8a80)",
        ).mapValues { JsonPrimitive(it.value) }
        /** Material's own sizes, and as heavy as everywhere. */
        val Letters: Map<String, JsonObject> = mapOf("largeTitle" to (32 to 700), "title" to (24 to 700), "headline" to (16 to 600), "body" to (16 to 400), "caption" to (12 to 400))
            .mapValues { (_, it) -> buildJsonObject { put("fontSize", it.first); put("fontWeight", it.second) } }
    }
}

/** How letters look. What a block does not say is as in the block around it, as in CSS. */
internal data class Letters(
    val size: Double = 16.0, val weight: Int = 400, val family: String = "", val italic: Boolean = false, val height: Double? = null, val spacing: Double = 0.0, val align: String = "",
    val tabular: Boolean = false, val color: Tint = Tint.of(JsonPrimitive("ink"))!!,
) {
    /** `textStyle` is what the theme has under that word, and what is said beside it counts more. */
    fun with(style: Style, theme: Theme): Letters {
        val it = theme.letters[style.textStyle]?.let { with(it, theme) } ?: this
        return Letters(
            style.fontSize ?: it.size, style.fontWeight?.toInt() ?: it.weight, style.fontFamily ?: it.family, style.italic ?: it.italic, style.lineHeight ?: it.height, style.letterSpacing ?: it.spacing,
            style.textAlign ?: it.align, style.tabular || it.tabular, style.color ?: it.color,
        )
    }

    fun style(around: Around, decoration: TextDecoration? = null) = TextStyle(
        color = color.color(around), fontSize = size.sp, fontWeight = FontWeight(weight.coerceIn(1, 1000)), fontStyle = if (italic) FontStyle.Italic else null,
        fontFamily = when (family) { "serif" -> FontFamily.Serif; "mono", "monospace" -> FontFamily.Monospace; else -> FontFamily.Default },
        letterSpacing = (spacing / size).em, lineHeight = height?.em ?: TextUnit.Unspecified, fontFeatureSettings = if (tabular) "tnum" else null, textDecoration = decoration,
        // Half of what is between two lines is over the first and under the last, as in CSS.
        lineHeightStyle = LineHeightStyle(LineHeightStyle.Alignment.Center, LineHeightStyle.Trim.None),
        textAlign = when (align) { "center" -> TextAlign.Center; "end" -> TextAlign.End; else -> TextAlign.Start },
    )
}

internal data class Edges(val left: Double, val top: Double, val right: Double, val bottom: Double) {
    val wide get() = left + right
    val tall get() = top + bottom
    companion object { val None = Edges(0.0, 0.0, 0.0, 0.0) }
}

internal class Style(val all: JsonObject) {
    private val said: JsonElement = all
    data class Gradient(val colors: List<Tint>, val angle: Double)
    data class Shadow(val x: Double, val y: Double, val blur: Double, val color: Tint?)

    private fun number(name: String) = said[name].number
    private fun word(name: String) = said[name].word
    /** The narrower word wins: `paddingLeft` over `paddingX` over `padding`. */
    private fun edges(name: String): Edges {
        val all = number(name) ?: 0.0; val x = number("${name}X") ?: all; val y = number("${name}Y") ?: all
        return Edges(number("${name}Left") ?: x, number("${name}Top") ?: y, number("${name}Right") ?: x, number("${name}Bottom") ?: y)
    }

    // The box.
    val width = number("width"); val height = number("height")
    /** How much of what it stands in, where that is what its width says: 0.8 for "80%". */
    val share = word("width")?.let { said -> said.dropLast(1).toIntOrNull()?.takeIf { it in 1..100 && said == "$it%" } }?.let { it / 100.0 }
    val minWidth = number("minWidth"); val maxWidth = number("maxWidth"); val minHeight = number("minHeight"); val maxHeight = number("maxHeight")
    val flex = number("flex"); val aspectRatio = number("aspectRatio"); val padding = edges("padding"); val margin = edges("margin")
    val left = number("left"); val top = number("top"); val right = number("right"); val bottom = number("bottom")
    val gap = number("gap") ?: 0.0; val alignItems = word("alignItems") ?: "stretch"; /** Where it is a row of a table: a cell stands in the middle, as in a browser. */ val alignCells = word("alignItems") ?: "center"; val justifyContent = word("justifyContent") ?: "start"
    val alignSelf = word("alignSelf"); val justifySelf = word("justifySelf"); val wraps = word("flexWrap") == "wrap"
    /** It is somewhere by itself, and nothing around it is larger for it. */
    val free get() = left != null || top != null || right != null || bottom != null

    /** Nothing says how high it is, so it is as high as what is in it, and has nothing to scroll by itself. */
    val isAsHighAsItsContent get() = height == null && maxHeight == null && flex == null && (top == null || bottom == null)

    // How it looks.
    val clips = word("overflow") == "hidden"; val background = Tint.of(said["background"])
    val gradient = said["gradient"].takeIf { !it.isNull }?.let { Gradient(it["colors"].list.mapNotNull(Tint::of), it["angle"].number ?: 180.0) }
    val borderColor = Tint.of(said["borderColor"]); val borderWidth = number("borderWidth") ?: 0.0; val radius = number("borderRadius") ?: 0.0
    val shadow = said["boxShadow"].takeIf { !it.isNull }?.let { Shadow(it["x"].number ?: 0.0, it["y"].number ?: 0.0, it["blur"].number ?: 0.0, Tint.of(it["color"]) ?: Tint.of(JsonPrimitive("#00000033"))) }
    val opacity = number("opacity") ?: 1.0; val rotate = number("rotate") ?: 0.0; val scale = number("scale") ?: 1.0
    val translateX = number("translateX") ?: 0.0; val translateY = number("translateY") ?: 0.0; val zIndex = number("zIndex") ?: 0.0

    // The letters in it, and what a path is filled and drawn with.
    val color = Tint.of(said["color"]); val fontFamily = word("fontFamily"); val fontSize = number("fontSize"); val fontWeight = number("fontWeight")
    val italic = word("fontStyle")?.let { it == "italic" }; val lineHeight = number("lineHeight"); val letterSpacing = number("letterSpacing")
    val textAlign = word("textAlign"); val textStyle = word("textStyle"); val tabular = word("fontVariantNumeric") == "tabular-nums"
    val decoration = when (word("textDecoration")) { "underline" -> TextDecoration.Underline; "line-through" -> TextDecoration.LineThrough; else -> null }
    val fill = Tint.of(said["fill"]); val stroke = Tint.of(said["stroke"]); val strokeWidth = number("strokeWidth") ?: 1.0
    val cap = when (word("strokeLinecap")) { "round" -> StrokeCap.Round; "square" -> StrokeCap.Square; else -> StrokeCap.Butt }

    override fun equals(other: Any?) = this === other || other is Style && said == other.said
    override fun hashCode() = said.hashCode()

    /** It is painted, and seen as something by itself. */
    val isGround get() = background != null || gradient != null || borderWidth > 0
    /** The room that the device keeps for itself at an edge of the screen is this one's to keep, or that of what is in it: a row that says nothing of itself hands it on. */
    fun keeps(kind: Kind) = isGround || padding != Edges.None || (kind != Kind.Row && kind != Kind.Column && kind != Kind.Layers)

    /** The box of what scrolls, and what is in that: its padding moves with it. */
    val bare by lazy { Style(JsonObject(all.filterKeys { !it.startsWith("padding") })) }
    val inside by lazy { Style(JsonObject(all.filterKeys { it.startsWith("padding") || it == "gap" || it == "alignItems" })) }
    fun with(name: String, value: Double) = Style(JsonObject(all + (name to JsonPrimitive(value))))
    fun with(name: String, value: String) = Style(JsonObject(all + (name to JsonPrimitive(value))))

    companion object {
        val None = Style(JsonObject(emptyMap()))
        fun of(said: JsonElement) = if (said is JsonObject) Style(said) else None
    }
}
