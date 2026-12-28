package us.nimbusxr.appd.blocks

import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Matrix
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.PathMeasure
import androidx.compose.ui.graphics.vector.PathParser
import us.nimbusxr.appd.get
import us.nimbusxr.appd.list
import us.nimbusxr.appd.number
import us.nimbusxr.appd.text
import kotlinx.serialization.json.JsonElement

/** The line of a `path`, as SVG writes it: "M12 2l3.1 6.3 6.9 1z". What cannot be read is not drawn. */
internal class Drawing(said: JsonElement) {
    val path: Path = runCatching { PathParser().parsePathString(said["d"].text).toPath() }.getOrDefault(Path())
    val box: Rect = said["viewBox"].list.mapNotNull { it.number?.toFloat() }.let { if (it.size == 4) Rect(it[0], it[1], it[0] + it[2], it[1] + it[3]) else path.getBounds() }
    private val measure by lazy { PathMeasure().apply { setPath(path, false) } }

    /** Only the part of it from here to there. */
    private fun part(from: Float, to: Float): Path = if (from <= 0 && to >= 1) path else Path().also { measure.getSegment(measure.length * from.coerceAtLeast(0f), measure.length * to.coerceAtMost(1f), it, true) }

    /** It in this room: whole and in the middle, over all of it, or drawn out to fill it. And how much larger its lines are. */
    fun fitted(fit: String, room: Size, from: Float, to: Float): Pair<Path, Float> {
        if (box.width <= 0 || box.height <= 0) return part(from, to) to 1f
        val x = room.width / box.width; val y = room.height / box.height; val even = if (fit == "cover") maxOf(x, y) else minOf(x, y)
        val (sx, sy) = if (fit == "fill") x to y else even to even
        val there = Matrix().apply { translate(room.width / 2 - box.center.x * sx, room.height / 2 - box.center.y * sy); scale(sx, sy) }
        return Path().apply { addPath(part(from, to)); transform(there) } to even
    }
}
