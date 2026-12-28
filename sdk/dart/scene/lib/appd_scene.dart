/// Things in three dimensions that somebody turns and presses: a piece for an app whose screens components make.
library;

import 'dart:math';

import 'package:appd/appd.dart' show Json, same;
import 'package:appd_blocks/appd_blocks.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter/gestures.dart';
import 'package:flutter/rendering.dart' show PlatformViewHitTestBehavior;
import 'package:flutter/services.dart';
import 'package:flutter/widgets.dart';

/// For the name `scene` or any other: `pieces: {'scene': (_, piece) => SolidScene(piece)}`. What it is told is in `starters/pieces/scene.schema.json`:
/// boxes, spheres, cylinders, outlines pulled up, lines, and blocks that stand on a place.
///
/// One finger that begins sideways turns it, and one that begins up or down scrolls the page; two come closer. What has a `key` can be pressed,
/// and is a button for whoever hears the screen or goes by keys. The solids are drawn by the view of the SDK for the iPhone or for Android, in a
/// place among Flutter's own, when something changed and not otherwise; the blocks are drawn here, where that view says that they stand. Where it
/// cannot draw, the `fallback` is there.
class SolidScene extends StatefulWidget {
  const SolidScene(this.piece, {super.key});
  final Piece piece;
  @override State<SolidScene> createState() => _SolidSceneState();
}
class _SolidSceneState extends State<SolidScene> {
  MethodChannel? _way; Object? _scene; Map<String, Object?> _said = const {}; List<Json?> _things = const [];
  final _places = ValueNotifier<Map<int, PlaceOfBlock>>(const {});

  void _made(int id) {
    _way = MethodChannel('appd/scene/$id')..setMethodCallHandler((it) async {
      if (!mounted) return;
      switch (it.method) {
        case 'pressed': _chooses(it.arguments as String);
        case 'moved': final all = it.arguments as Float64List; _places.value = {for (var i = 0; i < all.length; i += 5) all[i].toInt(): (at: Offset(all[i + 1], all[i + 2]), deep: all[i + 3], seen: all[i + 4])};
        case 'cannot': widget.piece.cannot();
      }
    });
  }
  void _chooses(String key) { final name = widget.piece.says['name'].text; widget.piece.happened('pressed', {if (name.isNotEmpty) name: key}); }
  void _goes(double turn, double tilt, double near, {bool now = false}) => _way?.invokeMethod('goes', Float64List.fromList([turn, tilt, near, now ? 1 : 0]));

  /// What the view is told now: all of it when it is made, and after that `scene` only if it is another.
  Map<String, Object?> _says(bool still) {
    final piece = widget.piece, says = piece.says, name = says['name'].text, chosen = name.isEmpty ? const Json(null) : piece.value(name);
    final words = {'line', if (says.has('chosen')) says['chosen'].text, for (final thing in _things) if (thing != null && thing.has('color')) thing['color'].text};
    return {'chosen': chosen.isNull ? null : chosen.text, 'still': still, 'colors': {for (final one in words) one: piece.color(Json(one)).toARGB32()}};
  }
  void _tells(bool still) {
    final scene = widget.piece.says.value, other = !same(scene, _scene);
    if (other) { _scene = scene; _things = [for (final one in widget.piece.says['things'].list) _known(one)]; }
    final now = _says(still);
    if (_way != null && (other || !same(now, _said))) _way!.invokeMethod('says', {...now, if (other) 'scene': scene});
    _said = now;
  }
  @override void dispose() { _way?.setMethodCallHandler(null); _places.dispose(); super.dispose(); }

  @override Widget build(BuildContext context) {
    const type = 'appd/scene', codec = StandardMessageCodec(), through = PlatformViewHitTestBehavior.transparent;
    _tells(MediaQuery.disableAnimationsOf(context));
    final piece = widget.piece, chosen = _said['chosen'], labels = piece.says['view']['labels'], first = {..._said, 'scene': _scene};
    final blocks = [for (final (n, thing) in _things.indexed) if (thing != null && thing.has('block')) n];
    final heard = [for (final (n, thing) in _things.indexed) if (thing != null && !thing.has('block') && thing.has('key') && thing['label'].text.isNotEmpty) n];
    return AsTallAsWide(child: ClipRect(child: RawGestureDetector(
      behavior: HitTestBehavior.opaque,
      gestures: {
        _Fingers: GestureRecognizerFactoryWithHandlers<_Fingers>(() => _Fingers(), (it) => it.goes = (by, near) => _goes(by.dx * -0.4, by.dy * 0.4, near, now: true)),
        TapGestureRecognizer: GestureRecognizerFactoryWithHandlers<TapGestureRecognizer>(() => TapGestureRecognizer(), (it) => it.onTapUp = (up) => _way?.invokeMethod('presses', Float64List.fromList([up.localPosition.dx, up.localPosition.dy]))),
      },
      child: Stack(fit: StackFit.expand, children: [
        if (defaultTargetPlatform == TargetPlatform.iOS) UiKitView(viewType: type, creationParams: first, creationParamsCodec: codec, onPlatformViewCreated: _made, hitTestBehavior: through)
        else if (defaultTargetPlatform == TargetPlatform.android) AndroidView(viewType: type, creationParams: first, creationParamsCodec: codec, onPlatformViewCreated: _made, hitTestBehavior: through),
        if (heard.isNotEmpty) Standing(_places, heard, middle: (_) => true, children: [
          for (final n in heard) _Button(key: ValueKey(_things[n]!['key'].text), _things[n]!['label'].text, chosen: _things[n]!['key'].text == chosen, () => _chooses(_things[n]!['key'].text)),
        ]),
        if (blocks.isNotEmpty) Standing(_places, blocks, children: [
          for (final n in blocks) RepaintBoundary(key: ValueKey(_things[n]!.has('key') ? _things[n]!['key'].text : n), child: piece.draw(_things[n]!['block'])),
        ]),
        Align(alignment: Alignment.bottomRight, child: Padding(padding: const EdgeInsets.all(8), child: Row(mainAxisSize: MainAxisSize.min, spacing: 4, children: [
          for (final way in _Way.all) if (labels[way.name].text.isNotEmpty) Semantics(button: true, label: labels[way.name].text, child: GestureDetector(
            onTap: () => _goes(way.turn, way.tilt, way.near),
            child: CustomPaint(size: const Size.square(44), painter: _Sign(way, piece.color(const Json('ink')), piece.color(const Json('paper')))),
          )),
        ]))),
      ]),
    )));
  }
}

const _kinds = ['box', 'sphere', 'cylinder', 'shape', 'line', 'block'];
/// The thing itself, or what is said to be there where nobody knows its kind.
Json? _known(Json said) {
  var thing = said;
  for (var i = 0; i < 9; i++) { if (_kinds.any(thing.has)) return thing; thing = thing['fallback']; }
  return null;
}

/// What is heard of a thing, and pressed with a key.
class _Button extends StatelessWidget {
  const _Button(this.label, this.presses, {super.key, required this.chosen});
  final String label; final bool chosen; final VoidCallback presses;
  @override Widget build(BuildContext context) => FocusableActionDetector(
    actions: {ActivateIntent: CallbackAction<ActivateIntent>(onInvoke: (_) { presses(); return null; })},
    child: Semantics(button: true, selected: chosen, label: label, onTap: presses, child: const SizedBox.square(dimension: 48)),
  );
}

class _Way {
  const _Way(this.name, this.lines, {this.turn = 0, this.tilt = 0, this.near = 1});
  final String name; final List<List<Offset>> lines; final double turn, tilt, near;
  static const all = [
    _Way('left', [[Offset(15, 5), Offset(8, 12), Offset(15, 19)]], turn: 20), _Way('right', [[Offset(9, 5), Offset(16, 12), Offset(9, 19)]], turn: -20),
    _Way('up', [[Offset(5, 15), Offset(12, 8), Offset(19, 15)]], tilt: 12), _Way('down', [[Offset(5, 9), Offset(12, 16), Offset(19, 9)]], tilt: -12),
    _Way('closer', [[Offset(12, 5), Offset(12, 19)], [Offset(5, 12), Offset(19, 12)]], near: 1.4), _Way('further', [[Offset(5, 12), Offset(19, 12)]], near: 1 / 1.4),
  ];
}
class _Sign extends CustomPainter {
  const _Sign(this.way, this.ink, this.paper);
  final _Way way; final Color ink, paper;
  @override void paint(Canvas canvas, Size size) {
    canvas.drawCircle(size.center(Offset.zero), size.width / 2, Paint()..color = paper.withValues(alpha: 0.86));
    canvas.translate(12, 12); canvas.scale((size.width - 24) / 24);
    final line = Paint()..color = ink..style = PaintingStyle.stroke..strokeWidth = 2..strokeCap = StrokeCap.round;
    for (final one in way.lines) { canvas.drawPath(Path()..addPolygon(one, false), line); }
  }
  @override bool shouldRepaint(_Sign was) => way != was.way || ink != was.ink || paper != was.paper;
}

// ---- fingers ----------------------------------------------------------------------------------------

/// One finger that begins sideways, or two: `goes` with how far they went since the last time, and how much further apart they are. One that
/// begins up or down is on its way over the page.
class _Fingers extends OneSequenceGestureRecognizer {
  void Function(Offset by, double near) goes = (_, _) {};
  final _down = <int, Offset>{}; Offset _went = Offset.zero; bool _turns = false;

  @override void addAllowedPointer(PointerDownEvent event) {
    super.addAllowedPointer(event); _down[event.pointer] = event.localPosition;
    if (_down.length > 1) _begins();
  }
  void _begins() { _turns = true; resolve(GestureDisposition.accepted); }
  Offset get _middle => _down.values.reduce((a, b) => a + b) / _down.length.toDouble();
  double get _apart { final middle = _middle; return _down.values.fold(0.0, (sum, one) => sum + (one - middle).distance) / _down.length; }

  @override void handleEvent(PointerEvent event) {
    if (event is PointerMoveEvent) {
      if (!_turns) {
        _went += event.localDelta; _down[event.pointer] = event.localPosition;
        if (_went.distance < computeHitSlop(event.kind, gestureSettings)) return;
        if (_went.dy.abs() > _went.dx.abs()) { resolve(GestureDisposition.rejected); return; }
        _begins(); return;
      }
      final middle = _middle, apart = _apart; _down[event.pointer] = event.localPosition;
      goes(_middle - middle, _down.length > 1 ? _apart / max(apart, 1) : 1);
    } else if (event is PointerUpEvent || event is PointerCancelEvent) {
      _down.remove(event.pointer); stopTrackingPointer(event.pointer);
    }
  }
  @override void rejectGesture(int pointer) { _down.remove(pointer); super.rejectGesture(pointer); }
  @override void didStopTrackingLastPointer(int pointer) { if (!_turns) resolve(GestureDisposition.rejected); _down.clear(); _went = Offset.zero; _turns = false; }
  @override String get debugDescription => 'turns';
}
