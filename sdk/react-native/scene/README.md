# Three dimensions, in React Native

A [piece](../../pieces.md) for an app in React Native that shows an [appd](https://appd.nimbusxr.us) application: things in three dimensions that somebody turns
and presses, in the place that a component gives it, with blocks standing in it.

```tsx
import { SolidScene } from "@nimbusxr/appd-react-native-scene";

<AppdScreens at="https://library.example/library/main/desk" pieces={{ scene: SolidScene }} />
```
