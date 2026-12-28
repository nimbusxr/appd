package us.nimbusxr.appd.ui

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.scale
import androidx.compose.ui.graphics.vector.PathParser
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import us.nimbusxr.appd.Notice
import us.nimbusxr.appd.Panel
import us.nimbusxr.appd.blocks.Piece
import kotlinx.serialization.json.JsonElement

// A Jetpack Compose library for the screens of an application on appd. The application's components
// say which screens there are, where, and what is on each; this draws the components they are made of, and
// an app may draw some its own way or add its own:
//
//   class Library : Application() { val appd by lazy { AppdApp(this) } }
//
//   private val design = Design(components = mapOf("chart" to { Chart(it.it) }))
//   setContent {
//       var places by rememberSaveable { mutableStateOf(emptyList<Place>()) }
//       Page((application as Library).appd, places, { places = it }, design)
//   }

/**
 * What a component of this library is drawn from: what it says, the piece of the panel as it came, and the panel it is in, whose buttons
 * `panel.action(it["lend"])` are. The application itself is `LocalApp.current`, and `LocalOpenPlace.current` opens a place.
 */
class Drawn(val it: JsonElement, val piece: JsonElement, val panel: Panel)

/**
 * How an app draws: components of its own (or this library's, its own way) by the name they are said with, what it draws among
 * building blocks, icons by their names, and its words.
 */
class Design(
    val components: Map<String, @Composable (Drawn) -> Unit> = emptyMap(),
    /**
     * What draws a `piece` among building blocks, by its name, as the SDK's `Blocks` takes it: `mapOf("scanner" to { CameraScanner(it) })`.
     * The one of that name reads the codes for this library's own `scan` too: without it, a code is typed.
     */
    val pieces: Map<String, @Composable (Piece) -> Unit> = emptyMap(),
    /** The components that are as wide as the screen where it folds; the others stay on one side of it. */
    spread: Set<String> = emptySet(),
    /** Icons as they are drawn: a line in a square of 24. */
    icons: Map<String, String> = emptyMap(),
    val words: Words = Words(),
) {
    internal val spread = spread + setOf("cards", "banner")
    internal val icons = Icons + icons
}

/** What is said to a person where the application says nothing of its own. */
data class Words(
    val refused: String = "That could not be done",
    val kept: String = "Kept on this device. It is sent as soon as there is a connection.",
    val unreachable: String = "Could not connect. Try again.",
    val waiting: String = "One moment…",
    val read: String = "Read",
    val unread: String = "That code could not be read",
    val notAnAddress: String = "That is not a screen's address",
    val unlocked: String = "Set a screen lock on this device first: without one, anyone who picks it up could be you",
    val notOwner: String = "Only this device's owner can do that",
    val unasked: String = "This app has no way to ask for that, so nothing was done",
    val ready: String = "Works without a connection.",
    val offline: String = "Offline. This device goes on working.",
    val offlineWaiting: (Int) -> String = { "Offline. $it ${if (it == 1) "change" else "changes"} will be sent when you are back." },
    val unapplied: (Int) -> String = { "$it ${if (it == 1) "change" else "changes"} made offline could not be applied." },
    val nothing: String = "Nothing is installed on this screen yet",
    val missing: String = "Nothing is here",
    val missingMore: String = "No screen is at this address.",
    val failed: String = "This part of the screen is not available right now",
    val away: String = "This needs a connection. It will be here when you are back.",
    val opening: String = "One moment…",
    /** Why the device asks whether it is its owner who shows who they are; the button they pressed. */
    val confirm: (String) -> String = { "Show who you are to ${it.lowercase()}" },
    val shows: (Int) -> String = { "It says who you are and that you agree to this, once, for $it minutes." },
    val signedBy: (String) -> String = { "Signed by $it." },
    val answerBack: String = "Read their answer",
    val yourCode: String = "Your code",
    val slip: String = "Code",
    /** The two answers to whether somebody agrees to what their device is to sign. */
    val agrees: String = "I agree",
    val notNow: String = "Not now",
) {
    internal fun of(notice: Notice): String = notice.said.ifEmpty {
        when (notice.what) {
            Notice.What.Done -> ""
            Notice.What.Refused -> refused
            Notice.What.Kept -> kept
            Notice.What.Unreachable -> unreachable
            Notice.What.Waiting -> waiting
            Notice.What.Read -> read
            Notice.What.Unread -> unread
            Notice.What.NotAnAddress -> notAnAddress
            Notice.What.Unlocked -> unlocked
            Notice.What.NotOwner -> notOwner
            Notice.What.Unasked -> unasked
        }
    }
}

/** An icon by the name a component gives it. */
@Composable
fun Icon(name: String, size: Dp = 22.dp, color: Color = Look.ink, modifier: Modifier = Modifier) {
    val drawn = LocalDesign.current.icons.let { it[name] ?: it.getValue("grid") }
    val path = remember(drawn) { PathParser().parsePathString(drawn).toPath() }
    Canvas(modifier.size(size)) {
        scale(this.size.width / 24, androidx.compose.ui.geometry.Offset.Zero) { drawPath(path, color, style = Stroke(1.7f, cap = StrokeCap.Round, join = StrokeJoin.Round)) }
    }
}
