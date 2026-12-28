package us.nimbusxr.appd.ui

import androidx.compose.runtime.Composable
import androidx.compose.runtime.compositionLocalOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.retain.retain
import androidx.compose.runtime.saveable.Saver
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.runtime.staticCompositionLocalOf
import us.nimbusxr.appd.Action
import us.nimbusxr.appd.AppdApp
import us.nimbusxr.appd.Outcome
import us.nimbusxr.appd.Panel
import us.nimbusxr.appd.Place
import us.nimbusxr.appd.Screen
import us.nimbusxr.appd.Showing
import us.nimbusxr.appd.get
import us.nimbusxr.appd.text
import kotlinx.coroutines.MainScope
import kotlinx.coroutines.launch
import kotlinx.serialization.json.JsonElement

// What the composables have themselves, and the application does not: where somebody is and how they got there, what is
// typed, and what lies over the screen.

/** Where somebody is, and how they got there. The app has the places; none is where the application was opened. */
internal class Stack(private val app: AppdApp, private val view: AppdApp.View, places: List<Place>, private val put: (List<Place>) -> Unit) {
    private val all = places.ifEmpty { listOf(view.start) }
    val screen: Screen get() = app.screen(all.last())
    val deep: Boolean get() = all.size > 1

    /** One of the ways in starts over from there; anything else is a step further, which `back` undoes. */
    fun open(place: Place) {
        val to = app.screen(place)
        if (to === screen) MainScope().launch { to.refresh() }
        else if (to.place == view.home || view.ways.any { it.to == place }) put(listOf(place))
        else put(all + place)
    }
    fun back() { if (deep) put(all.dropLast(1)) }
    /** Another application has other places, also where it is the same one opened anew. */
    fun start() = put(emptyList())
}

/** What is typed and chosen, by the panel it is in and its name there. It is there again when somebody comes back to the screen. */
internal class Forms(private var who: Int = 0) {
    private class Said {
        var text by mutableStateOf<String?>(null)
        /** What was typed is done with once something was done with it. What was chosen stays chosen. */
        var typed = false
        var secret = false
        /** Any button may ask for it, so it is put on the screen as well. */
        var panel: Panel? = null
    }
    private val all = mutableMapOf<String, Said>()

    /** "reader" is in this panel, "desk/reader" in that one. */
    private fun at(name: String, panel: Panel) = if ("/" in name) name else "${panel.name}/$name"
    private fun said(name: String, panel: Panel) = all.getOrPut(at(name, panel)) { Said() }
    fun text(name: String, panel: Panel): String? = said(name, panel).text

    fun type(name: String, text: String, panel: Panel, secret: Boolean) {
        said(name, panel).also { it.typed = true; it.secret = secret }
        choose(name, text, panel)
    }
    fun choose(name: String, value: String, panel: Panel) {
        said(name, panel).also { it.text = value; it.panel = panel }
        panel.put(name, value)
    }
    private fun empty(at: String) {
        val said = all.remove(at) ?: return
        said.text = null
        said.panel?.put(at, null)
    }

    /**
     * Presses a button, with what is typed and chosen for it. What was typed for something that has now been done (and did not only look) is empty
     * again, for the next message or question, unless something else has been typed there since. And what the fields say of a
     * refusal is not said below once more.
     */
    fun press(action: Action, panel: Panel, app: AppdApp) {
        val given = action.asks.mapNotNull { asked -> text(asked, panel)?.let { asked to it } }.toMap()
        val pressed = action.press(given)
        // The phone may be turned before there is an outcome, or somebody goes on: it is waited for all the same.
        MainScope().launch {
            val outcome = pressed.await()
            if ((outcome is Outcome.Done || outcome is Outcome.Kept) && !action.looks) for ((asked, text) in given) at(asked, panel).let { if (all[it]?.typed == true && all[it]?.text == text) empty(it) }
            if (outcome is Outcome.Refused) panel.explained(outcome, panel.pieces.map { it["field"]["name"].text }.toSet())
        }
    }

    /** Somebody else is here now: what was typed and chosen is not for them to see. */
    fun whose(who: Int) {
        if (who != this.who) all.keys.toList().forEach(::empty)
        this.who = who
    }

    /** What Android keeps of it when it ends the app, but no password. */
    fun kept(): ArrayList<HashMap<String, String>> = listOf(true, false).mapTo(ArrayList()) { typed ->
        all.filterValues { it.typed == typed && !it.secret && it.text != null }.mapValuesTo(HashMap()) { it.value.text!! }
    }
    fun back(kept: List<Map<String, String>>) {
        if (all.isEmpty()) kept.forEachIndexed { i, some -> some.forEach { (at, text) -> all[at] = Said().also { it.text = text; it.typed = i == 0 } } }
    }
}

/**
 * The same ones after the phone was turned. Where Android ended the app and brings it back, others that have what was in
 * them, but for passwords.
 */
@Composable
internal fun rememberForms(view: AppdApp.View): Forms {
    val forms = retain(view.opened) { Forms(view.who) }
    return rememberSaveable(view.opened, saver = Saver({ it.kept() }, { forms.apply { back(it) } })) { forms }
}

/** Something to scan for: what asked (`{ to }`, or `{ method, path, body }`), and the panel it is in. */
internal class Scan(val scan: JsonElement, val panel: Panel)

/** What lies over the screen. */
internal class Over {
    var scanning by mutableStateOf<Scan?>(null)
    /** The code on the screen for someone else's device to read; and how many slips were read before: one more is the answer to it. */
    var showing by mutableStateOf<Showing?>(null)
    var slips = 0
}

/** The application whose screens these are, for the pieces that an app draws itself. */
val LocalApp = staticCompositionLocalOf<AppdApp> { error("There is an application only inside a Page") }
/**
 * Opens a place, as Compose's `LocalUriHandler` opens an address. For the pieces that an app draws itself:
 *
 *     val open = LocalOpenPlace.current
 *     Text(it["title"].text, Modifier.clickable { open(it["to"].place) })
 */
val LocalOpenPlace = staticCompositionLocalOf<(Place?) -> Unit> { {} }
/** The shell's own colour. */
val LocalAccent = compositionLocalOf { Look.ink }
/** Whether there is room for things side by side. */
val LocalWide = compositionLocalOf { false }

internal val LocalDesign = staticCompositionLocalOf { Design() }
internal val LocalForms = staticCompositionLocalOf { Forms() }
internal val LocalOver = staticCompositionLocalOf { Over() }
/** Where the application keeps its pictures. */
internal val LocalMedia = compositionLocalOf { "" }
/** Whether each part is to say whose it is. */
internal val LocalMade = compositionLocalOf { false }
/** Where somebody is: what leads there is marked. */
internal val LocalHere = compositionLocalOf<Place?> { null }
