package us.nimbusxr.appd.ui

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import com.google.zxing.EncodeHintType
import com.google.zxing.qrcode.decoder.ErrorCorrectionLevel
import com.google.zxing.qrcode.encoder.Encoder
import us.nimbusxr.appd.blocks.Piece
import us.nimbusxr.appd.get
import us.nimbusxr.appd.text

/** The squares of a code, as large as its room. */
@Composable
internal fun Squares(rows: List<String>, name: String, modifier: Modifier = Modifier) {
    Canvas(modifier.aspectRatio(1f).background(Color.White, RoundedCornerShape(14.dp)).border(1.dp, Look.line, RoundedCornerShape(14.dp)).semantics { contentDescription = name; role = Role.Image }) { squares(rows, 2) }
}
/** `edge`: so many squares are left free around them. */
private fun DrawScope.squares(rows: List<String>, edge: Int) {
    val cell = size.width / (rows.size + 2 * edge)
    // A hair wider than it is, so no line shows between two dark ones.
    val dark = Size(cell * 1.04f, cell * 1.04f)
    rows.forEachIndexed { y, row -> row.forEachIndexed { x, bit -> if (bit == '1') drawRect(Color.Black, Offset((x + edge) * cell, (y + edge) * cell), dark) } }
}

/**
 * The piece `code`: it holds up a text as a QR code, for another device's camera (`sdk/pieces.md`).
 *
 *     pieces = mapOf("code" to { QRCode(it) })
 *
 * `text` is what is held up, and `below` a block that stands under it. While there is no text nothing is drawn, neither the one nor the
 * other. A text that is more than a QR code can carry cannot be here: the block's `fallback` is drawn.
 */
@Composable
fun QRCode(piece: Piece) {
    val text = piece.says["text"].text; val rows = remember(text) { if (text.isEmpty()) emptyList() else qr(text, low = true) }
    if (text.isNotEmpty() && rows.isEmpty()) LaunchedEffect(text) { piece.cannot() }
    if (rows.isEmpty()) return
    Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
        // Dark on white whatever the screen is, with the white edge that a camera needs.
        Canvas(Modifier.fillMaxWidth().aspectRatio(1f).background(Color.White, RoundedCornerShape(12.dp))) { squares(rows, 4) }
        piece.Draw(piece.says["below"])
    }
}

/**
 * The squares of a QR code of some text, row by row: "1" where one is dark. None, if it is more than one can hold. `low`: it is as large as it
 * can be in its room, and is held up in front of a camera; without it there is more to make up for what is in the way.
 */
internal fun qr(text: String, low: Boolean = false): List<String> = runCatching {
    val squares = Encoder.encode(text, if (low) ErrorCorrectionLevel.L else ErrorCorrectionLevel.M, mapOf(EncodeHintType.CHARACTER_SET to "UTF-8")).matrix
    List(squares.height) { y -> String(CharArray(squares.width) { x -> if (squares.get(x, y).toInt() == 1) '1' else '0' }) }
}.getOrDefault(emptyList())
