# Building blocks, in Flutter

Draws in Flutter what a component of an [appd](https://appd.nimbusxr.us) application made of rows, letters, pictures and lines. It has no look of its own, no
words and no routes.

```dart
import 'package:appd/appd.dart';
import 'package:appd_blocks/appd_blocks.dart';

BlockScreen(screen, app)                          // a whole screen
BlockScreen(screen, app, pieces: {'map': myMap})  // with a piece that the app draws itself
```

`screen` and `app` are those of [`appd`](https://pub.dev/packages/appd). A whole app that needs one line is [`appd_ui`](https://pub.dev/packages/appd_ui).
