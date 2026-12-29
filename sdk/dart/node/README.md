# With no connection, in Flutter

What an app in Flutter names to go on working with no connection: appd's edge host, as a library inside the app. It runs the components that an
[appd](https://appd.nimbusxr.us) application embeds on a device, keeps what was done meanwhile and sends it when it can.

```dart
import 'package:appd_node/appd_node.dart';
import 'package:appd_ui/appd_ui.dart';

runApp(AppdScreens(at: 'https://library.example/library/main/desk', node: linked));
```

For an app that draws its screens itself it is `node: await phone.node(linked, at)`, of [`appd_phone`](https://pub.dev/packages/appd_phone). It is built for iPhone
and its simulator from iOS 17, and for Android 11 and later with a 64-bit ARM processor. So far it was tried in the simulator and on an emulator only.
