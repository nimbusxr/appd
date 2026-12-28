// An app that is all `AppdScreens` and nothing besides, but for two pieces: `test-web/guests` is the same in a browser, `Starter` on an iPhone
// (`test-ios`) and on Android (`test-android`). A scenario says with a link what it shows: appd-flutter://open?at=<an address>.
import 'package:appd_camera/appd_camera.dart';
import 'package:appd_node/appd_node.dart';
import 'package:appd_scene/appd_scene.dart';
import 'package:appd_ui/appd_ui.dart';
import 'package:flutter/widgets.dart';

void main() => runApp(AppdScreens(at: 'http://127.0.0.1:8787/library/main/desk', node: linked, pieces: {'scanner': (_, piece) => CameraScanner(piece), 'scene': (_, piece) => SolidScene(piece)}));
