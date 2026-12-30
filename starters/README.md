# Starter packages

UI libraries to begin with: ready-made tables, buttons, forms and the like, for an app that wants them. They are
libraries like any other, which an app depends on. An app with a design of its own uses `sdk/` and none of these.

They draw what appd components say is on a screen, and hold what people type there and the way back. There are no
screens, no addresses and no requests in them.

An app takes them from where its tools look for libraries: npm, Maven Central, pub.dev, or a Swift package
([where, and under which names](../sdk/publish/README.md)).
Each names the SDKs that it was released with, so an app names the library and gets those with it. (In React Native an app names what is native as well:
[which](react-native/README.md).)

| | |
|---|---|
| `react/` | `@nimbusxr/appd-react`, for the web, on `sdk/web` |
| `web/` | `@nimbusxr/appd-pieces`, for the web without a library: what building blocks cannot say, each a file of its own that an app imports if it wants it. `scanner`: the camera, and a reader for codes. `code`: holds a text up as a QR code, whose squares `qr` works out. `agree`: the question before a device signs something for somebody. `scene`: a view in three dimensions, of solids, lines and blocks that a component says; what can be said is in `pieces/scene.schema.json`, `solids.test.mjs` tries its numbers |
| `swiftui/` | `AppdUI`, for iOS, on `sdk/swift`. `AppdScreens(at: "https://…")` is a whole app for one application, and the only line such an app needs. `AppdPieces` beside it is the question before a device signs something, and the piece that holds up a QR code, for an app that draws the rest itself |
| `compose/` | `us.nimbusxr.appd.ui`, for Android in Jetpack Compose, on `sdk/android`. `AppdScreens(at = "https://…")` is the same there. An app's `settings.gradle.kts` applies `appd.settings.gradle.kts` from here, and then names `project(":appd-compose")` and nothing else |
| `flutter/` | `appd_ui`, for both phones in Flutter, on `sdk/dart` (experimental): `AppdScreens(at: 'https://…')` is the same there. It draws [building blocks](flutter/README.md) and none of the larger pieces |
| `react-native/` | `@nimbusxr/appd-react-native-ui`, for both phones in React Native, on `sdk/react-native`. `<AppdScreens at="https://…" />` is the same there, with `node={linked}` of `@nimbusxr/appd-react-native-node` for an app that goes on with no connection. Experimental: it draws building blocks, and none of the pieces. Its frame is on purpose the one of the device (the bar with the title and the way back, a page that is pushed aside), and not the bar with a mark that the others have: that is what people know from an app in React Native |
| `pieces/` | The other side: what `react/`, `swiftui/` and `compose/` know how to draw, for components written in Rust to say. And `pieces::blocks`, for screens in building blocks: a button, a field, a sheet, a dialog, a carousel, a row that is swiped, a heading that grows smaller, a chart one slides along. They need nothing of an app. For components in Go (`pieces/go`) and in Kotlin (`pieces/kotlin`) there are the same, which say the same: `node sdk/conformance/check.mjs` compares them |

Each of the first three that draw (`react/`, `swiftui/`, `compose/`) takes building blocks as well (`{ "blocks": [...] }`), beside the pieces, in one panel or one
screen.

Each has the piece `code`, which holds up a text for another device's camera, and asks whether somebody agrees before their device signs something
([`sdk/pieces.md`](../sdk/pieces.md)). An app puts its own in the place of either: `pieces`, and `agree`.

The message that says what became of a press goes by itself, in all five after the same time: four seconds, or six where it went wrong. That it takes a moment longer stays until
it is answered.

None of them has a camera. An app for a phone that scans hands its scanner over by name (`pieces`, `scanner`: `AppdCamera`, `:appd-camera`,
`appd_camera` or `@nimbusxr/appd-react-native-camera` of the SDK), for the blocks and for the older `scan`; in one that does not, a code is typed.

An app hands over what it draws itself by name, under the same two words on all three. `components` are the larger ones these
libraries draw: it puts its own in their place, or adds some. `pieces` are what stands among building blocks
([`sdk/pieces.md`](../sdk/pieces.md)). A library's app may add a plan of its shelves to the first, and a camera to the second.
