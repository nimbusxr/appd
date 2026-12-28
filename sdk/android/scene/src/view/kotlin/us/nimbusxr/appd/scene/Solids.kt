package us.nimbusxr.appd.scene

import kotlin.math.PI
import kotlin.math.abs
import kotlin.math.acos
import kotlin.math.atan2
import kotlin.math.cos
import kotlin.math.hypot
import kotlin.math.max
import kotlin.math.min
import kotlin.math.round
import kotlin.math.sin
import kotlin.math.sqrt

// The solids of a scene, as triangles, and where they stand: numbers only, nothing of a screen. Metres, y is up, and what is
// turned turns right-handed. The same as `starters/web/src/solids.ts`, and `SolidsTest` asks the same of it.

internal data class At(val x: Double, val y: Double, val z: Double) {
    operator fun plus(o: At) = At(x + o.x, y + o.y, z + o.z)
    operator fun minus(o: At) = At(x - o.x, y - o.y, z - o.z)
    operator fun times(n: Double) = At(x * n, y * n, z * n)
    operator fun unaryMinus() = At(-x, -y, -z)
    fun dot(o: At) = x * o.x + y * o.y + z * o.z
    fun cross(o: At) = At(y * o.z - z * o.y, z * o.x - x * o.z, x * o.y - y * o.x)
    val long get() = sqrt(dot(this))
    fun least(o: At) = At(min(x, o.x), min(y, o.y), min(z, o.z))
    fun most(o: At) = At(max(x, o.x), max(y, o.y), max(z, o.z))
    companion object { val Zero = At(0.0, 0.0, 0.0); val One = At(1.0, 1.0, 1.0) }
}
internal data class Flat(val x: Double, val y: Double)
internal data class Ink(val r: Double, val g: Double, val b: Double, val a: Double)
private fun mix(a: Double, b: Double, n: Double) = a + (b - a) * n

/** Inside a cube that is one metre wide. */
internal sealed interface Mesh {
    data object Box : Mesh
    data object Sphere : Mesh
    data object Cylinder : Mesh
    data class Outline(val points: List<Flat>) : Mesh

    /** Three for each triangle, six numbers for each: where it is, and which way the surface looks there. */
    fun corners(): FloatArray = when (this) {
        Box -> pulled(listOf(Flat(-0.5, -0.5), Flat(0.5, -0.5), Flat(0.5, 0.5), Flat(-0.5, 0.5)))
        Cylinder -> pulled(List(32) { Flat(cos(it * PI / 16) / 2, sin(it * PI / 16) / 2) }, round = true)
        is Outline -> pulled(points)
        Sphere -> Corners().apply {
            for (i in 0 until 12) for (j in 0 until 24) for ((u, v) in listOf(0 to 0, 1 to 0, 1 to 1, 0 to 0, 1 to 1, 0 to 1)) {
                val a = (i + u) * PI / 12; val b = (j + v) * PI / 12; val p = At(sin(a) * cos(b), cos(a), sin(a) * sin(b)); add(p * 0.5, p)
            }
        }.all()
    }

    companion object {
        private class Corners { private val all = ArrayList<Float>(); fun add(p: At, up: At) { for (v in doubleArrayOf(p.x, p.y, p.z, up.x, up.y, up.z)) all += v.toFloat() }; fun all() = all.toFloatArray() }

        /** An outline pulled up, one metre high. `round`: its side is one surface, without edges. */
        private fun pulled(outline: List<Flat>, round: Boolean = false): FloatArray {
            val points = if (area(outline) < 0) outline.reversed() else outline; val all = Corners()
            points.forEachIndexed { i, a ->
                val b = points[(i + 1) % points.size]; val long = max(hypot(b.x - a.x, b.y - a.y), 1e-12); val side = At((b.y - a.y) / long, 0.0, (a.x - b.x) / long)
                val from = if (round) At(a.x, 0.0, a.y) else side; val to = if (round) At(b.x, 0.0, b.y) else side
                for ((p, y, up) in listOf(Triple(a, -0.5, from), Triple(b, -0.5, to), Triple(b, 0.5, to), Triple(a, -0.5, from), Triple(b, 0.5, to), Triple(a, 0.5, from))) all.add(At(p.x, y, p.y), up)
            }
            for (up in listOf(1.0, -1.0)) for (p in cut(points)) all.add(At(p.x, up / 2, p.y), At(0.0, up, 0.0))
            return all.all()
        }
        private fun across(a: Flat, b: Flat, c: Flat) = (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x)
        fun area(points: List<Flat>) = points.indices.sumOf { val a = points[it]; val b = points[(it + 1) % points.size]; a.x * b.y - b.x * a.y } / 2

        /** An outline without holes, cut into triangles, an ear at a time. */
        fun cut(outline: List<Flat>): List<Flat> {
            val left = (if (area(outline) < 0) outline.reversed() else outline).toMutableList(); val all = mutableListOf<Flat>(); var i = 0; var tried = 0
            while (left.size > 2 && tried <= left.size) {
                val n = left.size; val at = i % n; val a = left[(at + n - 1) % n]; val b = left[at]; val c = left[(at + 1) % n]; val turns = across(a, b, c)
                if (turns < 0 || turns > 0 && left.any { it != a && it != b && it != c && across(a, b, it) > 0 && across(b, c, it) > 0 && across(c, a, it) > 0 }) { i++; tried++; continue }
                if (turns > 0) { all += a; all += b; all += c }
                left.removeAt(at); i = at; tried = 0
            }
            return all
        }
    }
}

/** Where its middle is, how large it is, how it is turned (degrees), and its colour. */
internal data class Solid(val mesh: Mesh, val at: At, val size: At, val turn: At = At.Zero, val ink: Ink = Ink(0.0, 0.0, 0.0, 1.0)) {
    /** Its three sides, as long as it is wide, high and deep: turned around z first, then x, and the upright axis last. */
    val sides: Triple<At, At, At> by lazy(LazyThreadSafetyMode.NONE) {
        val (x, y, z) = turn * (PI / 180); val sx = sin(x); val cx = cos(x); val sy = sin(y); val cy = cos(y); val sz = sin(z); val cz = cos(z)
        Triple(At(cy * cz + sy * sx * sz, cx * sz, cy * sx * sz - sy * cz) * size.x, At(sy * sx * cz - cy * sz, cx * cz, sy * sz + cy * sx * cz) * size.y, At(sy * cx, -sx, cy * cx) * size.z)
    }
    /** On its way to the other, which is of the same mesh. */
    fun toward(to: Solid, n: Double) = Solid(to.mesh, at + (to.at - at) * n, size + (to.size - size) * n, turn + (to.turn - turn) * n, Ink(mix(ink.r, to.ink.r, n), mix(ink.g, to.ink.g, n), mix(ink.b, to.ink.b, n), mix(ink.a, to.ink.a, n)))

    /** How far along the way from `eye` it is met first, or never. */
    fun met(eye: At, way: At, corners: FloatArray): Double? {
        val (a, b, c) = sides; val into = { v: At -> At(a.dot(v) / a.dot(a), b.dot(v) / b.dot(b), c.dot(v) / c.dot(c)) }
        val o = into(eye - at); val d = into(way); var first: Double? = null
        val corner = { i: Int -> At(corners[i].toDouble(), corners[i + 1].toDouble(), corners[i + 2].toDouble()) }
        for (i in corners.indices step 18) {
            val p = corner(i); val ab = corner(i + 6) - p; val ac = corner(i + 12) - p; val ao = o - p; val n = d.cross(ac); val all = ab.dot(n)
            if (abs(all) < 1e-12) continue
            val q = ao.cross(ab); val u = ao.dot(n) / all; val v = d.dot(q) / all; val t = ac.dot(q) / all
            if (u >= 0 && v >= 0 && u + v <= 1 && t > 0 && t < (first ?: Double.POSITIVE_INFINITY)) first = t
        }
        return first
    }

    companion object {
        fun at(said: Said): At { val all = said.list; val one = { i: Int -> all.getOrNull(i)?.number ?: 0.0 }; return At(one(0), one(1), one(2)) }

        /** What a thing is made of, or nothing where nobody here knows its kind. */
        fun made(thing: Said, ink: Ink): List<Solid>? {
            val middle = at(thing["at"]); val turn = if (thing["rotate"].it is List<*>) at(thing["rotate"]) else At(0.0, thing["rotate"].number ?: 0.0, 0.0)
            // (What has no height at all has no side to look at either.)
            fun one(mesh: Mesh, size: At, at: At = middle, turned: At = turn) = Solid(mesh, at, At(max(abs(size.x), 1e-3), max(abs(size.y), 1e-3), max(abs(size.z), 1e-3)), turned, ink)
            if (thing.has("box")) return listOf(one(Mesh.Box, at(thing["box"]["size"])))
            if (thing.has("sphere")) return listOf(one(Mesh.Sphere, At.One * (2 * (thing["sphere"]["radius"].number ?: 0.0))))
            if (thing.has("cylinder")) { val wide = 2 * (thing["cylinder"]["radius"].number ?: 0.0); return listOf(one(Mesh.Cylinder, At(wide, thing["cylinder"]["height"].number ?: 0.0, wide))) }
            if (thing.has("shape")) {
                val points = thing["shape"]["points"].list.map { at(it) }; if (points.size < 3) return emptyList()
                val low = points.reduce(At::least); val high = points.reduce(At::most); val w = max(high.x - low.x, 1e-3); val d = max(high.y - low.y, 1e-3)
                // (As a mesh it is the same one, wherever it stands and however large it is.)
                val near = { v: Double -> round((v - 0.5) * 1e5) / 1e5 }; val outline = points.map { Flat(near((it.x - low.x) / w), near((it.y - low.y) / d)) }
                val (a, _, c) = Solid(Mesh.Box, At.Zero, At.One, turn).sides
                return listOf(one(Mesh.Outline(outline), At(w, thing["shape"]["height"].number ?: 0.0, d), middle + a * ((low.x + high.x) / 2) + c * ((low.y + high.y) / 2)))
            }
            if (thing.has("line")) {
                val points = thing["line"]["points"].list.map { at(it) }; val wide = thing["line"]["width"].number ?: 0.05; val dash = thing["line"]["dash"].number ?: 0.0
                return points.flatMapIndexed { i, from ->
                    val all = mutableListOf<Solid>()
                    if (dash <= 0 && i > 0 && i < points.size - 1) all += one(Mesh.Sphere, At.One * wide, middle + from, At.Zero)
                    val way = (points.getOrNull(i + 1) ?: return@flatMapIndexed all) - from; val long = way.long; val step = if (dash > 0) max(dash * 1.5, long / 1000) else long
                    val turned = if (long > 0) At(acos(way.y / long), atan2(way.x, way.z), 0.0) * (180 / PI) else At.Zero; var begun = 0.0
                    while (begun < long) {
                        val part = min(if (dash > 0) dash else long, long - begun)
                        all += one(Mesh.Cylinder, At(wide, part, wide), middle + from + way * ((begun + part / 2) / long), turned); begun += step
                    }
                    all
                }
            }
            return null
        }
    }
}
