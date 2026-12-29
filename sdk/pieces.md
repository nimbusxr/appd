# Pieces: what an app draws its own way

*A trial, with the blocks it belongs to.*

A component draws a screen from blocks: rows, letters, pictures, shapes. Some things cannot be made of those: a camera's picture, a
map, a chart from another library. Such a thing is a **piece**. It is in the app when that is released, and from then on every
component may use it: say where it is, how large, what lies over it and what happens with it, and change all of that without a new
app.

The component names it, tells it what it needs, and says what is done when something happens in it. An app that has nothing under
that name draws the `fallback`:

```json
{ "piece": { "name": "scanner", "says": { "name": "code", "formats": ["ean_13"] } },
  "on": { "found": { "method": "POST", "path": "/found", "body": { "code": { "$value": "code" } } } },
  "style": { "height": 330, "borderRadius": 20 },
  "fallback": { "input": { "name": "code", "kind": "number" }, "label": "Number on the back" } }
```

The app says at its start what it has. The names are its own: appd knows none of them. What we offer is in packages by itself, and
any other library may stand under the same name.

```swift
let pieces: [String: any PieceView.Type] = ["scanner": CameraScanner.self, "map": AppleMap.self]
BlockScreen(screen, pieces: pieces)
AppdScreens(at: "https://library.example/library/main/desk", pieces: pieces)   // the same, in an app on AppdUI
```
```kotlin
val pieces: Map<String, @Composable (Piece) -> Unit> = mapOf("scanner" to { CameraScanner(it) })
BlockScreen(screen, app, pieces = pieces)
AppdScreens(at = "https://library.example/library/main/desk", pieces = pieces)   // the same, in an app on us.nimbusxr.appd.ui
```
```dart
final Map<String, PieceBuilder> pieces = {'scanner': (_, piece) => CameraScanner(piece), 'map': (_, piece) => AppleMap(piece)};
BlockScreen(screen, app, pieces: pieces)
AppdScreens(at: 'https://library.example/library/main/desk', pieces: pieces)   // the same, in an app on appd_ui
```
```ts
import { scanner } from "@nimbusxr/appd-pieces/scanner";
draw(element, blocks, panel, { pieces: { scanner }, href, go });
start({ pieces: { scanner }, owner: passkey });   // the same, in an app on @nimbusxr/appd-react
```
```tsx
import { CameraScanner } from "@nimbusxr/appd-react-native-camera";
import { AppleMap } from "@nimbusxr/appd-react-native-map";
<AppdScreens at="https://library.example/library/main/desk" pieces={{ scanner: CameraScanner, map: AppleMap }} />   // in React Native
```

## What a piece is given

The same in Swift, Kotlin, Dart and TypeScript:

| | |
|---|---|
| `says` | What its component tells it. Where that says `{ "$value": "code" }`, the piece is told what stands under that name on the screen; and in place of `{ "$slip": id }`, this device's signed word on what it did (below). It may be something else at any time, and then the piece is drawn again with that. So it is when a value it read is another (on the web: the one under the name in `says.name`) |
| `draw(block)` | A block, drawn inside the piece: a pin on a map, a frame over a picture. It works as everywhere, with its presses, values and states. It is as large as the place it is given, or where it is given none, as what is in it. (On the web the piece says into which element: `draw(at, blocks)`, and `draw(at, [])` when it is done with that one) |
| `happened(name, values)` | Something happened in the piece. The values stand under their names as what somebody chose does, and stay when something was done with them. Then what the component said for that name in `on` is done. If it said nothing, only the values are there. When the piece is not there any more, nothing of it happens: a code that was still being read when somebody went on lends no book. What another device handed over (below) is read by this one: no name has it, and nothing that the component said is done |
| `value(name)`, `put(name, value)` | What was typed, chosen or read on the panel, and a change of it |
| `cannot()` | It cannot be here: no camera, or nobody may use it. The `fallback` is drawn, until the screen is opened again |

A piece never sees a request, a path or who is signed in. How large it is and how its corners are is the block's `style`; where that
says no height, the piece has one of its own. When its screen goes, it goes as everything on that platform does, and switches off
what it switched on.

Whatever a finger drags, in a piece or in a block, has something beside it to press that does the same (WCAG 2.5.7). For a block's `drag` the
SDK sees to the keys and to whoever hears the screen, with the `label` of each place it can rest at; for a mouse the component draws a button.

## Asking for the owner

A press can need the person the device belongs to: `"owner": "To lend this book"`. Then the device asks for their face, their finger or
their code, and without a yes the press did not happen. How it asks is a function that the app hands over, like a piece. It answers yes, no, or
that there is no way to ask here; on a phone also that the device has no lock:

```swift
app.owner = Owner.ask
```
```kotlin
app.owner = Owner.ask(activity)
```
```ts
app.owner = passkey(app);  // from @nimbusxr/appd-web/passkey, for an address with a name
```

An app for the iPhone says in its Info.plist why it wants to know a face (`NSFaceIDUsageDescription`). Without that nobody is asked, and nothing
is done: iOS may end an app that asks all the same. While the app is being built, the screen says what is lacking.

`AppdScreens` does this by itself, unless the app hands over another way to ask (`owner`).

On iPhone, say this in `.onAppear`, or in `init` before the object becomes a `State` (`_app = State(initialValue: app)`): until the app is shown,
each use of a `State` makes another object, and the one that is shown has no owner to ask.

An app that hands none over cannot do such a press, and says so. It protects somebody whose phone lies there unlocked. It proves
nothing to a component, and nothing about it is sent.

## Asking whether somebody agrees

A press can be signed by the person's own device instead of being sent, for another device to do in their name. Neither needs a
connection. The component says the sentence that the person is asked first:

```json
{ "text": { "value": "Hand it back at the desk" },
  "press": { "method": "POST", "path": "/returns", "body": { "book": "emma" },
    "sign": { "agrees": "Hand back Emma at the main library", "records": ["main/card/r-1"], "into": "code", "came": "slip" } } }
```

How it asks is a function that the app hands over: it is given the sentence, and answers whether that was a yes. It lies over everything a
component draws, a sheet that opens meanwhile too, and says nothing but the sentence and its two answers. An app that hands none over signs
nothing, and says so. `AppdScreens`, and `start` of `@nimbusxr/appd-react`, have one; an app that draws the rest itself can take it from there:

```swift
app.agree = Agree.asks(yes: "I agree", no: "Not now")              // AppdPieces, of starters/swiftui
```
```kotlin
app.agree = Agree.asks(activity, yes = "I agree", no = "Not now")  // us.nimbusxr.appd.ui
```
```ts
app.agree = agree({ yes: "I agree", no: "Not now" });              // @nimbusxr/appd-pieces/agree
```

After a yes, what was signed is a text on the screen, under the name in `into`, until its time is over. A piece gets it to the other device, in
whatever way it knows: `{ "piece": { "name": "code", "says": { "text": { "$value": "code" } } } }` holds it up as a QR code. No component
gets that text: a press does not take it along. Whatever reads it at the other end hands it on with `happened`, like anything it read, and that
device opens the screen that the application has for it. There `{ "text": { "$agreed": id } }` is the sentence, and `{ "$slip": id }`, in what a
piece is told, the answer that goes back the same way. Once the first device has read that, what the other one said stands under the name in `came`.

Only a device that carries the application can sign. A page that does not is refused, and says why where the component put `{ "$refusal": "code" }`.

## The pieces that are here

| | Told | Where |
|---|---|---|
| Scanner | `name`: where what it reads is put. `formats`: as the web's Barcode Detection API calls them, all if left out. `over`: a block over the picture. `found` happens once for each code, and again for the same one after another was read or it was out of sight for two seconds. It reads a code anywhere in the picture, also outside a frame that `over` draws | iPhone `AppdCamera`, Android `android/camera`, Flutter `dart/camera`, React Native `react-native/camera`, web `@nimbusxr/appd-pieces/scanner` ([`starters/web`](../starters/README.md)), in the browsers that can read codes: Safari and Firefox cannot, and draw the `fallback` |
| Map | `center` and each marker's `at`: `[east, north]`, as in GeoJSON. `zoom`: 13 if left out; the world is 256 points wide at 0, and twice that with each step. `markers`: each `{ at, key, block }`, standing on the middle of its lower edge, or `"anchor": "center"`. Where somebody moved the map to, it stays until `center` or `zoom` is another | iPhone `AppdMap`, Flutter `dart/map` and React Native `react-native/map` on an iPhone |
| Scene | Things in three dimensions that a component says, in meters: boxes, spheres, cylinders, outlines pulled up, lines, and blocks that stand on a place. Everything it is told is in one schema, [`starters/pieces/scene.schema.json`](../starters/pieces/scene.schema.json), from which the types for Rust and TypeScript are made; `starters/pieces` has the words for Rust. What has a `key` can be pressed: the key then stands under `name`, and `pressed` happens | iPhone `AppdScene`, Android `android/scene`, Flutter `dart/scene`, React Native `react-native/scene`, web `@nimbusxr/appd-pieces/scene` |

Each of them is a view by itself on both phones (`CameraView`, `SceneView`, `MapView`), without a word of SwiftUI, Compose or components, and the piece is thin
around it: for whatever else draws an app's screens and can place a view in them. Flutter and React Native do. The view takes numbers, texts and maps, says what was read or
pressed, and where the blocks stand that belong into it, and knows no finger of its own but the map's.

| Code | `text`: held up as a QR code, for another device's camera. `below`: a block under it. Without a text neither is there; one that is more than such a code can hold draws the `fallback` | Every library in `starters/` has it under the name `code`: web `@nimbusxr/appd-pieces/code`, iPhone `AppdPieces`, Android `us.nimbusxr.appd.ui`, Flutter `appd_ui`, React Native `@nimbusxr/appd-react-native-ui` |

### How the scene is drawn

One finger that begins sideways turns it, and one that begins up or down scrolls the page; two come closer. Everything is in sight at
first. Each thing with a `key` and a `label` is a button for whoever goes by ear or by keys. It is drawn when something changed, and
otherwise not at all. It needs no connection: what a component said is all there is to it. A thing of a kind that an app does not know is
left out, or its `fallback` is drawn.

The web draws with WebGL 2, Android with OpenGL ES 3 and the same shaders, the iPhone with Metal; an app gets no library with it. On the
iPhone it is neither SceneKit nor RealityKit: SceneKit gets no more than repairs, and Apple sends whoever uses it to RealityKit. RealityKit
goes through its scene sixty times a second while nothing in it moves (counted in a simulator, with one box), and we found no way to stop it;
its view for an app without a camera also needs iOS 18, where ours says 17. Metal draws when it is told to, not once in ten still seconds, and
the solids and the light are those of the web, nearly line by line.
