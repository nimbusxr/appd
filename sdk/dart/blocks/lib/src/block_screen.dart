import 'dart:math';

import 'package:appd/appd.dart' show AppdApp, Screen, ScreenView;
import 'package:flutter/rendering.dart';
import 'package:flutter/widgets.dart';

import 'blocks.dart';
import 'piece.dart';
import 'style.dart';

/// Draws a whole screen whose panels are made of blocks, with as much room between them and around them as whoever owns the screen says. A
/// panel may go to the edge all the same (`edge`), and one that has nothing to show takes no room. It does not scroll by itself.
class BlockScreen extends StatefulWidget {
  const BlockScreen(this.screen, this.app, {super.key, this.pieces = const {}, this.theme});
  final Screen screen; final AppdApp app; final Map<String, PieceBuilder> pieces; final Theme? theme;
  @override State<BlockScreen> createState() => _BlockScreenState();
}
class _BlockScreenState extends State<BlockScreen> {
  late void Function() _stop = widget.screen.listen(_other);
  void _other() { if (mounted) setState(() {}); }
  @override void initState() { super.initState(); _stop; }
  @override void didUpdateWidget(BlockScreen was) { super.didUpdateWidget(was); if (was.screen != widget.screen) { final stop = _stop; _stop = widget.screen.listen(_other); stop(); } }
  @override void dispose() { _stop(); super.dispose(); }
  @override Widget build(BuildContext context) => BlockPanels(widget.screen.view, widget.app, pieces: widget.pieces, theme: widget.theme);
}
/// The panels of a screen that somebody else listens to.
class BlockPanels extends StatelessWidget {
  const BlockPanels(this.view, this.app, {super.key, this.pieces = const {}, this.theme});
  final ScreenView view; final AppdApp app; final Map<String, PieceBuilder> pieces; final Theme? theme;
  @override Widget build(BuildContext context) => _Panels(gap: view.gap ?? 16, padding: view.padding ?? 16, children: [
    for (final panel in view.panels) _AtEdge(key: ValueKey(panel.key), edge: panel.edge, child: Column(mainAxisSize: MainAxisSize.min, crossAxisAlignment: CrossAxisAlignment.stretch, children: [for (final piece in panel.pieces) if (!piece['blocks'].isNull) Blocks(piece['blocks'], panel: panel, app: app, pieces: pieces, theme: theme)])),
  ]);
}

class _At extends ContainerBoxParentData<RenderBox> { bool edge = false; }
/// It goes to the sides; as the first one to the top as well, and as the last one to the bottom.
class _AtEdge extends ParentDataWidget<_At> {
  const _AtEdge({super.key, required this.edge, required super.child});
  final bool edge;
  @override void applyParentData(RenderObject render) { final it = render.parentData! as _At; if (it.edge != edge) { it.edge = edge; render.parent?.markNeedsLayout(); } }
  @override Type get debugTypicalAncestorWidgetClass => _Panels;
}
class _Panels extends MultiChildRenderObjectWidget {
  const _Panels({required this.gap, required this.padding, super.children});
  final double gap, padding;
  @override _RenderPanels createRenderObject(BuildContext context) => _RenderPanels(gap, padding);
  @override void updateRenderObject(BuildContext context, _RenderPanels render) => render.says(gap, padding);
}
class _RenderPanels extends RenderBox with ContainerRenderObjectMixin<RenderBox, _At>, RenderBoxContainerDefaultsMixin<RenderBox, _At> {
  _RenderPanels(this._gap, this._padding);
  double _gap, _padding;
  void says(double gap, double padding) { if (gap != _gap || padding != _padding) { _gap = gap; _padding = padding; markNeedsLayout(); } }
  @override void setupParentData(RenderBox child) { if (child.parentData is! _At) child.parentData = _At(); }
  @override void performLayout() {
    final all = getChildrenAsList(), wide = constraints.maxWidth; _At at(RenderBox one) => one.parentData! as _At;
    for (final one in all) { one.layout(BoxConstraints.tightFor(width: max(0, wide - (at(one).edge ? 0 : 2 * _padding))), parentUsesSize: true); }
    // What has nothing to show has no height.
    final shown = all.where((it) => it.size.height > 0).toList(); var y = 0.0;
    for (final (which, one) in shown.indexed) { y += which > 0 ? _gap : at(one).edge ? 0 : _padding; at(one).offset = Offset(at(one).edge ? 0 : _padding, y); y += one.size.height; }
    if (shown.isNotEmpty && !at(shown.last).edge) y += _padding;
    size = constraints.constrain(Size(wide, y));
  }
  @override void paint(PaintingContext context, Offset offset) => defaultPaint(context, offset);
  @override bool hitTestChildren(BoxHitTestResult result, {required Offset position}) => defaultHitTestChildren(result, position: position);
}
