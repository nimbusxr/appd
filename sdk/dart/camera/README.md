# The camera, in Flutter

A [piece](https://github.com/nimbusxr/appd/blob/main/sdk/pieces.md) for an app in Flutter that shows an [appd](https://appd.nimbusxr.us) application: what the
camera at the back sees, in the place that a component gives it, and what it reads there (QR codes and the usual bar codes).

```dart
import 'package:appd_camera/appd_camera.dart';

AppdScreens(at: 'https://library.example/library/main/desk', pieces: {'scanner': (_, piece) => CameraScanner(piece)})
```

An iPhone asks for the camera with your sentence: `NSCameraUsageDescription` in `Info.plist`.
