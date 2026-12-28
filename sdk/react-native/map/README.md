# Apple's map, in React Native

A [piece](../../pieces.md) for an app in React Native that shows an [appd](https://appd.nimbusxr.us) application: Apple's map, in the place that a component gives
it, with blocks standing on it. For iPhone and iPad only; elsewhere the component's `fallback` is drawn.

```tsx
import { AppleMap } from "@nimbusxr/appd-react-native-map";

<AppdScreens at="https://library.example/library/main/desk" pieces={{ map: AppleMap }} />
```
