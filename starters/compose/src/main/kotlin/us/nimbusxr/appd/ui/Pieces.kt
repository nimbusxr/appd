package us.nimbusxr.appd.ui

import android.app.Activity
import androidx.activity.compose.LocalActivity
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsPressedAsState
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.Text
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.semantics.*
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.text.input.VisualTransformation
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import us.nimbusxr.appd.*
import us.nimbusxr.appd.blocks.Blocks
import us.nimbusxr.appd.blocks.Piece
import kotlinx.coroutines.launch
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive

private val Digits = TextStyle(fontFeatureSettings = "tnum")
private val Tight = RoundedCornerShape(12.dp)

/** One piece of a screen: the app's own way, if it has one. A piece nobody here knows is left out. */
@Composable
internal fun PieceView(piece: JsonElement, panel: Panel) {
    val design = LocalDesign.current
    val said = names(piece)
    val own = said.firstOrNull { it in design.components }
    val at = { name: String -> Drawn(piece[name], piece, panel) }
    when {
        own != null -> design.components.getValue(own)(at(own))
        "blocks" in said -> Drawing(piece["blocks"], panel)
        "text" in said -> Line(at("text"))
        "notice" in said -> Note(piece["notice"]["text"].text, piece["notice"]["tone"].text.ifEmpty { "info" })
        "banner" in said -> Banner(at("banner"))
        "cards" in said -> Cards(at("cards"))
        "gallery" in said -> Gallery(piece["gallery"]["pictures"].list)
        "bullets" in said -> Bullets(piece["bullets"].list)
        "items" in said -> Items(at("items"))
        "lines" in said -> Lines(at("lines"))
        "choice" in said -> Choice(at("choice"))
        "field" in said -> Field(at("field"))
        "action" in said -> ActionButton(piece["action"], panel, if (panel.slot == "side") "primary wide" else "primary")
        "links" in said -> Links(at("links"))
        "link" in said -> Link(at("link"))
        "table" in said -> Table(at("table"))
        "tag" in said -> Tag(piece["tag"]["text"].text, piece["tag"]["tone"].text)
        "steps" in said -> Steps(piece["steps"].list)
        "code" in said -> Code(piece["code"])
        "scan" in said -> LocalOver.current.let { over -> Press(piece["scan"]["label"].text, piece["scan"]["style"].text.ifEmpty { "primary" } + " wide", icon = "scan") { over.scanning = Scan(piece["scan"], panel) } }
        "present" in said -> Present(at("present"))
        "slip" in said -> Slip(at("slip"))
        "by" in said -> By(piece["by"].text)
        "empty" in said -> Empty(piece["empty"])
    }
}

/** What is drawn above, by name. */
private val Names = setOf("text", "notice", "banner", "cards", "gallery", "bullets", "items", "lines", "choice", "field", "action", "links", "link", "table", "tag", "steps", "code", "scan", "present", "slip", "by", "empty")

/**
 * What a component draws itself, in building blocks, among the components this library draws. A `piece` among the blocks is one of this
 * library's again, or one of the app's own.
 */
@Composable
private fun Drawing(blocks: JsonElement, panel: Panel) {
    val app = LocalApp.current; val design = LocalDesign.current; val here by rememberUpdatedState(panel)
    val shell = app.view.collectAsStateWithLifecycle().value.shell
    val theme = remember(shell.accent, shell.theme) { Look.theme(shell) }
    val pieces = remember(design) { (Names + design.components.keys).associateWith<String, @Composable (Piece) -> Unit> { name -> { PieceView(JsonObject(mapOf(name to it.says)), here) } } + design.pieces }
    Blocks(blocks, panel, app, theme = theme, pieces = pieces)
}

/** What a piece says it is, among what else it says. */
private fun names(piece: JsonElement) = (piece as? JsonObject)?.keys.orEmpty()

@Composable
private fun Line(at: Drawn) {
    val text = at.it.text
    if (at.panel.slot == "announce") return Text(text, color = Look.paper, textAlign = TextAlign.Center, style = Look.foot)
    when (at.piece["tone"].text) {
        "quiet" -> Text(text, color = Look.soft, style = Look.sub)
        "strong" -> Text(text, fontWeight = FontWeight.SemiBold, style = Look.body)
        "title" -> Text(text, Modifier.semantics { heading() }, fontSize = if (LocalWide.current) 34.sp else 27.sp, lineHeight = if (LocalWide.current) 40.sp else 33.sp, fontWeight = FontWeight.Bold, letterSpacing = (-0.8).sp)
        "eyebrow" -> Eyebrow(text, Look.soft)
        else -> Text(text, style = Look.body)
    }
}

@Composable
private fun Eyebrow(text: String, color: Color) = Text(text.uppercase(), Modifier.clearAndSetSemantics { contentDescription = text }, color, fontSize = 12.sp, fontWeight = FontWeight.SemiBold, letterSpacing = 1.1.sp)

@Composable
private fun Note(words: String, tone: String) {
    val (ground, ink) = Look.tone(tone)
    Text(words, Modifier.fillMaxWidth().background(ground, Tight).padding(14.dp, 11.dp), ink, fontWeight = FontWeight.Medium, style = Look.sub)
}

@Composable
private fun Bullets(facts: List<JsonElement>) = Column(verticalArrangement = Arrangement.spacedBy(7.dp)) {
    facts.forEach { fact -> Text(fact.text, Modifier.drawBehind { drawCircle(Look.faint, 2.2.dp.toPx(), Offset(2.2.dp.toPx(), 10.dp.toPx())) }.padding(start = 14.dp), style = Look.sub) }
}

/** Which component something in a panel is from, for whoever asks what the screen is made of. */
@Composable
private fun By(whose: String, modifier: Modifier = Modifier) {
    if (LocalMade.current && whose.isNotEmpty()) Text("from $whose", modifier, Look.made, fontSize = 10.5.sp, fontFamily = FontFamily.Monospace)
}

@Composable
private fun Lines(at: Drawn) = Column(verticalArrangement = Arrangement.spacedBy(9.dp)) {
    at.it.list.forEach { line ->
        val sum = line["strong"].isTrue; val value = line["value"].text
        if (sum) Rule()
        val style = if (sum) Look.body.copy(fontWeight = FontWeight.Bold) else Look.sub
        Row(Modifier.fillMaxWidth(), Arrangement.spacedBy(6.dp)) {
            Text(line["label"].text, Modifier.alignByBaseline(), style = style)
            Text(line["note"].text, Modifier.alignByBaseline().weight(1f), Look.soft, fontSize = 12.sp)
            By(line["by"].text, Modifier.alignByBaseline())
            Text(value, Modifier.alignByBaseline(), if (value.startsWith("-")) Look.good else Look.ink, style = style.merge(Digits))
        }
    }
}

/** Places to go, side by side: the departments under the brand. */
@Composable
private fun Links(at: Drawn) = Row(Modifier.horizontalScroll(rememberScrollState()).padding(horizontal = if (LocalWide.current) 24.dp else 16.dp), Arrangement.spacedBy(22.dp)) {
    at.it.list.forEach { link ->
        val here = link["to"].place == LocalHere.current; val open = LocalOpenPlace.current
        Text(link["label"].text, Modifier.clickable(role = Role.Button) { open(link["to"].place) }.semantics { selected = here }.drawBehind { if (here) drawRect(Look.ink, Offset(0f, size.height - 2.dp.toPx()), Size(size.width, 2.dp.toPx())) }.padding(top = 6.dp, bottom = 9.dp), if (here) Look.ink else Look.soft, fontWeight = if (here) FontWeight.SemiBold else FontWeight.Normal, style = Look.sub)
    }
}

@Composable
private fun Link(at: Drawn) {
    val label = at.it["label"].text; val open = LocalOpenPlace.current; val go = { open(at.it["to"].place) }
    when {
        at.it["style"].text == "button" -> Press(label, "primary wide", press = go)
        at.panel.slot == "announce" -> Text(label, Modifier.clickable(role = Role.Button, onClick = go), Look.paper, fontWeight = FontWeight.Medium, textDecoration = TextDecoration.Underline, style = Look.foot)
        else -> Row(Modifier.clickable(role = Role.Button, onClick = go).padding(vertical = 8.dp), Arrangement.spacedBy(5.dp), Alignment.CenterVertically) { Text(label, fontWeight = FontWeight.SemiBold, style = Look.sub); Icon("next", 16.dp) }
    }
}

@Composable
private fun Steps(all: List<JsonElement>) = Column {
    all.forEachIndexed { at, step ->
        val state = step["state"].text; val done = state == "done"; val last = at == all.lastIndex
        val ring = if (state == "next" || state.isEmpty()) Look.line else Look.good
        Column(
            Modifier.fillMaxWidth().drawBehind {
                val x = 7.dp.toPx(); val y = 11.dp.toPx()
                if (!last) drawLine(if (done) Look.good else Look.line, Offset(x, y), Offset(x, size.height + y), 2.dp.toPx())
                drawCircle(ring, x, Offset(x, y)); if (!done) drawCircle(Look.paper, x - 2.dp.toPx(), Offset(x, y))
            }.padding(start = 26.dp, bottom = if (last) 0.dp else 20.dp),
        ) {
            Text(step["label"].text, color = if (state == "next") Look.faint else Look.ink, fontWeight = FontWeight.SemiBold, style = Look.sub)
            if (step["note"].text.isNotEmpty()) Text(step["note"].text, color = if (state == "next") Look.faint else Look.soft, style = Look.foot)
        }
    }
}

@Composable
private fun Empty(it: JsonElement) = Column(Modifier.fillMaxWidth().padding(vertical = 34.dp), Arrangement.spacedBy(8.dp), Alignment.CenterHorizontally) {
    Icon(it["icon"].text.ifEmpty { "box" }, 34.dp, Look.faint)
    Text(it["title"].text, fontWeight = FontWeight.SemiBold, textAlign = TextAlign.Center, style = Look.body)
    if (it["text"].text.isNotEmpty()) Text(it["text"].text, color = Look.soft, textAlign = TextAlign.Center, style = Look.sub)
}

@Composable
internal fun Tag(text: String, tone: String) {
    val (ground, ink) = Look.tone(tone)
    Text(text, Modifier.background(ground, CircleShape).padding(9.dp, 4.dp), ink, fontSize = 12.sp, fontWeight = FontWeight.SemiBold, maxLines = 1, lineHeight = 15.sp)
}

// ---- pictures with something to say ---------------------------------------------------------------

/** What is on: a picture with a few words over it, and somewhere to go. */
@Composable
private fun Banner(at: Drawn) {
    val it = at.it; val wide = LocalWide.current; val room = LocalRoom.current; val open = LocalOpenPlace.current
    val tone = it["tone"].text; val slim = it["slim"].isTrue; val to = it["to"].place; val brand = tone == "brand" || tone.isEmpty()
    val ground = if (tone == "loud") Look.signal else Look.ink
    val size = when { slim -> 20; tone == "loud" -> if (wide) 40 else 30; else -> if (wide) 36 else 27 }
    val inside = if (slim) 16.dp else if (wide) 34.dp else 22.dp
    Box(Modifier.fillMaxWidth().clip(RoundedCornerShape(if (slim) 14.dp else 20.dp)).background(ground).clickable(remember { MutableInteractionSource() }, null, to != null) { open(to) }, if (slim) Alignment.CenterStart else Alignment.BottomStart) {
        if (!it["picture"].isNull) {
            Shot(it["picture"], Modifier.matchParentSize(), large = true, quiet = true)
            val shade = listOf(ground.copy(alpha = if (brand) 0.78f else 0.94f), ground.copy(alpha = if (brand) 0.05f else 0.35f))
            Box(Modifier.matchParentSize().background(if (wide) Brush.horizontalGradient(shade) else Brush.verticalGradient(shade.reversed())))
        }
        // On a screen partly open, its words are on the first page: none are over the fold.
        val across = room?.fold?.let { fold -> fold.from - 24.dp - 34.dp } ?: if (wide) 520.dp else 2000.dp
        Column(Modifier.heightIn(min = if (slim) 0.dp else if (brand) (if (wide) 360.dp else 300.dp) else if (wide) 220.dp else 190.dp).padding(inside).widthIn(max = across), Arrangement.spacedBy(if (slim) 3.dp else 8.dp, if (slim) Alignment.CenterVertically else Alignment.Bottom)) {
            if (it["eyebrow"].text.isNotEmpty()) Eyebrow(it["eyebrow"].text, Color.White.copy(alpha = 0.85f))
            Text(it["title"].text, Modifier.semantics { heading() }, Color.White, fontSize = size.sp, lineHeight = (size * 1.15).sp, fontWeight = FontWeight.Bold, letterSpacing = (-0.6).sp)
            if (it["text"].text.isNotEmpty()) Text(it["text"].text, color = Color.White.copy(alpha = 0.92f), style = if (slim) Look.foot else Look.sub)
            if (it["cta"].text.isNotEmpty()) Text(it["cta"].text, Modifier.padding(top = 6.dp).clip(CircleShape).background(Look.paper).clickable(role = Role.Button) { open(to) }.padding(16.dp, 10.dp), Look.ink, fontWeight = FontWeight.SemiBold, style = Look.sub)
        }
    }
}

/** Things to choose from. `beside` is what an app says next to a card's button: how many there are, say. */
@Composable
fun Cards(at: Drawn, beside: (@Composable (JsonElement) -> Unit)? = null, hasBeside: (JsonElement) -> Boolean = { beside != null }) {
    val layout = at.it["layout"].text; val cards = at.it["items"].list; val wide = LocalWide.current; val fold = LocalRoom.current?.fold
    val least = when (layout) { "tiles" -> if (wide) 260.dp else 220.dp; "keys" -> 104.dp; else -> if (wide) 190.dp else 150.dp }
    val ratio = when (layout) { "tiles" -> 5 / 4f; "keys" -> 4 / 3f; else -> 4 / 5f }
    val between = if (layout == "keys") 10.dp else 14.dp
    BoxWithConstraints(Modifier.fillMaxWidth()) {
        // How many across, each at least so wide: with no card alone on its last row, where one more
        // column leaves none. A folded screen has as many on each page, and the fold between them.
        val all = maxWidth
        var across = maxOf(1, ((all + between) / (least + between)).toInt())
        if (fold != null) across = maxOf(1, ((all / 2 - fold.gutter + between) / (minOf(least, 150.dp) + between)).toInt()) * 2
        else if (across > 1 && cards.size > across && cards.size % across == 1 && (all - between * across) / (across + 1) >= least * 0.7f) across += 1
        Column(verticalArrangement = Arrangement.spacedBy(if (layout == "keys") 10.dp else 22.dp)) {
            cards.chunked(across).forEach { row ->
                Row(Modifier.fillMaxWidth()) {
                    for (i in 0 until across) {
                        if (i > 0) Spacer(Modifier.width(if (fold != null && i == across / 2) fold.gutter else between))
                        Box(Modifier.weight(1f)) { row.getOrNull(i)?.let { Card(it, at, layout, ratio, beside?.takeIf { _ -> hasBeside(it) }) } }
                    }
                }
            }
        }
    }
}

@Composable
private fun Card(card: JsonElement, at: Drawn, layout: String, ratio: Float, beside: (@Composable (JsonElement) -> Unit)?) {
    val to = card["to"].text; val open = LocalOpenPlace.current; val go = { open(card["to"].place) }
    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
        Box(Modifier.clip(RoundedCornerShape(if (layout == "keys") 9.dp else 14.dp)).then(if (to.isEmpty()) Modifier else Modifier.clickable(onClick = go).clearAndSetSemantics { })) {
            Shot(card["picture"], Modifier.fillMaxWidth(), ratio, layout == "tiles")
            if (card["tag"].text.isNotEmpty()) { val loud = card["tagTone"].text == "loud"; Text(card["tag"].text, Modifier.padding(9.dp).background(if (loud) Look.signal else Look.paper, CircleShape).padding(9.dp, 4.dp), if (loud) Color.White else Look.ink, fontSize = 11.5.sp, fontWeight = FontWeight.SemiBold, lineHeight = 14.sp) }
        }
        Column(verticalArrangement = Arrangement.spacedBy(3.dp)) {
            Title(card["title"].text, to, go, 2)
            if (card["note"].text.isNotEmpty()) Text(card["note"].text, color = Look.soft, maxLines = 2, overflow = TextOverflow.Ellipsis, style = Look.foot)
            if (beside != null || !card["action"].isNull) Row(Modifier.fillMaxWidth().padding(top = 2.dp), Arrangement.SpaceBetween, Alignment.CenterVertically) {
                Box(Modifier.weight(1f, false)) { beside?.invoke(card) }
                if (!card["action"].isNull) ActionButton(card["action"], at.panel, "small primary")
            }
        }
    }
}

/** What something is called, and the way to it if there is one. */
@Composable
private fun Title(title: String, to: String, go: () -> Unit, lines: Int = Int.MAX_VALUE) = Text(title, if (to.isEmpty()) Modifier else Modifier.clickable(role = Role.Button, onClick = go), fontWeight = FontWeight.SemiBold, maxLines = lines, overflow = TextOverflow.Ellipsis, style = Look.sub)

/** One thing's pictures: one large, the others to pick from. */
@Composable
private fun Gallery(pictures: List<JsonElement>) = Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
    var shown by remember { mutableIntStateOf(0) }
    pictures.getOrNull(shown)?.let { Shot(it, Modifier.fillMaxWidth().clip(RoundedCornerShape(20.dp)), 1f, true) }
    if (pictures.size > 1) Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        pictures.forEachIndexed { at, picture ->
            Box(Modifier.size(64.dp).clip(RoundedCornerShape(10.dp)).border(2.dp, if (at == shown) Look.ink else Color.Transparent, RoundedCornerShape(10.dp)).clickable(role = Role.Button) { shown = at }.clearAndSetSemantics { contentDescription = "Picture ${at + 1}"; selected = at == shown }) { Shot(picture, Modifier.matchParentSize().padding(if (at == shown) 2.dp else 0.dp)) }
        }
    }
}

/** Things one per row. */
@Composable
private fun Items(at: Drawn) = Column {
    at.it.list.forEachIndexed { i, item ->
        val to = item["to"].text; val open = LocalOpenPlace.current; val go = { open(item["to"].place) }
        if (i > 0) Rule()
        Row(Modifier.fillMaxWidth().padding(vertical = 13.dp), Arrangement.spacedBy(12.dp)) {
            if (!item["picture"].isNull) Shot(item["picture"], Modifier.width(76.dp).clip(Tight).then(if (to.isEmpty()) Modifier else Modifier.clickable(onClick = go)), 1f, quiet = true)
            Column(Modifier.weight(1f).alpha(if (item["state"].text == "done") 0.55f else 1f), Arrangement.spacedBy(4.dp)) {
                Title(item["title"].text, to, go)
                if (item["note"].text.isNotEmpty()) Text(item["note"].text, color = Look.soft, style = Look.foot)
                if (!item["count"].isNull) Count(item, at)
            }
            Column(horizontalAlignment = Alignment.End, verticalArrangement = Arrangement.spacedBy(6.dp)) {
                if (item["value"].text.isNotEmpty()) Text(item["value"].text, fontWeight = FontWeight.SemiBold, style = Look.sub.merge(Digits))
                if (item["tag"].text.isNotEmpty()) Tag(item["tag"].text, item["tagTone"].text)
                if (!item["action"].isNull) ActionButton(item["action"], at.panel, "small plain")
                if (!item["remove"].isNull) {
                    val remove = item["remove"]
                    Words(remove["label"].text.ifEmpty { "Remove" }, remove["name"].text.ifEmpty { "Remove" }, Look.soft) { at.panel.action(remove).press() }
                }
            }
        }
    }
}

@Composable
private fun Count(item: JsonElement, at: Drawn) {
    val count = item["count"]; val title = item["title"].text
    val one: @Composable (JsonElement, String, String) -> Unit = { action, icon, name ->
        Box(Modifier.size(40.dp, 36.dp).clickable(role = Role.Button) { at.panel.action(action).press() }.semantics { contentDescription = action["name"].text.ifEmpty { name } }, Alignment.Center) { Icon(icon, 16.dp) }
    }
    Row(Modifier.padding(top = 3.dp).clip(CircleShape).border(1.dp, Look.line, CircleShape), verticalAlignment = Alignment.CenterVertically) {
        one(count["fewer"], "minus", "One fewer $title")
        Text(count["value"].text, Modifier.widthIn(min = 26.dp), fontWeight = FontWeight.SemiBold, textAlign = TextAlign.Center, style = Look.sub.merge(Digits))
        one(count["more"], "plus", "One more $title")
    }
}

// ---- what a person says ---------------------------------------------------------------------------

/** One of several. */
@Composable
private fun Choice(at: Drawn) {
    val name = at.it["name"].text; val options = at.it["options"].list; val forms = LocalForms.current; val now = forms.text(name, at.panel); val accent = LocalAccent.current
    // It starts on its first option, and falls back to it when what was chosen is no longer offered, or somebody else is here.
    val offered = options.map { it["value"].text }
    LaunchedEffect(offered, now == null) { (offered.firstOrNull { it == forms.text(name, at.panel) } ?: offered.firstOrNull())?.let { forms.choose(name, it, at.panel) } }
    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
        Text(at.it["label"].text, color = Look.soft, fontWeight = FontWeight.SemiBold, style = Look.foot)
        options.forEach { option ->
            val picked = option["value"].text == now
            Row(
                Modifier.fillMaxWidth().clip(Tight).border(if (picked) 1.6.dp else 1.dp, if (picked) accent else Look.line, Tight).clickable(role = Role.RadioButton) { forms.choose(name, option["value"].text, at.panel) }.semantics { selected = picked }.padding(13.dp, 12.dp),
                Arrangement.spacedBy(10.dp), Alignment.CenterVertically,
            ) {
                Box(Modifier.size(20.dp).border(if (picked) 6.dp else 1.5.dp, if (picked) accent else Look.faint, CircleShape))
                Text(option["label"].text, Modifier.weight(1f), style = Look.sub)
                Text(option["hint"].text, color = Look.soft, style = Look.sub.merge(Digits))
            }
        }
    }
}

/** Something to type; and what was wrong with it, once a button of the panel was pressed. */
@Composable
private fun Field(at: Drawn) {
    val name = at.it["name"].text; val kind = at.it["kind"].text; val panel = at.panel; val forms = LocalForms.current; val app = LocalApp.current
    val buttons = panel.pieces.filter { it.has("action") }.map { it["action"] }; val text = forms.text(name, panel)
    // It is there again for whoever comes back to the screen, and has to be on the screen again for its buttons.
    LaunchedEffect(Unit) { if (text != null) panel.put(name, text) }
    Typed(text ?: "", { forms.type(name, it, panel, kind == "password" || kind == "pin") }, at.it["label"].text, kind, buttons.firstNotNullOfOrNull { panel.action(it).outcome?.fields?.get(name) }) {
        // Done does what the panel's main button does.
        buttons.firstOrNull { "plain" !in it["style"].text }?.let { forms.press(panel.action(it), panel, app) }
    }
}

/** A line to type in, under what it is for, and over what is wrong with it. */
@Composable
internal fun Typed(value: String, put: (String) -> Unit, label: String, kind: String, wrong: String? = null, done: () -> Unit) {
    Column(verticalArrangement = Arrangement.spacedBy(5.dp)) {
        Text(label, Modifier.clearAndSetSemantics { }, Look.soft, fontWeight = FontWeight.SemiBold, style = Look.foot)
        BasicTextField(
            value, put, Modifier.fillMaxWidth().semantics { contentDescription = label; if (wrong != null) error(wrong) }, textStyle = Look.body.copy(color = Look.ink), singleLine = true, cursorBrush = SolidColor(LocalAccent.current),
            visualTransformation = if (kind == "password" || kind == "pin") PasswordVisualTransformation() else VisualTransformation.None,
            keyboardOptions = KeyboardOptions(if (kind == "text") KeyboardCapitalization.Words else KeyboardCapitalization.None, false, when (kind) { "email" -> KeyboardType.Email; "number" -> KeyboardType.Number; "password" -> KeyboardType.Password; "pin" -> KeyboardType.NumberPassword; "address" -> KeyboardType.Uri; else -> KeyboardType.Text }, ImeAction.Done),
            keyboardActions = KeyboardActions(onDone = { defaultKeyboardAction(ImeAction.Done); done() }),
            decorationBox = { inner -> Box(Modifier.height(48.dp).background(Look.paper, Tight).border(1.2.dp, if (wrong == null) Look.line else Look.signal, Tight).padding(horizontal = 13.dp), Alignment.CenterStart) { inner() } },
        )
        if (wrong != null) Text(wrong, color = Look.signal, style = Look.foot)
    }
}

/** Rows and columns. The first takes the room that is left, so a table is as wide as its panel. */
@Composable
private fun Table(at: Drawn) {
    val columns = at.it["columns"].list.map { it.text }; val rows = at.it["rows"].list.map { it.list }
    val number = Regex("""^-?\$?[\d.,]+$""")
    val numeric = columns.indices.map { column -> rows.any { number.matches(it.getOrNull(column)?.text ?: "") } }
    val between = 12.dp
    androidx.compose.ui.layout.Layout({
        columns.forEach { Text(it, color = Look.soft, fontSize = 12.sp, fontWeight = FontWeight.SemiBold) }
        rows.forEach { row ->
            columns.indices.forEach { i ->
                val value = row.getOrNull(i) ?: JsonNull
                Box { if (!value["action"].isNull) ActionButton(value["action"], at.panel, "small plain") else if (!value["tag"].isNull) Tag(value["tag"]["text"].text, value["tag"]["tone"].text) else Text(value.text, style = Look.sub.merge(Digits)) }
            }
        }
        repeat(rows.size) { Rule() }
    }, Modifier.fillMaxWidth()) { all, room ->
        val across = columns.size.coerceAtLeast(1); val gap = between.roundToPx(); val loose = room.copy(minWidth = 0, minHeight = 0)
        val cells = all.take(across * (rows.size + 1)); val rest = cells.withIndex().filter { it.index % across > 0 }.associate { it.index to it.value.measure(loose) }
        val widths = IntArray(across) { i -> if (i == 0) 0 else rest.filterKeys { it % across == i }.values.maxOf { it.width } }
        widths[0] = (room.maxWidth - widths.sum() - gap * (across - 1)).coerceAtLeast(0)
        val placed = cells.mapIndexed { i, cell -> rest[i] ?: cell.measure(loose.copy(maxWidth = widths[0])) }
        val rules = all.drop(cells.size).map { it.measure(loose.copy(minWidth = room.maxWidth)) }
        val pad = 9.dp.roundToPx(); val tall = placed.chunked(across).map { row -> row.maxOf { it.height } }
        layout(room.maxWidth, tall.sum() + rules.size * (pad * 2 + 1.dp.roundToPx())) {
            var y = 0
            placed.chunked(across).forEachIndexed { r, row ->
                if (r > 0) { y += pad; rules[r - 1].place(0, y); y += 1.dp.roundToPx() + pad }
                var x = 0
                row.forEachIndexed { i, cell -> val last = i > 0 && (numeric[i] || r > 0 && !(rows[r - 1].getOrNull(i) ?: JsonNull)["action"].isNull); cell.place(if (last) x + widths[i] - cell.width else x, y + (tall[r] - cell.height) / 2); x += widths[i] + gap }
                y += tall[r]
            }
        }
    }
}

// ---- codes ----------------------------------------------------------------------------------------

/** A button to show who this device's person is, for one thing to be done for them; and once it was, the word they were given on it. */
@Composable
private fun Present(at: Drawn) {
    val words = LocalDesign.current.words; val activity: Activity? = LocalActivity.current; val scope = rememberCoroutineScope(); val over = LocalOver.current
    val view by LocalApp.current.view.collectAsStateWithLifecycle()
    var slip by remember { mutableStateOf<JsonElement?>(null) }
    var busy by remember { mutableStateOf(false) }
    LaunchedEffect(view.slips) { slip = at.panel.slip(at.it) }
    Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
        slip?.let { Note(it["says"].text, "good"); Text(words.signedBy(it["by"].text), color = Look.soft, style = Look.foot) }
        if (view.keyed && activity != null) Press(at.it["label"].text, "primary wide", busy = busy) {
            if (busy) return@Press
            busy = true
            scope.launch {
                at.panel.show(at.it, words.confirm(at.it["label"].text), activity)?.let { over.slips = view.slips; over.showing = it }
                busy = false
            }
        }
    }
}

/** What a device gives back for that: a code for the person's own device to read. */
@Composable
private fun Slip(at: Drawn) {
    var rows by remember { mutableStateOf(emptyList<String>()) }
    LaunchedEffect(at.it["id"].text) { rows = at.panel.slip(at.it["id"].text).let { if (it.isEmpty()) emptyList() else qr(it, low = true) } }
    if (rows.isNotEmpty()) Column(Modifier.fillMaxWidth(), Arrangement.spacedBy(10.dp), Alignment.CenterHorizontally) {
        Squares(rows, LocalDesign.current.words.slip, Modifier.widthIn(max = 320.dp))
        if (at.it["caption"].text.isNotEmpty()) Text(at.it["caption"].text, color = Look.soft, textAlign = TextAlign.Center, style = Look.foot)
    }
}

/** A code to show someone: its squares, and the same in letters. */
@Composable
private fun Code(it: JsonElement) = Column(Modifier.fillMaxWidth(), Arrangement.spacedBy(10.dp), Alignment.CenterHorizontally) {
    val value = it["value"].text
    Squares(remember(value) { qr(value) }, "Code $value", Modifier.width(210.dp))
    Text(value, fontSize = 20.sp, fontWeight = FontWeight.Bold, fontFamily = FontFamily.Monospace, letterSpacing = 2.sp)
    if (it["caption"].text.isNotEmpty()) Text(it["caption"].text, color = Look.soft, textAlign = TextAlign.Center, style = Look.foot)
}

/** The code itself, on the whole screen, for the other device's camera; and then the other way round. */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
internal fun ShowSheet(showing: Showing, notice: Notice?, close: () -> Unit) {
    val words = LocalDesign.current.words
    var reading by remember { mutableStateOf<Scan?>(null) }
    ModalBottomSheet(close, sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true), containerColor = Look.paper) {
        InSight(most = 420.dp) {
            Text(showing.offer["label"].text, Modifier.semantics { heading() }, fontSize = 20.sp, fontWeight = FontWeight.Bold)
            Squares(remember(showing) { qr(showing.code, low = true) }, words.yourCode)
            Column(Modifier, Arrangement.spacedBy(16.dp), Alignment.CenterHorizontally) {
                Text(showing.offer["caption"].text, fontWeight = FontWeight.SemiBold, textAlign = TextAlign.Center, style = Look.body)
                Text(words.shows(showing.minutes), color = Look.soft, textAlign = TextAlign.Center, style = Look.foot)
                // What the page would say under this sheet.
                notice?.takeIf { it.refused }?.let { Text(words.of(it), color = Look.signal, fontWeight = FontWeight.Medium, textAlign = TextAlign.Center, style = Look.sub) }
                Press(words.answerBack, "primary wide") { reading = Scan(JsonObject(mapOf("label" to JsonPrimitive(words.answerBack))), showing.panel) }
                Press("Close", "plain wide", press = close)
            }
        }
    }
    reading?.let { ScanSheet(it) { reading = null } }
}

// ---- buttons --------------------------------------------------------------------------------------

/** What is drawn and not said aloud, where what is around it has a name of its own that says it better. */
internal fun Modifier.unsaid(named: Boolean = true) = if (named) clearAndSetSemantics { } else this

/** How a button looks, by the style its action names: "primary", "plain", with "wide" and "small". */
@Composable
internal fun Press(label: String, style: String, modifier: Modifier = Modifier, name: String = label, busy: Boolean = false, icon: String? = null, press: () -> Unit) {
    val primary = "primary" in style; val small = "small" in style; val ink = if (primary) Look.onAccent else Look.ink
    val touched = remember { MutableInteractionSource() }; val held by touched.collectIsPressedAsState()
    Row(
        modifier.then(if ("wide" in style) Modifier.fillMaxWidth() else Modifier).alpha(if (busy) 0.6f else if (held) 0.75f else 1f).clip(CircleShape).background(if (primary) LocalAccent.current else Look.paper).then(if (primary) Modifier else Modifier.border(1.2.dp, Look.line, CircleShape))
            .clickable(touched, null, role = Role.Button, onClick = press).semantics { if (name != label) contentDescription = name }.heightIn(min = if (small) 36.dp else 50.dp).padding(horizontal = if (small) 13.dp else 20.dp),
        Arrangement.spacedBy(9.dp, Alignment.CenterHorizontally), Alignment.CenterVertically,
    ) {
        if (icon != null) Icon(icon, 20.dp, ink)
        // A button's label is never cut short: what is beside it gives way instead.
        Text(label, Modifier.unsaid(name != label), ink, fontWeight = FontWeight.SemiBold, maxLines = 1, softWrap = false, style = if (small) Look.foot else Look.body)
    }
}

/** A button: pressing it sends what the component that described it said. It is paler until there is an outcome, and can be pressed all the same: that is still the one change. */
@Composable
internal fun ActionButton(said: JsonElement, panel: Panel, fallback: String) {
    val app = LocalApp.current; val forms = LocalForms.current; val focus = LocalFocusManager.current; val action = panel.action(said)
    Press(action.label, action.style ?: fallback, name = action.name ?: action.label, busy = action.sending) {
        // Whoever presses a button has finished typing: the keyboard is not left over what it brings.
        focus.clearFocus()
        forms.press(action, panel, app)
    }
}
