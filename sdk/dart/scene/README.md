# Three dimensions, in Flutter

A [piece](https://github.com/nimbusxr/appd/blob/main/sdk/pieces.md) for an app in Flutter that shows an [appd](https://appd.nimbusxr.us) application: things in three
dimensions that somebody turns and presses, in the place that a component gives it, with blocks standing in it.

```dart
import 'package:appd_scene/appd_scene.dart';

AppdScreens(at: 'https://library.example/library/main/desk', pieces: {'scene': (_, piece) => SolidScene(piece)})
```
