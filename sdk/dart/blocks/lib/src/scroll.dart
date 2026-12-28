import 'dart:math';

import 'package:appd/appd.dart' show Json;
import 'package:flutter/physics.dart' show FrictionSimulation;
import 'package:flutter/rendering.dart';
import 'package:flutter/widgets.dart';

import 'arrange.dart';
import 'block.dart';
import 'block_view.dart';
import 'many.dart';
import 'style.dart';
import 'table.dart';

/// What can be scrolled, and goes on where its component said that there is more.
class Scrolls extends StatefulWidget {
  const Scrolls(this.block, this.style, this.within, this.around, {super.key});
  final Block block; final Style style; final Within within; final Around around;
  @override State<Scrolls> createState() => _ScrollsState();
}
class _ScrollsState extends State<Scrolls> {
  final _way = ScrollController(), _sight = Sight();
  var _begins = <double>[];
  String get _name => widget.block.it['name'].text;
  bool get _across => widget.block.it['direction'].text == 'row';
  double get _unit { final it = _way.position; return widget.block.it['ofAll'].isTrue ? it.maxScrollExtent : widget.block.it['ofSize'].isTrue ? it.viewportDimension : 1; }

  @override void initState() { super.initState(); _way.addListener(_told); _look(); }
  @override void didUpdateWidget(Scrolls was) { super.didUpdateWidget(was); _look(); }
  @override void dispose() { final name = _name, motion = widget.around.stage.motion; if (name.isNotEmpty) WidgetsBinding.instance.addPostFrameCallback((_) => motion.ends(name)); _way.dispose(); super.dispose(); }
  void _look() => WidgetsBinding.instance.addPostFrameCallback((_) {
    if (!mounted) return;
    if (_name.isNotEmpty) widget.around.stage.motion.scrolls(_name, (to) { if (!_way.hasClients) return; final at = to * _unit; widget.around.still ? _way.jumpTo(at) : _way.animateTo(at, duration: const Duration(milliseconds: 300), curve: Curves.easeOut); });
    _told(); _ends();
  });
  void _told() {
    if (_name.isEmpty || !_way.hasClients || !_way.position.hasContentDimensions) return;
    // (Where nothing is to scroll there is none of all.)
    final unit = _unit; if (unit > 0) widget.around.stage.entries.moves(_name, _way.offset / unit);
  }

  // What follows is asked for when somebody is closer to the end than what they see at once.
  ScrollPosition? _page;
  @override void didChangeDependencies() { super.didChangeDependencies(); final page = _across ? null : Scrollable.maybeOf(context)?.position; if (page != _page) { _page?.removeListener(_ends); _page = page?..addListener(_ends); } }
  @override void deactivate() { _page?.removeListener(_ends); _page = null; super.deactivate(); }
  bool _asking = false;
  Future<void> _ends() async {
    if (_asking || !mounted || widget.block.it['more'].isNull) return;
    final box = context.findRenderObject(); if (box is! RenderBox || !box.hasSize) return;
    final all = MediaQuery.sizeOf(context), end = box.localToGlobal(box.size.bottomRight(Offset.zero));
    final near = _way.hasClients ? _way.position.extentAfter < _way.position.viewportDimension : _across ? end.dx < 2 * all.width : end.dy < 2 * all.height;
    if (!near) return;
    _asking = true;
    final panel = widget.around.stage.panel;
    try { await panel?.more(); } finally { _asking = false; }
  }

  /// What is drawn of a list is what is in sight, or nearly: that is asked for again when something changed.
  void _sees(List<Block> drawn) { if (!widget.block.it['more'].isNull) widget.around.stage.panel?.sees([for (final one in drawn) one.id]); }

  @override Widget build(BuildContext context) {
    final style = widget.style, all = widget.block.children, within = widget.within.and(rim: noRim), long = !_across && all.length > Many.few;
    if (!long) _sees(all);
    final Widget inside = long ? Many(all, style.inside, (_) => within, widget.around, begins: (all) => _begins = all, drawn: _sees)
      : Arrange(_across ? const InRow() : const InColumn(), style.inside, sight: _across ? _sight : null, begins: (all) => _begins = all, children: [for (final one in all) BlockView(one, within, widget.around)]);
    // Nothing says how high it is: it is as high as what is in it, and the page around it scrolls.
    if (!_across && style.isAsHighAsItsContent) return inside;
    final way = SingleChildScrollView(controller: _way, clipBehavior: Clip.none, scrollDirection: _across ? Axis.horizontal : Axis.vertical, physics: widget.block.it['snap'].isTrue ? _Snaps(() => _begins) : null, child: inside);
    return _across ? Tells(_sight, child: ClipRect(clipper: const _Sides(), child: way)) : ClipRect(child: way);
  }
}
/// A row is cut off at its sides, and what reaches over it, a shadow say, is not.
class _Sides extends CustomClipper<Rect> { const _Sides(); @override Rect getClip(Size size) => Rect.fromLTRB(0, -64, size.width, size.height + 64); @override bool shouldReclip(_Sides old) => false; }

/// It comes to rest where one of them begins: at the one that is closest to where it would have run out.
class _Snaps extends ScrollPhysics {
  const _Snaps(this.begins, {super.parent});
  final List<double> Function() begins;
  @override _Snaps applyTo(ScrollPhysics? ancestor) => _Snaps(begins, parent: buildParent(ancestor));
  @override Simulation? createBallisticSimulation(ScrollMetrics at, double velocity) {
    if (at.outOfRange || begins().isEmpty) return super.createBallisticSimulation(at, velocity);
    final free = FrictionSimulation(0.135, at.pixels, velocity).finalX, all = begins().map((it) => it.clamp(at.minScrollExtent, at.maxScrollExtent).toDouble());
    final to = all.reduce((a, b) => (b - free).abs() < (a - free).abs() ? b : a);
    return (to - at.pixels).abs() < 0.5 && velocity.abs() < 1 ? null : ScrollSpringSimulation(spring, at.pixels, to, velocity, tolerance: toleranceFor(at));
  }
  @override bool get allowImplicitScrolling => false;
}

/// Rows whose cells stand in columns, each as wide as the widest thing in it.
class TableView extends StatefulWidget {
  const TableView(this.block, this.style, this.within, this.around, {super.key});
  final Block block; final Style style; final Within within; final Around around;
  @override State<TableView> createState() => _TableViewState();
}
class _TableViewState extends State<TableView> {
  final _measures = Measures(); List<Block>? _others;
  @override void didUpdateWidget(TableView was) { super.didUpdateWidget(was); if (!identical(was.block, widget.block)) _others = null; _measures.keep({for (final one in widget.block.children) one.id}); }
  @override void dispose() { _measures.dispose(); super.dispose(); }
  @override Widget build(BuildContext context) => ListenableBuilder(listenable: _measures, builder: (context, _) {
    final rows = widget.block.children, gap = rows.isEmpty ? 0.0 : Style.of(rows.first.json['style']).gap, columns = Columns.of(widget.block.it['columns'].list, _measures, gap);
    final apart = Style(Json({'gap': widget.style.gap})), inner = widget.within.and(columns: (columns,)), head = widget.block.it['header'].isTrue;
    if (rows.length <= Many.few) return Arrange(const InColumn(), apart, children: [for (final (at, row) in rows.indexed) BlockView(row, head && at == 0 ? inner.and(head: true) : inner, widget.around)]);
    if (!head) return Many(rows, apart, (_) => inner, widget.around);
    // It is drawn however far somebody is down the others, of which only those in sight are.
    return Arrange(const InColumn(), apart, children: [BlockView(rows.first, inner.and(head: true), widget.around), Many(_others ??= rows.sublist(1), apart, (_) => inner, widget.around)]);
  });
}

/// Stays at the upper edge of what scrolls up and down, so far from it, as long as what it is in is in sight. Its place among the others is where it
/// was said: it is only seen elsewhere, and there a finger finds it.
class Sticks extends SingleChildRenderObjectWidget {
  const Sticks(this.top, {super.key, required Widget super.child});
  final double top;
  @override RenderSticks createRenderObject(BuildContext context) => RenderSticks()..says(Scrollable.maybeOf(context, axis: Axis.vertical), top, MediaQuery.viewPaddingOf(context).top);
  @override void updateRenderObject(BuildContext context, RenderSticks render) => render.says(Scrollable.maybeOf(context, axis: Axis.vertical), top, MediaQuery.viewPaddingOf(context).top);
}
class RenderSticks extends RenderProxyBox {
  ScrollableState? _page; ScrollPosition? _way; double _top = 0, _bar = 0;
  void says(ScrollableState? page, double top, double bar) {
    if (attached) _way?.removeListener(_scrolled);
    _page = page; _way = page?.position; _top = top; _bar = bar;
    if (attached) _way?.addListener(_scrolled);
    _scrolled();
  }
  void _scrolled() { markNeedsPaint(); markNeedsSemanticsUpdate(); }
  @override void attach(PipelineOwner owner) { super.attach(owner); _way?.addListener(_scrolled); }
  @override void detach() { _way?.removeListener(_scrolled); super.detach(); }

  /// By how much. (The page may reach under the clock: what stays, stays below that.)
  double get _by {
    final page = _page; if (page == null || !page.mounted || !hasSize) return 0;
    final box = page.context.findRenderObject(); if (box is! RenderBox || !box.hasSize) return 0;
    final around = parent; if (around is! RenderArrange) return 0;
    final at = MatrixUtils.transformPoint(getTransformTo(box), Offset.zero).dy, edge = max(0.0, _bar - box.localToGlobal(Offset.zero).dy);
    // (As far as the room goes that the others have in what it is in.)
    final room = around.size.height - around.style.padding.bottom - around.style.borderWidth - (parentData! as Placed).offset.dy - size.height;
    return min(max(0, edge + _top - at), max(0, room));
  }
  @override void paint(PaintingContext context, Offset offset) => super.paint(context, offset + Offset(0, _by));
  @override void applyPaintTransform(RenderBox child, Matrix4 transform) { transform.translateByDouble(0, _by, 0, 1); }
  @override bool hitTest(BoxHitTestResult result, {required Offset position}) => result.addWithPaintOffset(offset: Offset(0, _by), position: position, hitTest: (result, at) => super.hitTest(result, position: at));
}
