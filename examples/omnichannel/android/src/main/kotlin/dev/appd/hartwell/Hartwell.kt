package dev.appd.hartwell

import android.app.Application
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import us.nimbusxr.appd.AppdApp
import us.nimbusxr.appd.Place
import us.nimbusxr.appd.Visits
import us.nimbusxr.appd.camera.CameraScanner
import us.nimbusxr.appd.get
import us.nimbusxr.appd.isNull
import us.nimbusxr.appd.text
import us.nimbusxr.appd.ui.Cards
import us.nimbusxr.appd.ui.Design
import us.nimbusxr.appd.ui.Look
import us.nimbusxr.appd.ui.Page
import us.nimbusxr.appd.ui.Words
import kotlinx.serialization.json.JsonElement

/**
 * Hartwell's app: the shop on a phone, the handheld a store's staff carry, the register on a tablet.
 * Which of them a device is, a link says (appd-screen://open?at=…). What is on its screens, and where,
 * the appd components say; here is what a price and a store's floor look like, which the UI library
 * knows nothing of.
 */
class Hartwell : Application() {
    /** One for as long as the app runs, whichever way up it is held. */
    val appd by lazy { AppdApp(this).also { it.visits = Visits.window(this) } }
}

class Main : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        setContent {
            var places by rememberSaveable { mutableStateOf(emptyList<Place>()) }
            Page((application as Hartwell).appd, places, { places = it }, design)
        }
    }
}

private val design = Design(
    components = mapOf(
        "price" to { Cost(it.it) },
        "cards" to { at -> Cards(at, { Price(it["price"]) }) { !it["price"].isNull } },
        "map" to { StoreFloor(it.it) },
    ),
    pieces = mapOf("scanner" to { CameraScanner(it) }),
    spread = setOf("map"),
    icons = mapOf(
        "bag" to "M5 8h14l-1 12H6zM9 8V6a3 3 0 0 1 6 0v2", "tag" to "M3 12V4h8l10 10-8 8zM7.5 7.5h0.01", "receipt" to "M6 3h12v18l-3-2-3 2-3-2-3 2zM9 8h6M9 12h6",
        "return" to "M9 14l-5-5 5-5M4 9h10a6 6 0 0 1 0 12h-3", "truck" to "M3 6h11v10H3zM14 9h4l3 3v4h-7M7 19a2 2 0 1 0 0 -4a2 2 0 0 0 0 4zM17 19a2 2 0 1 0 0 -4a2 2 0 0 0 0 4z",
        "store" to "M4 9l1-5h14l1 5M4 9v11h16V9M4 9a2.7 2.7 0 0 0 5.300 0a2.7 2.7 0 0 0 5.4 0A2.7 2.7 0 0 0 20 9M9 20v-6h6v6",
    ),
    words = Words(away = "The store cannot be reached", answerBack = "Read their receipt", slip = "Receipt code", read = "Receipt kept"),
)

/** What something costs: what it cost before struck through, when it is less now. */
@Composable
private fun Price(price: JsonElement, size: Float = 15f) = Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
    val was = price["was"].text
    if (was.isNotEmpty()) Text(was, color = Look.faint, fontSize = (size * 0.82f).sp, textDecoration = TextDecoration.LineThrough, modifier = androidx.compose.ui.Modifier.alignByBaseline())
    Text(price["now"].text, color = if (was.isEmpty()) Look.ink else Look.signal, fontSize = size.sp, fontWeight = FontWeight.SemiBold, style = TextStyle(fontFeatureSettings = "tnum"), modifier = androidx.compose.ui.Modifier.alignByBaseline())
}

/** The same on its own, with a note. */
@Composable
private fun Cost(price: JsonElement) = Row(horizontalArrangement = Arrangement.spacedBy(10.dp), verticalAlignment = androidx.compose.ui.Alignment.CenterVertically) {
    Price(price, 26f)
    if (price["note"].text.isNotEmpty()) Text(price["note"].text, color = Look.soft, fontSize = 13.sp)
}
