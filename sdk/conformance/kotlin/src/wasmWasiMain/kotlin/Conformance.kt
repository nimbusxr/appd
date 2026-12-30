// Uses everything the Kotlin SDK has, once: what ../rust/src/lib.rs does, as Kotlin says it.
import appd.*
import appd.screens.*
import kotlin.wasm.ExperimentalWasmInterop
import kotlin.wasm.WasmExport

private fun why(e: Refused) = obj("message" to e.message, "status" to e.status, "offline" to e.offline, "unknown" to e.unknown, "fields" to e.fields, "why" to e.why)
private fun orWhy(ask: () -> Any?): Any? = try { ask() } catch (e: Refused) { why(e) }

/** What is said to a system that does not speak HTTP. (The bytes that come have no text in them.) */
private fun lines(): Any {
    val line = connect("log")
    val quiet = connect("quiet", "quiet-2.example:5432")
    val every = ByteArray(256) { it.toByte() }
    for (many in listOf(0, 1, 2, 3, 256)) line.send(every.copyOf(many))
    val told = mutableListOf<String>()
    fun hands(answer: String) = { said: String -> told += "$answer $said"; if (said.startsWith("n,,")) "r=abcd,s=c2FsdA==,i=4096" else answer }
    fun done(ask: () -> Unit) = orWhy { ask(); "done" }
    fun read(line: Line, many: Int) = orWhy { line.read(many).map { it.toInt() and 255 } }
    return ok(obj(
        "lines" to listOf(line, quiet).map { listOf(it.at, it.user, it.mechanism) },
        "read" to listOf(read(line, 0), read(line, 5), read(line, 256), read(line, 1001), read(quiet, 5)),
        "proved" to listOf(done { line.prove("SCRAM-SHA-256", hands("v=ok")) }, done { line.prove("SCRAM-SHA-512", hands("v=no")) }, done { line.prove("SCRAM-SHA-256") { refuse(502, "it hung up") } }, done { quiet.prove("SCRAM-SHA-256", hands("v=ok")) }),
        "password" to listOf(done { line.password() }, done { quiet.password() }), "told" to told,
        "sent" to done { quiet.send("x".encodeToByteArray()) }, "away" to done { connect("away") }, "nowhere" to done { connect("nowhere") },
    ))
}

private fun hosts(): Any {
    val entry = entries("board", "note")[0]
    val offered = tools("shop.ui")
    val letIn = assistants()
    val who = presented()!!
    register("board", "note", "n1", obj("says" to "<b>&"), "Note")
    register("board", "note", "n2", obj())
    install("child", "child@1.0.0", obj("a" to 1))
    hold("h1")
    release("h1")
    count("sold", 3)
    event("loan.returned", "l1", obj("book" to "b1"))
    again(60)
    undo("Undo", "back", "x", 1)
    sleep(5)
    log("a line")
    return obj(
        "call" to call("stock", "level", "é", 2, null, true, mapOf("a" to listOf(1))), "bare" to call("stock", "all"),
        "entity" to entity("bag", "b1", "add", "tee"),
        "entry" to arr(entry.ref, entry.owner, entry.operation, entry.id, entry.data, entry.callable, entry.release.name, entry.release.version), "invoked" to invoke("board", entry, "draw", 1),
        "some" to entriesWhere("board", "note", "says", "hi").size, "none" to entriesWhere("board", "note", "says", mapOf("a" to listOf(1))).size,
        "config" to config(), "scope" to scope(), "name" to installedAs(), "subject" to subject(),
        "presented" to arr(who.id, who.subject, who.knownIn, who.scope, who.method, who.path, who.body, who.records),
        "now" to now(), "minute" to minute(), "uuid" to uuid(), "sequence" to sequence("orders"),
        "outside" to outside("bank", "/charge", obj("cents" to 5)), "look" to outsideLook("bank", "/rate"), "put" to outsideHttp("PUT", "bank", "/limits/ada", obj("cents" to 7)), "get" to outsideHttp("GET", "bank", "/limits/ada"), "check" to outsideHttpLook("PUT", "bank", "/limits/check", obj("cents" to 7)),
        "unanswered" to listOf(orWhy { outside("printer", "/slips", obj("n" to 1)) }, orWhy { outside("mail", "/letters", obj("n" to 1)) }, orWhy { outsideLook("slow", "/rate") }, orWhy { found { outside("printer", "/slips", obj("n" to 2)) } }),
        "tools" to offered.map { listOf(it.name, it.description, it.input, it.acts, it.team) },
        "used" to useTool("shop.ui", "find", obj("q" to "tee")), "refused" to orWhy { useTool("shop.ui", "refuse", obj()) }, "wordless" to orWhy { useTool("shop.ui", "wordless", obj()) },
        "assistants" to letIn.map { listOf(it.id, it.name, it.address, it.shell, it.acts, it.since, it.used, it.ends) }, "cut" to arr(cutOff("q1"), cutOff("q9")),
        "missing" to orWhy { call("stock", "missing") }, "away" to orWhy { call("stock", "away") }, "broken" to orWhy { call("stock", "broken") },
        "found" to arr(found { call("stock", "level", 1) }, found { call("stock", "missing") }, found { call("stock", "away") }, found { call("stock", "hidden") }, orWhy { found { call("stock", "broken") } }),
    )
}

private fun screen(): Any {
    val face = Face("shop.ui", "Tests")
    face.screen("order/:id/return/:line", "Return")
    face.screen("cover", "Cover", Room(gap = 24, padding = 16))
    face.panel("p", screen = "home", entrypoint = "Panel")
    face.panel("q", screen = "home", entrypoint = "Panel", title = "A panel", slot = "side", order = 20, edge = true)
    face.nav("n", label = "Home", to = "home")
    face.nav("m", label = "Bag", to = "bag", icon = "bag", order = 2, entrypoint = "Badge")
    face.tool("find", "Finds", "GET", "/find/{q}", obj("type" to "object"), false)
    return show(listOf(
        of("text", "a"), of("card", obj("title" to "b")).with("note" to "c", "nothing" to null), obj("title" to "d").with("note" to "e"),
        action("Go", "POST", "/go", obj("size" to chosen("size"))), action("Bare", "DELETE", "/go").with("done" to "Gone"),
        offer("Add", "shop", "add", obj("sku" to "tee"), "/told"),
        of("link", obj("to" to to("product", "sku" to "tee"))), renew("/fresh", 1), follow("/here", "says so"),
    ), "All", head("All there is", "Two lines", "/covers/all.jpg", names = mapOf("robots" to "noindex"), properties = mapOf("og:type" to "book")))
}

private fun needs(http: Http): Any {
    val all = listOf("word", "many", "half", "empty", "none", "deep", "other")
    return ok(arr(all.map { orWhy { http.text(it) } }, all.map { orWhy { http.int(it) } }))
}

private fun asked(r: Request): Any {
    val h = r.http
    val a = Asked(r.arg(1))
    val c = r.condition
    return created(obj(
        "target" to r.target, "method" to r.method, "http" to arr(h.method, h.path, h.param("id"), h.param("none"), h.under, h.query, h.body, h.contentType, h.accept, h.follows, h.wantsPage),
        "asked" to arr(a.screen, a.id, a.param("sku"), a.scope, a.place?.toList()),
        "condition" to arr(c.name, c.scope, c.session, c.subject, c.device?.let { listOf(it.key, it.name, it.registered) }),
    ))
}

private fun kept(r: Request): Any {
    val before = state.has("n")
    state["n"] = obj("a" to arr(1, "<&>"))
    state.delete("m")
    return arr(r.target, r.id, before, state["n"], state["m"], state.list("n").map { it.toList() })
}

@OptIn(ExperimentalWasmInterop::class)
@WasmExport("appd_handle")
fun run() = component { r ->
    when (r.target) {
        "activate" -> null
        "Hosts" -> hosts()
        "Screens" -> screen()
        "Asked" -> asked(r)
        "Needs" -> needs(r.http)
        "Lines" -> lines()
        "Holds" -> holds(r.condition.subject != null)
        "Book" -> book().json
        "Blocks" -> allBlocks()
        "MoreBlocks" -> moreBlocks()
        "Pieces" -> starterPieces()
        "Cards" -> cards()
        "HeadedBlocks" -> headedBlocks()
        "NoComparison" -> noComparison()
        "DrawEach" -> eachDrawn(r)
        "Html" -> html("<p>é</p>")
        "Text" -> page("text/css", "a{}", "max-age=60")
        "GoesOn" -> goingOn("application/json", "", "7")
        "Hidden" -> hide()
        "Addresses" -> ok(listOf(
            orWhy { address("/authors/:author/books/:id?by=:author&at=12:30&none=:none", "author" to "Ada/B é+%?", "id" to "{id}", "none" to "") },
            orWhy { address("/a:b/:n/", "n" to "7") }, orWhy { address("/:n", "n" to "..") }, orWhy { address("/:n/x", "n" to "") }, orWhy { address("/:n") },
        ))
        "Refuses" -> refuse(409, "sold out")
        "SaysMore" -> refuse(422, "that does <not> work", "due" to "Not before today", "reader.email" to "Not an é-mail address", why = "too-soon")
        "Because", "Breaks" -> try {
            call("stock", if (r.entrypoint == "Breaks") "broken" else "missing")
        } catch (e: Refused) {
            throw Refused(e.message.orEmpty(), e.status, mapOf("n" to "Not this one"), "gone")
        }
        "HandsOn" -> call("stock", "extend")
        "Itself" -> own("Shelf", "drawn", "north", obj("é" to 1))
        "Relays" -> handOn(r, "board", entries("board", "note")[0], "draw")
        "Renames" -> rename("due" to "until", "reader" to "borrower") { call("stock", "extend") }
        "Adds" -> try { call("stock", "extend") } catch (e: Refused) {
            throw Refused(e.message.orEmpty(), e.status, e.fields + mapOf("n" to "Not this one", "due" to "Not on a Sunday"), "closed")
        }
        "Lacks" -> r.http.int("n")
        "Fails" -> call("stock", "broken")
        "Passes" -> call("stock", "missing")
        "entity:bag" -> if (r.method == "add") kept(r) else unknown(r)
        else -> unknown(r)
    }
}

fun main() {}
