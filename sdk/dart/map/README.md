# Apple's map, in Flutter

A [piece](https://github.com/nimbusxr/appd/blob/main/sdk/pieces.md) for an app in Flutter that shows an [appd](https://appd.nimbusxr.us) application: Apple's map, in
the place that a component gives it, with blocks standing on it. For iPhone and iPad only; elsewhere the component's `fallback` is drawn.

```dart
import 'package:appd_map/appd_map.dart';

AppdScreens(at: 'https://library.example/library/main/desk', pieces: {'map': (_, piece) => AppleMap(piece)})
```
