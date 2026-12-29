# The SDK for iPhone and iPad

For an app in SwiftUI that shows the screens which components make. The SDK asks for the screens and sends what is pressed.
It draws nothing: the views, the texts in the fields and the way back are the app's. (`AppdBlocks`, another product of this package,
is a trial that does draw: `Blocks(piece["blocks"], in: panel)` shows what a component made of rows, letters and lines itself, and
`BlockScreen(screen)` a whole screen of that.)

```swift
import Appd
import SwiftUI

@main struct Library: App {
    @State private var app = AppdApp()
    @State private var path: [Place] = []

    var body: some Scene {
        WindowGroup {
            NavigationStack(path: $path) {
                ScreenView(screen: app.screen(app.home))
                    .navigationDestination(for: Place.self) { ScreenView(screen: app.screen($0)) }
            }
            // A component may lead somewhere, after something was done.
            .onAppear { app.onGo = { path.append($0) } }
        }
    }
}

struct ScreenView: View {
    let screen: Screen

    var body: some View {
        List(screen.panels) { panel in
            ForEach(Array(panel.pieces.enumerated()), id: \.offset) { _, piece in
                // One piece that a component calls "lend". What this app does not know it leaves out.
                if piece.has("lend") { LendForm(book: piece["lend"]["title"].text, lend: panel.action(piece["lend"]["action"])) }
            }
        }
        .task { await screen.show() }
    }
}

struct LendForm: View {
    let book: String
    let lend: Action
    @State private var typed: Values = [:]

    var body: some View {
        Section(book) {
            TextField("Who takes it?", text: $typed.reader)
            if let wrong = lend.outcome?.fields["reader"] { Text(wrong).foregroundStyle(.red) }
            Button(lend.label) {
                Task { if await lend.press(typed).value.isDone { typed = [:] } }
            }
            .disabled(lend.sending)
        }
    }
}
```

**A button knows how it is doing.** `sending` is true from the tap until there is an outcome. The outcome is `.done`,
`.refused` (with the component's words, and which field is wrong), `.kept` (no connection: it is sent later, and
`await change.settled` says what came of it) or `.unreachable` (nobody knows; pressed again it is still that one change).
What was pressed arrives in the order it was pressed in, for the whole app: the first at once, and what is pressed before
its answer is there together, in the next request. Where somebody else has signed in before
the answer comes, it is `.unreachable`, and they are told nothing of it.

**What became of a press is said once more**, for a line at the edge of the screen: `app.notice`. Where the component said it, that is
`notice.said`. Where nobody but the app can know (no connection, or nobody said yes for the device's owner), `said` is empty and
`notice.what` says which it is. Have words for these, or somebody presses a button and hears nothing of it. (`AppdUI` has its own.)

**Somebody goes to an address outside.** An action may have a `visit`: to pay, to sign a paper, to let something else of theirs be used. Where the component knows the address they leave at once; where only its answer has it, the press is sent first. Either way
it is sent when they are back, with what they came back with, and the button is `sending` until then. How it is opened is the app's to say, as with `owner`: `app.visits = .window()`, in the system's own window, which sends people back to "<the bundle identifier>:/back" with nothing to set up. Whoever closes it has pressed
nothing: the outcome is `refused`, with `why` `"visit"`. ([ADR 150](../../docs/adrs/0150-a-press-may-take-somebody-to-an-address-outside.md))

**A device signs for its person.** An action that has a `sign` is not sent: the app asks the person first (`app.agree`, a function that is given the
sentence and says whether they agree), and the node in it signs the request together with the sentence. What was signed is a value on the screen, under the
name that the component gave it, and no request takes it along. What another device handed over goes to `panel.takes(text)`.
[`../pieces.md`](../pieces.md) has the whole of it. An app with no node cannot, and the refusal says so.

**More rows, or what fits a word.** A component says so with an action that has `"method": "GET"`, or `"QUERY"` where what is asked is long or private. It is pressed like any other (its `looks` is true: leave what was typed for it where it is), and the answer is in the
outcome: `if case .done(let found) = await panel.action(list["more"]).press(["after": last]).value { rows += found.answer["loans"].list }`. It
changes nothing: it waits for no other press, and it is given up when the person leaves the screen.

**Where a row leads.** A list says it once, `"to": "book/{id}"`, and each row fills it in: `app.to(way, row)`.

**`.task { await screen.show() }`** is what makes a screen ask, and hear of changes, while somebody sees it. It stands there because
nothing tells an object that its view was covered by the next one or is gone; `.task` ends when it is. An app writes it once, where
it draws a screen. Where one view is given another screen, it is `.task(id: screen.id)`.

**Types.** A piece is JSON. `panel.read(Loan.self, piece["loan"])` makes any `Decodable` type of it, or nothing where a newer component sends
something else, and then the log says why. `press` takes a dictionary, `Values`, or any `Encodable` type.

**No connection.** An app can carry a node of the application (`Node.swift`), which answers when nobody else does. A change is written down
under a key before it is sent, so an app that was killed meanwhile does not make it twice. The node is a library, which such an app
links. It names the product `AppdNode` of this package besides `Appd` and says `AppdApp(node: .linked)`:
`examples/calculator/ios/Package.swift` and `build.sh` beside it show how. An app without one asks its host each time, and says nothing of it.
**The phone's backup** has neither who is signed in nor the key of the node: both are in the Keychain, for this device only (`Safe.swift`). Nor has it what the
node copied, and what still waits to be sent stays on this phone, too. Only where an app does everything by itself (`AppdApp(alone:)`) does the phone have the one
copy there is, so that one goes along.

The node keeps what it compiled among the app's caches, and lets go of what it remembers when iOS warns that memory is short.
An operator with a certificate authority of their own puts its certificate (PEM) into the app and says the file's name in the app's Info.plist, as
`AppdAuthority`: the node then believes that authority and no other, nothing on the phone has to trust it, and all the app asks at the application's address goes through the node, pictures too.

**From iOS 17 on, with Xcode 26.6 or newer.** (`starters/swiftui` makes nothing special of a phone that folds
when it is built with one older than 27.1.) One thing is only right from iOS 18 on: before that, VoiceOver still names what a box of blocks cuts off, such as
the button beside a row that can be swiped away.

**With a keyboard.** iOS itself shows where its keys are, to whoever has switched on Full Keyboard Access, and does not tell a block of it. So
a block that says how it looks while it is `focused` looks so here while somebody types in it, and at no other time; in a browser and on
Android also while the keys are at something in it.

**Tests** need no simulator: `xcrun swift test --package-path sdk/swift` (in `mise run test`, on a Mac). `Tests/AppdTests/Host.swift` stands in for the host.
A view's own preview needs neither: `Action(label: "Lend", sending: true)`.
