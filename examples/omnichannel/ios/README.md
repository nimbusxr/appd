# Hartwell, for iOS

The shop on a phone, the handheld the store's staff carry, the register on a tablet: one small app. Which
of them a device is, a link says. What is on its screens the appd components say; the app is what a
price and a store's floor look like (`Sources/`), and two dependencies: the appd SDK (`sdk/swift`),
which draws nothing, and a library that draws (`starters/swiftui`). So what a team installs is in the
app a moment later, with no release of the app.

```sh
mise run ios      # builds build/Hartwell.app for the simulator (needs Xcode; there is no Xcode project)
mise run media    # the shop's photos
mise run serve    # a host, in another terminal
mise run shop     # Hartwell composed on it, as the application "hartwell"

xcrun simctl boot "iPhone 17"             # or an iPad, for the register
xcrun simctl install booted examples/omnichannel/ios/build/Hartwell.app
xcrun simctl launch booted dev.appd.hartwell -at http://127.0.0.1:8787/hartwell/ecommerce/shop
open -a Simulator
```

`-at <address>` opens it at launch, and `-session <token>` acts as someone without signing in (a
configured person's standing key, such as `key-ada-5d0c81f3`). It is also opened with a link,
`appd-screen://open?at=<address>&session=<token>`, or by typing an address into the app. (Outside a simulator a
link only goes to a screen of what is open already, ADR 93: it may come from anybody.) The store's
are at `.../hartwell/store-001/handheld` and `.../hartwell/store-001/register` (badge 1001, PIN 2468).

**In the store.** Where a shell says its screens may be for a place, the app asks for the device's location
and sends it with each request for a screen. Inside the store the shop gains the store's panels, among
them its floor in 3D (`Sources/StoreFloor.swift`), with where you are and the way to what you are looking for. In the
simulator, set a location: `xcrun simctl location booted set 37.76515,-122.41962`.

**Signing in.** A customer signs in on the provider's page, in the system's own window over the app (`app.visits` in
`Sources/Hartwell.swift`), and comes back to `dev.appd.hartwell:/back`, which the provider knows (`../sign-in.yaml`). `mise run shop`
starts it, and says who can sign in there.

**With no connection.** The app links appd's edge host (`framework/edge/`) and starts a node of the application on
this device (`sdk/swift/Sources/Appd/Node.swift`). Every request goes through it: with a connection it
passes them on, without one it runs what the composition embeds on a device against its own copy, and
keeps what was changed to send later. The app says so, and says afterwards if something was not applied.

**Siri.** Two actions list the shop's tools and use one (`Sources/Intents.swift`, ADR 61).

`acceptance/features/examples/omnichannel/shop/native.feature` and `acceptance/features/examples/omnichannel/offline/native.feature` (tagged `@ios`)
tap through the app on simulators.
