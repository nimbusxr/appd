import 'dart:async';
import 'dart:math';

import 'package:appd/appd.dart' show Json;
import 'package:flutter/rendering.dart';
import 'package:flutter/widgets.dart';

import 'block.dart';
import 'stage.dart';
import 'style.dart';

// What goes along with a finger, and with how far somebody scrolled. A component says it beforehand, and it is done here on every frame:
// nobody is asked while the finger is down.
//
//   drag    how far somebody dragged a block is a number, under a name on the screen, and it comes to rest at one of its `stops`
//   scroll  so is how far a `scroll` was scrolled that has a `name`
//   sight   so is how much of a block is in sight of the scroll that it is in: that is known where it is drawn, and stands under no name
//   follow  where a block is, how large, how turned and how faint, by such a number: straight from one point to the next, held at the ends

/// How much of a block is in sight of the scroll that it is in: each has its own.
const sight = 'block/sight';
enum Word { translateX, translateY, scale, rotate, opacity }

/// One word of a block that goes by a number. [from], [to]: the points, and what it is at each of them; without any it is the number itself.
/// [share]: of the block's own size, and not in points.
final class Follower {
  const Follower(this.word, this.name, this.from, this.to, this.share);
  final Word word; final String name; final List<double> from, to; final bool share;

  /// Straight from one point to the next, and as at the first or the last one beyond them.
  double along(double at) {
    if (from.isEmpty) return at;
    if (at < from[0]) return to[0];
    final next = from.indexWhere((it) => at < it);
    return next < 0 ? to.last : to[next - 1] + (to[next] - to[next - 1]) * (at - from[next - 1]) / (from[next] - from[next - 1]);
  }
  /// What a block says of this, and nothing that cannot be done: as many points as numbers, and the points in their order.
  static List<Follower> all(Json said) => [for (final word in Word.values) ?_one(word, said[word.name])];
  static Follower? _one(Word word, Json one) {
    final name = one[r'$value'].text, share = one['ofSize'].isTrue && (word == Word.translateX || word == Word.translateY);
    if (name.isEmpty) return null;
    if (one['from'].isNull && one['to'].isNull) return Follower(word, name, const [], const [], share);
    final from = [for (final it in one['from'].list) ?it.number], to = [for (final it in one['to'].list) ?it.number];
    final right = from.length > 1 && from.length == to.length && from.length == one['from'].list.length && to.length == one['to'].list.length && [for (var at = 1; at < from.length; at++) from[at - 1] <= from[at]].every((it) => it);
    return right ? Follower(word, name, from, to, share) : null;
  }
}

final class Stop { const Stop(this.at, this.label, this.press); final double at; final String label; final Json press; }
/// One way that a block can be dragged.
final class Dragged {
  const Dragged(this.name, this.across, this.stops, this.least, this.most, this.ofSize, this.jump);
  final String name; final bool across; final List<Stop> stops; final double least, most; final bool ofSize, jump;
  double within(double at) => max(least, min(most, at));
  Stop? nearest(double at) => stops.isEmpty ? null : stops.reduce((a, b) => (b.at - at).abs() < (a.at - at).abs() ? b : a);
  static List<Dragged> all(Json said) => [for (final way in ['x', 'y']) if (said[way]['name'].text.isNotEmpty) () {
    final one = said[way], stops = [for (final it in one['stops'].list) if (it['at'].number case final at?) Stop(at, it['label'].text, does(it['press']))]..sort((a, b) => a.at.compareTo(b.at));
    final least = one['min'].number ?? stops.firstOrNull?.at ?? double.negativeInfinity, most = one['max'].number ?? stops.lastOrNull?.at ?? double.infinity;
    return Dragged(one['name'].text, way == 'x', stops, least, max(least, most), one['ofSize'].isTrue, one['jump'].isTrue);
  }()];
}

/// How much is in sight of one that is so long, where `past` of it is scrolled away and there is so much room: 0 while all of it is, or all that
/// there is room for, up to 1 as it comes in, and down to -1 as it goes on the other side.
double inSight(double past, double long, double room) {
  final part = min(long, room);
  if (part <= 0) return 0;
  return past + room < part ? min(1, (part - past - room) / part) : max(-1.0, min(0.0, (long - part - past) / part));
}

class _Run { const _Run(this.from, this.to, this.speed, this.begun, this.over); final double from, to, speed, begun; final void Function() over; }
class _Grip { const _Grip(this.says, this.unit); final Dragged says; final double Function() unit; }

/// How far things are dragged and scrolled, on their way or at rest. The numbers themselves are among what was typed and chosen.
class Motion {
  Motion(this._stage);
  final Stage _stage;
  /// The person wants less to move.
  bool still = false;
  /// What can be dragged and is there now, and how many points one of its number is.
  final _grips = <String, _Grip>{};
  /// What is scrolled, and how to scroll it to one of its number.
  final _scrolls = <String, void Function(double)>{};
  final _runs = <String, _Run>{};
  /// Where each was when it last came to rest.
  final rests = <String, double>{};
  /// Under a finger.
  final _held = <String>{};
  /// Where it goes as soon as it is there: a sheet that is opened comes up.
  final _comes = <String, double>{};
  final _time = Stopwatch()..start();
  /// Has [step] run on every frame, until it says that nothing is on its way.
  void Function() begins = () {};

  double get _now => _time.elapsedMicroseconds / 1000;
  double _at(String name) => _stage.entries.number(name) ?? 0;
  void _put(String name, double at) => _stage.entries.moves(name, at);
  /// It is at rest there: what other panels hear of it is only that.
  void _rested(String name, double at) { rests[name] = at; _stage.entries.put(name, at, _stage.panel); }

  /// What a word is now. Whoever wants less motion sees a block at one of its points and never between them, unless it is under their finger.
  double now(Follower line, double? seen) {
    if (line.name == sight) return line.along(still && line.word != Word.opacity ? 0 : seen ?? 0);
    final at = _at(line.name);
    if (!still || line.word == Word.opacity || line.from.isEmpty || _held.contains(line.name)) return line.along(at);
    return line.along(line.from.reduce((a, b) => (b - at).abs() < (a - at).abs() ? b : a));
  }

  // ---- what is there ----------------------------------------------------------------------------
  /// It can be dragged, from now on, or as it is said now.
  void takesHold(Dragged says, double Function() unit) {
    final fresh = !_grips.containsKey(says.name);
    _grips[says.name] = _Grip(says, unit);
    if (_stage.entries.number(says.name) == null) _put(says.name, says.within(0));
    if (_comes.remove(says.name) case final to?) return _run(says, to, over: () {});
    if (fresh && !_runs.containsKey(says.name)) _rested(says.name, _at(says.name));
  }
  void scrolls(String name, void Function(double) goes) => _scrolls[name] = goes;
  /// It is not there any more, and neither is how far it was dragged: whoever comes under that name begins anew.
  void ends(String name) {
    if (_grips.remove(name) == null && _scrolls.remove(name) == null) return;
    _runs.remove(name); rests.remove(name); _held.remove(name);
    _stage.entries.forget(name, _stage.panel);
  }
  /// Said by a press: it goes there, and is seen to. False: nothing here has that name.
  bool goes(String name, Object? value) {
    if (value is! num) return false;
    final to = value.toDouble(), was = _stage.entries.number(name);
    if (_grips[name]?.says case final says?) { _run(says, says.within(to), over: () => _rested(name, says.within(to))); return true; }
    if (_scrolls[name] case final goes?) { goes(to); return true; }
    // It is not there yet, but may come with this. (A little on its way: where it was, it is perhaps not to be seen.)
    if (still || !_stage.drags.contains(name) || was == null || was == to) return false;
    _put(name, was + (to - was) / 1000);
    _comes[name] = to; rests[name] = to;
    Timer(const Duration(milliseconds: 500), () { if (_comes.remove(name) != null) _rested(name, to); });
    return true;
  }

  // ---- a finger ---------------------------------------------------------------------------------
  /// A finger came down on it: what was on its way stays there. Whether it was.
  bool stops(String name) => _runs.remove(name) != null;
  /// A finger has hold of it. Where it is.
  double takes(String name) { _runs.remove(name); _held.add(name); return _at(name); }
  void moves(Dragged says, double to) => _put(says.name, says.within(to));
  /// It is let go, as fast as that for each millisecond, and comes to rest at the stop where it would have got to. What that one says is done.
  /// `back`: it was taken from under the finger, and goes to where it was.
  void letsGo(Dragged says, {double? at, double speed = 0, bool back = false}) {
    final now = at ?? _at(says.name), was = rests[says.name] ?? _at(says.name), stop = says.nearest(back ? was : now + speed * 150);
    _held.remove(says.name);
    _run(says, stop?.at ?? says.within(back ? was : now + speed * 100), speed: speed, over: () => _stopped(says, stop, was));
  }
  /// Somebody chose that stop who does not drag.
  void chosen(Dragged says, Stop stop) { final was = rests[says.name]; _run(says, stop.at, over: () => _stopped(says, stop, was)); }
  Future<void> _stopped(Dragged says, Stop? stop, double? was) async {
    _rested(says.name, _at(says.name));
    if (stop == null || stop.press.isNull || stop.at == was) return;
    // Where that is refused, or reaches nobody, it goes back.
    if (!await _stage.does(stop.press) && _grips.containsKey(says.name) && was != null) _run(says, was, over: () => _rested(says.name, was));
  }

  // ---- on its way -------------------------------------------------------------------------------
  /// As a spring that does not swing, from as fast as it was: a third of a second.
  void _run(Dragged says, double to, {double speed = 0, required void Function() over}) {
    final from = _at(says.name);
    if (still || (to - from).abs() * _unit(says.name) < 0.5) { _runs.remove(says.name); _put(says.name, to); return over(); }
    _runs[says.name] = _Run(from, to, speed, _now, over);
    begins();
  }
  double _unit(String name) => _grips[name]?.unit() ?? 1;
  /// Where all of them are now. Whether any is still on its way.
  bool step() {
    for (final MapEntry(key: name, value: one) in [..._runs.entries]) {
      final time = max(0.0, _now - one.begun), off = one.from - one.to, left = (off + (one.speed + _stiff * off) * time) * exp(-_stiff * time);
      // (Thrown hard it would go beyond where it is to be: there it stops.)
      final done = left.abs() * _unit(name) < 0.3 || left * off < 0;
      if (done) _runs.remove(name);
      _put(name, done ? one.to : one.to + left);
      if (done) one.over();
    }
    return _runs.isNotEmpty;
  }
  /// How hard the spring pulls that brings a block to where it rests, for each millisecond.
  static const _stiff = 0.018;
}

/// How large a block is, how turned, where it is moved to and how much of it is seen: as its style says, or as it goes along with a number. That
/// number is read where it is drawn, and so nothing but the drawing is done again while a finger is down. What nobody sees is not there for a
/// finger, nor for whoever hears the screen, and has its place all the same.
class Moved extends SingleChildRenderObjectWidget {
  const Moved(this.look, this.lines, this.stage, {super.key, required Widget super.child});
  final Look look; final List<Follower> lines; final Stage stage;
  @override RenderMoved createRenderObject(BuildContext context) => RenderMoved(this);
  @override void updateRenderObject(BuildContext context, RenderMoved render) => render.says(this);
}
class RenderMoved extends RenderProxyBox {
  RenderMoved(this._it);
  Moved _it;
  Listenable? _heard;
  void says(Moved it) {
    final was = _it; _it = it;
    if (was.look == it.look && identical(was.lines, it.lines)) return;
    if (attached) { _heard?.removeListener(_moved); _hears(); }
    _moved();
  }
  void _hears() { final names = {for (final one in _it.lines) if (one.name != sight) one.name}; _heard = names.isEmpty ? null : Listenable.merge([for (final name in names) _it.stage.entries.entry(name)]); _heard?.addListener(_moved); }
  bool _was = false;
  void _moved() { markNeedsPaint(); final gone = _faint <= 0; if (gone != _was) { _was = gone; markNeedsSemanticsUpdate(); } if (alwaysNeedsCompositing != _layered) { _layered = alwaysNeedsCompositing; markNeedsCompositingBitsUpdate(); } }
  bool _layered = false;
  @override void attach(PipelineOwner owner) { super.attach(owner); _hears(); }
  @override void detach() { _heard?.removeListener(_moved); super.detach(); }

  double? _of(Word word) { for (final one in _it.lines) { if (one.word == word) return _it.stage.motion.now(one, one.name == sight ? _seen : null) * (one.share ? (word == Word.translateX ? size.width : size.height) : 1); } return null; }
  /// How much of it is in sight of what scrolls around it.
  double get _seen {
    final page = RenderAbstractViewport.maybeOf(this); if (page == null) return 0;
    final room = (page as RenderBox).size, at = MatrixUtils.transformPoint(getTransformTo(page), Offset.zero), across = page.getOffsetToReveal(this, 0, axis: Axis.horizontal).rect.left != page.getOffsetToReveal(this, 1, axis: Axis.horizontal).rect.left;
    return across ? inSight(-at.dx, size.width, room.width) : inSight(-at.dy, size.height, room.height);
  }
  double get _faint => (_it.lines.any((it) => it.word == Word.opacity) ? (hasSize ? _of(Word.opacity)! : 1) : _it.look.opacity).clamp(0, 1).toDouble();
  Matrix4? get _there {
    final Look(:scale, :rotate, :x, :y) = _it.look; final larger = _of(Word.scale) ?? scale, turn = _of(Word.rotate) ?? rotate, by = Offset(_of(Word.translateX) ?? x, _of(Word.translateY) ?? y);
    if (larger == 1 && turn == 0 && by == Offset.zero) return null;
    final middle = size.center(Offset.zero);
    return Matrix4.translationValues(middle.dx + by.dx, middle.dy + by.dy, 0)..rotateZ(turn * pi / 180)..scaleByDouble(larger, larger, 1, 1)..translateByDouble(-middle.dx, -middle.dy, 0, 1);
  }
  @override bool get alwaysNeedsCompositing => child != null && (_it.lines.any((it) => it.word == Word.opacity) || (_it.look.opacity > 0 && _it.look.opacity < 1));
  @override void paint(PaintingContext context, Offset offset) {
    final faint = _faint, there = _there;
    if (faint <= 0) return;
    void drawn(PaintingContext context, Offset offset) => there == null ? super.paint(context, offset) : context.pushTransform(needsCompositing, offset, there, super.paint);
    faint >= 1 ? drawn(context, offset) : context.pushOpacity(offset, (faint * 255).round(), drawn);
  }
  @override void applyPaintTransform(RenderBox child, Matrix4 transform) { if (_there case final it?) transform.multiply(it); }
  @override bool hitTest(BoxHitTestResult result, {required Offset position}) {
    if (_faint <= 0) return false;
    final there = _there;
    return there == null ? super.hitTest(result, position: position) : result.addWithPaintTransform(transform: there, position: position, hitTest: (result, at) => super.hitTest(result, position: at));
  }
  @override void visitChildrenForSemantics(RenderObjectVisitor visitor) { if (_faint > 0) super.visitChildrenForSemantics(visitor); }
}
