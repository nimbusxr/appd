package us.nimbusxr.appd.blocks

import androidx.compose.animation.core.AnimationState
import androidx.compose.animation.core.DecayAnimationSpec
import androidx.compose.animation.core.Spring
import androidx.compose.animation.core.animateTo
import androidx.compose.animation.core.calculateTargetValue
import androidx.compose.animation.core.spring
import androidx.compose.animation.splineBasedDecay
import androidx.compose.foundation.ScrollState
import androidx.compose.foundation.gestures.FlingBehavior
import androidx.compose.foundation.gestures.ScrollScope
import androidx.compose.foundation.gestures.animateScrollBy
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.gestures.awaitTouchSlopOrCancellation
import androidx.compose.foundation.gestures.scrollBy
import androidx.compose.foundation.relocation.BringIntoViewRequester
import androidx.compose.foundation.relocation.bringIntoViewRequester
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.input.pointer.AwaitPointerEventScope
import androidx.compose.ui.input.pointer.PointerInputChange
import androidx.compose.ui.input.pointer.changedToUp
import androidx.compose.ui.input.pointer.changedToUpIgnoreConsumed
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.input.pointer.util.VelocityTracker
import androidx.compose.ui.layout.LayoutCoordinates
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.layout.onPlaced
import androidx.compose.ui.layout.positionInParent
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.Velocity
import kotlinx.coroutines.launch
import kotlin.math.abs
import kotlin.math.roundToInt

/** Tells how far a finger drags the block. It stands behind what moves the block: the finger is asked for where the block is seen. */
@Composable
internal fun Modifier.dragged(block: Block, style: Style, motion: Motion): Modifier {
    val dense = LocalDensity.current; val grip = remember(motion) { Grip(motion) }
    SideEffect { grip.says(block.drag, style.padding, dense) }
    DisposableEffect(grip) { onDispose { grip.ends() } }
    return onPlaced { grip.here = it }.pointerInput(grip) { awaitEachGesture { with(grip) { follows() } } }
}

private class Grip(private val motion: Motion) {
    private var all = emptyList<Dragged>()
    private var padding = Edges.None
    private var dense = Density(1f)
    var here: LayoutCoordinates? = null

    fun says(all: List<Dragged>, padding: Edges, dense: Density) {
        for (one in this.all) if (all.none { it.name == one.name }) motion.ends(one.name)
        this.all = all; this.padding = padding; this.dense = dense
        for (one in all) motion.begins(one) { unit(one) }
    }
    fun ends() = all.forEach { motion.ends(it.name) }

    /** How many points one of its number is. Where it goes to the finger, the block's padding is beside the way. */
    private fun unit(says: Dragged): Double {
        if (!says.ofSize) return 1.0
        val size = here?.takeIf { it.isAttached }?.size ?: return 300.0
        val points = if (says.across) size.width / dense.density - (if (says.jump) padding.wide else 0.0) else size.height / dense.density - (if (says.jump) padding.tall else 0.0)
        return if (points > 0) points else 300.0
    }
    private fun under(says: Dragged, finger: Offset) = (if (says.across) finger.x / dense.density - padding.left else finger.y / dense.density - padding.top) / unit(says)
    /** Where it is on the screen: the block goes along with it, and is no measure. */
    private fun seen(finger: PointerInputChange) = here?.takeIf { it.isAttached }?.localToWindow(finger.position) ?: finger.position

    suspend fun AwaitPointerEventScope.follows() {
        val down = awaitFirstDown(requireUnconsumed = false); val from = seen(down)
        // What was on its way stays under it.
        val caught = all.map { motion.stops(it.name) }.any { it }
        // Something in it that scrolls or is dragged the same way hears of the finger first, and the page around it last.
        val taken = awaitTouchSlopOrCancellation(down.id) { change, _ ->
            val by = seen(change) - from; val across = abs(by.x) > abs(by.y)
            if (all.any { it.across == across }) change.consume()
        }
        if (taken == null) {
            // It went up without having moved: what goes to a finger goes there, and what was on its way goes on.
            val up = currentEvent.changes.firstOrNull { it.id == down.id }?.takeIf { it.changedToUp() }
            if (caught || (up != null && all.any { it.jump })) for (one in all) motion.rests(one, if (up != null && one.jump) one.within(under(one, up.position)) else null)
            return
        }
        // Without the way that it took to be sure, or what is dragged would jump by it.
        val start = seen(taken); val began = all.associate { it.name to motion.takes(it.name) }; val speeds = VelocityTracker(); var last = taken.uptimeMillis
        fun goes(change: PointerInputChange) {
            last = change.uptimeMillis; speeds.addPosition(last, seen(change))
            val by = (seen(change) - start) / dense.density
            for (one in all) motion.moves(one, if (one.jump) under(one, change.position) else (began[one.name] ?: 0.0) + (if (one.across) by.x else by.y) / unit(one))
        }
        goes(taken)
        while (true) {
            val change = awaitPointerEvent().changes.firstOrNull { it.id == down.id }
            // Taken from under the finger: by the device, or by somebody around it.
            if (change == null || change.isConsumed) return all.forEach { motion.rests(it, back = true) }
            if (change.changedToUpIgnoreConsumed()) {
                change.consume()
                // A finger that stays where it is says nothing any more: whoever holds still before they let go does not throw it.
                val speed = if (change.uptimeMillis - last > 40) Velocity.Zero else speeds.calculateVelocity()
                return all.forEach { motion.rests(it, speed = (if (it.across) speed.x else speed.y) / dense.density / 1000 / unit(it)) }
            }
            goes(change)
            change.consume()
        }
    }
}

/** Lets how far it is scrolled be a number under that name, and scrolls it there. In pages, of all there is to scroll, or in points. Where nothing is to scroll there is none of all. */
@Composable
internal fun Scrolled(name: String, state: ScrollState, pages: Boolean, ofAll: Boolean, stage: Stage) {
    val dense = LocalDensity.current.density; val scope = rememberCoroutineScope()
    DisposableEffect(name, state, pages, ofAll, dense) {
        // (Before it was laid out, there is no end to it.)
        fun all() = state.maxValue.takeIf { it != Int.MAX_VALUE } ?: 0
        fun unit() = if (ofAll) all().toDouble() else if (pages) state.viewportSize.coerceAtLeast(1).toDouble() else dense.toDouble()
        stage.entries.goesBy(name) { if (ofAll && all() == 0) null else state.value / unit() }
        stage.motion.begins(name) { to -> scope.launch { val px = (to * unit()).roundToInt(); if (stage.motion.still) state.scrollTo(px) else state.animateScrollTo(px) } }
        onDispose { stage.entries.goesBy(name, null); stage.motion.ends(name) }
    }
}

/** Tells how far the page was scrolled that this is in: that is the app's own, and it is asked for where it is smaller than what is in it. */
@Composable
internal fun Modifier.tellsTop(stage: Stage): Modifier {
    val asks = remember { BringIntoViewRequester() }; val scope = rememberCoroutineScope(); val dense = LocalDensity.current.density
    /** Where the panel begins in what is scrolled, and how much of that is seen at once. */
    val panel = remember { floatArrayOf(0f, 0f) }
    DisposableEffect(stage) {
        stage.motion.begins(Motion.TOP) { to -> scope.launch { val top = to.toFloat() * dense - panel[0]; asks.bringIntoView(Rect(0f, top, 1f, top + panel[1])) } }
        onDispose { stage.motion.ends(Motion.TOP) }
    }
    return bringIntoViewRequester(asks).onGloballyPositioned { here ->
        var inner = here; var page = here.parentCoordinates
        while (page != null && page.size.height >= inner.size.height) { inner = page; page = page.parentCoordinates }
        val top = if (page == null) 0f else -inner.positionInParent().y
        if (page != null) { panel[0] = inner.localPositionOf(here).y; panel[1] = page.size.height.toFloat() }
        stage.entries.put(Motion.TOP, (top / dense).toDouble())
    }
}

/** A scroll that stops at each comes to rest where one begins: at the one that is closest to where it would have run out. */
internal class Snaps(private val state: ScrollState, private val decay: DecayAnimationSpec<Float>, private val still: Boolean) : FlingBehavior {
    /** Where each of them begins. */
    var begins = emptyList<Int>()

    override suspend fun ScrollScope.performFling(initialVelocity: Float): Float {
        val to = nearest(begins, state.value + decay.calculateTargetValue(0f, initialVelocity), state.maxValue) ?: return initialVelocity
        val way = (to - state.value).toFloat(); var gone = 0f
        if (still) scrollBy(way) else AnimationState(0f, initialVelocity).animateTo(way, spring(stiffness = Spring.StiffnessMediumLow, visibilityThreshold = 0.5f)) { scrollBy(value - gone); gone = value }
        return 0f
    }
    companion object {
        /** Those that begin past the end are all reached there. */
        fun nearest(begins: List<Int>, wished: Float, last: Int) = begins.map { it.coerceAtMost(last) }.minByOrNull { abs(it - wished) }
    }
}
