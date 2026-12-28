package us.nimbusxr.appd.scene

import android.graphics.SurfaceTexture
import android.opengl.EGL14
import android.opengl.EGLConfig
import android.opengl.EGLContext
import android.opengl.EGLDisplay
import android.opengl.EGLExt
import android.opengl.EGLSurface
import android.opengl.GLES30.*
import java.nio.ByteBuffer
import java.nio.ByteOrder
import java.nio.FloatBuffer
import kotlin.math.hypot
import kotlin.math.max
import kotlin.math.min

/**
 * Draws solids with OpenGL ES 3, all of one mesh at once. The words of its shaders are those of `starters/web/src/scene.ts`. It is made once, on
 * the thread that draws the app, and every scene of the app has it draw into a surface of its own.
 */
internal class Glass private constructor(private val display: EGLDisplay, private val config: EGLConfig, private val context: EGLContext) {
    /** What stays as it is while somebody only looks around: how far everything reaches, and what the shaders are told of each solid. */
    class Built(val by: Glass, val low: At?, val high: At?, val dense: List<Triple<Mesh, FloatBuffer, Int>>, val spots: Pair<FloatBuffer, Int>?, val clear: List<Triple<Mesh, FloatBuffer, At>>)

    private val none = EGL14.eglCreatePbufferSurface(display, config, intArrayOf(EGL14.EGL_WIDTH, 1, EGL14.EGL_HEIGHT, 1, EGL14.EGL_NONE), 0)
    private val see: Int; private val soft: Int; private val told: Int; private val meshes = HashMap<Mesh, Pair<Int, Int>>()

    init {
        check(EGL14.eglMakeCurrent(display, none, none, context))
        val made = glCreateProgram()
        for ((kind, text) in listOf(GL_VERTEX_SHADER to Vertex, GL_FRAGMENT_SHADER to Fragment)) { val part = glCreateShader(kind); glShaderSource(part, text); glCompileShader(part); glAttachShader(made, part) }
        listOf("p", "n", "a", "b", "c", "k").forEachIndexed { i, name -> glBindAttribLocation(made, i, name) }
        glLinkProgram(made); val fine = IntArray(1); glGetProgramiv(made, GL_LINK_STATUS, fine, 0); check(fine[0] == GL_TRUE) { glGetProgramInfoLog(made) }
        glUseProgram(made); see = glGetUniformLocation(made, "see"); soft = glGetUniformLocation(made, "soft"); told = IntArray(1).also { glGenBuffers(1, it, 0) }[0]
        glEnable(GL_DEPTH_TEST); glEnable(GL_BLEND); glBlendFunc(GL_ONE, GL_ONE_MINUS_SRC_ALPHA); glPolygonOffset(-2f, -2f)
    }

    fun surface(on: SurfaceTexture): EGLSurface = EGL14.eglCreateWindowSurface(display, config, on, intArrayOf(EGL14.EGL_NONE), 0)
    fun ends(surface: EGLSurface) { EGL14.eglMakeCurrent(display, none, none, context); EGL14.eglDestroySurface(display, surface) }

    /** The solids; then the soft spots under them; then what one looks through, from the back to the front. False: the context is lost, as after a crash of the driver. */
    fun draw(built: Built, matrix: FloatArray?, back: At, wide: Int, high: Int, to: EGLSurface): Boolean {
        // (It waits for no screen: it is asked once for each picture, and stands on the thread that draws everything else.)
        if (!EGL14.eglMakeCurrent(display, to, to, context)) return false
        EGL14.eglSwapInterval(display, 0)
        glViewport(0, 0, wide, high); glDepthMask(true); glClearColor(0f, 0f, 0f, 0f); glClear(GL_COLOR_BUFFER_BIT or GL_DEPTH_BUFFER_BIT)
        if (matrix != null) {
            glUniformMatrix4fv(see, 1, false, matrix, 0)
            for ((mesh, all, many) in built.dense) puts(mesh, all, many)
            glDepthMask(false)
            // (The upper end of a box: the first triangles after its four sides.)
            built.spots?.let { (all, many) -> glUniform1i(soft, 1); glEnable(GL_POLYGON_OFFSET_FILL); puts(Mesh.Box, all, many, 24, 6); glDisable(GL_POLYGON_OFFSET_FILL); glUniform1i(soft, 0) }
            for ((mesh, all) in built.clear.sortedBy { back.dot(it.third) }) puts(mesh, all, 1)
        }
        return EGL14.eglSwapBuffers(display, to)
    }
    private fun puts(mesh: Mesh, all: FloatBuffer, many: Int, from: Int = 0, count: Int? = null) {
        val (of, corners) = meshes.getOrPut(mesh) {
            val corners = corners(mesh); val of = IntArray(1).also { glGenVertexArrays(1, it, 0) }[0]; val into = IntArray(1).also { glGenBuffers(1, it, 0) }[0]
            glBindVertexArray(of); glBindBuffer(GL_ARRAY_BUFFER, into); glBufferData(GL_ARRAY_BUFFER, corners.size * 4, buffer(corners), GL_STATIC_DRAW)
            for (i in 0 until 6) { glEnableVertexAttribArray(i); if (i < 2) glVertexAttribPointer(i, 3, GL_FLOAT, false, 24, i * 12) else glVertexAttribDivisor(i, 1) }
            of to corners.size / 6
        }
        glBindVertexArray(of); glBindBuffer(GL_ARRAY_BUFFER, told); glBufferData(GL_ARRAY_BUFFER, all.capacity() * 4, all, GL_STREAM_DRAW)
        for (i in 0 until 4) glVertexAttribPointer(i + 2, 4, GL_FLOAT, false, 64, i * 16)
        glDrawArraysInstanced(GL_TRIANGLES, from, count ?: corners, many)
    }

    fun build(solids: List<Solid>, places: List<At>): Built {
        class Known(val solid: Solid) {
            val a = solid.sides.first; val b = solid.sides.second; val c = solid.sides.third; private val half = At(reach(a.x, b.x, c.x), reach(a.y, b.y, c.y), reach(a.z, b.z, c.z))
            val low = solid.at - half; val high = solid.at + half; val size = high - low; val told = one(a, solid.at.x, b, solid.at.y, c, solid.at.z, solid.ink)
            private fun reach(a: Double, b: Double, c: Double) = (kotlin.math.abs(a) + kotlin.math.abs(b) + kotlin.math.abs(c)) / 2
        }
        val all = solids.map(::Known); val stand = all.filter { it.solid.ink.a >= 1 }
        // (What something stands on is looked for among the widest only, or a thousand things would each ask a thousand.)
        val grounds = stand.sortedByDescending { it.size.x * it.size.z }.take(50)
        val spots = stand.mapNotNull { one ->
            val at = one.solid.at; val size = one.size
            val ground = grounds.filter { it.high.y <= one.low.y + 0.02 && it.low.x <= at.x && it.high.x >= at.x && it.low.z <= at.z && it.high.z >= at.z }.maxOfOrNull { it.high.y } ?: return@mapNotNull null
            val fades = min(size.y, max(size.x, size.z)) * 0.35; val dark = 0.25 * (1 - (one.low.y - ground) / size.y); if (dark <= 0.01) return@mapNotNull null
            val wider = { side: At -> side * (1 + 2 * fades / side.long) }; val upright = hypot(one.b.x, one.b.z) < 1e-6
            val u = wider(if (upright) one.a else At(size.x, 0.0, 0.0)); val v = wider(if (upright) one.c else At(0.0, 0.0, size.z)); val round = one.solid.mesh == Mesh.Sphere || one.solid.mesh == Mesh.Cylinder
            one(u, at.x, At(0.0, 0.002, 0.0), ground, v, at.z, Ink(fades, if (round) min(u.long, v.long) / 2 else fades, 0.0, dark))
        }
        val lows = all.map { it.low } + places; val highs = all.map { it.high } + places
        return Built(this, lows.reduceOrNull(At::least), highs.reduceOrNull(At::most), stand.groupBy { it.solid.mesh }.map { (mesh, of) -> Triple(mesh, buffer(of.map { it.told }), of.size) },
            if (spots.isEmpty()) null else buffer(spots) to spots.size, all.filter { it.solid.ink.a < 1 }.map { Triple(it.solid.mesh, buffer(it.told), it.solid.at) })
    }

    companion object {
        private var one: Glass? = null; private val known = HashMap<Mesh, FloatArray>()
        /** Nothing, where there is no OpenGL ES 3. */
        fun here(): Glass? = one ?: runCatching { opens() }.getOrNull()?.also { one = it }
        /** Its context was lost: the next one that asks has a new one. */
        fun lost(which: Glass) { if (one === which) one = null }

        private fun opens(): Glass? {
            val display = EGL14.eglGetDisplay(EGL14.EGL_DEFAULT_DISPLAY); if (!EGL14.eglInitialize(display, IntArray(1), 0, IntArray(1), 0)) return null
            val config = listOf(4, 0).firstNotNullOfOrNull { smooth ->
                val some = arrayOfNulls<EGLConfig>(1); val many = IntArray(1)
                val asks = intArrayOf(EGL14.EGL_RENDERABLE_TYPE, EGLExt.EGL_OPENGL_ES3_BIT_KHR, EGL14.EGL_SURFACE_TYPE, EGL14.EGL_WINDOW_BIT or EGL14.EGL_PBUFFER_BIT, EGL14.EGL_RED_SIZE, 8, EGL14.EGL_GREEN_SIZE, 8, EGL14.EGL_BLUE_SIZE, 8, EGL14.EGL_ALPHA_SIZE, 8, EGL14.EGL_DEPTH_SIZE, 24, EGL14.EGL_SAMPLES, smooth, EGL14.EGL_NONE)
                if (EGL14.eglChooseConfig(display, asks, 0, some, 0, 1, many, 0) && many[0] > 0) some[0] else null
            } ?: return null
            val context = EGL14.eglCreateContext(display, config, EGL14.EGL_NO_CONTEXT, intArrayOf(EGL14.EGL_CONTEXT_CLIENT_VERSION, 3, EGL14.EGL_NONE), 0)
            return if (context == EGL14.EGL_NO_CONTEXT) null else Glass(display, config, context)
        }
        fun corners(mesh: Mesh): FloatArray = known.getOrPut(mesh) { mesh.corners() }

        /** The sixteen numbers that the shaders are told of one solid. */
        private fun one(a: At, x: Double, b: At, y: Double, c: At, z: Double, ink: Ink) =
            floatArrayOf(a.x.toFloat(), a.y.toFloat(), a.z.toFloat(), x.toFloat(), b.x.toFloat(), b.y.toFloat(), b.z.toFloat(), y.toFloat(), c.x.toFloat(), c.y.toFloat(), c.z.toFloat(), z.toFloat(), ink.r.toFloat(), ink.g.toFloat(), ink.b.toFloat(), ink.a.toFloat())
        private fun buffer(all: FloatArray) = buffer(listOf(all))
        private fun buffer(all: List<FloatArray>): FloatBuffer = ByteBuffer.allocateDirect(all.sumOf { it.size } * 4).order(ByteOrder.nativeOrder()).asFloatBuffer().apply { for (one in all) put(one); position(0) }

        private const val Vertex = """#version 300 es
in vec3 p, n; in vec4 a, b, c, k; uniform mat4 see; out vec3 up; out vec4 ink; out vec2 on; out vec2 wide;
void main() { mat3 m = mat3(a.xyz, b.xyz, c.xyz); vec3 s = vec3(dot(a.xyz, a.xyz), dot(b.xyz, b.xyz), dot(c.xyz, c.xyz));
  gl_Position = see * vec4(m * p + vec3(a.w, b.w, c.w), 1); up = m * (n / s); ink = k; wide = sqrt(s.xz); on = p.xz * wide; }"""
        // (`soft`: the dark spot under a solid. The first two numbers of its colour are how far it fades out, and how round its corners are.)
        private const val Fragment = """#version 300 es
precision highp float; in vec3 up; in vec4 ink; in vec2 on; in vec2 wide; uniform bool soft; out vec4 seen;
void main() { if (soft) { seen = vec4(0, 0, 0, ink.a * clamp((ink.g - length(max(abs(on) - wide / 2. + ink.g, 0.))) / ink.r, 0., 1.)); return; }
  vec3 n = normalize(up); float light = .68 + .14 * n.y + .22 * max(0., dot(n, vec3(.37, .8, .47))); seen = vec4(min(ink.rgb * light, 1.) * ink.a, ink.a); }"""
    }
}
