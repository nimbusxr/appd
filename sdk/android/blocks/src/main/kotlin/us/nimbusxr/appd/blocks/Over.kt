package us.nimbusxr.appd.blocks

import android.app.Activity
import android.content.Context
import android.content.ContextWrapper
import android.view.WindowInsetsController
import android.view.WindowManager
import androidx.compose.animation.core.Animatable
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.statusBars
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.FirstBaseline
import androidx.compose.ui.layout.LayoutCoordinates
import androidx.compose.ui.layout.layout
import androidx.compose.ui.layout.positionInWindow
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.semantics.paneTitle
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.Dialog
import androidx.compose.ui.window.DialogProperties
import androidx.compose.ui.window.DialogWindowProvider
import androidx.compose.ui.zIndex
import us.nimbusxr.appd.get
import us.nimbusxr.appd.isNull
import kotlin.math.max
import kotlin.math.min

/**
 * What lies over the whole screen: a sheet, a question. It takes no room where it is said, and what is behind it is out of reach.
 * `there`: whether it is to be there. It goes when its `show` says so, and never by itself.
 */
@Composable
internal fun Over(block: Block, within: Within, around: Around, there: Boolean) {
    // It comes and goes in as long as its block says.
    val seen = remember { Animatable(if (block.motion == null && there) 1f else 0f) }
    LaunchedEffect(there) { seen.animateTo(if (there) 1f else 0f, around.motion(block.motion)) }
    if (!there && seen.value == 0f) return
    val stage = around.stage; val app = LocalContext.current.activity
    var up by remember { mutableStateOf(false) }
    if (!up && stage.asked) return
    SideEffect { up = true }
    val close by rememberUpdatedState { Block.does(block.it["close"]).let { if (!it.isNull) stage.press(it) } }
    Dialog({ close() }, DialogProperties(dismissOnClickOutside = false, usePlatformDefaultWidth = false, decorFitsSystemWindows = false)) {
        val window = (LocalView.current.parent as? DialogWindowProvider)?.window; val focus = LocalFocusManager.current
        SideEffect {
            window ?: return@SideEffect
            // How dark it is behind it, and how it comes, is its component's to say.
            window.clearFlags(WindowManager.LayoutParams.FLAG_DIM_BEHIND); window.setWindowAnimations(0)
            window.setLayout(WindowManager.LayoutParams.MATCH_PARENT, WindowManager.LayoutParams.MATCH_PARENT)
            // It reaches under the clock and to the edges, where a dialog of the system has bars of its own.
            window.addFlags(WindowManager.LayoutParams.FLAG_DRAWS_SYSTEM_BAR_BACKGROUNDS)
            @Suppress("DEPRECATION") window.apply { statusBarColor = 0; navigationBarColor = 0 }; window.isNavigationBarContrastEnforced = false
            window.attributes = window.attributes.apply { layoutInDisplayCutoutMode = WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_ALWAYS }
            // The clock itself stays as it was.
            app?.window?.insetsController?.systemBarsAppearance?.let { window.insetsController?.setSystemBarsAppearance(it, Bars) }
        }
        DisposableEffect(focus) { val before = stage.focusOver; stage.focusOver = { focus.clearFocus() }; onDispose { stage.focusOver = before } }
        val style = around.style(block, within); val letters = within.letters.with(style, stage.theme)
        Box(Modifier.fillMaxSize().graphicsLayer { alpha = seen.value }.semantics { paneTitle = block.label }) {
            // Beside all that is in it: what only darkens the screen is no more than that.
            Box(Modifier.fillMaxSize().pointerInput(Unit) { detectTapGestures { close() } })
            Arrange(Rule.Layers, style, Modifier.fillMaxSize(), letters.align) {
                for (one in block.children) key(one.id) {
                    val said = around.style(one, within); val inner = Within(letters, over = true, glued = true, rim = Rim(top = true, bottom = true))
                    // What stands in the middle is in the middle of what is free.
                    if ((said.alignSelf ?: style.alignItems) != "center") BlockView(one, inner.handing(Kind.Layers, style, one, first = true, last = true), around)
                    else Box(Modifier.then(Placing(Spot(said, sized = false))).windowInsetsPadding(WindowInsets.safeDrawing), propagateMinConstraints = true) { BlockView(one, inner.copy(rim = Rim.None), around) }
                }
            }
        }
    }
}
private const val Bars = WindowInsetsController.APPEARANCE_LIGHT_STATUS_BARS or WindowInsetsController.APPEARANCE_LIGHT_NAVIGATION_BARS
private val Context.activity: Activity? get() = generateSequence(this) { (it as? ContextWrapper)?.baseContext }.firstNotNullOfOrNull { it as? Activity }

/** Stays at the upper edge of what is scrolled, so far from it, as long as what it is in is in sight. */
@Composable
internal fun Modifier.sticks(top: Double): Modifier {
    // The page may reach under the clock: what stays, stays below that.
    val bar = WindowInsets.statusBars.getTop(LocalDensity.current)
    return zIndex(1f).layout { block, room ->
        val it = block.measure(room)
        // Its place among the others is where it was said, and where its letters stand too: it is only seen elsewhere. (Were it placed there, what
        // it is in would be measured anew each time, for it goes by where the letters stand, and place it anew, without an end.)
        layout(it.width, it.height, mapOf(FirstBaseline to it[FirstBaseline])) {
            // (Asked for here, this is done again whenever something around it is scrolled.)
            val here = coordinates?.takeIf { it.isAttached }; val by = if (here == null) 0 else down(here, top.dp.roundToPx(), bar)
            it.placeWithLayer(0, 0) { translationY = by.toFloat() }
        }
    }
}
/** By how much: the edge is that of the page, which is the first that is smaller than what is in it. */
internal fun down(here: LayoutCoordinates, top: Int, bar: Int): Int {
    val around = generateSequence(here.parentLayoutCoordinates) { it.parentLayoutCoordinates }.firstOrNull { it.size.height > here.size.height } ?: return 0
    var inner = here; var page = here.parentCoordinates
    while (page != null && page.size.height >= inner.size.height) { inner = page; page = page.parentCoordinates }
    val edge = max(page?.positionInWindow()?.y?.toInt() ?: 0, bar); val y = here.positionInWindow().y.toInt()
    return min(max(0, edge + top - y), max(0, around.size.height - here.size.height - around.localPositionOf(here).y.toInt()))
}
