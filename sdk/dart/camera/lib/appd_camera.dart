/// What the camera at the back sees and what it reads there: a piece for an app whose screens components make.
library;

import 'package:appd_blocks/appd_blocks.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter/rendering.dart';
import 'package:flutter/services.dart';
import 'package:flutter/widgets.dart';

/// For the name `scanner` or any other: `pieces: {'scanner': (_, piece) => CameraScanner(piece)}`. What it is told:
///
///     { "name": "code", "formats": ["ean_13", "qr_code"], "over": { … } }
///
/// What it read stands under `name`, and then `found` happened: once for each code, and again for the same one after another was read or it was
/// out of sight for two seconds. Without `formats` it reads all it can. `over` is a block that lies over the picture. It is the same camera as in the
/// SDKs for the iPhone and for Android, in a place among Flutter's own. The iPhone wants to be told in Info.plist what it is for
/// (`NSCameraUsageDescription`).
class CameraScanner extends StatefulWidget {
  const CameraScanner(this.piece, {super.key});
  final Piece piece;
  @override State<CameraScanner> createState() => _CameraScannerState();
}
class _CameraScannerState extends State<CameraScanner> {
  MethodChannel? _way; List<String> _said = const [];
  List<String> get _formats => [for (final one in widget.piece.says['formats'].list) one.text];

  void _made(int id) {
    _way = MethodChannel('appd/camera/$id')..setMethodCallHandler((it) async {
      if (!mounted) return;
      switch (it.method) {
        case 'found': widget.piece.happened('found', {widget.piece.says['name'].text: it.arguments as String});
        case 'cannot': widget.piece.cannot();
      }
    });
    _tells();
  }
  void _tells() { final now = _formats; if (_way != null && !listEquals(now, _said)) { _said = now; _way!.invokeMethod('says', now); } }
  @override void didUpdateWidget(CameraScanner was) { super.didUpdateWidget(was); _tells(); }
  @override void dispose() { _way?.setMethodCallHandler(null); super.dispose(); }

  @override Widget build(BuildContext context) {
    const type = 'appd/camera', codec = StandardMessageCodec(), through = PlatformViewHitTestBehavior.transparent;
    // It is off while another screen is over this one, which Flutter keeps meanwhile.
    final isSeen = TickerMode.of(context);
    if (!isSeen) { _way?.setMethodCallHandler(null); _way = null; }
    return AsTallAsWide(child: Stack(fit: StackFit.expand, children: [
      const ColoredBox(color: Color(0xff000000)),
      // A finger on it is the page's, which scrolls.
      if (isSeen && defaultTargetPlatform == TargetPlatform.iOS) UiKitView(viewType: type, creationParams: _said = _formats, creationParamsCodec: codec, onPlatformViewCreated: _made, hitTestBehavior: through)
      else if (isSeen && defaultTargetPlatform == TargetPlatform.android) AndroidView(viewType: type, creationParams: _said = _formats, creationParamsCodec: codec, onPlatformViewCreated: _made, hitTestBehavior: through),
      widget.piece.draw(widget.piece.says['over']),
    ]));
  }
}
