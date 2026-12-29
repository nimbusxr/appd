# With no connection, in React Native

What an app in React Native names to go on working with no connection: appd's edge host, as a library inside the app. It runs the components that an
[appd](https://appd.nimbusxr.us) application embeds on a device, keeps what was done meanwhile and sends it when it can.

```tsx
import { AppdScreens } from "@nimbusxr/appd-react-native-ui";
import { linked } from "@nimbusxr/appd-react-native-node";

<AppdScreens at="https://library.example/library/main/desk" node={linked} />
```

For an app that draws its screens itself it is `new App(phone(at, linked))`, of [`@nimbusxr/appd-react-native`](../README.md). It is built for iPhone and its
simulator from iOS 17, and for Android 11 and later with a 64-bit ARM processor. So far it was tried in the simulator and on an emulator only. React Native's
new architecture is needed.
