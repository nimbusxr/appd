package us.nimbusxr.appd.blocks

import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.layout.LayoutCoordinates

/**
 * Where the blocks of a panel stand that their component gave a name (`key`): for a page that keeps in place what somebody reads when more comes at the top of its
 * list. (A block with no name cannot be told from the others once it stands elsewhere.) The page provides one to each of its panels, with [LocalStanding].
 */
class Standing {
    private val drawn = mutableMapOf<Any, LayoutCoordinates>()
    private var stood = emptyMap<Any, Rect>(); private var from = 0f
    internal fun stands(mark: Any, at: LayoutCoordinates) { drawn[mark] = at }
    private fun now(panel: LayoutCoordinates): Map<Any, Rect> {
        drawn.values.removeAll { !it.isAttached }
        return drawn.mapValues { panel.localBoundingBoxOf(it.value, false) }
    }

    /** Others are about to be laid out in [panel]: where these stand is noted before. What is in view begins [edge] down in it. */
    fun looks(panel: LayoutCoordinates, edge: Float) { stood = now(panel); from = edge }
    /** By how much further down in [panel] that is now which somebody read there: it is said once. */
    fun moved(panel: LayoutCoordinates): Float {
        if (stood.isEmpty()) return 0f
        val now = now(panel); val was = stood.filterKeys { it in now }.entries.toList(); stood = emptyMap()
        val read = was.getOrNull(read(was.map { it.value }, from) ?: return 0f) ?: return 0f
        return now.getValue(read.key).top - read.value.top
    }
}
/** The [Standing] of the panel that this is in. */
val LocalStanding = staticCompositionLocalOf<Standing?> { null }

/** Which of these somebody reads: the first that does not begin above what is in view, or the innermost that goes on there. */
internal fun read(all: List<Rect>, edge: Float): Int? {
    fun Rect.holds(it: Rect) = this != it && left <= it.left && top <= it.top && right >= it.right && bottom >= it.bottom
    var found: Int? = null
    while (true) {
        // (Of two that begin beside each other it is the left one, and of two in the same place the outer one.)
        val next = all.indices.filter { at -> all[at].bottom > edge && all[at].height > 0 && at != found && found?.let { all[it].holds(all[at]) } != false }
            .minWithOrNull(compareBy({ all[it].top }, { all[it].left }, { -all[it].height }, { -all[it].width })) ?: return found
        if (all[next].top >= edge) return next
        found = next
    }
}

/** How much later that one comes now which was at [at], or the next that is still there. */
internal fun later(was: List<String>, now: List<String>, at: Int): Int {
    val there = now.withIndex().associate { it.value to it.index }
    for (i in at.coerceAtLeast(0)..<was.size) return (there[was[i]] ?: continue) - i
    return 0
}
