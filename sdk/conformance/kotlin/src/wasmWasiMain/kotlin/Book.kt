import appd.blocks.*
import appd.blocks.Align.*
import appd.blocks.StateName.*
import appd.*
import appd.screens.*
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonPrimitive
import pieces.blocks.*

private const val RING = "M 32 4 A 28 28 0 1 1 31.99 4"
private const val STAR = "M12 2l3.1 6.3 6.9 1-5 4.9 1.2 6.8L12 17.8 5.8 21 7 14.2 2 9.3l6.9-1z"
private const val HILL = "M0 60 C 40 20 80 90 130 50 S 220 30 300 70 L 300 120 L 0 120 Z"

private fun cover(title: String, by: String) = layers(
    column().style(Style(height = 220.0, gradient = Gradient(angle = 160.0, colors = listOf("#1b3a4b", "#5b8a72")), borderRadius = 24.0)),
    path(HILL, listOf(0, 0, 300, 120), Fit.Fill).style(Style(height = 120.0, left = 0.0, right = 0.0, bottom = 0.0, fill = "#ffffff22")),
    column(
        text(title).role(Role.Heading).style(Style(fontSize = 34.0, fontWeight = 700.0, color = "#ffffff", letterSpacing = -0.6)),
        text(by).style(Style(fontSize = 15.0, color = "#ffffffcc")),
    ).style(Style(left = 22.0, bottom = 20.0, gap = 4.0)),
).style(Style(height = 220.0, borderRadius = 24.0, overflow = Overflow.Hidden))

private fun read(percent: Int): Block {
    val line = Style(width = points(64), height = 64.0, stroke = "line", strokeWidth = 7.0)
    return layers(
        path(RING, listOf(0, 0, 64, 64)).style(line),
        path(RING, listOf(0, 0, 64, 64), from = 0.0, to = percent / 100.0).style(line.copy(stroke = "accent", strokeLinecap = Linecap.Round)).transition(600.0),
        text("$percent%").style(Style(fontSize = 15.0, fontWeight = 700.0, alignSelf = Center, justifySelf = Center)),
    ).role(Role.Image).label("$percent percent read").style(Style(width = points(64), height = 64.0))
}

private fun star(n: Int) = path(STAR, listOf(0, 0, 24, 24)).label(listOf("One star", "Two stars", "Three stars")[n - 1]).press(put("stars", n))
    .style(Style(width = points(40), height = 40.0, fill = "line")).on(atLeast("stars", n.toDouble()), Style(fill = "#f2a900")).transition(150.0)

/** The page of `sdk/schemas/book.json`. */
fun book(): Block {
    val card = Style(padding = 16.0, borderRadius = 20.0, borderWidth = 1.0, borderColor = "line")
    val strong = Style(fontSize = 17.0, fontWeight = 600.0)
    return column(
        cover("Persuasion", "Jane Austen, 1817"),
        row(
            read(62),
            column(
                text("Due back on Friday").style(strong),
                text("96 pages left, about 18 a day").style(Style(fontSize = 14.0, color = "soft")),
            ).style(Style(flex = 1.0, gap = 2.0)),
            text("Keep longer").press(post("/loans/persuasion/longer", obj()))
                .style(Style(paddingX = 16.0, paddingY = 10.0, borderRadius = 99.0, background = "accent", color = "onAccent", fontWeight = 600.0, fontSize = 15.0))
                .on(Pressed, Style(scale = 0.96, opacity = 0.85)).transition(120.0),
        ).style(card.copy(gap = 14.0, alignItems = Center)),
        column(
            text("How did you like it?").style(strong),
            row((1..3).map(::star)).style(Style(gap = 8.0)),
            text("Send it").show(atLeast("stars", 1.0)).press(post("/books/persuasion/stars", obj("stars" to chosen("stars"))))
                .style(Style(paddingX = 16.0, paddingY = 12.0, borderRadius = 14.0, background = "ink", color = "paper", fontWeight = 600.0, textAlign = Center)).transition(200.0),
        ).style(Style(gap = 12.0, padding = 16.0, borderRadius = 20.0, background = "light-dark(#f6f3ec, #23211c)")),
        piece("map", obj("at" to "Main library", "lat" to 52.37, "lon" to 4.89))
            .fallback(row(text("On the shelf in the main library, second floor").style(Style(fontSize = 15.0, flex = 1.0))).style(card)),
    ).style(Style(gap = 16.0, padding = 16.0, maxWidth = 640.0))
}

/** Whatever else there is to say in blocks, once. */
fun allBlocks() = show(
    text("Emma").role(Role.Heading).style(Style(textStyle = TextStyle.Title)),
    input("mail", InputKind.Email, placeholder = "ada@example.org").label("E-mail").on(Refused, Style(borderColor = "danger")),
    refusal("mail"),
    text("Borrow").press(post("/loans", obj("book" to "emma", "mail" to chosen("mail"))).done("Yours.").go("loan/{id}").session("token").each().aside()).role(Role.Button),
    line(text("Due back on "), time(1766440000000, Format.Date).style(Style(fontWeight = 600.0)), money(18.75, "EUR")),
    line(time(1766440000000, Format.Day), day("2027-01-07"), day("2027-01-07", Format.Day)),
    text(chosen("stars")).value("stars", 2).show(equals("tab", "about")),
    text("Wide").key("wide").on(atLeast("stars", 1.0).copy(minWidth = 480.0), Style(opacity = 1.0)).on(maxWidth(300.0), Style(opacity = 0.0)),
    table(listOf(TableColumn(align = End, rank = 1)), listOf(row(number(3.0)).hold(to("book", "id" to "emma"))), header = true),
    switch("remind", true),
    slider("pages", 300.0, 100.0, 900.0, step = 50.0),
    choice("branch", "main", "main" to "Main library", "east" to "East branch"),
    scroll(Direction.Row, listOf(image("emma", Fit.Contain).label("The cover")), more = obj("after" to "emma")),
    grid(listOf(text("Remove").press(send("DELETE", "/loans/emma").disabled(true))), columns = 2),
    text("Lend").press(post("/lend/emma", obj()).owner("To lend this book")),
    text("Pay the fee").press(post("/fees", obj("loan" to "l-7", "came" to chosen("came"))).visiting("{address}", "came")),
    text("Hand it back").press(post("/returns", obj("book" to "emma")).sign("Hand back Emma", "code", "30s", listOf("main/card/ada"), "answer")),
    agreed("a-7"),
    piece("code", obj("text" to slip("a-7"))),
    piece("scanner", obj("name" to "code")).on("found", to("book", "id" to "emma")).on("lost", put("code", "")),
    over(text("Lend it").drag(Drag(y = Dragged(name = "lend", ofSize = true, stops = listOf(Stop(0.0), Stop(1.0, "Close")))))
        .follow(Follow(translateY = Followed("lend", ofSize = true))), close = put("lend", 1)).show(below("lend", 1.0)),
    text("Emma").drag(Drag(x = Dragged(name = "emma", min = -1.0, max = 0.0, jump = true, stops = listOf(Stop(0.0, "Keep Emma"), Stop(-1.0, "Remove Emma", send("DELETE", "/wanted/emma"))))))
        .follow(Follow(opacity = Followed("emma", from = listOf(-1.0, 0.0), to = listOf(0.0, 1.0)))),
    scroll(Direction.Row, listOf(text("Emma")), name = "new", ofSize = true, snap = true),
    text("All books").sticky(),
    column(text("North").press(put("branch", "north")).role(Role.Radio)).label("Which branch?"),
    // (Three quarters of a row, of what is in sight of one that scrolls, of a column, and of a sheet.)
    row(text("Emma").style(Style(width = percent(75)))), scroll(Direction.Row, listOf(text("Emma").style(Style(width = percent(75))))), column(text("Emma").style(Style(width = percent(75)))),
    over(text("Emma").style(Style(width = percent(75))), close = put("emma", 0)).show(equals("emma", 1)),
    // (How far a row was scrolled of all there is, and how much of one in it is in sight.)
    scroll(Direction.Row, listOf(text("Emma").follow(Follow(scale = Followed("block/sight", from = listOf(0.0, 1.0), to = listOf(1.0, 0.92))))), name = "new", ofAll = true).show(atLeast("new", 0.0)),
    grid(listOf(text("As ever").press(action("Lend", "POST", "/loans", obj()).with("done" to "Lent."))), columns = 2, minColumn = 160.0),
)

/** More of a list that was asked for, and where it goes on. */
fun moreBlocks() = showMore(listOf(text("Emma")), obj("after" to "emma"))

/** What the starter package has (`starters/pieces`), each once, and where a piece goes by how many it is given, with others too. */
fun starterPieces() = show(
    title("Emma"),
    title(chosen("name")),
    button("Borrow", post("/loans", obj("book" to "emma"))),
    button("Emma", to("book", "id" to "emma")),
    field("to", "Reader"),
    field("mail", "E-mail", InputKind.Email, "ada@example.org"),
    sheet("lend", "Lend it", text("For three weeks"), text("To Ada")),
    dialog("sure", "Stop waiting", text("Stop waiting?")),
    carousel("new", points(264), listOf("Emma", "Walden", "Villette", "Persuasion").map { text(it) }),
    carousel("one", percent(80), text("Emma")),
    carousel("none", points(264)),
    swiped("emma", text("Emma"), "Give it back", post("/loans/emma/back", obj())),
    heading("All books"),
    heading(chosen("shelf")),
    chart("month", "How often it was lent", listOf("3 in May" to 3.0, "5 in June" to 5.0)),
    chart("days", "How often it was looked at", (0..16).map { "Day $it" to it * it % 7 - 1.5 }),
    chart("once", "Lent once", listOf("" to 0.35)),
    chart("never", "Never lent", listOf()),
)

/** Cards that another component draws, or does not. */
fun cards(): JsonElement {
    val books = listOf("Emma", "Walden", "Villette").map(::JsonPrimitive)
    val all = listOf("cards", "broken").flatMap { how -> drawnBy("card.ui", how, books) { text(it.text) } }
    return show(*all.map { it.key("k") }.toTypedArray())
}
fun headedBlocks(): JsonElement = show(text("Emma"), title = "Emma", head = head(description = "By Jane Austen"))
/** A condition that nothing meets, which is a mistake. */
fun noComparison() = show(text("Emma").show(equals("shelf", null)))
/** What is drawn for another component, but for what cannot be. */
fun eachDrawn(r: Request): JsonElement = drawEach(r.arg(0)) { if (it.text.isEmpty()) refuse(422, "it has a title") else text(it.text) }
