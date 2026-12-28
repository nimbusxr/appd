import 'package:appd/appd.dart' show Json;
import 'package:flutter/foundation.dart';
import 'package:flutter/rendering.dart';
import 'package:flutter/widgets.dart';

import 'arrange.dart';
import 'block.dart';
import 'block_view.dart';
import 'style.dart';

/// Draws a `piece` that a component placed.
typedef PieceBuilder = Widget Function(BuildContext context, Piece piece);

/// What something is given that the app draws its own way, in a place that a component chose: a camera, a map, a chart from another library.
/// The app says at its start what it has, by name, and from then on every component may use it (`pieces.md`).
final class Piece {
  Piece(this._block, this._within, this._around, this._reads);
  final Block _block; final Within _within; final Around _around; final void Function(String name) _reads;
  /// What its component tells it. What stands under a name there (`{ "$value": "code" }`) is that value.
  Json get says => _block.told.isEmpty && !_block.slips ? _block.it['says'] : _around.stage.told(_block.it['says']);
  /// What was typed, chosen or read under that name on the panel. When that is another, the piece is drawn again.
  Json value(String name) { _reads(name); return Json(_around.stage.entries.value(name)); }
  /// Changes such a value, as somebody does who chooses.
  void put(String name, Object? value) => _around.stage.entries.put(name, value, _around.stage.panel);
  /// Something happened in it. The values stand under their names as what somebody chose, and then what the component said for that name (`on`)
  /// is done, as when a button is pressed. When the piece is not there any more, nothing happens at all.
  void happened(String name, [Map<String, Object?> values = const {}]) {
    // (What another device handed over is read by this one, whatever the component would have done with it.)
    if (!_around.stage.has(_block) || values.values.any((it) => _around.stage.panel?.takes(it) ?? false)) return;
    values.forEach(put);
    if (_block.on[name] case final press?) _around.stage.does(press);
  }
  /// A colour as a style says it.
  Color color(Json said) => Tint.of(said)?.color(_around.stage.theme, _around.dark) ?? const Color(0x00000000);
  /// It cannot be here: there is no camera, or nobody may use it. The block's `fallback` is drawn in its place.
  void cannot() => _around.stage.cannot(_block.it['name'].text);
  /// A block inside it, which works as it does everywhere.
  Widget draw(Json said) => said.isNull ? const SizedBox.shrink() : _Inside(said, _within, _around);
}
class _Inside extends StatefulWidget {
  const _Inside(this.said, this.within, this.around);
  final Json said; final Within within; final Around around;
  @override State<_Inside> createState() => _InsideState();
}
class _InsideState extends State<_Inside> {
  Block? _block;
  @override Widget build(BuildContext context) => Arrange(const InLayers(), Style.none, children: [BlockView(_block = widget.around.stage.takeInside(widget.said, _block), widget.within, widget.around)]);
}

/// As wide as there is room, and where nothing says how tall, as tall as wide: for a piece that has no size of its own.
class AsTallAsWide extends SingleChildRenderObjectWidget {
  const AsTallAsWide({super.key, required Widget super.child});
  @override RenderObject createRenderObject(BuildContext context) => _RenderAsTallAsWide();
}
class _RenderAsTallAsWide extends RenderProxyBox {
  @override Size computeDryLayout(BoxConstraints constraints) {
    final wide = constraints.hasBoundedWidth ? constraints.maxWidth : 320.0;
    return constraints.constrain(Size(wide, constraints.hasBoundedHeight ? constraints.maxHeight : wide));
  }
  @override void performLayout() { size = computeDryLayout(constraints); child!.layout(BoxConstraints.tight(size)); }
  @override double computeMinIntrinsicWidth(double height) => 0;
  @override double computeMaxIntrinsicWidth(double height) => 320;
  @override double computeMinIntrinsicHeight(double width) => width.isFinite ? width : 320;
  @override double computeMaxIntrinsicHeight(double width) => computeMinIntrinsicHeight(width);
}

/// Where something stands in a piece: from its left and its top, how far away it is, and how much of it is seen, from 0 to 1.
typedef PlaceOfBlock = ({Offset at, double deep, double seen});

/// For a piece in which blocks stand somewhere, on a map or in three dimensions, that move with it: the child for each of `which` is at the place
/// of that number, upright and with the middle of its lower edge there, or with its own middle, and over those that are further away. One that
/// has no place is not there. While the places change they are only painted anew.
class Standing extends Flow {
  Standing(this.places, List<int> which, {super.key, bool Function(int)? middle, required super.children}) : super.unwrapped(delegate: _Stands(places, which, middle ?? (_) => false));
  final ValueListenable<Map<int, PlaceOfBlock>> places;
  @override RenderFlow createRenderObject(BuildContext context) => _RenderStanding(places, delegate: delegate);
}
class _RenderStanding extends RenderFlow {
  _RenderStanding(this.places, {required super.delegate});
  final ValueListenable<Map<int, PlaceOfBlock>> places;
  // (Whoever hears the screen finds each where it is now.)
  @override void attach(PipelineOwner owner) { super.attach(owner); places.addListener(markNeedsSemanticsUpdate); }
  @override void detach() { places.removeListener(markNeedsSemanticsUpdate); super.detach(); }
}
class _Stands extends FlowDelegate {
  _Stands(this.places, this.which, this.middle) : super(repaint: places);
  final ValueListenable<Map<int, PlaceOfBlock>> places; final List<int> which; final bool Function(int) middle;
  @override BoxConstraints getConstraintsForChild(int i, BoxConstraints constraints) => const BoxConstraints();
  @override void paintChildren(FlowPaintingContext context) {
    final all = [for (final (i, n) in which.indexed) if (places.value[n] case final place?) (i, place)]..sort((a, b) => b.$2.deep.compareTo(a.$2.deep));
    for (final (i, place) in all) {
      final size = context.getChildSize(i)!;
      context.paintChild(i, transform: Matrix4.translationValues(place.at.dx - size.width / 2, place.at.dy - (middle(which[i]) ? size.height / 2 : size.height), 0), opacity: place.seen.clamp(0, 1));
    }
  }
  @override bool shouldRepaint(_Stands was) => true;
}
