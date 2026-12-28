# A library, drawn by its components

A trial: here no app has a view for anything. A component says its screens in **building blocks** (rows, text, pictures, shapes,
and how they look, with the words of CSS), and the SDK of each platform draws them. So another look, or a screen nobody thought of
when the app was built, is a release of a component and of nothing else.

- `components/books/`: which books there are, the first screen, a page for each, and all of them at once.
- `components/loans/`: what somebody has borrowed. It has no screen of its own: it puts a part on the first screen and one on each
  book's.
- `components/cards/`: how a book looks, wherever one is shown. It belongs to those who care for the looks. The other two ask it, and
  put what they are given among their own blocks.
- `components/circulation/`: lending a book by yourself, at `/desk/scan`: the camera reads the label on its back. Or on a book's own page, in a
  sheet; one that somebody else has (*Wives and Daughters*) is kept for you when it comes back. Either way the device asks for its owner before a
  book is lent. And on a map where its copies are, `/desk/where/emma`. Camera and map are pieces of the app's own; what lies over them,
  and what is there where an app has none, the component says (`src/look.rs`). Below the map stands the reading room of the main library in
  three dimensions (`src/room.rs`), with the way to the shelf; turn it, and press a shelf.
- `components/readers/`: who somebody is. Whoever opens the library for the first time gets a card with a made-up name.
- `components/handback/`: handing a book back at the desk while neither the reader's device nor the one at the desk has a connection. On the page of a
  book that somebody has (*Persuasion* and *Middlemarch*, to begin with) a button asks them whether they agree, and their device signs that one return
  and holds it up as a code. The desk's device reads it at `/desk/scan` and shows who it is, the sentence they agreed to, and a button. What it
  did goes back the same way. The desk has to be a device that the operator enrolled (`appd enrol`).
- `compositions/library.yaml`: these six and the shell, installed as `desk`, with its web app.
- `ios/`: the app for an iPhone, in SwiftUI, with a camera, a map and the room: `sh ios/build.sh`, and `sh ios/build.sh device` for a real one, which whoever
  has it signs. It asks where the library is when it is opened first.
- `react-native/`: the same for both phones, in React Native: one line that says where the library is, that it goes on with no connection, and that it has a camera, a map and a view in three dimensions.
- `web/`: all there is of an app: a place for the blocks and a line for what became of a press. It does not know that this is a library.
  The camera's piece is `@nimbusxr/appd-pieces/scanner`, the room's `@nimbusxr/appd-pieces/scene`, the code's `@nimbusxr/appd-pieces/code`; there is no map for the web yet.
- `flutter/`: the same app for both phones, in Flutter. Its own part is to say where the library is and which pieces it has: the camera, the map (on an iPhone) and the reading room ([how to start it](flutter/README.md)).

A button, a sheet, what is swiped away, a chart one slides along: these are functions over the blocks, from the starter package
`starters/pieces` (`pieces::blocks`). `components/cards` uses none of them. What follows a finger is said beforehand and done by the app:
no component is asked while a finger is down.

The blocks are `appd::blocks`; what each means is in [`sdk/schemas/blocks.schema.json`](../../sdk/schemas/blocks.schema.json).

`cards` and `circulation` each have a second version, 1.1.0 (`component.sun.json`, `component.copies.json`): another look, to release while somebody uses the
library. The videos on the website do that (`acceptance/demos/`).

Open it, from this folder:

```sh
../../framework/cli/appd dev compositions/library.yaml
```

The screens are at `/library/main/desk/`, `…/desk/book/persuasion` and `…/desk/all`. Change something in `components/cards/src/hill.rs`
and save, say `border_radius: 24`: `cards` alone is built and released, and the others show the new card at once.

A browser asks for the device's owner only where the address has a name: open `http://localhost:8787`, and not `http://127.0.0.1:8787`.

The app in React Native shows the same while that runs. `build.sh` fetches React Native where it is not there yet, and builds what lets the app go on
with no connection as well:

```sh
cd react-native
sh build.sh ios
xcrun simctl install booted ios/build/app/Build/Products/Release-iphonesimulator/Library.app && xcrun simctl launch booted dev.appd.library

sh build.sh android
adb reverse tcp:8787 tcp:8787             # so that the phone finds this machine at 127.0.0.1
adb install -r android/app/build/outputs/apk/debug/app-debug.apk && adb shell am start -n dev.appd.library/.MainActivity
```

A link opens a screen in it: `appd-library://open?at=http://127.0.0.1:8787/library/main/desk/book/emma`. In a simulator, and in an app built to be
debugged, it opens any application's (`sdk/react-native/src/link.ts`).

For another screen or another look nothing of this is built again: that is a release of a component.
