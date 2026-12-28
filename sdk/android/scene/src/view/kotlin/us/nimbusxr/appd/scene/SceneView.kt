package us.nimbusxr.appd.scene

import android.annotation.SuppressLint
import android.content.Context
import android.graphics.Color
import android.graphics.PointF
import android.graphics.SurfaceTexture
import android.opengl.EGLSurface
import android.os.Handler
import android.os.Looper
import android.view.Choreographer
import android.view.MotionEvent
import android.view.TextureView
import android.view.ViewConfiguration
import kotlin.math.PI
import kotlin.math.abs
import kotlin.math.cos
import kotlin.math.exp
import kotlin.math.hypot
import kotlin.math.max
import kotlin.math.sin
import kotlin.math.tan

/**
 * A view in three dimensions, as a view of Android's like any other: for whatever draws an app's screens and places a view in them. (In Compose that is
 * `SolidScene`.) It draws the solids, and only when something changed. It has no word of components in it: who shows it draws the blocks, and what can be
 * heard of it, where `moved` says that they stand. All of it is on the main thread.
 *
 * One finger that begins sideways turns it, and one that begins up or down is the page's; two come closer; one that only touches it presses what it sees
 * there. Whoever has the fingers to themselves (Flutter) says `goes` and `presses` in their place.
 */
class SceneView(context: Context) : TextureView(context), TextureView.SurfaceTextureListener, Choreographer.FrameCallback {
    private data class Look(val turn: Double = 0.0, val tilt: Double = 45.0, val near: Double = 1.0)
    /** Where something stands: in points (dp) from the left and from the top, how far away it is, and how much of it is seen, from 0 to 1. */
    data class Place(val x: Double, val y: Double, val deep: Double, val seen: Double)
    /** `at`: which of `things` it is. `isPlaced`: whoever shows it wants to know where it stands. */
    private class Thing(val at: Int, val key: String?, val isBlock: Boolean, val isPlaced: Boolean, val to: List<Solid>) { var solids = to; var from: List<Solid>? = null; var begun = 0L; var lasts = 0.0 }

    /** What has this key was pressed. */
    var pressed: (String) -> Unit = {}
    /** Where the blocks stand now, and what has a key and a label: by which of `things` it is. While somebody turns it that is so on every frame. */
    var moved: (Map<Int, Place>) -> Unit = {}
    /** There is no OpenGL ES 3 here, or none any more. */
    var cannot: () -> Unit = {}
    private var places = emptyMap<Int, Place>(); private var things = emptyList<Thing>(); private var chosen: String? = null
    private var said = Said(null); private var inks = emptyList<Ink>(); private var still = false
    private var look = Look(); private var want = Look(); private var from: List<Said>? = null; private var built: Glass.Built? = null; private var last = 0L
    private var eye = At(0.0, 0.0, 1.0); private var axes = Triple(At(1.0, 0.0, 0.0), At(0.0, 1.0, 0.0), At(0.0, 0.0, 1.0))
    private var on: SurfaceTexture? = null; private var surface: EGLSurface? = null; private var wide = 1; private var high = 1; private val density = resources.displayMetrics.density.toDouble(); private var failed = 0
    private var asked = false; private var stale = false; private var at = 0L; private var next: Map<Int, Place>? = null; private val after = Handler(Looper.getMainLooper()); private val picture = Runnable { draw(at) }

    // (In the page like everything else, with its corners and with what lies over it, and not a window behind it.)
    init { isOpaque = false; surfaceTextureListener = this }

    /**
     * What there is to see, as `starters/pieces/scene.schema.json` has it, as maps, lists, numbers and texts. `chosen`: what has this key has the colour that is
     * said for it. `still`: whoever looks wants less to move. `color`: a colour as it was said, as Android has them.
     */
    fun takes(scene: Map<String, Any?>, chosen: String?, still: Boolean, color: (Any?) -> Int) {
        if (Glass.here() == null) { post { cannot() }; return }
        val says = Said(scene); this.still = still
        val known = says["things"].list.map(::known); val colors = HashMap<Any?, Int>()
        val inks = known.map { thing ->
            if (thing == null) return@map Ink(0.0, 0.0, 0.0, 0.0)
            val word = if (chosen != null && thing["key"].text == chosen && says.has("chosen")) says["chosen"].it else if (thing.has("color")) thing["color"].it else "line"
            val it = colors.getOrPut(word) { color(word) }
            Ink(Color.red(it) / 255.0, Color.green(it) / 255.0, Color.blue(it) / 255.0, Color.alpha(it) / 255.0 * (thing["opacity"].number ?: 1.0))
        }
        if (says == said && chosen == this.chosen && inks == this.inks) return
        said = says; this.chosen = chosen; this.inks = inks
        val now = System.nanoTime(); val were = things.associateByTo(HashMap()) { (it.key ?: it.at) to it.isBlock }; val stood = HashMap<Int, Place>(); val first = things.isEmpty()
        things = known.mapIndexedNotNull { n, thing ->
            if (thing == null) return@mapIndexedNotNull null
            val key = if (thing.has("key")) thing["key"].text else null; val isBlock = thing.has("block")
            val to = if (isBlock) listOf(Solid(Mesh.Box, Solid.at(thing["at"]), At.One)) else Solid.made(thing, inks[n]).orEmpty()
            val new = Thing(n, key, isBlock, isBlock || key != null && thing["label"].text.isNotEmpty(), to); val one = were.remove((key ?: n) to isBlock); val was = one?.takeIf { key != null }
            // (It stands where it stood, until it is drawn.)
            if (new.isPlaced) one?.let { places[it.at] }?.let { stood[n] = it }
            val lasts = if (still) 0.0 else thing["transition"].number ?: 0.0
            // (What is new beside others comes in.)
            if (was == null && key != null && !first && lasts > 0) { new.solids = to.map { it.copy(ink = it.ink.copy(a = 0.0)) }; new.from = new.solids; new.begun = now; new.lasts = lasts }
            if (was != null && was.to.map { it.mesh } == to.map { it.mesh }) {
                if (was.to == to) { new.from = was.from; new.begun = was.begun; new.lasts = was.lasts; new.solids = was.solids }
                else if (lasts > 0) { new.from = was.solids; new.begun = now; new.lasts = lasts; new.solids = was.solids }
            }
            new
        }
        built = null; next = null; if (stood != places) { places = stood; moved(stood) }
        val view = says["view"]; val from = listOf(view["turn"], view["tilt"])
        if (from != this.from) { want = Look(view["turn"].number ?: 0.0, (view["tilt"].number ?: 45.0).coerceIn(0.0, 90.0)); if (this.from == null) look = want; this.from = from }
        draws()
    }
    /** The thing itself, or what is said to be there where nobody knows its kind. */
    private fun known(said: Said): Said? = generateSequence(said) { it["fallback"].takeIf { !it.isNull } }.take(9).firstOrNull { thing -> Kinds.any { thing.has(it) } }

    /** Turned by so many degrees, and so many times nearer: at once, as under a finger, or on its way there. */
    fun goes(turn: Double, tilt: Double, near: Double, now: Boolean) {
        want = Look(want.turn + turn, (want.tilt + tilt).coerceIn(0.0, 90.0), (want.near * near).coerceIn(1.0, 12.0)); if (now || still) look = want
        draws()
    }
    /** Somebody pressed here, in points: what they see there first is `pressed`, if it has a key. */
    fun presses(x: Double, y: Double) {
        val (right, up, back) = axes; val way = right * ((x * density / wide * 2 - 1) * tall * wide / high) + up * ((1 - y * density / high * 2) * tall) - back
        things.filter { !it.isBlock }.flatMap { thing -> thing.solids.mapNotNull { solid -> solid.met(eye, way, Glass.corners(solid.mesh))?.let { it to thing.key } } }.minByOrNull { it.first }?.second?.let { pressed(it) }
    }

    // ---- fingers -------------------------------------------------------------------------------------
    private val slop = ViewConfiguration.get(context).scaledTouchSlop; private var turns = false; private var isPages = false; private var began = PointF(); private var middle = PointF(); private var apart = 0f

    @SuppressLint("ClickableViewAccessibility") override fun onTouchEvent(event: MotionEvent): Boolean {
        when (event.actionMasked) {
            MotionEvent.ACTION_DOWN -> { turns = false; isPages = false; began = PointF(event.x, event.y) }
            MotionEvent.ACTION_POINTER_DOWN -> begins()
            MotionEvent.ACTION_MOVE -> {
                if (!turns) {
                    val x = abs(event.x - began.x); val y = abs(event.y - began.y); if (isPages || hypot(x, y) < slop) return true
                    if (y > x) isPages = true else begins()
                } else {
                    val was = middle; val far = apart; holds(event)
                    goes((middle.x - was.x) / density * -0.4, (middle.y - was.y) / density * 0.4, if (event.pointerCount > 1 && far > 0) (apart / far).toDouble() else 1.0, now = true); return true
                }
            }
            MotionEvent.ACTION_UP -> if (!turns && !isPages) presses(event.x / density, event.y / density)
        }
        holds(event); return true
    }
    /** From here on it is the scene's finger, and the page does not take it away. */
    private fun begins() { turns = true; parent?.requestDisallowInterceptTouchEvent(true) }
    /** Where the fingers are that stay: their middle, and how far they are from it. */
    private fun holds(event: MotionEvent) {
        val all = (0 until event.pointerCount).filter { event.actionMasked != MotionEvent.ACTION_POINTER_UP || it != event.actionIndex }
        middle = PointF(all.map(event::getX).average().toFloat(), all.map(event::getY).average().toFloat()); apart = all.map { hypot(event.getX(it) - middle.x, event.getY(it) - middle.y) }.average().toFloat()
    }

    /** How much is seen above the middle, a metre away. As wide as it is high at least: a narrow place sees as much to its sides. */
    private val tall get() = tan(20 * PI / 180) * max(1.0, high.toDouble() / wide)
    private fun spot(at: At, seen: Double): Place? {
        val (right, up, back) = axes; val to = at - eye; val deep = -back.dot(to); val across = tall * wide / high
        return if (deep > 1e-3) Place((right.dot(to) / deep / across + 1) * wide / 2 / density, (1 - up.dot(to) / deep / tall) * high / 2 / density, deep, seen) else null
    }

    // ---- frames --------------------------------------------------------------------------------------
    private fun draws() { stale = true; asks() }
    private fun asks() { if (!asked && on != null) { asked = true; Choreographer.getInstance().postFrameCallback(this) } }
    override fun onSurfaceTextureAvailable(on: SurfaceTexture, wide: Int, high: Int) { this.on = on; onSurfaceTextureSizeChanged(on, wide, high) }
    override fun onSurfaceTextureSizeChanged(on: SurfaceTexture, wide: Int, high: Int) { this.wide = wide; this.high = high; draws() }
    override fun onSurfaceTextureUpdated(on: SurfaceTexture) {}
    override fun onSurfaceTextureDestroyed(on: SurfaceTexture): Boolean { ends(); return true }
    /** (It begins again by itself where it is put on a screen once more.) */
    private fun ends() { surface?.let { built?.by?.ends(it) }; surface = null; on = null; asked = false; after.removeCallbacks(picture); Choreographer.getInstance().removeFrameCallback(this) }

    /**
     * A picture of a texture is seen in the frame after it was drawn, and what stands in it goes along with it. It is drawn when the page is
     * through with its frame: before that it would take the place of the last one, which the page had not taken yet, and every second one was lost.
     */
    override fun doFrame(now: Long) { asked = false; next?.let { places = it; moved(it) }; next = null; if (stale) { stale = false; at = now; after.post(picture) } }
    private fun draw(now: Long) {
        val on = on ?: return; val glass = Glass.here() ?: return
        val nearer = if (still) 1.0 else 1 - exp(-((now - last) / 1e6).coerceIn(0.0, 32.0) / 70); last = now
        var goes = look != want
        if (goes) { val to = { a: Double, b: Double -> if (abs(b - a) > 0.002) a + (b - a) * nearer else b }; look = Look(to(look.turn, want.turn), to(look.tilt, want.tilt), to(look.near, want.near)) }
        for (one in things) one.from?.let { from ->
            val n = ((now - one.begun) / 1e6 / one.lasts).coerceIn(0.0, 1.0); val eased = n * n * (3 - 2 * n)
            one.solids = from.zip(one.to) { a, b -> a.toward(b, eased) }; built = null
            if (n < 1) goes = true else one.from = null
        }
        val built = built?.takeIf { it.by === glass } ?: glass.build(things.filter { !it.isBlock }.flatMap { it.solids }, things.filter { it.isBlock }.map { it.solids[0].at }).also { built = it }
        val matrix = if (built.low == null || built.high == null) null else sees(built.low, built.high)
        val to = surface ?: glass.surface(on).also { surface = it }
        if (glass.draw(built, matrix, axes.third, wide, high, to)) failed = 0
        else { Glass.lost(glass); surface = null; if (++failed > 3) { cannot(); return }; goes = true }
        val now = buildMap { for (one in things) if (one.isPlaced) one.solids.firstOrNull()?.let { spot(it.at, it.ink.a) }?.let { put(one.at, it) } }
        if (now != places) next = now
        if (goes) draws() else if (next != null) asks()
    }
    /** From where all of it is in sight. Beside it there is room for the blocks that stand on something, and for the buttons. */
    private fun sees(low: At, high: At): FloatArray {
        val turn = look.turn * PI / 180; val tilt = look.tilt * PI / 180; val sT = sin(turn); val cT = cos(turn); val sE = sin(tilt); val cE = cos(tilt)
        val right = At(cT, 0.0, -sT); val up = At(-sE * sT, cE, -sE * cT); val back = At(cE * sT, sE, cE * cT); val across = tall * wide / this.high; val middle = (low + high) * 0.5
        val corners = List(8) { At(if (it and 1 > 0) high.x else low.x, if (it and 2 > 0) high.y else low.y, if (it and 4 > 0) high.z else low.z) - middle }
        val room = { points: Int, of: Int, seen: Double -> seen * max(1 - 2.0 * points * density / of, 0.1) }; val reach = { to: At, seen: Double -> corners.maxOf { to.dot(it) + seen * back.dot(it) } }
        val side = room(12, wide, across); val over = room(if (things.any { it.isBlock }) 44 else 12, this.high, tall); val under = room(if (said["view"]["labels"].isNull) 12 else 60, this.high, tall)
        val r = reach(right, side); val l = reach(-right, side); val t = reach(up, over); val b = reach(-up, under); val all = maxOf((r + l) / (2 * side), (t + b) / (over + under), 0.01); val far = all / look.near
        val centre = middle + right * ((r - l) / 2) + up * ((t - b + (under - over) * all) / 2); val to = things.firstOrNull { it.key != null && it.key == chosen && !it.isBlock }?.solids?.firstOrNull()?.at ?: middle
        eye = centre + (to - centre) * (1 - 1 / look.near) + back * far; axes = Triple(right, up, back)
        val long = 2 * corners[0].long + all; val close = far / 50; val deep = (long + close) / (long - close)
        return doubleArrayOf(right.x / across, up.x / tall, -back.x * deep, -back.x, right.y / across, up.y / tall, -back.y * deep, -back.y, right.z / across, up.z / tall, -back.z * deep, -back.z,
            -right.dot(eye) / across, -up.dot(eye) / tall, back.dot(eye) * deep - 2 * long * close / (long - close), back.dot(eye)).map { it.toFloat() }.toFloatArray()
    }
}
internal val Kinds = listOf("box", "sphere", "cylinder", "shape", "line", "block")
