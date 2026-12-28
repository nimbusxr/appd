// What the shop is saying this week. The deals team's component. They write Kotlin.
//
// The line across the very top, the picture that opens the home screen and, while a deal is on,
// the banner that announces it. It reads the deals from where they take effect: the adjustments
// registered with pricing right now. So a deal is announced exactly as long as it changes prices,
// and the day a campaign is removed its banner is gone with its discount.
//
// Configuration: `hero` (`eyebrow`, `title`, `text`, `cta`, `to`, `picture`), the picture that
// opens the home screen, and `standing`, what the top line says when no deal is on.
import appd.*
import appd.blocks.*
import appd.screens.Face
import appd.screens.hide
import appd.screens.show
import appd.screens.to
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject
import kotlin.wasm.ExperimentalWasmInterop
import kotlin.wasm.WasmExport

private val shop = Face("shop.ui", team = "Deals")

/** What the design team calls a banner, or an announcement: its component draws them (../../look says what there is), and that is handed on unread.
 *  Without that component each is words and a link. */
private fun drawn(vararg pieces: Block): JsonElement {
    fun plain(piece: Block) = piece.json["piece"]["says"].let { says -> column(listOf("title", "words", "call").map { says[it].text }.filter { it.isNotEmpty() }.map { text(it) }).press(obj("to" to says["press"])) }
    val drawing = orNull { unread("look.ui", "draw", pieces.map { it.json }) }?.takeIf { "$it".startsWith("{") }
    return show(obj("blocks" to arr(drawing ?: column(*pieces.map(::plain).toTypedArray()).json)))
}
private fun announcement(loud: String, words: String, call: String? = null, press: JsonElement? = null) =
    piece("announcement", obj("title" to loud, "words" to words, "call" to call, "press" to press))
private fun banner(kind: String, eyebrow: String, title: String, words: String, call: String, press: JsonElement, picture: String? = null) =
    piece("banner", obj("kind" to kind, "eyebrow" to eyebrow, "title" to title, "words" to words, "call" to call, "press" to press, "picture" to picture?.let { obj("key" to it, "tint" to "#b0aba0") }))
private fun money(cents: Long) = "\$${cents / 100}.${(cents % 100).toString().padStart(2, '0')}"

/** Where a department is, or all there is. (Not in [Deal]: in a class `to("shop")` is Kotlin's own `to`, a pair of it and "shop".) */
private fun screen(of: String?) = if (of == null) to("shop") else to("department", "id" to of)

/** A deal, as the component that changes the prices registered it. */
private class Deal(registered: Entry) {
    private val data = registered.data
    private val department = data["department"].text.ifEmpty { null }
    val label = data["label"].text
    val leadsTo = screen(of = department)

    /** In a sentence: "20% off everything in Outdoors", "10% off everything when you spend $50.00". */
    val says: String get() {
        // The department by its name, as the catalog team spells it.
        val named = department?.let { id ->
            orNull { call("catalog", "departments") }.list.firstOrNull { it["id"].text == id }?.get("name")?.text ?: id
        }
        val spend = data["minSubtotal"].int
        return "${data["percentOff"].int}% off everything" + (named?.let { " in $it" } ?: "") + (if (spend > 0) " when you spend ${money(spend)}" else "")
    }
}

private fun <T> orNull(ask: () -> T): T? = try { ask() } catch (_: Refused) { null }
private fun deals() = entries("pricing", "adjustment").map(::Deal)

private fun announcement(): Any {
    val deal = deals().firstOrNull() ?: return config()["standing"].text.let { if (it.isEmpty()) hide() else drawn(announcement("", it)) }
    return drawn(announcement(deal.label, deal.says, "Shop now", deal.leadsTo))
}

private fun hero(): Any {
    val hero = config()["hero"]
    fun said(what: String, otherwise: String) = hero[what].text.ifEmpty { otherwise }
    return drawn(banner(
        "season", said("eyebrow", "New this season"), said("title", "Made for every day"),
        said("text", "Things that are a pleasure to use, made to be kept. Delivered, or waiting for you at the store in an hour."),
        said("cta", "Shop new arrivals"), json(said("to", "shop")), said("picture", "hero/home"),
    ))
}

private fun banners(): Any = deals().map {
    banner("deal", "On now", it.label, "${it.says}. Prices are as marked, and the saving shows in your bag.", "Shop the deal", it.leadsTo)
}.let { if (it.isEmpty()) hide() else drawn(*it.toTypedArray()) }

@OptIn(ExperimentalWasmInterop::class)
@WasmExport("appd_handle")
fun run() = component { r ->
    when (r.target) {
        "activate" -> {
            shop.panel("announcement", screen = "*", entrypoint = "Announcement", slot = "announce", alike = true)
            shop.panel("hero", screen = "home", entrypoint = "Hero", slot = "hero")
            shop.panel("deals", screen = "home", entrypoint = "Deals")
        }
        "Announcement" -> announcement()
        "Hero" -> hero()
        "Deals" -> banners()
        else -> unknown(r)
    }
}

fun main() {}
