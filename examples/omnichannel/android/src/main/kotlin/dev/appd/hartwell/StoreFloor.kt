package dev.appd.hartwell

import android.graphics.Matrix
import android.graphics.Paint
import android.graphics.Typeface
import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.RepeatMode
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.tween
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.foundation.gestures.detectHorizontalDragGestures
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.lerp
import androidx.compose.ui.graphics.nativeCanvas
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import us.nimbusxr.appd.get
import us.nimbusxr.appd.isNull
import us.nimbusxr.appd.isTrue
import us.nimbusxr.appd.list
import us.nimbusxr.appd.number
import us.nimbusxr.appd.text
import us.nimbusxr.appd.ui.Icon
import us.nimbusxr.appd.ui.LocalWide
import us.nimbusxr.appd.ui.Look
import us.nimbusxr.appd.ui.color
import kotlinx.serialization.json.JsonElement
import kotlin.math.cos
import kotlin.math.hypot
import kotlin.math.sin

/** A place in three dimensions: the floor, what stands on it, where you are, and the way. */
@Composable
fun StoreFloor(plan: JsonElement) = Column(Modifier.fillMaxWidth().clip(RoundedCornerShape(18.dp)).background(Look.wash)) {
    Floor(plan, Modifier.fillMaxWidth().aspectRatio(if (LocalWide.current) 2f else 1.5f).heightIn(max = 520.dp))
    Column(Modifier.padding(14.dp), Arrangement.spacedBy(8.dp)) {
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) { Text(plan["title"].text, fontSize = 15.sp, fontWeight = FontWeight.SemiBold); Text(plan["note"].text, color = Look.soft, fontSize = 13.sp) }
        val toward = plan["toward"]
        if (!toward.isNull) Row(Modifier.fillMaxWidth().background(Color.White, RoundedCornerShape(12.dp)).padding(13.dp, 10.dp), Arrangement.spacedBy(10.dp), Alignment.CenterVertically) {
            Icon("pin", 20.dp, Look.signal)
            Column { Text(toward["label"].text, fontSize = 15.sp, fontWeight = FontWeight.SemiBold); if (toward["note"].text.isNotEmpty()) Text(toward["note"].text, color = Look.soft, fontSize = 13.sp) }
        }
    }
}

/** Seen from the entrance, from above and behind it: all of the floor, at an angle. A finger along it turns it. */
@Composable
private fun Floor(plan: JsonElement, modifier: Modifier) {
    val w = (plan["floor"]["w"].number ?: 30.0).toFloat(); val d = (plan["floor"]["d"].number ?: 20.0).toFloat()
    var turned by remember { mutableFloatStateOf(0f) }
    val you = plan["you"]
    val x by animateFloatAsState((you["x"].number ?: 0.0).toFloat(), tween(900)); val z by animateFloatAsState((you["z"].number ?: 0.0).toFloat(), tween(900))
    val moving = rememberInfiniteTransition()
    val breath by moving.animateFloat(0f, 1f, infiniteRepeatable(tween(1300, easing = LinearEasing)))
    val bob by moving.animateFloat(0f, 0.5f, infiniteRepeatable(tween(700), RepeatMode.Reverse))
    Canvas(modifier.pointerInput(Unit) { detectHorizontalDragGestures { _, by -> turned = (turned + by * 0.004f).coerceIn(-0.9f, 0.9f) } }.semantics { contentDescription = "Map of ${plan["title"].text}"; role = Role.Image }) {
        val eye = Eye(w, d, turned, size.width, size.height)
        fun plate(ax: Float, az: Float, bx: Float, bz: Float, y: Float) = listOf(eye.at(ax, y, az), eye.at(bx, y, az), eye.at(bx, y, bz), eye.at(ax, y, bz))
        face(plate(-0.6f, -0.6f, w + 0.6f, d + 0.6f, -0.3f), Color(0x22000000)); face(plate(-0.6f, -0.6f, w + 0.6f, d + 0.6f, 0f), Color.White)
        val door = plan["door"]
        door["x"].number?.let { at -> val near = minOf((door["z"].number ?: 0.0).toFloat(), d); label("ENTRANCE", plate(at.toFloat() - 2.5f, near - 1.4f, at.toFloat() + 2.5f, near - 0.3f, 0.02f), 5f, 1.1f, Look.faint, 0.75f) }

        // The way: dashes on the floor, from you to what you are looking for.
        val points = plan["path"].list.mapNotNull { it.list.firstOrNull()?.number?.toFloat()?.let { x -> x to (it.list.last().number ?: 0.0).toFloat() } }
        points.zipWithNext { from, to ->
            val dx = to.first - from.first; val dz = to.second - from.second; val length = hypot(dx, dz)
            var along = 0.3f
            while (along < length) {
                val ux = dx / length; val uz = dz / length; val end = minOf(along + 0.62f, length)
                val side = { t: Float, s: Float -> eye.at(from.first + ux * t - uz * s, 0.03f, from.second + uz * t + ux * s) }
                face(listOf(side(along, -0.15f), side(end, -0.15f), side(end, 0.15f), side(along, 0.15f)), Look.way)
                along += 1.1f
            }
        }

        // What stands on it, the farthest first.
        plan["fixtures"].list.map { it to eye.far(((it["x"].number ?: 0.0) + (it["w"].number ?: 4.0) / 2).toFloat(), ((it["z"].number ?: 0.0) + (it["d"].number ?: 2.0) / 2).toFloat()) }.sortedByDescending { it.second }.forEach { (it, _) ->
            val fx = (it["x"].number ?: 0.0).toFloat(); val fz = (it["z"].number ?: 0.0).toFloat(); val fw = (it["w"].number ?: 4.0).toFloat(); val fd = (it["d"].number ?: 2.0).toFloat(); val fh = (it["h"].number ?: 1.6).toFloat()
            val goal = it["goal"].isTrue; val paint = if (goal) Look.way else color(it["color"].text.ifEmpty { "#d8dee6" })
            val foot = plate(fx, fz, fx + fw, fz + fd, 0f); val lid = plate(fx, fz, fx + fw, fz + fd, fh)
            face(plate(fx + 0.25f, fz + 0.1f, fx + fw + 0.7f, fz + fd + 0.35f, 0.01f), Color(0x14000000))
            // The sides that are turned to the eye, each a little darker than the last.
            for (i in 0..3) { val j = (i + 1) % 4; if (cross(foot[i], foot[j], lid[j]) < 0) face(listOf(foot[i], foot[j], lid[j], lid[i]), lerp(paint, Color.Black, if (i % 2 == 0) 0.14f else 0.24f)) }
            face(lid, lerp(paint, Color.White, 0.28f))
            label(it["label"].text, lid, fw, fd, if (goal) Color.White else Look.ink.copy(alpha = 0.82f))
        }

        if (you["x"].number != null) {
            val at = eye.at(x, 0.06f, z); val r = eye.size(x, z)
            drawOval(Look.way.copy(alpha = 0.25f * (1 - breath * 0.9f)), at - Offset(r * (1 + breath * 1.1f), r * 0.8f * (1 + breath * 1.1f)), androidx.compose.ui.geometry.Size(2 * r * (1 + breath * 1.1f), 1.6f * r * (1 + breath * 1.1f)))
            val up = eye.at(x, 0.55f, z); drawCircle(Color.White, r * 0.62f, up); drawCircle(Look.way, r * 0.5f, up)
        }
        plan["pin"]["x"].number?.let { px ->
            val pz = (plan["pin"]["z"].number ?: 0.0).toFloat(); val tip = eye.at(px.toFloat(), 1.9f + bob, pz); val head = eye.at(px.toFloat(), 3.5f + bob, pz); val r = eye.size(px.toFloat(), pz) * 0.7f
            drawPath(Path().apply { moveTo(tip.x, tip.y); lineTo(head.x - r * 0.9f, head.y + r * 0.3f); lineTo(head.x + r * 0.9f, head.y + r * 0.3f); close() }, Look.signal); drawCircle(Look.signal, r, head); drawCircle(Color.White, r * 0.36f, head)
        }
    }
}

/** Where a place on the plan is on the screen: seen from a height, turned about the floor's middle. */
private class Eye(private val w: Float, private val d: Float, turned: Float, private val across: Float, private val down: Float) {
    private val c = cos(turned); private val s = sin(turned)
    private val tilt = Math.toRadians(54.0).toFloat(); private val high = sin(tilt); private val back = cos(tilt)
    private val away = maxOf(w, d * 1.3f) * 1.45f
    private fun turn(x: Float, y: Float, z: Float): Triple<Float, Float, Float> {
        val dx = x - w / 2; val dz = z - d / 2; val rx = dx * c - dz * s; val rz = dx * s + dz * c
        return Triple(rx, rz * high - y * back, away - rz * back - y * high)
    }
    private val scale = minOf(across / (w + 3) * (away - d / 2 * back), down / (d * high + 4) * away) * 0.98f
    fun at(x: Float, y: Float, z: Float): Offset { val (rx, ry, far) = turn(x, y, z); return Offset(across / 2 + rx / far * scale, down * 0.5f + ry / far * scale) }
    fun far(x: Float, z: Float) = turn(x, 0f, z).third
    /** How long one metre is there. */
    fun size(x: Float, z: Float) = scale / far(x, z)
}

private fun cross(a: Offset, b: Offset, c: Offset) = (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x)

private fun DrawScope.face(corners: List<Offset>, color: Color) = drawPath(Path().apply { corners.forEachIndexed { i, at -> if (i == 0) moveTo(at.x, at.y) else lineTo(at.x, at.y) }; close() }, color)

/** A name on something flat, lying as it lies. */
private fun DrawScope.label(text: String, on: List<Offset>, w: Float, d: Float, color: Color, share: Float = 0.42f) {
    if (text.isEmpty()) return
    val unit = 100f
    val paint = Paint(Paint.ANTI_ALIAS_FLAG).apply { this.color = color.toArgb(); typeface = Typeface.create(Typeface.DEFAULT, Typeface.BOLD); textAlign = Paint.Align.CENTER; textSize = minOf(d * unit * share, 95f) }
    val wide = paint.measureText(text); if (wide > w * unit * 0.92f) paint.textSize *= w * unit * 0.92f / wide
    val lies = Matrix().apply { setPolyToPoly(floatArrayOf(0f, 0f, w * unit, 0f, w * unit, d * unit, 0f, d * unit), 0, on.flatMap { listOf(it.x, it.y) }.toFloatArray(), 0, 4) }
    drawContext.canvas.nativeCanvas.apply { save(); concat(lies); drawText(text, w * unit / 2, d * unit / 2 - (paint.ascent() + paint.descent()) / 2, paint); restore() }
}
