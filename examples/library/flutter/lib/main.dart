// All there is of this app in Flutter. What is on a screen its components say, in blocks. It names no screen, and is the same whatever they
// draw next. `linked` has it go on with no connection.
import 'package:appd_camera/appd_camera.dart';
import 'package:appd_map/appd_map.dart';
import 'package:appd_node/appd_node.dart';
import 'package:appd_scene/appd_scene.dart';
import 'package:appd_ui/appd_ui.dart';
import 'package:flutter/widgets.dart';

void main() => runApp(AppdScreens(
  at: const String.fromEnvironment('AT', defaultValue: 'http://127.0.0.1:8787/library/main/desk'), node: linked,
  pieces: {'scanner': (_, piece) => CameraScanner(piece), 'map': (_, piece) => AppleMap(piece), 'scene': (_, piece) => SolidScene(piece)},
));
