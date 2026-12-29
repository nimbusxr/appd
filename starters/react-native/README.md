# A whole app, in React Native

`<AppdScreens at="https://…" />` is a whole app for one [appd](https://appd.nimbusxr.us) application, for iPhone and Android, and the only line such an app
needs: the way back, the ways along the bottom, a line for what became of a press, and the screens, drawn from building blocks.

```sh
npm install @nimbusxr/appd-react-native-ui @nimbusxr/appd-react-native react-native-svg react-native-gesture-handler \
  react-native-screens react-native-safe-area-context @react-native-menu/menu @react-native-community/datetimepicker
```

All of these are named, because React Native builds in only what the app's own `package.json` names. This was made with React Native 0.89.

```tsx
import { AppRegistry } from "react-native";
import { AppdScreens } from "@nimbusxr/appd-react-native-ui";

AppRegistry.registerComponent("library", () => () => <AppdScreens at="https://library.example/library/main/desk" />);
```

- `node` is for an app that goes on with no connection: `linked`, of [`@nimbusxr/appd-react-native-node`](../../sdk/react-native/node/README.md).
- `pieces` are what the app draws itself, by name: a camera, a map. `code`, which holds a text up as a QR code, is there already.
- `words` is what it says by itself, for an app in another language.
- `back` is where somebody comes back to whom a button had led to an address outside, to pay or to sign a paper. Left out, "<the app's id>:/back".
- `agree` is how somebody is asked before their device signs something for them.

An app that draws its frame itself uses [`@nimbusxr/appd-react-native`](../../sdk/react-native/README.md) alone.
