package us.nimbusxr.appd.ui

import android.content.Context
import androidx.activity.ComponentActivity
import androidx.activity.compose.LocalActivity
import androidx.activity.enableEdgeToEdge
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.LocalContext
import us.nimbusxr.appd.AppdApp
import us.nimbusxr.appd.Owner
import us.nimbusxr.appd.Place
import us.nimbusxr.appd.Visits
import us.nimbusxr.appd.blocks.Piece

/**
 * A whole app for one application: its screens, the ways between them and what a person is told, by the address of its shell.
 *
 *     class Library : ComponentActivity() {
 *         override fun onCreate(state: Bundle?) {
 *             super.onCreate(state)
 *             setContent { AppdScreens(at = "https://library.example/library/main/desk") }
 *         }
 *     }
 *
 * It makes the app's object and keeps it, also when the phone is turned. It looks light or dark as the device is set, in the colours the
 * application says. An app that wants more of its own than this takes draws [Page] with an `AppdApp`, or its screens itself with
 * `BlockScreen`.
 *
 * @param at Where the application's shell is, as a browser would open it. Left out, it is the application this app opened last, and at
 *   first a place to type one.
 * @param pieces What draws a `piece` that a component places, by its name: `mapOf("scanner" to { CameraScanner(it) })`.
 * @param owner How the device asks for its owner, where a button wants them. Left out, by their face or finger, or how they unlock it.
 * @param agree How a person is asked whether they agree to a sentence, before their device signs something for them. Left out, it is the device's
 *   own question, with the two answers that are in `words`.
 * @param visits How a person gets to an address outside and back, where a button leads to one. Left out, in a tab of their browser over the app.
 * @param words What is said where the application says nothing of its own.
 * @param icons The pictures that components name, as they are drawn: a line in a square of 24.
 */
@Composable
fun AppdScreens(
    at: String? = null, pieces: Map<String, @Composable (Piece) -> Unit> = emptyMap(), owner: (suspend (reason: String) -> Owner.Answer)? = null, agree: (suspend (sentence: String) -> Boolean)? = null, visits: Visits? = null,
    words: Words = Words(), icons: Map<String, String> = emptyMap(),
) {
    val context = LocalContext.current; val app = Apps.at(at, context); val activity by rememberUpdatedState(LocalActivity.current); val own by rememberUpdatedState(owner); val asks by rememberUpdatedState(agree); val says by rememberUpdatedState(words)
    // (The activity is another one once the phone was turned.)
    DisposableEffect(app, visits) {
        val ask: suspend (String) -> Owner.Answer = { reason -> (own ?: activity?.let(Owner::ask))?.invoke(reason) ?: Owner.Answer.None }
        val agrees: suspend (String) -> Boolean = { sentence -> (asks ?: activity?.let { Agree.asks(it, says.agrees, says.notNow) })?.invoke(sentence) == true }
        app.owner = ask; app.agree = agrees
        val out = (visits ?: Visits.window(context.applicationContext)).also { app.visits = it }
        onDispose { if (app.owner === ask) app.owner = null; if (app.agree === agrees) app.agree = null; if (app.visits === out) app.visits = null }
    }
    // It is as large as the screen, also behind the system's bars, and has a top of its own.
    LaunchedEffect(activity) { (activity as? ComponentActivity)?.enableEdgeToEdge(); activity?.actionBar?.hide() }
    var places by rememberSaveable { mutableStateOf(emptyList<Place>()) }
    Page(app, places, { places = it }, remember(pieces, words, icons) { Design(pieces = mapOf<String, @Composable (Piece) -> Unit>("code" to { QRCode(it) }) + pieces, icons = icons, words = words) }, light = false)
}

/** One for each address, for as long as the app runs, whatever becomes of its activity. */
private object Apps {
    private val all = mutableMapOf<String?, AppdApp>()
    fun at(address: String?, context: Context) = all.getOrPut(address) { AppdApp(context, address) }
}
