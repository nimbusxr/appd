/// A map with blocks on it: a piece for an app whose screens components make.
library;

import 'package:appd/appd.dart' show Json;
import 'package:appd_blocks/appd_blocks.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter/gestures.dart';
import 'package:flutter/services.dart';
import 'package:flutter/widgets.dart';

/// For the name `map` or any other: `pieces: {'map': (_, piece) => AppleMap(piece)}`. What it is told:
///
///     { "center": [lon, lat], "zoom": 13, "markers": [ { "at": [lon, lat], "key": "main", "block": { … } } ] }
///
/// A marker is a block. It stands with the middle of its lower edge at its place, as a pin does, or with its own middle
/// (`"anchor": "center"`), and what happens when it is pressed is its own `press`. Where somebody moves the map to, it stays, until its component
/// says another `center` or `zoom`. A finger on it moves the map, and not the page. Only an iPhone has this map: anywhere else the block's
/// `fallback` is there.
class AppleMap extends StatefulWidget {
  const AppleMap(this.piece, {super.key});
  final Piece piece;
  @override State<AppleMap> createState() => _AppleMapState();
}
class _AppleMapState extends State<AppleMap> {
  MethodChannel? _way; Float64List _said = Float64List(0);
  final _places = ValueNotifier<Map<int, PlaceOfBlock>>(const {});

  @override void initState() {
    super.initState();
    if (defaultTargetPlatform != TargetPlatform.iOS) WidgetsBinding.instance.addPostFrameCallback((_) { if (mounted) widget.piece.cannot(); });
  }
  void _made(int id) {
    _way = MethodChannel('appd/map/$id')..setMethodCallHandler((it) async {
      if (!mounted || it.method != 'moved') return;
      final all = it.arguments as Float64List; _places.value = {for (var i = 0; i < all.length; i += 2) i ~/ 2: (at: Offset(all[i], all[i + 1]), deep: 0, seen: 1)};
    });
  }
  @override void dispose() { _way?.setMethodCallHandler(null); _places.dispose(); super.dispose(); }

  static List<double>? _place(Json said) => switch (said.list) { [final east, final north, ...] when east.number != null && north.number != null => [east.number!, north.number!], _ => null };

  @override Widget build(BuildContext context) {
    final says = widget.piece.says, markers = [for (final one in says['markers'].list) if (_place(one['at']) case final at?) (at, one)];
    final now = Float64List.fromList([says['zoom'].number ?? 13, ...?_place(says['center']), for (final (at, _) in markers) ...at]);
    if (_way != null && !listEquals(now, _said)) _way!.invokeMethod('says', now);
    _said = now;
    return AsTallAsWide(child: ClipRect(child: Stack(fit: StackFit.expand, children: [
      if (defaultTargetPlatform == TargetPlatform.iOS) UiKitView(
        viewType: 'appd/map', creationParams: now, creationParamsCodec: const StandardMessageCodec(), onPlatformViewCreated: _made,
        gestureRecognizers: {Factory<OneSequenceGestureRecognizer>(() => EagerGestureRecognizer())},
      ),
      Standing(_places, [for (final (n, _) in markers.indexed) n], middle: (n) => markers[n].$2['anchor'].text == 'center', children: [
        for (final (n, (_, one)) in markers.indexed) RepaintBoundary(key: ValueKey(one['key'].text.isEmpty ? n : one['key'].text), child: widget.piece.draw(one['block'])),
      ]),
    ])));
  }
}
