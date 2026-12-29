package us.nimbusxr.appd.blocks

import android.icu.text.CompactDecimalFormat
import android.icu.text.DisplayContext
import android.icu.text.RelativeDateTimeFormatter
import android.icu.text.RelativeDateTimeFormatter.RelativeDateTimeUnit
import android.icu.util.ULocale
import android.text.format.DateFormat
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.foundation.IndicationNodeFactory
import androidx.compose.foundation.combinedClickable
import androidx.compose.foundation.hoverable
import androidx.compose.foundation.interaction.FocusInteraction
import androidx.compose.foundation.interaction.InteractionSource
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsHoveredAsState
import androidx.compose.foundation.interaction.collectIsPressedAsState
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.WindowInsetsSides
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.only
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicText
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.geometry.RoundRect
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.geometry.toRect
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.ClipOp
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Paint
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.drawscope.ContentDrawScope
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.clipPath
import androidx.compose.ui.graphics.drawscope.clipRect
import androidx.compose.ui.graphics.drawscope.drawIntoCanvas
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.shadow.Shadow
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.ParentDataModifier
import androidx.compose.ui.layout.layout
import androidx.compose.ui.layout.onPlaced
import androidx.compose.ui.node.DelegatableNode
import androidx.compose.ui.node.DrawModifierNode
import androidx.compose.ui.node.invalidateDraw
import androidx.compose.ui.platform.LocalGraphicsContext
import androidx.compose.ui.semantics.CustomAccessibilityAction
import androidx.compose.ui.semantics.ProgressBarRangeInfo
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.customActions
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.hideFromAccessibility
import androidx.compose.ui.semantics.isTraversalGroup
import androidx.compose.ui.semantics.progressBarRangeInfo
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.selectableGroup
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.setProgress
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.text.withStyle
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.DpOffset
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.offset
import androidx.compose.ui.zIndex
import us.nimbusxr.appd.get
import us.nimbusxr.appd.isNull
import us.nimbusxr.appd.isTrue
import us.nimbusxr.appd.list
import us.nimbusxr.appd.number
import us.nimbusxr.appd.text
import java.text.NumberFormat
import java.time.Instant
import java.time.LocalDate
import java.time.ZoneId
import java.time.format.DateTimeFormatter
import java.time.format.FormatStyle
import java.util.Currency
import java.util.Locale
import kotlin.math.PI
import kotlin.math.abs
import kotlin.math.cos
import kotlin.math.roundToInt
import kotlin.math.sin
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.serialization.json.JsonElement

/** Tells the block around it what it says of its place. */
internal data class Placing(val spot: Spot) : ParentDataModifier { override fun Density.modifyParentData(parentData: Any?) = spot }

/** One block: whether it is there, what can be done with it, and where it is among the others. */
@Composable
internal fun BlockView(block: Block, within: Within, around: Around) {
    val stage = around.stage
    if (block.kind == Kind.Unknown || (block.kind == Kind.Piece && block.json["piece"]["name"].text.let { it !in stage.pieces || it in stage.gone })) { block.fallback?.let { BlockView(it, within, around) }; return }
    if (block.show == null && block.explains == null && block.agreed == null && block.kind != Kind.Over) return Touched(block, within, around, Modifier)
    val there = (block.show == null || around.holds(block.show, block, within)) && (block.explains == null || stage.refusal(block.explains) != null) && (block.agreed == null || stage.panel?.handed(block.agreed)?.agrees != null)
    if (block.kind == Kind.Over) return Over(block, within, around, there)
    if (block.motion == null) { if (there) Touched(block, within, around, Modifier); return }
    // What stands around it hears of its place from what comes and goes, not from what is in that.
    AnimatedVisibility(there, Modifier.then(Placing(Spot(around.style(block, within), sized = false))), fadeIn(around.motion(block.motion)), fadeOut(around.motion(block.motion))) { Touched(block, within, around, Modifier) }
}

/** What can be done with it: what has a press is a button, with all that a button has on this device. */
@Composable
private fun Touched(block: Block, within: Within, around: Around, modifier: Modifier) {
    val stage = around.stage; val hovers = block.states.any { it.first.state == Condition.State.Hover }; val focuses = block.states.any { it.first.state == Condition.State.Focused }
    val presses = !block.press.isNull && block.name == null; val holds = !block.hold.isNull
    if (!presses && !holds && !hovers && !focuses) return Box(block, within, around, modifier, Modifier)
    val touch = remember { MutableInteractionSource() }
    var inner = if (hovers) within.copy(hovered = touch.collectIsHoveredAsState().value || within.hovered) else within
    var does: Modifier = if (hovers) Modifier.hoverable(touch) else Modifier
    if (focuses) { var focused by remember { mutableStateOf(false) }; inner = inner.copy(focused = focused); does = does.onFocusChanged { focused = it.hasFocus } }
    if (presses || holds) {
        val off = block.press["disabled"].isTrue
        if (presses) inner = inner.copy(pressed = touch.collectIsPressedAsState().value, disabled = off, sending = stage.isSending(block.press))
        // What it looks like while it is pressed is its component's to say. (Where the keys are is seen on every one.)
        does = does.combinedClickable(touch, Ring(stage.theme.color("accent", around.dark) ?: Color.Black, stage.theme.color("paper", around.dark) ?: Color.White, around.style(block, inner).radius.toFloat()), !off, role = if (block.role == "radio") Role.RadioButton else Role.Button, onLongClickLabel = block.hold["label"].text.ifEmpty { null }, onLongClick = if (holds) ({ stage.hold(block) }) else null) { if (presses) stage.press(block.press) }
        // (Of one of several it is said as well that it is not the chosen one.)
        val chosen = presses && stage.isChosen(block.press)
        if (chosen || block.role == "radio") does = does.semantics { selected = chosen }
    }
    Box(block, inner, around, modifier, does)
}

/** A line around the button that the keys of a keyboard are at, in two colours, to be seen on any ground. A finger leaves none. */
private data class Ring(val line: Color, val beside: Color, val radius: Float) : IndicationNodeFactory {
    override fun create(interactionSource: InteractionSource): DelegatableNode = Line(interactionSource, this)
    private class Line(val touch: InteractionSource, val ring: Ring) : Modifier.Node(), DrawModifierNode {
        private var there = false
        override fun onAttach() { coroutineScope.launch { touch.interactions.collect { if (it is FocusInteraction) { there = it is FocusInteraction.Focus; invalidateDraw() } } } }
        override fun ContentDrawScope.draw() {
            drawContent()
            if (there) for ((colour, at) in listOf(ring.line to 1.dp.toPx(), ring.beside to 3.dp.toPx()))
                drawRoundRect(colour, Offset(at, at), Size(size.width - 2 * at, size.height - 2 * at), CornerRadius((ring.radius.dp.toPx() - at).coerceAtLeast(0f)), Stroke(2.dp.toPx()))
        }
    }
}

/** How a block looks now, on its way from how it looked. */
private class Look(
    val opacity: Float, val scale: Float, val rotate: Float, val x: Float, val y: Float, val radius: Float, val background: Color, val border: Color, val fill: Color, val stroke: Color,
    val strokeWidth: Float, val from: Float, val to: Float, val style: Style, val letters: Color,
)
@Composable
private fun look(block: Block, style: Style, letters: Letters, around: Around): Look {
    fun Tint?.now() = this?.color(around) ?: Color.Transparent
    val from = block.it["from"].number?.toFloat() ?: 0f; val to = block.it["to"].number?.toFloat() ?: 1f
    if (block.motion == null) return Look(style.opacity.toFloat(), style.scale.toFloat(), style.rotate.toFloat(), style.translateX.toFloat(), style.translateY.toFloat(), style.radius.toFloat(), style.background.now(), style.borderColor.now(), style.fill.now(), style.stroke.now(), style.strokeWidth.toFloat(), from, to, style, letters.color.color(around))
    @Composable fun number(to: Double) = animateFloatAsState(to.toFloat(), around.motion(block.motion), label = "").value
    @Composable fun color(to: Color) = animateColorAsState(to, around.motion(block.motion), label = "").value
    // Its size too, where it says one.
    var sized = style
    for ((name, length) in listOf("width" to style.width, "height" to style.height)) if (length != null) { val now = number(length); if (now != length.toFloat()) sized = sized.with(name, now.toDouble()) }
    return Look(number(style.opacity), number(style.scale), number(style.rotate), number(style.translateX), number(style.translateY), number(style.radius), color(style.background.now()), color(style.borderColor.now()), color(style.fill.now()), color(style.stroke.now()), number(style.strokeWidth), number(from.toDouble()), number(to.toDouble()), sized, color(letters.color.color(around)))
}

/** The block itself: its box, what is in it, and how it looks. */
@Composable
private fun Box(block: Block, within: Within, around: Around, modifier: Modifier, does: Modifier) {
    val said = around.style(block, within); val letters = within.letters.with(said, around.stage.theme); val look = look(block, said, letters, around); val style = look.style
    val shape = RoundedCornerShape(look.radius.dp); val margin = style.margin
    var it = modifier.then(Placing(Spot(style, sized = block.kind == Kind.Path))); val glued = within.glued || block.sticky
    LocalStanding.current?.let { page -> if (block.isKeyed && !glued && within.scroll == null) it = it.onPlaced { here -> page.stands(block.mark, here) } }
    if (style.zIndex != 0.0) it = it.zIndex(style.zIndex.toFloat())
    if (block.sticky) it = it.sticks(style.top ?: 0.0)
    if (margin != Edges.None) it = it.margin(margin)
    it = it.moved(block, look, around.stage.motion, within.scroll)
    if (block.drag.isNotEmpty()) it = it.dragged(block, style, around.stage.motion)
    // Beside what lies over the screen one gets out of it, and not on it.
    val grounds = within.over && ((style.isGround && block.children.isNotEmpty()) || (block.kind != Kind.Row && block.kind != Kind.Column && block.kind != Kind.Layers))
    if (grounds) it = it.pointerInput(Unit) {}
    it = it.then(does).stops(block, within, around.stage.motion).then(block.heard(within.heard, within.named))
    val shadow = style.shadow; if (shadow != null) it = it.shadow(shadow, shape, look, around)
    if (style.clips || block.kind == Kind.Image || (block.kind == Kind.Piece && style.radius > 0)) it = it.clip(shape)
    if (style.background != null || style.gradient != null) it = it.drawBehind { ground(style.gradient, look, around) }
    if (style.borderWidth > 0) it = it.drawWithContent {
        drawContent()
        val line = style.borderWidth.dp.toPx(); val round = (look.radius.dp.toPx().coerceAtMost(size.minDimension / 2) - line / 2).coerceAtLeast(0f)
        drawRoundRect(look.border, Offset(line / 2, line / 2), Size(size.width - line, size.height - line), CornerRadius(round), Stroke(line))
    }
    // What the device keeps for itself at an edge is painted by whoever reaches it, and stays empty otherwise.
    val keeps = style.keeps(block.kind)
    if (keeps && within.rim != Rim.None) it = it.windowInsetsPadding(WindowInsets.safeDrawing.only(if (!within.rim.top) WindowInsetsSides.Bottom else if (!within.rim.bottom) WindowInsetsSides.Top else WindowInsetsSides.Vertical))
    val inner = within.copy(glued = glued, letters = letters, columns = null, over = within.over && !grounds, rim = if (keeps) Rim.None else within.rim, stops = if (block.isHeard) emptyList() else within.stops + block.stops, heard = within.heard || (block.isHeard && !block.isNamed), named = if (block.hasOthers) block.label.isNotEmpty() else within.named && !block.isHeard)
    Arrange(rule(block, within), if (block.kind == Kind.Scroll) style.bare else style, it, letters.align) { Content(block, style, look, letters, within.columns, inner, around) }
}

/** Room around it, or less than none: then it reaches over what is beside it. */
private fun Modifier.margin(edges: Edges) = layout { block, room ->
    val wide = edges.wide.dp.roundToPx(); val tall = edges.tall.dp.roundToPx(); val it = block.measure(room.offset(-wide, -tall))
    layout((it.width + wide).coerceAtLeast(0), (it.height + tall).coerceAtLeast(0)) { it.placeRelative(edges.left.dp.roundToPx(), edges.top.dp.roundToPx()) }
}

/**
 * How large it is, how turned, where it is moved to and how much of it is seen: as its style says, or as it goes along with a number.
 * That number is read where it is drawn, and so nothing but the drawing is done again while a finger is down.
 */
@Composable
private fun Modifier.moved(block: Block, look: Look, motion: Motion, scroll: Scrolling?): Modifier {
    var it = this
    val sight = scroll?.takeIf { block.follow.any { it.name == Motion.SIGHT } }?.let { remember(it) { Sight(it) } }
    if (sight != null) it = it.onPlaced { here -> sight.at = here }
    fun now(line: Follower) = if (sight != null && line.name == Motion.SIGHT && (!motion.still || line.word == Follower.Word.Opacity)) line.along(sight.now()) else motion.now(line)
    val lines = remember(block.follow, motion, sight) { block.follow.come(::now) }
    if (look.scale != 1f || look.rotate != 0f || look.x != 0f || look.y != 0f || block.follow.any { it.word != Follower.Word.Opacity }) it = it.graphicsLayer {
        var scale = look.scale; rotationZ = look.rotate; translationX = look.x.dp.toPx(); translationY = look.y.dp.toPx()
        for ((line, at) in lines) {
            val now = at.value.toFloat()
            when (line.word) {
                Follower.Word.TranslateX -> translationX = if (line.share) now * size.width else now.dp.toPx()
                Follower.Word.TranslateY -> translationY = if (line.share) now * size.height else now.dp.toPx()
                Follower.Word.Scale -> scale = now
                Follower.Word.Rotate -> rotationZ = now
                Follower.Word.Opacity -> {}
            }
        }
        scaleX = scale; scaleY = scale
    }
    val (_, faint) = lines.firstOrNull { (line) -> line.word == Follower.Word.Opacity } ?: return if (look.opacity == 1f) it else it.together(look.opacity <= 0f) { look.opacity }
    val gone by remember(faint) { derivedStateOf { faint.value <= 0 } }
    return it.together(gone) { faint.value.toFloat() }
}

/**
 * Seen through as one, with its shadow and with what reaches over its edge: a layer of Compose's own would cut that off. What nobody
 * sees is not there for a finger, nor for whoever hears the screen, and has its place all the same.
 */
private fun Modifier.together(gone: Boolean, opacity: () -> Float) = layout { block, room -> block.measure(room).let { layout(it.width, it.height) { if (!gone) it.place(0, 0) } } }.drawWithContent {
    val far = 64.dp.toPx(); val now = opacity()
    if (now >= 1f) return@drawWithContent drawContent()
    drawIntoCanvas { it.saveLayer(Rect(-far, -far, size.width + far, size.height + far), Paint().apply { alpha = now.coerceAtLeast(0f) }); drawContent(); it.restore() }
}

/** The stops that have a label are something to do for whoever does not drag. Where nothing is done at any of many, as along a chart, one goes from each to the next. */
internal val Block.stops get() = if (goesAlong != null) emptyList() else drag.flatMap { says -> says.stops.filter { it.label.isNotEmpty() }.map { says to it } }
private val Block.goesAlong get() = drag.firstOrNull { says -> says.stops.count { it.label.isNotEmpty() } > 2 && says.stops.all { it.press.isNull } }

/** Whoever hears the screen stands at it: at words, at a button, at what has a name, and not at the box around them. */
private val Block.isHeard get() = name == null && (kind == Kind.Text || label.isNotEmpty() || !press.isNull || !hold.isNull)
/** It has a name, and something in it can be pressed or typed: whoever hears the screen is told where they are, and gets at each of these. */
private val Block.isNamed get() = label.isNotEmpty() && press.isNull && hold.isNull && role != "image" && children.any { it.acts }

@Composable
private fun Modifier.stops(block: Block, within: Within, motion: Motion): Modifier {
    val along = block.goesAlong
    if (along != null) {
        val all = along.stops.filter { it.label.isNotEmpty() }; val now = along.nearest(motion.rests[along.name] ?: 0.0); val at = all.indexOf(now).coerceAtLeast(0)
        return clearAndSetSemantics {
            contentDescription = block.label; stateDescription = now?.label.orEmpty(); progressBarRangeInfo = ProgressBarRangeInfo(at.toFloat(), 0f..all.lastIndex.toFloat(), all.size - 2)
            setProgress { to -> all.getOrNull(to.roundToInt())?.let { motion.goes(along, it) } != null }
        }
    }
    val all = within.stops + block.stops
    if (all.isEmpty() || !block.isHeard) return this
    return semantics(mergeDescendants = block.kind == Kind.Text) { customActions = all.map { (says, stop) -> CustomAccessibilityAction(stop.label) { motion.goes(says, stop); true } } }
}

/** Around it and never in it, also where it has no ground of its own that would hide it. */
@Composable
private fun Modifier.shadow(said: Style.Shadow, shape: RoundedCornerShape, look: Look, around: Around): Modifier {
    val context = LocalGraphicsContext.current.shadowContext; val color = said.color?.color(around) ?: Color.Transparent
    val drawn = remember(context, said, shape, color) { context.createDropShadowPainter(shape, Shadow(said.blur.dp, color, offset = DpOffset(said.x.dp, said.y.dp))) }
    return drawBehind {
        if (look.background.alpha == 1f) return@drawBehind with(drawn) { draw(size) }
        val round = CornerRadius(look.radius.dp.toPx().coerceAtMost(size.minDimension / 2))
        clipPath(Path().apply { addRoundRect(RoundRect(size.toRect(), round)) }, ClipOp.Difference) { with(drawn) { draw(size) } }
    }
}

private fun rule(block: Block, within: Within): Rule = when (block.kind) {
    Kind.Row -> if (within.columns != null) Rule.Cells(within.columns, block.id) else Rule.Row
    Kind.Column -> if (block.isLong) Rule.One() else Rule.Column
    Kind.Layers -> Rule.Layers
    Kind.Grid -> if (block.isLong) Rule.One() else Rule.Grid(block.it)
    Kind.Path -> block.drawing!!.box.let { Rule.One(it.width.toDouble(), it.height.toDouble()) }
    else -> Rule.One()
}

/** Its colour, or from one colour to the next, as CSS has it: 0 is upwards, 90 to the right, and the first and the last colour are just in the corners. */
private fun DrawScope.ground(gradient: Style.Gradient?, look: Look, around: Around) {
    val round = CornerRadius(look.radius.dp.toPx().coerceAtMost(size.minDimension / 2))
    if (look.background != Color.Transparent) drawRoundRect(look.background, cornerRadius = round)
    if (gradient == null || gradient.colors.size < 2) return
    val turn = gradient.angle * PI / 180; val x = sin(turn); val y = -cos(turn); val half = (abs(size.width * x) + abs(size.height * y)) / 2
    val by = Offset((x * half).toFloat(), (y * half).toFloat())
    drawRoundRect(Brush.linearGradient(gradient.colors.map { it.color(around) }, center - by, center + by), cornerRadius = round)
}

/** What somebody hears who does not see it. */
internal fun Block.heard(inside: Boolean, named: Boolean = false): Modifier {
    val button = role == "button"
    if (named && !acts) return Modifier.clearAndSetSemantics {}
    return when (role) {
        "none" -> Modifier.clearAndSetSemantics { hideFromAccessibility() }
        "image" -> Modifier.clearAndSetSemantics { contentDescription = label; role = Role.Image }
        // On a button it is one of its words.
        "heading" -> if (inside) Modifier else Modifier.semantics(mergeDescendants = true) { heading(); if (label.isNotEmpty()) contentDescription = label }
        else -> when {
            // What a field is called is said where it is typed.
            label.isEmpty() || name != null -> if (button) Modifier.semantics { role = Role.Button } else Modifier
            // The words in it are kept back one by one (`named`): with all of them would go what else can be pressed there.
            hasOthers -> Modifier.semantics { contentDescription = label }
            isNamed -> Modifier.semantics { contentDescription = label; isTraversalGroup = true; if (offers) selectableGroup() }
            // It is heard by its name in place of what stands in it, a button too: what can be done with it stays (`does`, around this).
            children.isNotEmpty() || kind == Kind.Text -> Modifier.clearAndSetSemantics { contentDescription = label; if (button) role = Role.Button }
            else -> Modifier.semantics { contentDescription = label; if (button) role = Role.Button }
        }
    }
}

@Composable
private fun Content(block: Block, style: Style, look: Look, letters: Letters, columns: Columns?, inner: Within, around: Around) {
    @Composable fun Each() { for ((at, child) in block.children.withIndex()) key(child.id) { BlockView(child, inner.handing(block.kind, style, child, at == 0, at == block.children.lastIndex), around) } }
    when (block.kind) {
        Kind.Row -> {
            if (columns == null) Each()
            // A row of a table, without the cells that there is no room for.
            else for (at in columns.shown) block.children.getOrNull(at)?.let { cell -> key(at) { BlockView(cell, if (letters.align.isEmpty()) inner.copy(letters = letters.copy(align = columns.align[at])) else inner, around) } }
        }
        Kind.Column -> if (block.isLong) Many(block.children, style.gap, around.room) { BlockView(it, inner.copy(rim = Rim.None), around) } else Each()
        Kind.Grid -> if (block.isLong) Many(block.children, style.gap, around.room, Rule.Grid(block.it)) { BlockView(it, inner.copy(rim = Rim.None), around) } else Each()
        Kind.Layers -> Each()
        Kind.Table -> TableView(block, style, letters, inner, around)
        Kind.Scroll -> Scroll(block, style, around) { one, scroll -> BlockView(one, inner.copy(scroll = scroll), around) }
        Kind.Text -> Words(block.it, style, look, letters, around)
        Kind.Path -> androidx.compose.foundation.Canvas(Modifier) {
            val (path, larger) = block.drawing!!.fitted(block.it["fit"].text, size, look.from, look.to)
            // Its box is a window, as in SVG.
            clipRect {
                if (style.fill != null) drawPath(path, look.fill)
                if (style.stroke != null) drawPath(path, look.stroke, style = Stroke(look.strokeWidth * larger, cap = style.cap))
            }
        }
        Kind.Image -> Picture(block.it, around.stage.media)
        Kind.Input -> Typed(block, letters, around)
        Kind.Switch, Kind.Slider, Kind.Choice -> Chosen(block, letters, around)
        Kind.Piece -> block.json["piece"]["name"].text.let { name -> around.stage.pieces[name]?.invoke(Piece(name, block, inner, around)) }
        Kind.Over, Kind.Unknown -> {}
    }
}

/** Letters, in one way or in several. */
@Composable
private fun Words(it: JsonElement, style: Style, look: Look, letters: Letters, around: Around) {
    // "3 min ago" goes on counting, from minute to minute.
    val counted = (it["spans"].list + it).firstOrNull { it["format"].text == "relative" }?.get("time")?.number?.toLong()
    var now by remember { mutableLongStateOf(System.currentTimeMillis()) }
    if (counted != null) LaunchedEffect(counted) { while (true) { now = System.currentTimeMillis(); delay(60_000 - Math.floorMod(now - counted, 60_000L)) } }
    val text = if (it["spans"].isNull) AnnotatedString(words(it, around, now)) else buildAnnotatedString {
        for (span in it["spans"].list) {
            val own = Style.of(span["style"]); val ground = own.background?.color(around)
            withStyle(letters.with(own, around.stage.theme).style(around, own.decoration).toSpanStyle().let { if (ground != null) it.copy(background = ground) else it }) { append(words(span, around, now)) }
        }
    }
    val drawn = @Composable { BasicText(text, style = letters.style(around, style.decoration).copy(color = look.letters), maxLines = it["lines"].number?.toInt()?.coerceAtLeast(1) ?: Int.MAX_VALUE, overflow = TextOverflow.Ellipsis) }
    if (it["selectable"].isTrue) SelectionContainer { drawn() } else drawn()
}

private val Units = listOf(RelativeDateTimeUnit.YEAR to 31_557_600_000L, RelativeDateTimeUnit.MONTH to 2_629_800_000L, RelativeDateTimeUnit.DAY to 86_400_000L, RelativeDateTimeUnit.HOUR to 3_600_000L, RelativeDateTimeUnit.MINUTE to 60_000L)

/** A day is the same day everywhere: no time zone has a part in it. */
internal fun day(said: String): String = runCatching { DateTimeFormatter.ofLocalizedDate(FormatStyle.MEDIUM).format(LocalDate.parse(said)) }.getOrDefault("")

/** The day that `"format": "day"` writes, and whether with its year: only where that is not this year, which is the year where the reader is (the cases: sdk/schemas/days.json). */
internal fun briefly(it: JsonElement, now: Long, here: ZoneId): Pair<LocalDate, Boolean>? {
    fun day(at: Long) = Instant.ofEpochMilli(at).atZone(here).toLocalDate()
    val day = if (it["date"].isNull) it["time"].number?.let { time -> day(time.toLong()) } else runCatching { LocalDate.parse(it["date"].text) }.getOrNull()
    return day?.let { one -> one to (one.year != day(now).year) }
}

/** What is said, what somebody chose, why an input was refused; or a number or a time, as the person reads them. */
private fun words(it: JsonElement, around: Around, now: Long): String {
    val here = Locale.getDefault(); val short = it["format"].text == "compact"; val number = it["number"].number
    if (!it["\$value"].isNull) return around.stage.entries.value(it["\$value"].text).text
    if (!it["\$refusal"].isNull) return around.stage.refusal(it["\$refusal"].text).orEmpty()
    if (!it["\$agreed"].isNull) return around.stage.panel?.handed(it["\$agreed"].text)?.agrees.orEmpty()
    if (number != null) {
        val money = it["currency"].text.takeIf { it.isNotEmpty() }?.let { runCatching { Currency.getInstance(it) }.getOrNull() }
        if (short) return CompactDecimalFormat.getInstance(here, CompactDecimalFormat.CompactStyle.SHORT).format(number).let { if (money == null) it else money.getSymbol(here) + it }
        return if (money == null) NumberFormat.getInstance(here).format(number) else NumberFormat.getCurrencyInstance(here).apply { currency = money; minimumFractionDigits = money.defaultFractionDigits; maximumFractionDigits = money.defaultFractionDigits }.format(number)
    }
    if (it["format"].text == "day") briefly(it, now, ZoneId.systemDefault())?.let { (day, year) -> return DateTimeFormatter.ofPattern(DateFormat.getBestDateTimePattern(here, if (year) "yMMMd" else "MMMd"), here).format(day) }
    if (!it["date"].isNull) return day(it["date"].text)
    val time = it["time"].number?.toLong() ?: return it["value"].text
    val at = Instant.ofEpochMilli(time).atZone(ZoneId.systemDefault())
    return when (it["format"].text) {
        "time" -> DateTimeFormatter.ofLocalizedTime(FormatStyle.SHORT).format(at)
        "date" -> DateTimeFormatter.ofLocalizedDate(FormatStyle.MEDIUM).format(at)
        // In whole ones of the largest that fits, as on the web. Less than a minute is "now".
        "relative" -> (time - now).let { by ->
            val (unit, long) = Units.firstOrNull { abs(by) >= it.second } ?: (RelativeDateTimeUnit.SECOND to 60_000L)
            RelativeDateTimeFormatter.getInstance(ULocale.forLocale(here), null, RelativeDateTimeFormatter.Style.SHORT, DisplayContext.CAPITALIZATION_NONE).format((by / long).toDouble(), unit)
        }
        else -> DateTimeFormatter.ofLocalizedDateTime(FormatStyle.MEDIUM, FormatStyle.SHORT).format(at)
    }
}
