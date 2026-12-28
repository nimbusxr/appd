package us.nimbusxr.appd.blocks

import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.layout.layout
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.dp
import us.nimbusxr.appd.get
import us.nimbusxr.appd.isNull
import us.nimbusxr.appd.text
import kotlinx.serialization.json.JsonElement

/**
 * What something is given that the app draws its own way, in a place that a component chose: a camera, a map, a chart from another
 * library. The app says at its start what it has, by name, and from then on every component may use it (`../../../pieces.md`):
 *
 *     val pieces: Map<String, @Composable (Piece) -> Unit> = mapOf("scanner" to { CameraScanner(it) }, "barcode" to { Bars(it.says["value"].text) })
 *     BlockScreen(screen, app, pieces = pieces)
 *
 * How large it is and what is around it is the block's style to say; where that says nothing of its height, the piece has one of its
 * own.
 */
@Immutable
class Piece internal constructor(internal val name: String, internal val block: Block, internal val within: Within, internal val around: Around) {
    /**
     * What its component tells it; what stands under a name there (`{ "$value": "code" }`) is that value. When it is something else, the piece
     * is drawn again with it, as anything in Compose is.
     */
    val says: JsonElement get() = if (block.fills) around.stage.told(block.it["says"]) else block.it["says"]
    /** What was typed, chosen or read under that name on the panel. */
    fun value(name: String): JsonElement = around.stage.entries.value(name)
    /** Changes such a value, as somebody does who chooses: it stays when something was done with it. */
    fun put(name: String, value: JsonElement) = around.stage.entries.put(name, value, around.stage.panel)
    /**
     * Something happened in it. The values stand under their names as what somebody chose, and then what the component said for
     * that name (`on`) is done, as when a button is pressed. If it said nothing, nothing more happens. When the piece is not there any
     * more, nothing happens at all.
     */
    fun happened(name: String, values: Map<String, JsonElement> = emptyMap()) {
        // (What another device handed over is read by this one, whatever the component would have done with it.)
        if (!around.stage.has(block) || values.values.any { around.stage.panel?.takes(it.text) == true }) return
        for ((one, value) in values) put(one, value)
        block.on[name]?.let(around.stage::press)
    }
    /** A colour as a style says it: "#1b3a4b", a word of the application's theme, or one for light and one for dark. */
    fun color(said: JsonElement): Color = Tint.of(said)?.color(around) ?: Color.Transparent
    /** It cannot be here: there is no camera, or nobody may use it. The block's `fallback` is drawn in its place. */
    fun cannot() { around.stage.gone += name }
    /**
     * A block inside it, which works as it does everywhere. Where its size is given it has that one, as a frame over a picture does;
     * where there is only room, it is as large as what is in it, as a pin on a map is.
     */
    @Composable
    fun Draw(said: JsonElement) {
        if (said.isNull) return
        val kept = remember { arrayOfNulls<Block>(1) }
        val block = around.stage.take(said, kept[0]).also { kept[0] = it }
        Arrange(Rule.Layers, Style.None) { BlockView(block, within, around) }
    }
}

/** As wide as there is room, and where nothing says how tall, as tall as wide: for a piece that has no size of its own. */
fun Modifier.asTallAsWide() = layout { one, room ->
    val wide = if (room.hasBoundedWidth) room.maxWidth else 320.dp.roundToPx(); val tall = if (room.hasBoundedHeight) room.maxHeight else wide
    one.measure(Constraints.fixed(wide, tall)).let { layout(wide, tall) { it.place(0, 0) } }
}
