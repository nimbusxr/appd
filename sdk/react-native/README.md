# The SDK for React Native

Experimental, as its interface may still change. For an app in React Native, on iPhone and on Android, whose screens the components of an application say. It draws **building blocks**
([`schemas/blocks.schema.json`](../schemas/blocks.schema.json)), so that the app need not be built again for a screen or a look that nobody
had thought of. It has no words, no colors of its own and no way back: a library has those ([`starters/react-native`](../../starters/README.md)), or your app.

```tsx
import { App, BlockScreen, phone } from "@nimbusxr/appd-react-native";

const app = new App(phone("https://library.example/library/main/desk"));
app.onGo = (place) => open(place); // your own navigation

<BlockScreen app={app} place={app.home} go={open} pieces={{ camera: MyCamera }} />
```

- **`App`** is the one of the SDK for the web ([`web/`](../web/README.md)): what is pressed, who is signed in, what is on its way. Nothing of
  that is written twice. `phone(…)` is what it has in place of a browser.
- **`BlockScreen`** is one screen. `pieces` are what blocks can't be, by the name that a component calls them ([`pieces.md`](../pieces.md)). Your
  own views stand beside it, or around it, as in any other React Native app.
- **`owner`** asks the device whether its owner holds it: `app.owner = owner`.
- **A button that leads to an address outside** (`visit`: to pay, to sign a paper) opens it in the system's own window over the app, and is sent when they are back. They come back to "<the app's id>:/back", or to what you
  hand to `phone(address, library, back)`
- **`app.agree`** is yours: it is given a sentence, and says whether the person agrees, before their device signs something for them
  ([`pieces.md`](../pieces.md)). `starters/react-native` has one.

What it brings along that is native (`ios/`, `android/`) is small: what it keeps, sealed by the device (the Keychain, the Keystore) so that no other phone
opens it, random numbers, and the question for the owner. What the node copied is in no backup, and what still waits to be sent stays on this phone, too. Besides that it needs `react-native-svg` for shapes,
`react-native-gesture-handler` for what somebody can drag, `@react-native-menu/menu` for a choice and `@react-native-community/datetimepicker` for a day.

What scrolls, and what follows it, moves without asking JavaScript. React Native has no grid and no layers, so both are worked out here; how large
something is, is asked before it is seen (`src/size.ts`).

A **link** opens the screen it names: `led(link, at)` says which one that is, and none for an address of somebody else's. It may come from anybody,
so nothing else in it counts (`src/link.ts`). And Android ends an app that is out of sight when it needs the room, which people do not know: `was()` is
what `remember(…)` was told last, for whoever comes back to one. `AppdScreens` of `starters/react-native` does both by itself.

## With no connection

An app goes on working with no connection where it carries a **node**: appd's edge host, as a library inside the app, which runs the components
that the composition embeds on a device. That is a package of its own, [`node/`](node), so that an app without one carries none of it:

```tsx
import { linked } from "@nimbusxr/appd-react-native-node";

const app = new App(phone("https://library.example/library/main/desk", linked));
```

The app talks to its node as it would to the application's host. With no connection the node answers by itself and keeps what was done, also when
the app is closed, and sends it when it can: `app.view.link` says how that is. The node's key is kept as whoever is signed in is, and it answers no
other app on the phone. On Android an app may talk to nobody without HTTPS, and the package says that
it may to its own node (`../../framework/edge/phone/network.gradle`): an app with a network security configuration of its own has to say so there.

What the node compiled is kept among the app's caches, and what it remembers goes when the phone wants memory back.

`sh node/build.sh ios`, or `android`, builds the library, for the iPhone simulator of this Mac and for 64-bit ARM.

**The camera** is a package of its own as well, [`camera/`](camera): `pieces={{ scanner: CameraScanner }}`. The view is the one of the SDKs for the iPhone
and Android; in this folder is only what React Native has to be told about it. It is on while it is in a window of the app, so not in a sheet that is closed
nor on a screen under another. `AsTallAsWide` is for a piece of your own that has no height.

**A view in three dimensions** is [`scene/`](scene), `pieces={{ scene: SolidScene }}`, and **Apple's map** [`map/`](map), `pieces={{ map: AppleMap }}`, for the
iPhone only. They are the views of the same SDKs. The blocks that stand in them are their children, and the view itself moves these: so they
stay where they belong while somebody turns it, however long JavaScript takes. A piece draws such a block with `draw([block], true)`.

**Long lists**: of more than forty in a list, a column, a table or a grid, only those are drawn that are in sight, and as much again before and
after it (`src/rows.ts`, `src/scrolled.tsx`). The room of the others is as high as they were when they were last seen. What stays at the edge
(`sticky`, a table's first row) is always there, and is moved by the device, as all that follows the scrolling is.

`node --test test/*.test.mjs` tries what can be worked out without a device. `mise run react-native:test` also looks where blocks are, by React Native's own
way of laying out and without a phone: the cases in `../schemas/widths.json`, whose numbers are a browser's, as for both phones and Flutter.
