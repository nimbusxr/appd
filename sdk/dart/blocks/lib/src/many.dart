import 'dart:math';

import 'package:appd/appd.dart' show Json;
import 'package:flutter/scheduler.dart';
import 'package:flutter/widgets.dart';

import 'arrange.dart';
import 'block.dart';
import 'block_view.dart';
import 'style.dart';

/// Many blocks below each other, or in the columns of a grid, of which only those are drawn that are in sight, or nearly. Flutter's own lists do
/// that where they are what scrolls; here the page around it scrolls, of which this is a part. [begins] is told where each row begins, and [drawn] which are drawn, each time that is others.
class Many extends StatefulWidget {
  const Many(this.blocks, this.style, this.within, this.around, {super.key, this.grid, this.begins, this.drawn});
  final List<Block> blocks; final Style style; final Within Function(int at) within; final Around around; final InGrid? grid;
  final void Function(List<double>)? begins; final void Function(List<Block>)? drawn;
  /// More than these are many.
  static const few = 40;
  @override State<Many> createState() => _ManyState();
}

class _ManyState extends State<Many> {
  /// So many more than are in sight, on both sides: each is there before somebody comes to it.
  static const _ahead = 4;
  final _rows = Rows();
  List<Block> get _all => widget.blocks;
  late int _from = 0, _to, _beside = _fits(widget.around.room);
  ScrollPosition? _page;

  int _fits(double room) => widget.grid?.beside(room, widget.style.gap) ?? 1;
  void _counts() {
    final later = _rows.has([for (var at = 0; at < _all.length; at += _beside) _all[at].mark]);
    // (Whoever is further down has the same ones drawn, wherever these are now.)
    if (_rows.seen > 0 && later != 0) { _from = max(0, _from + later); _to = max(0, _to + later); _rows.seen = max(0, _rows.seen + later); }
  }

  @override void initState() { super.initState(); _rows.moved = (by) { final page = _page; if (page != null && page.hasPixels && page.pixels > page.minScrollExtent) page.correctBy(by); }; _counts(); }
  @override void didChangeDependencies() {
    super.didChangeDependencies();
    // At first as many as there is room for on the device, if each is as high as what can be touched.
    if (_rows.drawn.isEmpty) _to = (MediaQuery.sizeOf(context).height / 48).ceil();
    final page = Scrollable.maybeOf(context, axis: Axis.vertical)?.position;
    if (page != _page) { _page?.removeListener(_looks); _page = page?..addListener(_looks); }
  }
  @override void didUpdateWidget(Many was) { super.didUpdateWidget(was); _beside = _fits(_rows.room ?? widget.around.room); if (!identical(was.blocks, _all) || was.grid != widget.grid) _counts(); }
  @override void dispose() { _page?.removeListener(_looks); super.dispose(); }

  /// Which of them are in sight now, of what scrolls, or of the screen.
  void _looks() {
    // (While a frame is laid out nothing can be drawn that was not: after it.)
    if (SchedulerBinding.instance.schedulerPhase == SchedulerPhase.persistentCallbacks) { _after(); return; }
    final box = mounted ? context.findRenderObject() : null; if (box is! RenderBox || !box.hasSize || _rows.count == 0) return;
    final page = Scrollable.maybeOf(context, axis: Axis.vertical)?.context.findRenderObject(), here = page is RenderBox && page.hasSize;
    final top = -box.localToGlobal(Offset(0, widget.style.padding.top + widget.style.borderWidth), ancestor: here ? page : null).dy, tall = here ? page.size.height : MediaQuery.sizeOf(context).height;
    final first = _rows.at(top), last = _rows.at(top + tall); _rows.seen = first;
    final beside = _fits(_rows.room ?? widget.around.room);
    // Whoever goes back and forth a little has them all there.
    final from = max(0, min(max(_from, first - 2 * _ahead), first - _ahead)), to = max(min(_to, last + 2 * _ahead), last + _ahead);
    if (from == _from && min(to, _rows.count) == min(_to, _rows.count) && beside == _beside) return;
    setState(() { _from = from; _to = to; if (beside != _beside) { _beside = beside; _counts(); } });
  }
  bool _waits = false;
  void _after() { if (_waits) return; _waits = true; SchedulerBinding.instance.addPostFrameCallback((_) { _waits = false; if (mounted) widget.drawn?.call(_drawn); _looks(); }); }

  var _made = <Object, BlockView>{}; var _drawn = <Block>[];
  @override Widget build(BuildContext context) {
    _after();
    // What stays at the upper edge is there however far somebody is below it.
    final from = min(_from, max(0, _rows.count - 1)), to = min(_to, _rows.count - 1), had = _made; _made = {};
    _rows.drawn = [for (var row = 0; row < from; row++) if (_all[row * _beside].sticky) row, for (var row = from; row <= to; row++) row];
    BlockView view(int at) {
      final one = _all[at], within = widget.within(at), was = had[one.mark];
      return _made[one.mark] = was != null && identical(was.block, one) && was.within == within && was.around == widget.around ? was : BlockView(one, within, widget.around);
    }
    final apart = Style(Json({'gap': widget.style.gap}));
    final rows = [for (final row in _rows.drawn) _beside == 1 ? view(row) : Arrange(key: ObjectKey(_all[row * _beside].mark), InGrid(_beside, null), apart, children: [for (var at = row * _beside; at < min((row + 1) * _beside, _all.length); at++) view(at)])];
    _drawn = [for (final row in _rows.drawn) for (var at = row * _beside; at < min((row + 1) * _beside, _all.length); at++) _all[at]];
    return Arrange(InMany(_rows), widget.style, begins: widget.begins, children: rows);
  }
}
