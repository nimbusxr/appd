package us.nimbusxr.appd.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.Text
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.isSpecified
import androidx.compose.ui.unit.sp
import us.nimbusxr.appd.blocks.Blocks
import us.nimbusxr.appd.blocks.Piece
import us.nimbusxr.appd.get
import us.nimbusxr.appd.json
import us.nimbusxr.appd.text

/** Scanning: the app's `scanner` reads the code, if it has one (`Design.pieces`), and it can always be typed. */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
internal fun ScanSheet(asked: Scan, close: () -> Unit) {
    var code by remember { mutableStateOf("") }
    val use = { said: String -> if (said.isNotBlank()) { close(); asked.panel.scanned(said, asked.scan) } }
    val scanner = LocalDesign.current.pieces["scanner"]
    // Full height from the start: a sheet that opens at half height grows when the keyboard comes up,
    // and its buttons move under the finger that was going for them.
    ModalBottomSheet(close, sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true), containerColor = Look.paper) {
        InSight {
            // The buttons and the field are at the top: the keyboard covers the lower half.
            Column(verticalArrangement = Arrangement.spacedBy(14.dp)) {
                Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) { Press("Cancel", "plain wide", Modifier.weight(1f), press = close); Press("Use code", "primary wide", Modifier.weight(1f)) { use(code) } }
                Text(asked.scan["label"].text, fontSize = 20.sp, fontWeight = FontWeight.Bold)
                Typed(code, { code = it }, "Code", "code") { use(code) }
                if (scanner != null) Text("Point the camera at the code, or type it.", color = Look.soft, style = Look.sub)
            }
            if (scanner != null) Box { Seen(scanner, use) }
        }
    }
}

/**
 * The whole of a sheet with a square in it, what the camera sees or a code to show: what is above it, the square, and what is below it. All of it is in
 * sight at once, however low the sheet is and while somebody types: the square takes the height that the others leave, or stands beside them where that
 * makes it clearly larger. It scrolls only where the letters are so large that there is no room.
 */
@Composable
internal fun InSight(most: Dp = Dp.Unspecified, content: @Composable () -> Unit) = BoxWithConstraints(Modifier.fillMaxWidth().imePadding()) {
    val room = constraints.maxHeight
    Layout(content, Modifier.verticalScroll(rememberScrollState()).padding(22.dp, 0.dp, 22.dp, 22.dp)) { views, limits ->
        val width = limits.maxWidth; val gap = 16.dp.roundToPx(); val height = room - 22.dp.roundToPx()
        val others = views.filterIndexed { at, _ -> at != 1 }; val square = views.getOrNull(1)
        val high = others.sumOf { it.maxIntrinsicHeight(width) } + gap * others.size
        val below = minOf(width, height - high); val side = minOf(width - 250.dp.roundToPx() - gap, height); val least = 140.dp.roundToPx()
        val beside = square != null && side >= least / 2 && side > maxOf(below, 0) * 1.25
        val size = minOf(if (beside) side else maxOf(below, minOf(width, least)), if (most.isSpecified) most.roundToPx() else Int.MAX_VALUE)
        val rest = if (beside) width - size - gap else width
        val drawn = square?.measure(Constraints.fixed(size, size)); val said = others.map { it.measure(Constraints(minWidth = rest, maxWidth = rest)) }
        val tall = said.sumOf { it.height } + gap * (said.size - 1)
        layout(width, if (drawn == null) tall else if (beside) maxOf(tall, size) else tall + gap + size) {
            var y = 0
            said.forEachIndexed { at, one ->
                one.placeRelative(0, y); y += one.height + gap
                if (at == 0 && drawn != null) { if (beside) drawn.placeRelative(width - size, 0) else { drawn.placeRelative((width - size) / 2, y); y += size + gap } }
            }
        }
    }
}

/** What the app's scanner sees, and the first it reads; and where it would look, where it cannot be. */
@Composable
private fun Seen(scanner: @Composable (Piece) -> Unit, found: (String) -> Unit) {
    val say by rememberUpdatedState(found)
    val pieces = remember(scanner) {
        mapOf<String, @Composable (Piece) -> Unit>(
            "scanner" to scanner,
            "read" to { val code = it.value("code").text; LaunchedEffect(code) { if (code.isNotEmpty()) say(code) } },
            "nowhere" to { Box(Modifier.fillMaxSize().background(Color.Black).clearAndSetSemantics { }, Alignment.Center) { Icon("scan", 52.dp, Color.White.copy(alpha = 0.8f)) } },
        )
    }
    Blocks(Sees, pieces = pieces)
}
private val Sees = json("""[{ "piece": { "name": "scanner", "says": { "name": "code", "formats": ["qr_code", "ean_13", "ean_8", "upc_e", "code_128"], "over": { "piece": { "name": "read" } } } },
    "style": { "aspectRatio": 1, "borderRadius": 14 }, "fallback": { "piece": { "name": "nowhere" }, "style": { "aspectRatio": 1, "borderRadius": 14 } } }]""")
