# The SDKs

**For components**, the small programs an application is made of. They run in appd, and say what the application
does and what is on its screens:

| | |
|---|---|
| `rust/`, `go/`, `kotlin/` | For writing one, in the language a team likes. The three do the same. Each has a second part, `screens`, for a component that puts something on a screen |
| `wasi/` | For writing one in another language, such as C or C++. Their libraries expect an operating system, and a component has none: this answers in its place, with the little a component may have (the time, random numbers). The libraries of Go and Kotlin expect one too, and get the same. [The same component in seven languages](../examples/languages/README.md) shows who needs it: Zig, AssemblyScript and Rust do not |
| `schemas/` | The building blocks that an SDK for apps draws by itself, as a JSON Schema: rows, text, pictures, shapes, and how they look. `mise run types` makes the types of it for the three SDKs above ([ADR 125](../docs/adrs/0125-the-building-blocks-have-one-schema-and-it-is-the-sdks.md)). Whoever writes a component uses `appd::blocks` in Rust, `sdk/go/screens` with `sdk/go/blocks` in Go and `appd.blocks` in Kotlin, and never sees it. `book.json` is a page made of them. `widths.json` says where blocks are whose width is a share of their place, as a browser has it: the tests of both phones go by it. `conditions.json` says which values meet a condition, `typed.json` what an input has after somebody typed, and `days.json` when a day is written with its year: the tests of every SDK that draws go by all three. `visits.json` says to which address a press takes somebody, and what they came back with: the tests of every SDK for apps go by it. **A trial**, not decided |
| `publish/` | What is published of all this, and of `starters/`: where, under which names, and what makes and tries it ([its README](publish/README.md)) |
| `conformance/` | The same component written with each of the three, and a check that they behave the same: `node sdk/conformance/check.mjs` |

**For apps**, which show those screens to a person. This is the half without any looks: it asks appd for a screen,
hands on what the person does and says what came of it, holds who is signed in, and goes on with no connection. What
people type and the way back are not in it: any UI library has those (ADR 117). What draws the screens is a library of
[`starters/`](../starters/README.md), or code of the app's own:

| | | Drawn by |
|---|---|---|
| `web/` | For the web, in TypeScript (`@nimbusxr/appd-web`): [how an app uses it](web/README.md). With `"offline": true` in a web app's `web.json`, its pages go on with no connection: `worker/` runs the application's components in the browser (ADR 83) | `starters/react` |
| `swift/` | For iPhone and iPad (`Appd`): [how an app uses it](swift/README.md) | `starters/swiftui` |
| `android/` | For Android, in Kotlin (`us.nimbusxr.appd`): [how an app uses it](android/README.md) | `starters/compose` |
| `dart/` | For Flutter, in Dart (`appd`; in it `blocks/` draws building blocks, `phone/` is what is asked of a phone, `node/` for going on with no connection, and `camera/`, `scene/` and `map/` are pieces), experimental: [how an app uses it](dart/README.md) | `starters/flutter` |
| `react-native/` | For both phones, in React Native (`@nimbusxr/appd-react-native`; beside it `node/` for going on with no connection, `camera/`, which reads codes, `scene/` for things in three dimensions and `map/` for Apple's map): [how an app uses it](react-native/README.md). Experimental, and for screens in blocks only. The application in it is that of `web/` | `starters/react-native` |

**Blocks.** A component can also draw its screen itself, from rows, columns, layers, letters, pictures, lines and what can
be typed or pressed, in the words of CSS. The app shows it with the device's own views, and need not be built again for a screen or
a look that nobody had thought of. For SwiftUI that is another product of the same package, `AppdBlocks` (`swift/Sources/AppdBlocks`),
for Compose a module beside the SDK, `android/blocks`; for React Native it is all there is. An app uses them for one panel, for all, or not at all. A row that is pulled
aside, a sheet or a heading that shrinks is said beforehand too, and the app does it by itself while the finger is down.

What blocks cannot be, a camera or a map, is a **piece** that the app has under a name of its own, and that a component places, dresses
and hears from: [`pieces.md`](pieces.md) is what one is given, the same in Swift, Kotlin, Dart and TypeScript. The ones that are here stand
by themselves (`AppdCamera`, `AppdMap` and `AppdScene` in `swift/`, `android/camera` and `android/scene`, `dart/camera`, `dart/scene` and `dart/map`), so that an app without a camera has no word about one.

No SDK has a list of what can be on a screen (ADR 84). A button is pressed like this, whatever draws it (here on the web, in a
library where somebody borrows a book):

```ts
const { what, fields } = await lend.press({ book, reader });
// "done", "refused" (fields.reader says what is wrong there), "kept" until there is a connection, or "unreachable"
```
