package us.nimbusxr.appd.scene

import android.provider.Settings
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.focusable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.clipToBounds
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.scale
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.graphics.vector.PathParser
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.input.key.KeyEventType
import androidx.compose.ui.input.key.key
import androidx.compose.ui.input.key.onKeyEvent
import androidx.compose.ui.input.key.type
import androidx.compose.ui.layout.layout
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.onClick
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import androidx.compose.ui.viewinterop.AndroidView
import androidx.compose.ui.zIndex
import us.nimbusxr.appd.blocks.Piece
import us.nimbusxr.appd.blocks.asTallAsWide
import us.nimbusxr.appd.get
import us.nimbusxr.appd.has
import us.nimbusxr.appd.isNull
import us.nimbusxr.appd.list
import us.nimbusxr.appd.text
import kotlin.math.roundToInt
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonPrimitive

/**
 * A view in three dimensions, for the name `scene` or any other: `mapOf("scene" to { SolidScene(it) })`. What it is told is in
 * `starters/pieces/scene.schema.json`: boxes, spheres, cylinders, outlines pulled up, lines, and blocks that stand on a place.
 *
 * One finger that begins sideways turns it, and one that begins up or down scrolls the page; two come closer. What has a `key` can be
 * pressed, and is a button for TalkBack. It is drawn when something changed, and not otherwise. Where there is no OpenGL ES 3 the
 * `fallback` is drawn.
 */
@Composable
fun SolidScene(piece: Piece) {
    val context = LocalContext.current; val still = remember { Settings.Global.getFloat(context.contentResolver, Settings.Global.ANIMATOR_DURATION_SCALE, 1f) == 0f }
    val says = piece.says; val name = says["name"].text; val chosen = if (name.isEmpty()) null else piece.value(name).takeIf { !it.isNull }?.text
    val labels = says["view"]["labels"]; val ink = piece.color(JsonPrimitive("ink")); val paper = piece.color(JsonPrimitive("paper"))
    val told = remember(says) { plain(says) as? Map<*, *> }; val things = remember(says) { says["things"].list.map(::known) }
    // Only what stands somewhere is placed anew while somebody turns it.
    var places by remember { mutableStateOf(emptyMap<Int, SceneView.Place>()) }
    val view = remember { SceneView(context) }
    fun chooses(key: String) = piece.happened("pressed", if (name.isEmpty()) emptyMap() else mapOf(name to JsonPrimitive(key)))
    SideEffect {
        view.pressed = ::chooses; view.moved = { places = it }; view.cannot = piece::cannot
        @Suppress("UNCHECKED_CAST") view.takes(told.orEmpty() as Map<String, Any?>, chosen, still) { piece.color(JsonPrimitive(it as? String)).toArgb() }
    }
    Box(Modifier.asTallAsWide().clipToBounds()) {
        AndroidView({ view }, Modifier.fillMaxSize())
        things.forEachIndexed { n, thing -> if (thing != null) key(thing["key"].text.ifEmpty { n }, thing.has("block")) {
            if (thing.has("block")) Box(Modifier.stands({ places[n] }, upright = true)) { piece.Draw(thing["block"]) }
            else if (thing.has("key") && thing["label"].text.isNotEmpty()) { val key = thing["key"].text; Box(
                Modifier.stands({ places[n] }, upright = false).size(48.dp)
                    .semantics { contentDescription = thing["label"].text; role = Role.Button; selected = key == chosen; onClick { chooses(key); true } }
                    .onKeyEvent { (it.key == Key.Enter || it.key == Key.DirectionCenter) && (it.type != KeyEventType.KeyUp || true.also { chooses(key) }) }.focusable(),
            ) }
        } }
        Row(Modifier.align(Alignment.BottomEnd).zIndex(1f).padding(8.dp), Arrangement.spacedBy(4.dp)) {
            for (way in Ways) if (labels[way.name].text.isNotEmpty()) Canvas(
                Modifier.size(44.dp).clip(CircleShape).background(paper.copy(alpha = 0.86f)).clickable(role = Role.Button) { view.goes(way.turn, way.tilt, way.near, now = false) }.semantics { contentDescription = labels[way.name].text }.padding(12.dp),
            ) { scale(size.width / 24, Offset.Zero) { drawPath(way.icon, ink, style = Stroke(2f, cap = StrokeCap.Round)) } }
        }
    }
}

/** The thing itself, or what is said to be there where nobody knows its kind. */
private fun known(said: JsonElement): JsonElement? = generateSequence(said) { it["fallback"].takeIf { !it.isNull } }.take(9).firstOrNull { thing -> Kinds.any { thing.has(it) } }

private class Way(val name: String, icon: String, val turn: Double, val tilt: Double, val near: Double) { val icon = PathParser().parsePathString(icon).toPath() }
private val Ways = listOf(
    Way("left", "M15 5l-7 7 7 7", 20.0, 0.0, 1.0), Way("right", "M9 5l7 7-7 7", -20.0, 0.0, 1.0), Way("up", "M5 15l7-7 7 7", 0.0, 12.0, 1.0),
    Way("down", "M5 9l7 7 7-7", 0.0, -12.0, 1.0), Way("closer", "M12 5v14M5 12h14", 0.0, 0.0, 1.4), Way("further", "M5 12h14", 0.0, 0.0, 1 / 1.4),
)

/** On its place: a block upright and equally large from wherever one looks, over those that are further away; what is pressed around its middle. */
private fun Modifier.stands(place: () -> SceneView.Place?, upright: Boolean) = layout { one, room ->
    val it = one.measure(room.copy(minWidth = 0, minHeight = 0))
    layout(room.maxWidth, room.maxHeight) { place()?.let { (x, y, deep, much) -> it.placeWithLayer((x * density - it.width / 2.0).roundToInt(), (y * density - if (upright) it.height.toDouble() else it.height / 2.0).roundToInt(), (1 / (1 + deep)).toFloat()) { alpha = much.toFloat() } } }
}
