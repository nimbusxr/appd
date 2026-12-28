package us.nimbusxr.appd.scene

import us.nimbusxr.appd.json
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import kotlin.math.PI
import kotlin.math.abs
import kotlin.math.cos
import kotlin.math.sin

/** Is an outline cut into triangles right, is a thing where it was said to be, and is what is pressed what one sees? */
class SolidsTest {
    private val corner = listOf(Flat(-6.0, -4.0), Flat(6.0, -4.0), Flat(6.0, 4.0), Flat(0.0, 4.0), Flat(0.0, 1.0), Flat(-6.0, 1.0))
    private fun made(said: String) = Solid.made(Said(plain(json(said))), Ink(0.0, 0.0, 0.0, 1.0))
    private fun near(a: At, b: At) = assertTrue("$a is not $b", (a - b).long < 1e-6)
    private fun covered(cuts: List<Flat>) = cuts.chunked(3).sumOf { abs(Mesh.area(it)) }

    @Test fun `an outline is covered once`() {
        assertEquals(78.0, covered(Mesh.cut(corner)), 1e-9)
        assertEquals(78.0, covered(Mesh.cut(corner.reversed())), 1e-9)
        for (n in 3 until 40) {
            val star = List(n) { val far = 0.2 + (it * 7919 % 13) / 13.0; val at = it * 2 * PI / n; Flat(cos(at) * far, sin(at) * far) }
            assertEquals(abs(Mesh.area(star)), covered(Mesh.cut(star)), 1e-9)
        }
        Mesh.cut(listOf(Flat(0.0, 0.0), Flat(1.0, 1.0), Flat(1.0, 0.0), Flat(0.0, 1.0)))
    }

    @Test fun `what is turned`() {
        // A number: around the upright axis, against the clock as seen from above. Three: z first, then x, and the upright axis last.
        near(At(0.0, 0.0, -2.0), made("""{ "box": { "size": [2, 1, 1] }, "rotate": 90 }""")!![0].sides.first)
        near(At(0.0, 0.0, 3.0), made("""{ "cylinder": { "radius": 1, "height": 3 }, "rotate": [0, 90, 90] }""")!![0].sides.second)
    }

    @Test fun `a line goes from point to point`() {
        val whole = made("""{ "line": { "points": [[0, 0, 0], [3, 0, 0], [3, 4, 0]], "width": 0.1 } }""")!!; val dashes = made("""{ "line": { "points": [[0, 0, 0], [3, 0, 0], [3, 4, 0]], "width": 0.1, "dash": 1 } }""")!!
        near(At(3.0, 0.0, 0.0), whole[0].sides.second); near(At(3.0, 2.0, 0.0), whole[2].at)
        assertEquals(5, dashes.size); near(At(2.0, 0.0, 0.0), dashes[1].at)
    }

    @Test fun `what is pressed is the outline itself`() {
        val floor = made("""{ "shape": { "points": [[-6, -4], [6, -4], [6, 4], [0, 4], [0, 1], [-6, 1]], "height": 0.2 }, "at": [10, 0, 0] }""")!![0]
        val down = { x: Double, z: Double -> floor.met(At(x, 5.0, z), At(0.0, -1.0, 0.0), floor.mesh.corners()) }
        assertEquals(4.9, down(13.0, 3.0)!!, 1e-6); assertNull(down(7.0, 3.0)); assertNull(down(17.0, 0.0))
    }

    @Test fun `what nobody knows is nothing`() {
        assertNull(made("""{ "model": { "source": "chair.glb" } }"""))
        assertEquals(0, made("""{ "shape": {} }""")!!.size); assertEquals(0, made("""{ "line": {} }""")!!.size)
        assertEquals(At.Zero, made("""{ "box": {}, "at": ["here"] }""")!![0].at)
    }
}
