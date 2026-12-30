package us.nimbusxr.appd.ui

import android.Manifest.permission.ACCESS_COARSE_LOCATION
import android.Manifest.permission.ACCESS_FINE_LOCATION
import android.content.Intent
import android.content.res.Configuration
import android.net.Uri
import android.view.WindowInsetsController.APPEARANCE_LIGHT_NAVIGATION_BARS
import android.view.WindowInsetsController.APPEARANCE_LIGHT_STATUS_BARS
import androidx.activity.ComponentActivity
import androidx.activity.compose.BackHandler
import androidx.activity.compose.LocalActivity
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts.RequestMultiplePermissions
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutVertically
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.Text
import androidx.compose.runtime.*
import androidx.compose.runtime.retain.retain
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.luminance
import androidx.compose.ui.graphics.PathEffect
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.LayoutCoordinates
import androidx.compose.ui.layout.LayoutModifier
import androidx.compose.ui.layout.Measurable
import androidx.compose.ui.layout.MeasureScope
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.max
import androidx.compose.ui.unit.min
import androidx.compose.ui.unit.sp
import androidx.core.util.Consumer
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.window.layout.FoldingFeature
import androidx.window.layout.WindowInfoTracker
import us.nimbusxr.appd.AppdApp
import us.nimbusxr.appd.Link
import us.nimbusxr.appd.Notice
import us.nimbusxr.appd.Panel
import us.nimbusxr.appd.Place
import us.nimbusxr.appd.Screen
import us.nimbusxr.appd.Way
import us.nimbusxr.appd.blocks.LocalStanding
import us.nimbusxr.appd.blocks.Standing
import us.nimbusxr.appd.has
import kotlin.math.abs
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.map
import kotlinx.serialization.json.JsonElement

/**
 * An application's screens, as this device shows them; and where to type an address, while nothing has said which application.
 * The places somebody went to are the app's own: none is where the application was opened.
 *
 *     var places by rememberSaveable { mutableStateOf(emptyList<Place>()) }
 *     Page(app, places, { places = it })
 *
 * `light`: it is light, however the device is set.
 */
@Composable
fun Page(app: AppdApp, places: List<Place>, onPlaces: (List<Place>) -> Unit, design: Design = remember { Design() }, light: Boolean = true) {
    val view by app.view.collectAsStateWithLifecycle()
    val activity = LocalActivity.current as? ComponentActivity
    val forms = rememberForms(view); val over = retain(view.opened, view.who) { Over() }
    val stack by rememberUpdatedState(Stack(app, view, places, onPlaces))
    val open = remember(app) { { place: Place? -> if (place != null) stack.open(place) } }

    // The link this app was opened with, once; and those that come while it is open.
    var begun by rememberSaveable { mutableStateOf(false) }
    DisposableEffect(activity) {
        val follow = { link: Uri ->
            val before = app.view.value.opened; val place = app.open(link)
            if (place != null) { if (app.view.value.opened == before) stack.open(place) else stack.start() }
        }
        if (!begun) { begun = true; activity?.intent?.data?.let(follow) }
        val more = Consumer<Intent> { it.data?.let(follow) }
        activity?.addOnNewIntentListener(more)
        onDispose { activity?.removeOnNewIntentListener(more) }
    }
    DisposableEffect(app) {
        app.onGo = open
        onDispose { if (app.onGo === open) app.onGo = null }
    }
    BackHandler(stack.deep) { stack.back() }
    LaunchedEffect(view.who) { forms.whose(view.who) }

    val ask = rememberLauncherForActivityResult(RequestMultiplePermissions()) { app.placed() }
    LaunchedEffect(view.wantsPlace) { if (view.wantsPlace) ask.launch(arrayOf(ACCESS_FINE_LOCATION, ACCESS_COARSE_LOCATION)) }

    // (The building blocks in it go by what the device is set to: here that is what this page is.)
    val set = LocalConfiguration.current; val here = remember(set, light) { if (light) Configuration(set).apply { uiMode = uiMode and Configuration.UI_MODE_NIGHT_MASK.inv() or Configuration.UI_MODE_NIGHT_NO } else set }
    Look.theme = remember(view.shell.accent, view.shell.theme) { Look.theme(view.shell) }
    Look.dark = here.uiMode and Configuration.UI_MODE_NIGHT_MASK == Configuration.UI_MODE_NIGHT_YES
    CompositionLocalProvider(
        LocalConfiguration provides here, LocalContentColor provides Look.ink, LocalApp provides app, LocalOpenPlace provides open, LocalForms provides forms, LocalOver provides over, LocalDesign provides design,
        LocalAccent provides Look.of("accent"), LocalMedia provides view.shell.media,
    ) {
        if (view.address == null) Welcome(view.notice) { if (app.open(it) != null) stack.start() } else Shown(stack, view, activity)
    }
}

/** Where the screen folds, while it is partly open: two pages, as an open book's. */
internal data class Fold(val from: Dp, val to: Dp) { val gutter get() = to - from }
/** The room of what runs the width of the screen, and where it folds; nothing for what is in a column of it. */
internal data class Room(val width: Dp, val fold: Fold?)
internal val LocalRoom = compositionLocalOf<Room?> { null }

/**
 * A shell's screen: the brand and the ways in, and the panels in their slots. A narrow device has the
 * ways in along the bottom and one column; a wide one (a phone unfolded, a tablet) has them at the top
 * and `side` beside `main`. Partly open, `main` and `side` have a page each, and nothing to read is
 * over the fold.
 */
@Composable
private fun Shown(stack: Stack, view: AppdApp.View, activity: ComponentActivity?) {
    val words = LocalDesign.current.words
    val density = LocalDensity.current
    val here = stack.screen; val next by key(here) { here.view.collectAsStateWithLifecycle() }
    // The last screen that there was something of: it is drawn until the next one is there. What somebody else was shown is not.
    var last by remember(view.opened, view.who) { mutableStateOf<Pair<Screen, Screen.View>?>(null) }
    SideEffect { if (next.state != Screen.State.Opening) last = here to next }
    val (drawn, screen) = last?.takeIf { next.state == Screen.State.Opening } ?: (here to next); val panels = screen.panels
    var made by rememberSaveable { mutableStateOf(false) }
    val fold by remember(activity) { activity?.let { WindowInfoTracker.getOrCreate(it).windowLayoutInfo(it) }?.map { it.displayFeatures.filterIsInstance<FoldingFeature>().firstOrNull { fold -> fold.isSeparating && fold.orientation == FoldingFeature.Orientation.VERTICAL } } ?: kotlinx.coroutines.flow.flowOf(null) }.collectAsStateWithLifecycle(null)
    val announced = panels.any { it.slot == "announce" }
    val bar = if (announced) Look.ink else Look.paper; val under = Look.paper
    SideEffect {
        val bars = (if (bar.luminance() > 0.5f) APPEARANCE_LIGHT_STATUS_BARS else 0) or if (under.luminance() > 0.5f) APPEARANCE_LIGHT_NAVIGATION_BARS else 0
        activity?.window?.insetsController?.setSystemBarsAppearance(bars, APPEARANCE_LIGHT_STATUS_BARS or APPEARANCE_LIGHT_NAVIGATION_BARS)
    }

    // What the phone itself calls this screen, as a browser has it on a tab: TalkBack says it.
    LaunchedEffect(activity, screen.title, view.shell.brand) { activity?.title = listOf(screen.title, view.shell.brand).filter { it.isNotEmpty() }.joinToString(" · ") }

    BoxWithConstraints(Modifier.fillMaxSize().background(Look.paper)) {
        val width = maxWidth; val wide = width >= 700.dp; val margin = if (wide) 24.dp else 16.dp
        val room = Room(width, fold?.bounds?.let { with(density) { Fold(it.left.toDp(), it.right.toDp()) } })
        // There is nothing on the screen itself, whatever is around it.
        val bare = panels.none { it.slot !in setOf("announce", "strip", "foot") }
        val scroll = rememberScrollState()
        LaunchedEffect(here) { scroll.scrollTo(0) }
        val stays = remember(scroll) { Stays { scroll.dispatchRawDelta(it) } }
        val said = view.link.said(words)
        val slot: @Composable (String) -> Unit = { Slot(it, panels, margin, room) }
        val way: @Composable (Way, Boolean, Modifier) -> Unit = { it, stacked, modifier -> WayButton(it, it.holds(stack.screen.place), stacked, modifier) { stack.open(it.to) } }
        CompositionLocalProvider(LocalWide provides wide, LocalRoom provides room, LocalMade provides made, LocalHere provides here.place, LocalStays provides stays) {
            Column(Modifier.fillMaxSize().imePadding()) {
                Box(Modifier.fillMaxWidth().background(bar).statusBarsPadding()) { slot("announce") }
                Top(stack, view, wide, margin) { view.ways.forEach { way(it, false, Modifier) } }
                slot("strip")
                Rule()
                val ways = !wide && view.ways.isNotEmpty() && !WindowInsets.isImeVisible
                Box(Modifier.weight(1f).fillMaxWidth()) {
                    var foot by remember { mutableIntStateOf(0) }
                    // (It is laid out once more for others, though it is as tall as before: a row may have come at the top of a list, and one gone at its end.)
                    val anew = remember(panels) { Anew() }
                    SideEffect { stays.looks(panels, scroll.value, drawn) }
                    Column(Modifier.fillMaxSize().verticalScroll(scroll).onGloballyPositioned { stays.placed(it, scroll.value, scroll.viewportSize, drawn) }.then(anew)) {
                        slot("hero")
                        Columns(panels, wide, margin, room, screen.gap)
                        slot("wide")
                        when {
                            screen.state == Screen.State.Away && bare -> Said(words.away, "")
                            screen.state == Screen.State.Opening -> Opening()
                            screen.state == Screen.State.Missing -> Said(words.missing, words.missingMore)
                            bare -> Text(words.nothing, Modifier.padding(24.dp), Look.soft, style = Look.body)
                        }
                        if (view.shell.brand.isNotEmpty()) Bottom(view, margin, made, { made = !made }) { slot("foot") }
                        if (wide || view.ways.isEmpty()) Spacer(Modifier.navigationBarsPadding())
                        // (It goes on under what is said of the connection, and can be scrolled as much further.)
                        if (said != null) Spacer(Modifier.height(with(density) { foot.toDp() }))
                    }
                    Connection(said, view.link.down, margin, Modifier.align(Alignment.BottomCenter).onSizeChanged { foot = it.height }, if (ways) Modifier else Modifier.navigationBarsPadding())
                }
                if (ways) {
                    Rule()
                    Row(Modifier.fillMaxWidth().navigationBarsPadding().padding(top = 6.dp, bottom = 4.dp)) { view.ways.forEach { way(it, true, Modifier.weight(1f)) } }
                }
            }
            // It stands above the keyboard, which comes back when the question for the owner is gone.
            // (For somebody else it is another one: what is said to the one before does not fade in front of them.)
            key(view.who) { Toast(view.notice, Modifier.align(if (room.fold == null) Alignment.BottomCenter else Alignment.BottomEnd).imePadding().navigationBarsPadding().padding(bottom = (if (wide) 28.dp else 72.dp) + if (said == null) 0.dp else 36.dp).widthIn(max = room.fold?.let { width - it.to } ?: 560.dp)) }
        }
    }
    val over = LocalOver.current
    over.scanning?.let { ScanSheet(it) { over.scanning = null } }
    over.showing?.takeIf { over.slips == view.slips }?.let { ShowSheet(it, view.notice) { over.showing = null } }
}

/**
 * What somebody looks at stays where it is on the glass when a panel comes late, or goes, and when a row comes at the top of the list that they read: the page is
 * scrolled by as much. Of what is in view what is under the new panel keeps its place, and what is above it makes room, for the button that somebody is about
 * to press is further down than what they have read. At its top a page stays as it is.
 */
private class Stays(val scrolls: (Float) -> Unit) {
    val panels = mutableMapOf<String, LayoutCoordinates>()
    val standing = mutableMapOf<String, Standing>()
    private var screen: Screen? = null; private var places = emptyMap<String, Rect>()
    private var said: List<Panel>? = null; private var anew = false

    /** Others are about to be laid out: where the rows stand in the panels that go on above what is in view is noted before. */
    fun looks(now: List<Panel>, top: Int, here: Screen) {
        if (now === said) return
        said = now; anew = top > 0 && here == screen
        if (anew) for ((name, at) in places) if (at.top < top && at.bottom > top) panels[name]?.takeIf { it.isAttached }?.let { standing[name]?.looks(it, top - at.top) }
    }
    fun placed(page: LayoutCoordinates, top: Int, height: Int, here: Screen) {
        val was = if (here == screen) places else emptyMap()
        val now = panels.filterValues { it.isAttached }.mapValues { page.localBoundingBoxOf(it.value, false) }
        screen = here; places = now
        if (top == 0 || (now == was && !anew)) return
        anew = false
        val seen = was.entries.filter { it.key in now && it.value.bottom > top && it.value.top < top + height }.sortedBy { it.value.top }
        val first = seen.firstOrNull() ?: return
        // What changed above all of that, and what came or went between two of them. (Where there are two columns, one would move for the other.)
        var by = now.getValue(first.key).top - first.value.top
        if (seen.distinctBy { it.value.left }.size == 1) seen.zipWithNext { above, under -> by += (now.getValue(under.key).top - now.getValue(above.key).bottom) - (under.value.top - above.value.bottom) }
        // And in a panel that goes on above what is in view, what came above that which somebody reads there.
        if (first.value.top < top) by += standing[first.key]?.moved(panels.getValue(first.key)) ?: 0f
        if (abs(by) >= 1) scrolls(by)
    }
}
private val LocalStays = staticCompositionLocalOf<Stays?> { null }
/** Another one of these has what it stands around laid out once more. */
private class Anew : LayoutModifier { override fun MeasureScope.measure(measurable: Measurable, constraints: Constraints) = measurable.measure(constraints).let { layout(it.width, it.height) { it.place(0, 0) } } }

@OptIn(ExperimentalLayoutApi::class)
private val WindowInsets.Companion.isImeVisible: Boolean @Composable get() = WindowInsets.ime.getBottom(LocalDensity.current) > 0

@Composable
internal fun Rule() = Box(Modifier.fillMaxWidth().height(1.dp).background(Look.line))

@Composable
private fun Said(title: String, more: String) = Column(Modifier.fillMaxWidth().padding(40.dp), Arrangement.spacedBy(8.dp), Alignment.CenterHorizontally) {
    Text(title, fontSize = 20.sp, fontWeight = FontWeight.Bold, textAlign = TextAlign.Center)
    if (more.isNotEmpty()) Text(more, color = Look.soft, textAlign = TextAlign.Center, style = Look.body)
}

// ---- the top: the brand, what the shell is being, the ways in -----------------------------------

@Composable
private fun Top(stack: Stack, view: AppdApp.View, wide: Boolean, margin: Dp, ways: @Composable () -> Unit) {
    Row(Modifier.fillMaxWidth().background(Look.paper).height(if (wide) 64.dp else 54.dp).padding(horizontal = margin), Arrangement.spacedBy(12.dp), Alignment.CenterVertically) {
        if (stack.deep) Box(Modifier.size(40.dp).clip(CircleShape).clickable(role = Role.Button) { stack.back() }.semantics { contentDescription = "Back" }, Alignment.Center) { Icon("back") }
        // (It is not known before the application answered for the first time.)
        if (view.shell.brand.isNotEmpty()) Row(Modifier.clickable(role = Role.Button) { stack.open(view.home) }.semantics { contentDescription = view.shell.brand }, Arrangement.spacedBy(9.dp), Alignment.CenterVertically) {
            Mark(LocalAccent.current, view.shell.brand, view.shell.mark)
            Text(view.shell.brand, Modifier.unsaid(), fontSize = 22.sp, fontWeight = FontWeight.Bold, letterSpacing = (-0.7).sp, maxLines = 1)
        }
        if (view.mode.isNotEmpty()) Text(view.mode, Modifier.weight(1f, false).background(Look.tone("good").first, CircleShape).padding(10.dp, 4.dp), Look.good, fontSize = 12.sp, fontWeight = FontWeight.SemiBold, maxLines = 1, overflow = TextOverflow.Ellipsis)
        Spacer(Modifier.weight(1f))
        if (wide) ways()
    }
}

/** What the device says about itself when it cannot reach the origin, or when something done while it could not was not applied afterwards. */
private fun Link.said(words: Words): String? = when {
    down && waiting == 0 -> words.offline
    down -> words.offlineWaiting(waiting)
    unapplied > 0 -> words.unapplied(unapplied)
    else -> null
}

/** It is at the foot of the page, and nothing moves for it: what somebody is about to press stays where it is, and is still pressed where this has just come over it. */
@Composable
private fun Connection(said: String?, down: Boolean, margin: Dp, modifier: Modifier, within: Modifier) {
    if (said == null) return
    val (ground, ink) = Look.tone(if (down) "warn" else "info")
    Row(modifier.justCame().fillMaxWidth().background(ground).then(within).padding(horizontal = margin, vertical = 8.dp), Arrangement.spacedBy(8.dp), Alignment.CenterVertically) {
        Icon(if (down) "cloud" else "alert", 16.dp, ink)
        Text(said, color = ink, fontWeight = FontWeight.Medium, style = Look.foot)
    }
}

/**
 * What has come over the page by itself lets a finger through at first: one that was on its way already is for what was there before.
 * Half a second is longer than a finger takes from where somebody looks to where they press.
 */
@Composable
private fun Modifier.justCame(): Modifier {
    var settled by remember { mutableStateOf(false) }
    LaunchedEffect(Unit) { delay(500); settled = true }
    // (What takes no touch at all is none that anything under it is covered by.)
    return if (settled) pointerInput(Unit) {} else this
}

/** One way in: its icon and label, a count when its component gives one, and whose it is. `here`: the one somebody came by. `stacked`: icon over label, as along the bottom of a phone. */
@Composable
private fun WayButton(way: Way, here: Boolean, stacked: Boolean, modifier: Modifier, open: () -> Unit) {
    val ink = if (here || !stacked) Look.ink else Look.soft
    val icon: @Composable () -> Unit = {
        Box(contentAlignment = Alignment.Center) {
            Icon(way.icon, if (stacked) 24.dp else 20.dp, ink)
            if (way.badge.isNotEmpty()) Text(way.badge, Modifier.align(Alignment.TopEnd).offset(11.dp, (-6).dp).background(Look.signal, CircleShape).padding(horizontal = 5.dp), Color.White, fontSize = 10.5.sp, fontWeight = FontWeight.Bold, lineHeight = 17.sp)
        }
    }
    Column(modifier.clip(RoundedCornerShape(20.dp)).clickable(role = Role.Button, onClick = open).clearAndSetSemantics { contentDescription = way.name; selected = here }.heightIn(min = 48.dp), Arrangement.Center, Alignment.CenterHorizontally) {
        if (stacked) {
            icon()
            Text(way.label, Modifier.padding(top = 3.dp), ink, fontSize = 11.sp, fontWeight = if (here) FontWeight.SemiBold else FontWeight.Medium, maxLines = 1, lineHeight = 14.sp)
        } else Row(Modifier.background(if (here) Look.wash else Color.Transparent, CircleShape).padding(12.dp, 8.dp), Arrangement.spacedBy(if (way.badge.isEmpty()) 7.dp else 15.dp), Alignment.CenterVertically) {
            icon()
            Text(way.label, color = ink, fontWeight = if (here) FontWeight.SemiBold else FontWeight.Medium, maxLines = 1, style = Look.sub)
        }
        if (LocalMade.current) Made(way.team.ifEmpty { way.from })
    }
}

/** Whose a part is, shown when someone asks what the screen is made of. */
@Composable
internal fun Made(words: String) = Text(words, Modifier.background(Look.tone("info").first, RoundedCornerShape(5.dp)).padding(7.dp, 3.dp), Look.made, fontSize = 10.5.sp, fontWeight = FontWeight.SemiBold, fontFamily = FontFamily.Monospace, maxLines = 1, overflow = TextOverflow.Ellipsis)

// ---- the slots ----------------------------------------------------------------------------------

@Composable
private fun Columns(all: List<Panel>, wide: Boolean, margin: Dp, room: Room, gap: Double?) {
    val main = all.filter { it.slot == "main" }; val side = all.filter { it.slot == "side" }
    if (main.isEmpty() && side.isEmpty()) return
    val stack: @Composable (List<Panel>, Modifier) -> Unit = { panels, modifier -> Column(modifier, Arrangement.spacedBy(26.dp)) { panels.forEach { key(it.id) { PanelView(it) } } } }
    // A screen that says how far its panels are apart has them in one column, and no card around each.
    val beside: @Composable (List<Panel>, Modifier) -> Unit = if (gap == null) stack else { panels, modifier -> Column(modifier, Arrangement.spacedBy(gap.dp)) { panels.forEach { key(it.id) { PanelView(it, cards = false) } } } }
    if (wide && main.isNotEmpty() && side.isNotEmpty()) CompositionLocalProvider(LocalRoom provides null) {
        Row(Modifier.fillMaxWidth().padding(horizontal = 24.dp).padding(top = 24.dp), Arrangement.spacedBy(room.fold?.gutter ?: 28.dp)) {
            stack(main, room.fold?.let { Modifier.width(it.from - 24.dp) } ?: Modifier.weight(1f))
            beside(side, if (room.fold != null) Modifier.weight(1f) else Modifier.width(min(max(room.width * 0.34f, 300.dp), 420.dp)))
        }
    } else Column(Modifier.fillMaxWidth().padding(horizontal = margin).padding(top = 18.dp), Arrangement.spacedBy(26.dp)) {
        if (main.isNotEmpty()) stack(main, Modifier)
        if (side.isNotEmpty()) beside(side, Modifier)
    }
}

@Composable
private fun Slot(name: String, panels: List<Panel>, margin: Dp, room: Room) {
    val mine = panels.filter { it.slot == name }
    if (mine.isEmpty()) return
    val wide = LocalWide.current
    val (modifier, between) = when (name) {
        "announce" -> Modifier.padding(start = margin, end = if (room.fold == null) margin else 0.dp).padding(vertical = 8.dp).then(room.fold?.let { Modifier.widthIn(max = it.from) } ?: Modifier.fillMaxWidth()) to 2.dp
        "strip" -> Modifier.fillMaxWidth().background(Look.paper) to 0.dp
        "hero" -> Modifier.fillMaxWidth().padding(horizontal = if (wide) 24.dp else 12.dp).padding(top = if (wide) 20.dp else 12.dp) to 14.dp
        else -> Modifier.fillMaxWidth().padding(horizontal = margin).padding(top = 30.dp) to 30.dp
    }
    Column(modifier, Arrangement.spacedBy(between)) {
        mine.forEach { panel ->
            // (A row of links of this library has the margin in it. One that a component drew is given it here.)
            val beside = if (name == "strip" && panel.pieces.any { it.has("blocks") }) margin else 0.dp
            key(panel.id) { Box(Modifier.padding(horizontal = beside)) { PanelView(panel) } }
        }
    }
}

/** A panel: its title where its slot has titles, whose it is when asked, and its pieces. `cards`: beside `main` each has a card of its own. */
@Composable
private fun PanelView(panel: Panel, cards: Boolean = true) {
    val design = LocalDesign.current; val wide = LocalWide.current; val room = LocalRoom.current; val made = LocalMade.current
    val plain = panel.slot in setOf("announce", "strip", "hero"); val announce = panel.slot == "announce"
    val boxed = cards && panel.slot == "side" && wide && !made
    val pieces: @Composable () -> Unit = {
        if (made) Made((if (panel.team.isEmpty()) "" else "${panel.team} team · ") + panel.from)
        if (panel.title.isNotEmpty() && !plain) Text(panel.title, Modifier.semantics { heading() }, fontSize = if (wide) 24.sp else 21.sp, lineHeight = 28.sp, fontWeight = FontWeight.Bold, letterSpacing = (-0.4).sp)
        if (panel.failed) Text(design.words.failed, color = Look.soft, style = Look.body)
        panel.pieces.forEachIndexed { at, piece ->
            // What is read along a line (a name and what it is) is on the first page of a screen partly
            // open, where it would run over the fold; pictures and cards have both.
            val page = room?.fold?.takeIf { !plain && design.spread.none(piece::has) }?.let { Modifier.widthIn(max = it.from - 24.dp) } ?: Modifier
            key(at) { Box(page) { PieceView(piece, panel) } }
        }
    }
    val stays = LocalStays.current; val standing = remember(stays, panel.id) { Standing() }
    DisposableEffect(stays, panel.id) { stays?.standing?.set(panel.id, standing); onDispose { stays?.panels?.remove(panel.id); stays?.standing?.remove(panel.id) } }
    val around = Modifier
        .onGloballyPositioned { stays?.panels?.set(panel.id, it) }
        .then(if (boxed) Modifier.background(Look.wash, RoundedCornerShape(16.dp)).padding(20.dp) else Modifier)
        .then(if (made) Modifier.drawBehind { drawRoundRect(Look.made.copy(alpha = 0.55f), cornerRadius = CornerRadius(10.dp.toPx()), style = Stroke(1.2.dp.toPx(), pathEffect = PathEffect.dashPathEffect(floatArrayOf(5.dp.toPx(), 4.dp.toPx())))) }.padding(8.dp) else Modifier)
        .fillMaxWidth()
    val held: @Composable () -> Unit = { CompositionLocalProvider(LocalStanding provides standing, content = pieces) }
    // What is announced is a line of its own where a line has room for it.
    val across = if (announce && room?.fold == null) Alignment.CenterHorizontally else Alignment.Start
    if (announce && wide && !made) Row(around, Arrangement.spacedBy(12.dp, across), Alignment.CenterVertically) { held() }
    else Column(around, Arrangement.spacedBy(if (plain) 6.dp else 14.dp), across) { held() }
}

// ---- the bottom: whose application it is, and what it is made of --------------------------------

@Composable
private fun Bottom(view: AppdApp.View, margin: Dp, made: Boolean, ask: () -> Unit, foot: @Composable () -> Unit) {
    Column(Modifier.fillMaxWidth().padding(top = 36.dp, bottom = 28.dp), Arrangement.spacedBy(14.dp)) {
        foot()
        Rule()
        Column(Modifier.padding(horizontal = margin)) {
            Text(listOf(view.shell.brand, view.shell.tagline).filter { it.isNotEmpty() }.joinToString("  "), color = Look.soft, style = Look.foot)
            if (view.link.ready && !view.link.down) Text(LocalDesign.current.words.ready, color = Look.soft, style = Look.foot)
            Words(if (made) "Hide what this is made of" else "Show what this is made of", press = ask)
        }
    }
}

/** A few words to press. */
@Composable
internal fun Words(label: String, name: String = label, color: Color = Look.ink, press: () -> Unit) =
    Box(Modifier.clickable(role = Role.Button, onClick = press).semantics { if (name != label) contentDescription = name }.padding(vertical = 10.dp)) { Text(label, Modifier.unsaid(name != label), color, fontWeight = FontWeight.Medium, textDecoration = TextDecoration.Underline, style = Look.foot) }

@Composable
private fun Toast(told: Notice?, modifier: Modifier) {
    val words = LocalDesign.current.words; val app = LocalApp.current
    val notice = told?.takeIf { words.of(it).isNotEmpty() }
    var last by remember { mutableStateOf(notice) }
    if (notice != null) last = notice
    // (That it takes a moment longer is so until it is answered.)
    LaunchedEffect(notice) { if (notice != null && notice.what != Notice.What.Waiting) { delay(if (notice.refused) 6000 else 4000); app.told() } }
    AnimatedVisibility(notice != null, modifier.padding(horizontal = 20.dp), slideInVertically { it } + fadeIn(), slideOutVertically { it } + fadeOut()) {
        last?.let { Text(words.of(it), Modifier.shadow(12.dp, RoundedCornerShape(24.dp)).background(if (it.refused) Look.signal else Look.ink, RoundedCornerShape(24.dp)).padding(18.dp, 11.dp).semantics { liveRegion = LiveRegionMode.Polite }, if (it.refused) Color.White else Look.paper, fontWeight = FontWeight.Medium, textAlign = TextAlign.Center, style = Look.sub) }
    }
}

/** What a screen shows before its first answer: nothing for a moment, so that a quick one does not flicker, then that it is on its way. */
@Composable
private fun Opening() {
    var shown by remember { mutableStateOf(false) }
    LaunchedEffect(Unit) { delay(250); shown = true }
    Column(Modifier.fillMaxWidth().height(320.dp), Arrangement.spacedBy(12.dp, Alignment.CenterVertically), Alignment.CenterHorizontally) {
        if (shown) { CircularProgressIndicator(color = LocalAccent.current); Text(LocalDesign.current.words.opening, color = Look.soft, style = Look.sub) }
    }
}

/** Asks which application to show, when no link said. */
@Composable
private fun Welcome(notice: Notice?, open: (String) -> Unit) {
    var address by rememberSaveable { mutableStateOf("") }
    Column(Modifier.fillMaxSize().background(Look.wash).safeDrawingPadding().padding(24.dp), Arrangement.spacedBy(12.dp)) {
        Text("Open an application", fontSize = 32.sp, lineHeight = 38.sp, fontWeight = FontWeight.Bold)
        Text("By its address, as a browser would.", color = Look.soft, style = Look.body)
        Typed(address, { address = it }, "Screen address", "address") { open(address) }
        Press("Open", "primary") { open(address) }
        notice?.let { Text(LocalDesign.current.words.of(it), color = Look.signal, style = Look.body) }
    }
}
