# The SDK for Android

For an app in Jetpack Compose that shows the screens which components make. The SDK asks for the screens and sends what is pressed.
It draws nothing: the composables, the texts in the fields and the way back are the app's. (`blocks/`, a module beside it, is a trial
that does draw: `Blocks(piece["blocks"], panel, app)` shows what a component made of rows, letters and lines itself, and
`BlockScreen(screen, app)` a whole screen of that. `src/main/baseline-prof.txt` in it says what Android compiles before the first start:
without it the first screens of an app that was just installed take longer. Measured on 2026-12-26 on an emulator, no phone yet (a
Pixel 9 with Android 16 at 60 Hz, on a Mac): in a row of 200 cards that follow the scroll, a scrolled frame takes 2.7 ms of the main
thread, and another text in one card 9 ms.)

```kotlin
class Library : Application() {
    // One for as long as the app runs, whichever way up it is held.
    val appd by lazy { AppdApp(this) }
}

@Composable
fun LibraryScreens(app: AppdApp) {
    val view by app.view.collectAsStateWithLifecycle()
    // Another application, if one is opened, has other places.
    var places by rememberSaveable(view.opened) { mutableStateOf(emptyList<Place>()) }
    BackHandler(places.isNotEmpty()) { places = places.dropLast(1) }
    // A component may lead somewhere, after something was done.
    DisposableEffect(app) {
        app.onGo = { places += it }
        onDispose { app.onGo = null }
    }
    ScreenView(app.screen(places.lastOrNull() ?: view.start))
}

@Composable
fun ScreenView(screen: Screen) {
    val now by screen.view.collectAsStateWithLifecycle()
    LazyColumn {
        items(now.panels, { it.id }) { panel ->
            panel.pieces.forEach { piece ->
                // One piece that a component calls "lend". What this app does not know it leaves out.
                if (piece.has("lend")) LendForm(piece["lend"]["title"].text, panel.action(piece["lend"]["action"]))
            }
        }
    }
}

// Android draws an app under the clock and the buttons as well: where nothing keeps them free, a screen begins there. So at the top:
// setContent { Box(Modifier.safeDrawingPadding()) { LibraryScreens((application as Library).appd) } }

@Composable
fun LendForm(book: String, lend: Action) {
    var reader by rememberSaveable { mutableStateOf("") }
    val scope = rememberCoroutineScope()
    val wrong = lend.outcome?.fields?.get("reader")
    Column {
        Text(book)
        TextField(reader, { reader = it }, label = { Text("Who takes it?") }, isError = wrong != null, supportingText = { wrong?.let { Text(it) } })
        Button({
            val lent = lend.press(mapOf("reader" to reader))
            scope.launch { if (lent.await().isDone) reader = "" }
        }, enabled = !lend.sending) { Text(lend.label) }
    }
}
```

**A button knows how it is doing.** `sending` is true from the tap until there is an outcome. The outcome is `Done`,
`Refused` (with the component's words, and which field is wrong), `Kept` (no connection: it is sent later, and
`change.settled()` says what came of it) or `Unreachable` (nobody knows; pressed again it is still that one change).
What was pressed arrives in the order it was pressed in, for the whole app: the first at once, and what is pressed before
its answer is there together, in the next request. Where somebody else has signed in before
the answer comes, it is `Unreachable`, and they are told nothing of it.

**What became of a press is said once more**, for a line at the edge of the screen: `app.view.value.notice`. Where the component said it, that is
`notice.said`. Where nobody but the app can know (no connection, or nobody said yes for the device's owner), `said` is empty and
`notice.what` says which it is. Have words for these, or somebody presses a button and hears nothing of it.

**Somebody goes to an address outside.** An action may have a `visit`: to pay, to sign a paper, to let something else of theirs be used. Where the component knows the address they leave at once; where only its answer has it, the press is sent first. Either way
it is sent when they are back, with what they came back with, and the button is `sending` until then. How it is opened is the app's to say, as with `owner`: `app.visits = Visits.window(context)`, in a tab of the browser over the app, which sends people back to "<the app's id>:/back": the SDK's own manifest says so. Whoever closes it has pressed
nothing: the outcome is `refused`, with `why` `"visit"`. Android may end the app meanwhile: what was pressed is kept with who is signed in, for an hour, and sent when they are back. ([ADR 150](../../docs/adrs/0150-a-press-may-take-somebody-to-an-address-outside.md))

**A device signs for its person.** An action that has a `sign` is not sent: the app asks the person first (`app.agree`, a function that is given the
sentence and says whether they agree), and the node in it signs the request together with the sentence. What was signed is a value on the screen, under the
name that the component gave it, and no request takes it along. What another device handed over goes to `panel.takes(text)`.
[`../pieces.md`](../pieces.md) has the whole of it. An app with no node cannot, and the refusal says so.

**More rows, or what fits a word.** A component says so with an action that has `"method": "GET"`, or `"QUERY"` where what is asked is long or private. It is pressed like any other (its `looks` is true: leave what was typed for it where it is), and the answer is in the
outcome: `(panel.action(list["more"]).press(mapOf("after" to last)).await() as? Outcome.Done)?.let { rows += it.answer["loans"].list }`. It
changes nothing: it waits for no other press, and it is given up when the person leaves the screen.

**Where a row leads.** A list says it once, `"to": "book/{id}"`, and each row fills it in: `app.to(way, row)`.

**A screen asks, and hears of changes, for as long as its `view` is collected.** `collectAsStateWithLifecycle` does that while the app
is in view, so there is nothing to start and nothing to stop. Whoever turns the phone has not left the screen: what came of a press is
still at its button.

**What is drawn again.** A panel is another object as soon as something in it changes, one of its buttons too, and the same one
otherwise. A composable that is given a panel is drawn again for that panel only.

**Types.** A piece is JSON. `panel.read<Loan>(piece["loan"])` makes any `@Serializable` type of it, or null where a newer component sends
something else, and then the log says why. `press` takes a map, or any `@Serializable` type.

**No connection.** The app carries a node of the application (`Node.kt`), which answers when nobody else does. A change is written down
under a key before it is sent, so an app that was killed meanwhile does not make it twice. The node is a library in a module
of its own, `node/` (`us.nimbusxr.appd:android-node`), which such an app names besides, and an app without one has none of it. In this repository the app's
build builds it: `examples/omnichannel/android/build.sh` shows how. `EdgeHost` starts it (`framework/edge/phone/java`), as in Flutter and React Native: it
has what is compiled kept among the app's caches, and lets go of what is remembered when Android wants memory back.

**The phone's backup** has neither who is signed in nor the key of the node, whatever the app says of `allowBackup`: both are in files that no backup takes along,
sealed with a key which the Keystore keeps (`Sealed.kt`). Nor has it what the node copied, and what still waits to be sent stays on this phone, too.

**Tests** need no emulator: `gradle testDebugUnitTest` in `examples/omnichannel/android`, which includes this SDK and its modules (in `mise run test`,
where there is an Android SDK). `src/test/kotlin/us/nimbusxr/appd/Host.kt` stands in for the host. A preview of a composable needs neither:
`Action("Lend", sending = true)`.
