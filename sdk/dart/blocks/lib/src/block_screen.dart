import 'dart:math';

import 'package:appd/appd.dart' show AppdApp, Screen, ScreenView;
import 'package:flutter/rendering.dart';
import 'package:flutter/widgets.dart';

import 'blocks.dart';
import 'piece.dart';
import 'stays.dart';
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
  @override Widget build(BuildContext context) => _Panels(gap: view.gap ?? 16, padding: view.padding ?? 16, page: Scrollable.maybeOf(context, axis: Axis.vertical)?.position, children: [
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
  const _Panels({required this.gap, required this.padding, this.page, super.children});
  final double gap, padding; final ScrollPosition? page;
  @override _RenderPanels createRenderObject(BuildContext context) => _RenderPanels(gap, padding)..page = page;
  @override void updateRenderObject(BuildContext context, _RenderPanels render) => render..looks()..says(gap, padding)..page = page;
}
class _RenderPanels extends RenderBox with ContainerRenderObjectMixin<RenderBox, _At>, RenderBoxContainerDefaultsMixin<RenderBox, _At> {
  _RenderPanels(this._gap, this._padding);
  double _gap, _padding;
  void says(double gap, double padding) { if (gap != _gap || padding != _padding) { _gap = gap; _padding = padding; markNeedsLayout(); } }
  /// What scrolls the page that they are on, and where they were on it.
  ScrollPosition? page; Map<RenderBox, Stand> _stood = const {};
  /// What somebody reads in the panel that goes on above what is in view, that panel, and how far down in it that is; and how far they had scrolled.
  (RenderBox it, RenderBox panel, double at, double top)? _read;
  /// Others are about to be drawn: what somebody reads is noted before.
  void looks() {
    final page = this.page, view = RenderAbstractViewport.maybeOf(this); _read = null;
    if (page == null || !page.hasPixels || page.pixels <= 0 || view == null || !attached) return;
    for (final MapEntry(key: panel, value: (from, to)) in _stood.entries) {
      if (panel.parent != this) continue;
      final top = panel.localToGlobal(Offset.zero, ancestor: view).dy; if (top >= 0 || top + to - from <= 0) continue;
      if (reads(panel, view) case final it?) _read = (it, panel, within(it, panel)!, page.pixels);
      return;
    }
  }
  @override void setupParentData(RenderBox child) { if (child.parentData is! _At) child.parentData = _At(); }
  @override void performLayout() {
    final all = getChildrenAsList(), wide = constraints.maxWidth; _At at(RenderBox one) => one.parentData! as _At;
    final page = this.page, view = RenderAbstractViewport.maybeOf(this), keeps = page != null && page.hasPixels && page.hasViewportDimension && view != null && _stood.isNotEmpty;
    // (Where they begin on the page, and what lists among them scroll it by while they are laid out.)
    final top = keeps ? page.pixels : 0.0, begin = keeps ? top + localToGlobal(Offset.zero, ancestor: view).dy : 0.0, gone = <(double, double)>[];
    for (final one in all) {
      final far = keeps ? page.pixels : 0.0;
      one.layout(BoxConstraints.tightFor(width: max(0, wide - (at(one).edge ? 0 : 2 * _padding))), parentUsesSize: true);
      if (keeps && page.pixels != far) { if (_stood[one] case final was?) gone.add((begin + was.$1, page.pixels - far)); }
    }
    // What has nothing to show has no height.
    final shown = all.where((it) => it.size.height > 0).toList(); var y = 0.0;
    for (final (which, one) in shown.indexed) { y += which > 0 ? _gap : at(one).edge ? 0 : _padding; at(one).offset = Offset(at(one).edge ? 0 : _padding, y); y += one.size.height; }
    if (shown.isNotEmpty && !at(shown.last).edge) y += _padding;
    size = constraints.constrain(Size(wide, y));
    final was = _stood; _stood = {for (final one in shown) one: (at(one).offset.dy, at(one).offset.dy + one.size.height)};
    // What somebody looks at stays where it is, in the same frame.
    double? inside; if (_read case (final it, final panel, final at, final far)? when far == top && _stood.containsKey(panel)) { if (within(it, panel) case final now?) inside = now - at; } _read = null;
    if (keeps) { Map<RenderBox, Stand> on(Map<RenderBox, Stand> all) => {for (final MapEntry(:key, value: (from, to)) in all.entries) key: (begin + from, begin + to)}; final by = stays(on(was), on(_stood), top, page.viewportDimension, gone, inside); if (by.abs() >= 1) page.correctBy(by); }
  }
  @override void paint(PaintingContext context, Offset offset) => defaultPaint(context, offset);
  @override bool hitTestChildren(BoxHitTestResult result, {required Offset position}) => defaultHitTestChildren(result, position: position);
}
