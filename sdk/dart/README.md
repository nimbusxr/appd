# The SDK in Dart, for Flutter

A trial. For an app in Flutter that shows the screens which components make. Four packages, and three for those who want them:

- **`appd`** (this folder) asks for the screens and sends what is pressed. It is Dart alone, and has no word of Flutter in it.
- **`appd_blocks`** (`blocks/`) draws in Flutter what a component made of [building blocks](../schemas/blocks.schema.json): `Blocks` one
  piece, `BlockPanels` what is in a screen's panels, `BlockScreen` a whole one. It has no look, no words and no routes of its own.
- **`appd_phone`** (`phone/`) is what an app asks of an iPhone or an Android phone and Flutter has no word for, in a few lines of Swift and Kotlin:
  where secrets are kept, whether whoever holds it is its owner, and where the app's own files go.
- **`appd_node`** (`node/`) is for an app that goes on with no connection: appd's edge host as a library.
- **`appd_camera`**, **`appd_scene`** and **`appd_map`** (`camera/`, `scene/`, `map/`) are [pieces](../pieces.md): what the camera reads, things in three
  dimensions, and Apple's map with blocks on it. Each is by itself, so that an app without a camera has no word about one.

The folder is named after the language, as the others are: an app without Flutter, or a program that draws nothing, can use the first.

```dart
const at = 'https://library.example/library/main/desk';
final phone = await Phone.open(), app = AppdApp(at, device: phone.device, node: await phone.node(linked, at))..owner = Phone.owner;
app.onGo = (place) => …;       // a component leads somewhere, after something was done
final home = app.screen(app.home), stop = home.listen(() => setState(() {}));

// In a widget:
BlockScreen(home, app)

// Or by hand: one piece that a component calls "lend".
final lend = home.view.panels.first.action(piece['lend']['action']);
switch (await lend.press({'reader': 'Ada'})) {
  case Done(:final said): …                 // "Emma is lent"
  case Refused(:final fields): …            // fields['reader'] says what is wrong there
  case Kept(:final change): …               // until there is a connection; change.settled says what became of it
  case Unreachable(): …                     // nothing answered; the same press again is the same change
}
```

What was pressed is done in the order it was pressed in, for the whole app: the first goes out at once, and what is pressed before its answer is
there goes out together, in the next request.

A link that the app was opened with leads to a place: `app.follow(FromLink(link, development: phone.development))`. It is null, and the person is told,
where that is no screen of this application's; nothing else a link says counts in an app that people have.

What the blocks cannot say, a camera or a map, is a piece that the app hands over by name (`pieces:`), with what
[`../pieces.md`](../pieces.md) says of one.

**Our own pieces** show a view of the iPhone's or of Android's in a place among Flutter's own. The view is the one that the SDK for that phone has:
`CameraView`, `SceneView` and `MapView` in `../swift/Sources`, `CameraView` and `SceneView` in `../android/camera/src/view` and `../android/scene/src/view`.
Those have no word of SwiftUI, Compose, Flutter or components in them. What a package here adds is what is said to the view and what it says back, and the blocks
that lie over it or stand in it, which are drawn as everywhere (`Standing` puts each where the view says that it stands).

A button that leads to an address outside (`visit`: to pay, to sign a paper) is sent when the person is back, with what they came back with. How it is opened is the app's to say, `app.visits = phone.visits()`: the system's
own window on an iPhone, a tab of the browser over the app on Android, and back to "<the app's id>:/back". `AppdScreens` does that.

A button with a `sign` is not sent: the phone signs it, for another device to do in the person's name, once they said yes to a sentence. How they are
asked is the app's to say, `app.agree = (sentence) async => …`; `AppdScreens` has a way. [`../pieces.md`](../pieces.md) says what becomes of what was
signed. It takes a node in the app:

**With no connection** the app goes on, if it names `linked` as above. It then carries a node, as the apps in Swift and Kotlin do: the components that
the composition embeds on a device (`"embed": true`), a copy of what this device reads, and what was done here meanwhile. It asks that node for
everything, says a word with each request that no other app knows, and is told what became of what somebody did, once the origin has decided.
What was done is sent once, also when the app was closed in between. Without `linked` nothing is kept: what is on the screen stays there, and a press
says that nothing answered. What the node compiled is kept among the app's caches, and what it
remembers goes when the phone wants memory back. The library is built by `node/build.sh ios` and `node/build.sh android`, for the iPhone simulator of this Mac and for 64-bit
Android. The app starts it through Swift and Java and not through `dart:ffi`: Android checks a certificate only for whoever hands over the app's
context, and only Java has that.

**What is secret** (who is signed in, and the key of the node) is in the Keychain of an iPhone, and on Android in a file that is sealed with a key which
the Keystore keeps. No backup carries either to another device. Where it cannot be opened nobody is signed in and there is no node, and nothing of
it is written elsewhere. What the node copied is in no backup either, and what still waits to be sent stays on this phone, too. What a screen showed last is in a file of the app's own.

**Long lists**: of more than forty in a list, a table, a column or a grid, only those are drawn that are in sight, and a few on both sides, although it is
the page around them that scrolls.

**Not here yet**: a map on Android, and an assistant's tools. A code that is shown is the piece `code` of [`starters/flutter`](../../starters/flutter/README.md). No app in Flutter
has run on a real phone yet, only in the iPhone Simulator and on an Android emulator.

`mise run dart:test` runs all the tests, as `mise run test` does where there is a Flutter: `dart test` here those of a press, one that leads outside (`../schemas/visits.json`), a screen and a node, `flutter test` in
`blocks/` where blocks are (the cases in `../schemas/widths.json`, as for both phones), what somebody hears of a screen who does not see it, the headings that stay while one scrolls, long lists, and what an input begins
with, which values meet a condition, what it has after somebody typed, when a day has its year, and what stays where it is when a panel comes late, or a row at the top of a list (`../schemas/conditions.json`, `../schemas/typed.json`, `../schemas/days.json`, `../schemas/stays.json`); `flutter test` in `starters/flutter` where a link leads, in an app that is closed and in one that is open, and the way back.

The scenarios in [`acceptance/features/appd/screens/flutter.feature`](../../acceptance/features/appd/screens/flutter.feature) run an app that is nothing but the starter, on Android and on the iPhone.
