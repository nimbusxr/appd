import 'dart:math';

import 'package:flutter/rendering.dart';
import 'package:flutter/widgets.dart';

import 'style.dart';
import 'table.dart';

/// What a block says of its place among the others around it. [sized]: it has a size of its own, as a line has. [gone]: it is not there, and
/// takes no room. [above]: it is drawn over the others.
@immutable
final class Spot {
  const Spot(this.style, {this.sized = false, this.gone = false, this.above = false});
  final Style style; final bool sized, gone, above;

  /// Whether it is as tall, or as wide, as its place where the others are aligned like this.
  bool tall(String align) => !sized && style.height == null && (style.alignSelf ?? align) == 'stretch';
  bool wide(String align) => !sized && style.width == null && style.share == null && (style.alignSelf ?? align) == 'stretch';
  /// The least and the most it may be given of what is left, in a row and in a column.
  (double, double) get across => _range(style.minWidth, style.maxWidth, style.margin.horizontal);
  (double, double) get down => _range(style.minHeight, style.maxHeight, style.margin.vertical);
  static (double, double) _range(double? least, double? most, double margins) { final it = max(0.0, (least ?? 0) + margins); return (it, max(it, (most ?? double.infinity) + margins)); }
  @override bool operator ==(Object other) => other is Spot && sized == other.sized && gone == other.gone && above == other.above && style == other.style;
  @override int get hashCode => Object.hash(sized, gone, above, style);
}
/// `free`: it is placed by an edge of the box.
class Placed extends ContainerBoxParentData<RenderBox> { Spot spot = Spot(Style.none); /** It is placed by an edge of the box. */ bool free = false; }

/// Says what its place is, to whoever arranges it.
class Placing extends ParentDataWidget<Placed> {
  const Placing({super.key, required this.spot, required super.child});
  final Spot spot;
  @override void applyParentData(RenderObject render) {
    final data = render.parentData! as Placed;
    if (data.spot != spot) { data.spot = spot; render.parent?..markNeedsLayout()..markNeedsPaint(); }
  }
  @override Type get debugTypicalAncestorWidgetClass => Arrange;
}

sealed class Rule { const Rule(); }
final class InRow extends Rule { const InRow(); }
final class InColumn extends Rule { const InColumn(); }
final class InLayers extends Rule { const InLayers(); }
/// One below the other too, and more than are here: [rows] knows where each of all of them is.
final class InMany extends Rule { InMany(this.rows) : _as = rows.as; final Rows rows; final int _as; @override bool operator ==(Object o) => o is InMany && identical(o.rows, rows) && o._as == _as; @override int get hashCode => _as; }
/// So many columns, or where [least] is said as many as fit, each at least that wide, but no fewer than so many. A number that is none counts as not said.
final class InGrid extends Rule {
  InGrid(int? columns, double? least) : fewest = max(1, columns ?? 1), least = least != null && least > 0 ? least : null;
  final int fewest; final double? least;
  int beside(double room, double gap) => switch (least) { final it? when room.isFinite => max(fewest, ((room + gap) / (it + gap)).floor()), _ => fewest };
  @override bool operator ==(Object o) => o is InGrid && o.fewest == fewest && o.least == least; @override int get hashCode => Object.hash(fewest, least);
}
/// One beside the other, in the columns of a table.
final class InCells extends Rule { const InCells(this.columns, this.row); final Columns columns; final String row; @override bool operator ==(Object o) => o is InCells && o.columns == columns && o.row == row; @override int get hashCode => Object.hash(columns, row); }
/// One thing, which has a size of its own, or this one. [fills]: it is as wide as there is room.
final class Alone extends Rule { const Alone({this.wide, this.tall, this.fills = false}); final double? wide, tall; final bool fills; @override bool operator ==(Object o) => o is Alone && o.wide == wide && o.tall == tall && o.fills == fills; @override int get hashCode => Object.hash(wide, tall, fills); }

/// Where each of many is that stand below each other, whether it is drawn or not: as tall as when it was last drawn, or, if nobody has seen it
/// yet, as those are that were first. A gap belongs to the one above it.
class Rows {
  var _all = const <Object>[], drawn = const <int>[]; final _tall = <Object, double>{}; double? _usual, _gap; List<double>? _starts;
  /// Another number each time there are others.
  int as = 0;
  /// The first in sight. What is above it turns out to be taller, or not so tall: [moved] is told by how much, and whoever looks sees none of it.
  int seen = 0; void Function(double by) moved = (_) {}; double? room; bool _others = true;
  int get count => _all.length;
  /// Says how much later the first in sight comes now, or the next one that is still there.
  int has(List<Object> all) {
    final there = all.toSet(), still = _all.indexWhere(there.contains, min(seen, _all.length)), later = still < 0 ? 0 : all.indexOf(_all[still]) - still;
    _all = all; _tall.removeWhere((one, _) => !there.contains(one)); _starts = null; _others = true; as++;
    return later;
  }
  /// Where each begins, and at last where all of them end.
  List<double> get _begin { if (_starts case final it?) return it; var y = 0.0; return _starts = [0, for (final one in _all) y += _tall[one] ?? _usual ?? 0]; }
  double begin(int at) => _begin[at];
  List<double> get begins => _begin.sublist(0, count);
  double get tall => max(0, _begin.last - (_gap ?? 0));
  /// Which of them is there.
  int at(double y) { final all = _begin; var from = 0, to = count - 1; while (from < to) { final half = (from + to + 1) ~/ 2; if (all[half] <= y) { from = half; } else { to = half - 1; } } return from; }
  /// They were laid out: this tall is each that is [drawn], or null if it is not there.
  void laidOut(List<double?> talls, double gap) {
    final was = _others || seen >= count ? null : begin(seen);
    for (final (n, tall) in talls.indexed) { final one = _all[drawn[n]], now = tall == null ? 0.0 : tall + gap; if (_tall[one] != now) { _tall[one] = now; _starts = null; } }
    _gap = gap; _others = false;
    if (_usual == null) { final all = _tall.values.where((it) => it > 0); if (all.isNotEmpty) { _usual = all.fold(0.0, (sum, it) => sum + it) / all.length; _starts = null; } }
    if (was != null && begin(seen) - was != 0) moved(begin(seen) - was);
  }
  /// How tall all of them would be, if those that are drawn were this tall.
  double would(List<double> talls, double gap) {
    final all = talls.fold(0.0, (sum, it) => sum + it + gap), here = {for (final at in drawn) at}, usual = _usual ?? (talls.isEmpty ? 0 : all / talls.length);
    return max(0, [for (var at = 0; at < count; at++) if (!here.contains(at)) _tall[_all[at]] ?? usual].fold(all, (sum, it) => sum + it) - gap);
  }
}

/// How much of a row that scrolls is in sight: what scrolls offers those in it all the room in the world.
class Sight { double? width; RenderArrange? row; }

/// The box of a block and how what is in it is placed: CSS's flexbox, and its grid. Flutter's rows and columns do not let one give way that is
/// too wide, know no margins below nothing, and stretch nobody whose neighbours have to be measured first. [begins] is told where each of them
/// begins, along the way they stand.
class Arrange extends MultiChildRenderObjectWidget {
  const Arrange(this.rule, this.style, {super.key, this.letters = '', this.begins, this.sight, super.children});
  final Rule rule; final Style style; final String letters; final void Function(List<double>)? begins; final Sight? sight;
  @override RenderArrange createRenderObject(BuildContext context) => RenderArrange()..says(this);
  @override void updateRenderObject(BuildContext context, RenderArrange render) => render.says(this);
}

class RenderArrange extends RenderBox with ContainerRenderObjectMixin<RenderBox, Placed>, RenderBoxContainerDefaultsMixin<RenderBox, Placed> {
  late Arrange _it;
  bool _begun = false;
  Rule get rule => _it.rule;
  Style get style => _it.style;
  void says(Arrange it) {
    final was = _begun ? _it : null;
    _it = it; _begun = true; it.sight?.row = this;
    if (was == null || was.rule != it.rule || was.letters != it.letters || was.sight != it.sight || was.style != it.style) markNeedsLayout();
  }

  @override void setupParentData(RenderBox child) { if (child.parentData is! Placed) child.parentData = Placed(); }
  static Placed _data(RenderBox one) => one.parentData! as Placed;
  static Spot _spot(RenderBox one) => _data(one).spot;
  List<RenderBox> get _there => [for (final one in getChildrenAsList()) if (!_spot(one).gone) one];

  double _wide(double value) => max(min(value, style.maxWidth ?? double.infinity), style.minWidth ?? 0);
  double _tall(double value) => max(min(value, style.maxHeight ?? double.infinity), style.minHeight ?? 0);
  double get _insetWide => style.padding.horizontal + 2 * style.borderWidth;
  double get _insetTall => style.padding.vertical + 2 * style.borderWidth;
  /// How much larger than high, where it says so or what is drawn has a shape of its own.
  double? get _ratio => style.aspectRatio ?? switch (rule) { Alone(:final wide?, :final tall?) when tall > 0 => wide / tall, _ => null };

  /// How wide this one is in so much room, with its margins, where it says that as a share.
  static double? _share(RenderBox one, double room) {
    final spot = _spot(one), share = spot.style.share; if (share == null) return null;
    final (least, most) = spot.across;
    return max(least, min(most, room * share + spot.style.margin.horizontal));
  }
  /// Nobody is told a size that it says it has not.
  static void _measure(RenderBox one, BoxConstraints told) {
    final spot = _spot(one), said = spot.style;
    double may(double value, double? own, double margins, (double, double) range) { final (least, most) = own == null ? range : (max(range.$1, min(range.$2, own + margins)), max(range.$1, min(range.$2, own + margins))); return max(least, min(most, value)); }
    double wide(double value) => may(value, said.width, said.margin.horizontal, spot.across);
    double tall(double value) => may(value, said.height, said.margin.vertical, spot.down);
    one.layout(BoxConstraints(minWidth: wide(told.minWidth), maxWidth: wide(told.maxWidth), minHeight: tall(told.minHeight), maxHeight: tall(told.maxHeight)), parentUsesSize: true);
  }

  @override void performLayout() {
    for (final one in getChildrenAsList()) { if (_spot(one).gone) one.layout(BoxConstraints.tight(Size.zero)); }
    final all = _there, ratio = _ratio;
    var width = style.width ?? (constraints.hasTightWidth ? constraints.maxWidth : null), height = style.height ?? (constraints.hasTightHeight ? constraints.maxHeight : null);
    if (ratio != null && width != null && height == null) height = width / ratio;
    if (ratio != null && height != null && width == null) width = height * ratio;
    final across = _wide(width ?? min(_natural(all, _inSight) + _insetWide, constraints.maxWidth));
    // What is in something that has to be higher than they are is told so: it may be as high, or have a share of it.
    if (style.minHeight case final least? when height == null && computeMaxIntrinsicHeight(across) <= least) height = least;
    final (tall, put) = _place(all, max(0, across - _insetWide), height == null ? null : max(0, _tall(height) - _insetTall));
    _it.begins?.call(switch (rule) { InMany(:final rows) => rows.begins, InRow() => [for (final (_, at) in put) at.dx], _ => [for (final (_, at) in put) at.dy] });
    final left = style.padding.left + style.borderWidth, top = style.padding.top + style.borderWidth;
    // What is placed by an edge goes by the edge of the box, not by the padding in it.
    for (final (one, at) in put) { final it = _data(one); it.offset = it.free ? at : at + Offset(left, top); }
    size = constraints.constrain(Size(across, _tall(height ?? tall + _insetTall)));
  }

  // How large it would be: rows ask that of what is in them before they give it its place.
  @override double computeMaxIntrinsicWidth(double height) { final high = style.height, ratio = _ratio; return _wide(style.width ?? (high != null && ratio != null ? high * ratio : _natural(_there) + _insetWide)); }
  @override double computeMinIntrinsicWidth(double height) => _wide(style.width ?? _insetWide);
  @override double computeMinIntrinsicHeight(double width) => computeMaxIntrinsicHeight(width);
  @override double computeMaxIntrinsicHeight(double width) {
    if (style.height case final own?) return _tall(own);
    final all = _there, across = _wide(style.width ?? (width.isFinite ? width : _natural(all, _inSight) + _insetWide));
    if (_ratio case final it?) return _tall(across / it);
    final room = max(0.0, across - _insetWide), gap = style.gap;
    double rows(Iterable<double> heights) => heights.fold(0.0, (sum, it) => sum + it) + gap * max(0, heights.length - 1);
    double most(Iterable<double> heights) => heights.fold(0, max);
    return _tall(_insetTall + switch (rule) {
      InRow() || InCells() => rows([for (final line in _lines(all, room)) most(line.map((it) => all[it.$1].getMaxIntrinsicHeight(it.$2)))]),
      InColumn() => rows([for (final one in all) _high(one, room)]),
      InMany(rows: final many) => many.would([for (final one in getChildrenAsList()) _spot(one).gone ? -gap : _high(one, room)], gap),
      InLayers() => most([for (final one in all) if (!_spot(one).style.free) _high(one, room)]),
      InGrid() => () { final n = _columns(room); return rows([for (final line in _chunks(all, n)) most(line.map((it) => _high(it, max(0, (room - gap * (n - 1)) / n))))]); }(),
      Alone() => all.isEmpty ? 0 : all.first.getMaxIntrinsicHeight(room),
    });
  }
  static double _high(RenderBox one, double room) => one.getMaxIntrinsicHeight(_share(one, room) ?? room);
  /// What a share of a row that scrolls is a share of.
  double? get _inSight { final it = _it.sight?.width; return it == null ? null : max(0, it - _insetWide); }
  // (A little more than its letters need, or the last word of a line that is counted together with others would not fit.)
  static double _own(RenderBox one) => (one.getMaxIntrinsicWidth(double.infinity) * 32).ceilToDouble() / 32;

  /// How wide what is in it would be if there were all the room in the world. Whoever is a share of its place is as wide there as if it did not
  /// say so, as CSS has it. Only where it is known what is in sight of it, is it a share of that.
  double _natural(List<RenderBox> all, [double? sight]) {
    final gaps = style.gap * max(0, all.length - 1); double wide(RenderBox it) => (sight == null ? null : _share(it, sight)) ?? _own(it); double widest(Iterable<RenderBox> all) => all.fold(0, (most, it) => max(most, wide(it)));
    return switch (rule) {
      InRow() => all.fold(0.0, (sum, it) => sum + wide(it)) + gaps,
      InCells(:final columns) => columns.shown.fold(0.0, (sum, it) => sum + columns.widths[it]) + gaps,
      InColumn() || InMany() => widest(all),
      InLayers() => widest(all.where((it) => !_spot(it).style.free)),
      InGrid(:final fewest, :final least) => ((least ?? widest(all)) + style.gap) * fewest - style.gap,
      Alone(wide: final own) => own ?? (all.isEmpty ? 0 : wide(all.first)),
    };
  }
  int _columns(double room) => (rule as InGrid).beside(room, style.gap);
  static List<List<RenderBox>> _chunks(List<RenderBox> all, int n) => [for (var at = 0; at < all.length; at += n) all.sublist(at, min(at + n, all.length))];

  /// Where each of them is, and how tall it is altogether. `tall`: where that is known.
  (double, List<(RenderBox, Offset)>) _place(List<RenderBox> all, double room, double? tall) {
    for (final one in all) { _data(one).free = false; }
    return switch (rule) { InRow() => _row(all, room, tall), InCells() => _cells(all, room, tall), InColumn() => _column(all, room, tall), InMany(:final rows) => _many(all, room, rows), InLayers() => _layers(all, room, tall), InGrid() => _grid(all, room), Alone() => _alone(all, room, tall) };
  }
  static double _base(RenderBox one) => one.getDistanceToBaseline(TextBaseline.alphabetic, onlyReal: true) ?? 0;

  // ---- one beside the other -------------------------------------------------------------------
  /// Which of them stand in each line, and how wide each is there.
  List<List<(int, double)>> _lines(List<RenderBox> all, double room) {
    if (rule case InCells(:final columns)) return [_widths(all, room, columns).indexed.toList()];
    final gap = style.gap, whole = _it.sight == null ? room : _inSight;
    final natural = [for (final one in all) _spot(one).style.flex != null ? _spot(one).across.$1 : (whole == null ? null : _share(one, whole)) ?? _own(one)];
    final lines = [<int>[]]; var used = 0.0;
    for (var at = 0; at < all.length; at++) {
      if (style.wraps && lines.last.isNotEmpty && used + gap + natural[at] > room + 0.05) { lines.add([]); used = 0; }
      used += natural[at] + (lines.last.isEmpty ? 0 : gap);
      lines.last.add(at);
    }
    return [for (final line in lines) () {
      final left = room - line.fold(0.0, (sum, it) => sum + natural[it]) - gap * max(0, line.length - 1), sharing = [for (final it in line) if (_spot(all[it]).style.flex != null) it];
      final shares = Map.fromIterables(sharing, shared(left + sharing.fold(0.0, (sum, it) => sum + natural[it]), [for (final it in sharing) (_spot(all[it]).style.flex!, _spot(all[it]).across)]));
      // Too wide: whoever has no width of its own gives way, as much as it has.
      final have = line.where((it) => _spot(all[it]).style.width == null).fold(0.0, (sum, it) => sum + natural[it]), over = left < -0.05 && have > 0;
      return [for (final at in line) (at, left > 0 && shares.containsKey(at) ? shares[at]! : over && _spot(all[at]).style.width == null ? max(0.0, natural[at] * (1 + left / have)) : natural[at])];
    }()];
  }
  (double, List<(RenderBox, Offset)>) _row(List<RenderBox> all, double room, double? tall) {
    final gap = style.gap, lines = _lines(all, room), put = <(RenderBox, Offset)>[], based = style.alignItems == 'baseline' || all.any((it) => _spot(it).style.alignSelf == 'baseline'); var down = 0.0;
    for (final line in lines) {
      bool stretched(int at) => _spot(all[at]).tall(style.alignItems);
      // Nothing is measured twice: how tall the tallest is, is asked before any of them is told to be as tall.
      final double? around = lines.length == 1 && tall != null ? tall : line.any((it) => stretched(it.$1)) ? line.fold<double>(0, (most, it) => max(most, all[it.$1].getMaxIntrinsicHeight(it.$2))) : null;
      for (final (at, wide) in line) { _measure(all[at], around != null && stretched(at) ? BoxConstraints.tightFor(width: wide, height: around) : BoxConstraints.tightFor(width: wide)); }
      final double height = around ?? line.fold(0.0, (most, it) => max(most, all[it.$1].size.height)), base = based ? line.fold<double>(0, (most, it) => max(most, _base(all[it.$1]))) : 0;
      var (x, apart) = _justified(room - line.fold(0.0, (sum, it) => sum + all[it.$1].size.width), line.length, gap);
      for (final (at, _) in line) {
        final one = all[at], align = _spot(one).style.alignSelf ?? style.alignItems;
        put.add((one, Offset(x, down + (align == 'baseline' ? base - _base(one) : _offset(align, height - one.size.height)))));
        x += one.size.width + apart;
      }
      down += height + gap;
    }
    return (max(0, down - gap), put);
  }

  List<double> _widths(List<RenderBox> all, double room, Columns columns) => columns.alone([for (final one in all.take(columns.shown.length)) _own(one)], room - style.gap * max(0, all.length - 1));
  (double, List<(RenderBox, Offset)>) _cells(List<RenderBox> all, double room, double? tall) {
    final InCells(:columns, :row) = rule as InCells; final cells = all.take(columns.shown.length).toList();
    columns.measures.note(row, {for (final (at, one) in cells.indexed) columns.shown[at]: _own(one)}, room);
    final widths = _widths(all, room, columns), based = style.alignItems == 'baseline'; var x = 0.0;
    for (final (at, one) in cells.indexed) { final own = _share(one, widths[at]); one.layout(own == null ? BoxConstraints(maxWidth: widths[at]) : BoxConstraints.tightFor(width: own), parentUsesSize: true); }
    final double height = tall ?? cells.fold(0.0, (most, it) => max(most, it.size.height)), base = based ? cells.fold(0.0, (most, it) => max(most, _base(it))) : 0.0;
    return (height, [for (final (at, one) in cells.indexed) () {
      final align = _spot(one).style.alignSelf ?? style.alignCells, it = Offset(x + _offset(columns.align[columns.shown[at]], widths[at] - one.size.width), align == 'baseline' ? base - _base(one) : _offset(align, height - one.size.height));
      x += widths[at] + style.gap;
      return (one, it);
    }()]);
  }

  (double, List<(RenderBox, Offset)>) _column(List<RenderBox> all, double room, double? tall) {
    final gap = style.gap, gaps = gap * max(0, all.length - 1), sharing = [if (tall != null) for (final one in all) if (_spot(one).style.flex != null) one];
    for (final one in all) { if (!sharing.contains(one)) _measure(one, _across(one, room)); }
    if (sharing.isNotEmpty) {
      final left = tall! - gaps - all.where((it) => !sharing.contains(it)).fold(0.0, (sum, it) => sum + it.size.height);
      for (final (n, high) in shared(left, [for (final one in sharing) (_spot(one).style.flex!, _spot(one).down)]).indexed) { _measure(sharing[n], _across(sharing[n], room).copyWith(minHeight: high, maxHeight: high)); }
    }
    final used = all.fold(0.0, (sum, it) => sum + it.size.height);
    var (y, apart) = tall == null ? (0.0, gap) : _justified(tall - used, all.length, gap);
    return (used + gaps, [for (final one in all) () { final it = Offset(_offset(_spot(one).style.alignSelf ?? style.alignItems, room - one.size.width), y); y += one.size.height + apart; return (one, it); }()]);
  }

  BoxConstraints _across(RenderBox one, double room) { final own = _share(one, room) ?? (_spot(one).wide(style.alignItems) ? room : null); return own == null ? BoxConstraints(maxWidth: room) : BoxConstraints.tightFor(width: own); }
  (double, List<(RenderBox, Offset)>) _many(List<RenderBox> all, double room, Rows rows) {
    for (final one in all) { _measure(one, _across(one, room)); }
    final here = getChildrenAsList(); rows..room = room..laidOut([for (final one in here) _spot(one).gone ? null : one.size.height], style.gap);
    return (rows.tall, [for (final (n, one) in here.indexed) if (!_spot(one).gone) (one, Offset(_offset(_spot(one).style.alignSelf ?? style.alignItems, room - one.size.width), rows.begin(rows.drawn[n])))]);
  }

  /// Where the first of them is, and how far apart they are. `left`: what they leave of the room without any gap.
  (double, double) _justified(double left, int count, double gap) {
    final rest = left - gap * max(0, count - 1), free = max(0.0, rest);
    return switch (style.justifyContent) {
      'center' => (rest / 2, gap),
      'end' => (rest, gap),
      'space-between' when count > 1 => (0, gap + free / (count - 1)),
      'space-around' when count > 0 => (free / count / 2, gap + free / count),
      'space-evenly' => (free / (count + 1), gap + free / (count + 1)),
      _ => (0, gap),
    };
  }
  static double _offset(String? align, double left) => switch (align) { 'center' => left / 2, 'end' => left, _ => 0 };

  // ---- one over the other, in columns, or alone -------------------------------------------------
  (double, List<(RenderBox, Offset)>) _layers(List<RenderBox> all, double room, double? tall) {
    final height = tall ?? all.where((it) => !_spot(it).style.free).fold<double>(0, (most, it) => max(most, _high(it, room))), over = room + _insetWide, down = height + _insetTall;
    return (height, [for (final one in all) () {
      final said = _spot(one).style;
      if (said.free) {
        _data(one).free = true;
        final Style(:left, :right, :top, :bottom) = said; final own = _share(one, over), most = own ?? max(0.0, over - (left ?? 0) - (right ?? 0));
        final high = top != null && bottom != null && said.height == null ? max(0.0, down - top - bottom) : null;
        _measure(one, BoxConstraints(minWidth: own != null || (left != null && right != null && said.width == null) ? most : 0, maxWidth: most, minHeight: high ?? 0, maxHeight: high ?? double.infinity));
        final x = left ?? (right != null ? over - right - one.size.width : _offset(said.justifySelf, over - one.size.width));
        return (one, Offset(x, top ?? (bottom != null ? down - bottom - one.size.height : _offset(said.alignSelf, down - one.size.height))));
      }
      // One that says nothing of its place is as large as all of it.
      final own = _share(one, room), wide = said.width == null && (said.justifySelf ?? 'stretch') == 'stretch', align = said.alignSelf ?? style.alignItems, high = said.height == null && align == 'stretch';
      _measure(one, BoxConstraints(minWidth: own ?? (wide ? room : 0), maxWidth: own ?? room, minHeight: high ? height : 0, maxHeight: high ? height : double.infinity));
      return (one, Offset(_offset(said.justifySelf, room - one.size.width), _offset(align, height - one.size.height)));
    }()]);
  }
  (double, List<(RenderBox, Offset)>) _grid(List<RenderBox> all, double room) {
    final gap = style.gap, n = _columns(room), wide = max(0.0, (room - gap * (n - 1)) / n), put = <(RenderBox, Offset)>[]; var y = 0.0;
    for (final line in _chunks(all, n)) {
      final height = line.fold(0.0, (most, it) => max(most, _high(it, wide)));
      for (final (at, one) in line.indexed) { _measure(one, BoxConstraints.tightFor(width: _share(one, wide) ?? wide, height: height)); put.add((one, Offset(at * (wide + gap), y))); }
      y += height + gap;
    }
    return (max(0, y - gap), put);
  }
  (double, List<(RenderBox, Offset)>) _alone(List<RenderBox> all, double room, double? tall) {
    final Alone(tall: own, :fills) = rule as Alone; final high = tall ?? own;
    if (all.isEmpty) return (high ?? 0, const []);
    final one = all.first;
    one.layout(own != null ? BoxConstraints.tightFor(width: room, height: high) : fills ? BoxConstraints.tightFor(width: room, height: tall) : BoxConstraints(maxWidth: room, maxHeight: tall ?? double.infinity), parentUsesSize: true);
    return (one.size.height, [(one, Offset(own != null ? 0 : _offset(_it.letters, room - one.size.width), 0))]);
  }

  @override double? computeDistanceToActualBaseline(TextBaseline baseline) {
    if (rule is InLayers || rule is InGrid) return null;
    for (final one in _there) { final it = one.getDistanceToActualBaseline(baseline); if (it != null) return it + _data(one).offset.dy; }
    return null;
  }

  // ---- drawing it -------------------------------------------------------------------------------
  /// Who is drawn over whom: as they are said, and by `zIndex`.
  static num _over(RenderBox one) { final it = _spot(one); return it.style.zIndex == 0 && it.above ? 1 : it.style.zIndex; }
  List<RenderBox> get _drawn { final all = _there; if (all.every((it) => _over(it) == 0)) return all; final by = all.indexed.toList()..sort((a, b) { final z = _over(a.$2).compareTo(_over(b.$2)); return z == 0 ? a.$1 - b.$1 : z; }); return [for (final (_, one) in by) one]; }
  @override void paint(PaintingContext context, Offset offset) { for (final one in _drawn) { context.paintChild(one, offset + _data(one).offset); } }
  @override bool hitTestChildren(BoxHitTestResult result, {required Offset position}) {
    for (final one in _drawn.reversed) { if (result.addWithPaintOffset(offset: _data(one).offset, position: position, hitTest: (result, at) => one.hitTest(result, position: at))) return true; }
    return false;
  }
  @override void visitChildrenForSemantics(RenderObjectVisitor visitor) => _there.forEach(visitor);
}

/// What there is, shared out by `flex`. Who may not have so little, or so much, has what it may, and the others share the rest: as CSS has it,
/// first those of the two that are more out.
List<double> shared(double there, List<(double, (double, double))> who) {
  final given = [for (final (_, (least, _)) in who) least]; var open = [for (var at = 0; at < who.length; at++) at], left = there;
  while (open.isNotEmpty) {
    final shares = open.fold(0.0, (sum, it) => sum + who[it].$1);
    final wished = [for (final at in open) shares > 0 ? max(0.0, left) * who[at].$1 / shares : 0.0], held = [for (final (n, at) in open.indexed) max(who[at].$2.$1, min(who[at].$2.$2, wished[n]))];
    final over = [for (var n = 0; n < open.length; n++) held[n] - wished[n]].fold(0.0, (sum, it) => sum + it), done = <int>{};
    for (final (n, at) in open.indexed) { if (over.abs() < 1e-9 || (over > 0 ? held[n] > wished[n] : held[n] < wished[n])) { given[at] = held[n]; left -= held[n]; done.add(at); } }
    if (done.isEmpty) break;
    open = [for (final at in open) if (!done.contains(at)) at];
  }
  return given;
}

/// Room around it, or less than none: then it reaches over what is beside it.
class Margins extends SingleChildRenderObjectWidget {
  const Margins(this.edges, {super.key, required Widget super.child});
  final EdgeInsets edges;
  @override RenderObject createRenderObject(BuildContext context) => _RenderMargins(edges);
  // ignore: library_private_types_in_public_api
  @override void updateRenderObject(BuildContext context, _RenderMargins render) => render.edges = edges;
}
class _RenderMargins extends RenderShiftedBox {
  _RenderMargins(this._edges) : super(null);
  EdgeInsets _edges;
  set edges(EdgeInsets it) { if (it != _edges) { _edges = it; markNeedsLayout(); } }
  double get _wide => _edges.horizontal;
  double get _tall => _edges.vertical;
  @override void performLayout() {
    double by(double value, double less) => max(0, value - less);
    final it = child!..layout(BoxConstraints(minWidth: by(constraints.minWidth, _wide), maxWidth: by(constraints.maxWidth, _wide), minHeight: by(constraints.minHeight, _tall), maxHeight: by(constraints.maxHeight, _tall)), parentUsesSize: true);
    (it.parentData! as BoxParentData).offset = _edges.topLeft;
    size = constraints.constrain(Size(max(0, it.size.width + _wide), max(0, it.size.height + _tall)));
  }
  @override double computeMaxIntrinsicWidth(double height) => max(0, child!.getMaxIntrinsicWidth(max(0, height - _tall)) + _wide);
  @override double computeMinIntrinsicWidth(double height) => max(0, child!.getMinIntrinsicWidth(max(0, height - _tall)) + _wide);
  @override double computeMaxIntrinsicHeight(double width) => max(0, child!.getMaxIntrinsicHeight(max(0, width - _wide)) + _tall);
  @override double computeMinIntrinsicHeight(double width) => computeMaxIntrinsicHeight(width);
}

/// What an app draws its own way is asked how large it would like to be, as a block is. Some of what Flutter has cannot say so before it is laid
/// out: that is as wide as there is room, and where nothing says how tall, as tall as it makes itself.
class Asked extends SingleChildRenderObjectWidget {
  const Asked({super.key, required Widget super.child});
  @override RenderObject createRenderObject(BuildContext context) => _RenderAsked();
}
class _RenderAsked extends RenderProxyBox {
  static double _says(double Function() would) { try { return would(); } on FlutterError { return 0; } }
  @override double computeMaxIntrinsicWidth(double height) => _says(() => super.computeMaxIntrinsicWidth(height));
  @override double computeMinIntrinsicWidth(double height) => _says(() => super.computeMinIntrinsicWidth(height));
  @override double computeMaxIntrinsicHeight(double width) => _says(() => super.computeMaxIntrinsicHeight(width));
  @override double computeMinIntrinsicHeight(double width) => _says(() => super.computeMinIntrinsicHeight(width));
}

/// Says how much of a row that scrolls is in sight.
class Tells extends SingleChildRenderObjectWidget {
  const Tells(this.sight, {super.key, required Widget super.child});
  final Sight sight;
  @override RenderObject createRenderObject(BuildContext context) => _RenderTells(sight);
}
class _RenderTells extends RenderProxyBox {
  _RenderTells(this.sight);
  final Sight sight;
  @override void performLayout() {
    final wide = constraints.hasBoundedWidth ? constraints.maxWidth : null;
    if (sight.width != wide) { sight.width = wide; invokeLayoutCallback((_) => sight.row?.markNeedsLayout()); }
    super.performLayout();
  }
}
