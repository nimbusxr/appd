import 'package:appd/appd.dart' show Json;
import 'package:flutter/foundation.dart' show TargetPlatform, defaultTargetPlatform;
import 'package:flutter/gestures.dart';
import 'package:flutter/material.dart' show Material, MaterialType;
import 'package:flutter/semantics.dart' show CustomSemanticsAction;
import 'package:flutter/widgets.dart';

import 'arrange.dart';
import 'block.dart';
import 'follow.dart';
import 'inputs.dart';
import 'many.dart';
import 'over.dart';
import 'piece.dart';
import 'scroll.dart';
import 'stage.dart';
import 'style.dart';
import 'table.dart';
import 'words.dart';

/// What a block is drawn by besides what it says: the device, the person's settings, and the panel. [room]: how wide the panel is. [still]: the
/// person wants less to move. [away]: there is no connection.
@immutable
final class Around {
  const Around(this.stage, {required this.dark, required this.room, required this.still, required this.away});
  final Stage stage; final bool dark, still, away; final double room;
  Color color(Tint? it) => it?.color(stage.theme, dark) ?? const Color(0x00000000);
  Color word(String word) => stage.theme.color(word, dark) ?? const Color(0xff808080);
  /// As CSS's `ease`.
  Duration motion(int? milliseconds) => Duration(milliseconds: still ? 0 : milliseconds ?? 0);
  @override bool operator ==(Object o) => o is Around && identical(o.stage, stage) && o.dark == dark && o.room == room && o.still == still && o.away == away;
  @override int get hashCode => Object.hash(dark, room, still, away);
}

/// The edges of the screen that a block reaches, of which the device keeps a part.
typedef Rim = ({bool top, bool bottom});
const noRim = (top: false, bottom: false);

/// What a block has from those around it: how its letters look, and how the button is doing that it is in, or is.
@immutable
final class Within {
  const Within(this.letters, {this.doing = const {}, this.columns, this.over = false, this.rim = noRim, this.heard = false, this.named = false, this.head = false});
  final Letters letters; final Set<Doing> doing;
  /// It is a row of a table.
  final Columns? columns;
  /// It is in something that lies over the screen, and seen through as far as nothing in it is painted; and it reaches these edges.
  final bool over; final Rim rim;
  /// It is in something that is heard as one, a button.
  final bool heard;
  /// It is in a button that has a name of its own: its words are not heard besides, and what can be done in it is.
  final bool named;
  /// It is the first row of a table, which says what is in the columns.
  final bool head;
  Within and({Letters? letters, Set<Doing>? doing, (Columns?,)? columns, bool? over, Rim? rim, bool? heard, bool? named, bool? head}) => Within(letters ?? this.letters, doing: doing ?? this.doing, columns: columns == null ? this.columns : columns.$1, over: over ?? this.over, rim: rim ?? this.rim, heard: heard ?? this.heard, named: named ?? this.named, head: head ?? this.head);
  /// For one that is in a block which does not keep that room itself: those that reach the same edge do.
  Within handing(Kind kind, Style style, Block one, {required bool first, required bool last}) {
    if (rim == noRim) return this;
    final said = one.json['style']['alignSelf'].text, align = said.isEmpty ? style.alignItems : said;
    return and(rim: switch (kind) {
      Kind.row || Kind.layers => (top: rim.top && (align == 'stretch' || align == 'start'), bottom: rim.bottom && (align == 'stretch' || align == 'end')),
      Kind.column => (top: rim.top && first, bottom: rim.bottom && last),
      _ => noRim,
    });
  }
  @override bool operator ==(Object o) => o is Within && letters == o.letters && doing.length == o.doing.length && doing.containsAll(o.doing) && columns == o.columns && over == o.over && rim == o.rim && heard == o.heard && named == o.named && head == o.head;
  @override int get hashCode => Object.hash(letters, doing.length, over, rim, heard, named, head);
}

/// One block: whether it is there, what can be done with it, how it looks, and where it is among the others. It is drawn anew when it says
/// something else itself, or when something is another way that it goes by.
class BlockView extends StatefulWidget {
  BlockView(this.block, this.within, this.around) : super(key: ObjectKey(block.mark));
  final Block block; final Within within; final Around around;
  @override State<BlockView> createState() => _BlockViewState();
}

class _BlockViewState extends State<BlockView> {
  Block get block => widget.block;
  Around get around => widget.around;
  Stage get stage => widget.around.stage;
  bool _pressed = false, _hovered = false, _focused = false;
  /// What it is lies over the screen. It does not come while somebody is being asked something: that is over everything.
  bool _up = false;

  // ---- what it goes by --------------------------------------------------------------------------
  Set<Listenable> _heard = {}, _hears = {};
  T _goesBy<T>(Listenable what, T value) { if (_hears.add(what) && !_heard.contains(what)) what.addListener(_other); return value; }
  /// A piece did, while it was drawn, which is after this was: it is drawn again when that is another.
  void _reads(String name) { final it = stage.entries.entry(name); if (_hears.add(it)) it.addListener(_other); }
  void _other() {
    if (!mounted) return;
    // (What lies over the screen is drawn elsewhere: it is not for whoever draws the panel to have it drawn too.)
    if (stage.taking && widget.within.over) { WidgetsBinding.instance.addPostFrameCallback((_) { if (mounted) setState(() {}); }); } else { setState(() {}); }
  }
  @override void dispose() { for (final one in _heard) { one.removeListener(_other); } super.dispose(); }

  bool _holds(Condition it, Within within) {
    if (it.unknown) return false;
    final so = switch (it.state) { null => true, Doing.away => around.away, Doing.refused => _goesBy(stage.note, block.inputs.any((name) => stage.refusal(name) != null)), final state => within.doing.contains(state) };
    if (!so || (it.name != null && !_goesBy(stage.entries.entry(it.name!), it.holds(stage.entries.value(it.name!))))) return false;
    return (it.minWidth == null || around.room >= it.minWidth!) && (it.maxWidth == null || around.room <= it.maxWidth!);
  }
  Style _style(Within within) { var holding = 0; for (final (at, (condition, _)) in block.states.indexed) { if (_holds(condition, within)) holding |= 1 << at; } return block.style(holding); }

  // ---- drawing it -------------------------------------------------------------------------------
  @override Widget build(BuildContext context) {
    final was = _heard; _hears = {};
    final drawn = _build(context);
    for (final one in was) { if (!_hears.contains(one)) one.removeListener(_other); }
    _heard = _hears;
    return drawn;
  }
  Widget _build(BuildContext context) {
    final within = widget.within;
    if (block.kind == Kind.unknown || (block.kind == Kind.piece && _goesBy(stage.note, !stage.pieces.containsKey(block.it['name'].text) || stage.gone.contains(block.it['name'].text)))) {
      return block.fallback == null ? _nothing : BlockView(block.fallback!, within, around);
    }
    final there = (block.show == null || _holds(block.show!, within)) && (block.explains == null || _goesBy(stage.note, stage.refusal(block.explains!) != null)) && (block.agreed == null || _goesBy(stage.note, stage.panel?.handed(block.agreed!).agrees != null));
    if (block.kind == Kind.over) {
      _up = there && (_up || !_goesBy(stage.note, stage.asked));
      return Placing(spot: Spot(Style.none, gone: true), child: Over(block, within, around, there: _up));
    }
    if (!there && block.motion == null) return _nothing;

    final presses = !block.press.isNull && block.name == null, holds = !block.hold.isNull, off = presses && block.press['disabled'].isTrue;
    var inner = within;
    final own = {..._states};
    if (own.isNotEmpty || presses || holds) {
      inner = within.and(doing: {
        if (_hovered || within.doing.contains(Doing.hover)) Doing.hover,
        if (own.contains(Doing.focused) ? _focused : within.doing.contains(Doing.focused)) Doing.focused,
        if (presses ? _pressed : within.doing.contains(Doing.pressed)) Doing.pressed,
        if (presses ? off : within.doing.contains(Doing.disabled)) Doing.disabled,
        if (presses ? _goesBy(stage.note, stage.isSending(block.press)) : within.doing.contains(Doing.sending)) Doing.sending,
      });
    }
    final style = _style(inner), letters = within.letters.within(style, stage.theme), spot = Spot(style, sized: block.kind == Kind.path);
    final sticks = block.sticky || within.head;
    final target = _look(style, letters), children = _children(style, letters, inner);
    Widget drawn(Look look) {
      final sized = look.width == style.width && look.height == style.height ? style : Style(Json({...style.all.value as Map, if (look.width != null) 'width': look.width, if (look.height != null) 'height': look.height}));
      Widget it = _box(look, sized, letters, inner, children, presses: presses, holds: holds, off: off);
      // (What goes by under the names of the columns is not to be seen through them.)
      if (within.head && !style.isGround) it = ColoredBox(color: around.word('paper'), child: it);
      return Placing(spot: identical(sized, style) && !sticks ? spot : Spot(sized, sized: spot.sized, above: sticks), child: sticks ? Sticks(within.head ? 0 : style.top ?? 0, child: it) : it);
    }
    if (block.motion == null) return drawn(target);
    return Looks(target, around.motion(block.motion), drawn, there: there);
  }
  static final _nothing = Placing(spot: Spot(Style.none, gone: true), child: const SizedBox.shrink());
  late final _states = {for (final (condition, _) in block.states) if (condition.state == Doing.hover || condition.state == Doing.focused) condition.state};

  Look _look(Style style, Letters letters) => Look(
    opacity: style.opacity, scale: style.scale, rotate: style.rotate, x: style.translateX, y: style.translateY, radius: style.radius, strokeWidth: style.strokeWidth, from: block.it['from'].number ?? 0, to: block.it['to'].number ?? 1,
    background: around.color(style.background), border: around.color(style.borderColor), fill: around.color(style.fill), stroke: around.color(style.stroke), letters: around.color(letters.color), width: style.width, height: style.height);

  /// The block itself: its box, what is in it, and how it looks.
  Widget _box(Look look, Style style, Letters letters, Within within, List<Widget> children, {required bool presses, required bool holds, required bool off}) {
    final radius = BorderRadius.circular(look.radius), keeps = _keeps(style), grounds = _grounds(style);
    final all = switch (block.kind) { Kind.text => [Words(block.it, style, look.letters, letters, around)], Kind.path => [CustomPaint(painter: Line(block.drawing!.path, block.drawing!.box, block.it['fit'].text, look, fills: style.fill != null, strokes: style.stroke != null, cap: style.cap))], _ => children };
    Widget it = Arrange(_rule(style), block.kind == Kind.scroll ? style.bare : style, letters: letters.align, children: all);
    if (keeps && within.rim != noRim) it = Rimmed(within.rim, child: it);
    if (style.isGround) it = CustomPaint(painter: Ground(look, gradient: [for (final one in style.gradient?.$1 ?? const <Tint>[]) around.color(one)], angle: style.gradient?.$2 ?? 180), foregroundPainter: style.borderWidth > 0 ? Ground(_lineOnly(look), line: style.borderWidth) : null, child: it);
    if (style.clips || block.kind == Kind.image || (block.kind == Kind.piece && style.radius > 0)) it = ClipRRect(borderRadius: radius, child: it);
    if (style.shadow case final shadow?) it = CustomPaint(painter: Ground(look, shadow: shadow, shade: around.color(shadow.color)), child: it);
    it = _spoken(it, presses: presses, off: off, within: within);
    if (presses || holds || _states.isNotEmpty) it = _touched(it, look, presses: presses, holds: holds, off: off);
    // Beside what lies over the screen one gets out of it, and not on it.
    if (grounds) it = GestureDetector(onTap: () {}, behavior: HitTestBehavior.opaque, excludeFromSemantics: true, child: it);
    if (block.drag.isNotEmpty) it = Grips(block, style, stage, child: it);
    if (block.follow.isNotEmpty || look.opacity != 1 || look.scale != 1 || look.rotate != 0 || look.x != 0 || look.y != 0 || block.motion != null) it = Moved(look, block.follow, stage, child: it);
    return style.margin == EdgeInsets.zero ? it : Margins(style.margin, child: it);
  }
  static Look _lineOnly(Look it) => Look(opacity: 1, scale: 1, rotate: 0, x: 0, y: 0, radius: it.radius, strokeWidth: 0, from: 0, to: 1, background: const Color(0x00000000), border: it.border, fill: const Color(0x00000000), stroke: const Color(0x00000000), letters: const Color(0x00000000));
  /// Many below each other: only those that are in sight are drawn.
  bool _isLong(Style style) => (block.kind == Kind.grid || (block.kind == Kind.column && style.justifyContent == 'start')) && block.children.length > Many.few;
  bool get _holdsOthers => block.kind == Kind.row || block.kind == Kind.column || block.kind == Kind.layers;
  bool _keeps(Style style) => style.isGround || style.padding != EdgeInsets.zero || !_holdsOthers;
  bool _grounds(Style style) => widget.within.over && ((style.isGround && block.children.isNotEmpty) || !_holdsOthers);

  Rule _rule(Style style) => switch (block.kind) {
    Kind.row => widget.within.columns != null ? InCells(widget.within.columns!, block.id) : const InRow(),
    Kind.column => _isLong(style) ? const Alone(fills: true) : const InColumn(),
    Kind.layers => const InLayers(),
    Kind.grid => _isLong(style) ? const Alone(fills: true) : _grid,
    Kind.path => Alone(wide: block.drawing!.box.width, tall: block.drawing!.box.height),
    Kind.image || Kind.piece || Kind.input || Kind.slider || Kind.scroll || Kind.table => const Alone(fills: true),
    _ => const Alone(),
  };

  InGrid get _grid => InGrid(block.it['columns'].whole, block.it['minColumn'].number);

  /// What is drawn of those in it: the same as before, where nothing is another way for one.
  Map<Object, BlockView> _made = {};
  BlockView _child(Block one, Within within) { final had = _made[one.mark]; return had != null && identical(had.block, one) && had.within == within && had.around == around ? had : BlockView(one, within, around); }
  List<Widget> _children(Style style, Letters letters, Within within) {
    final inner = within.and(letters: letters, columns: (null,), over: within.over && !_grounds(style), rim: _keeps(style) ? noRim : within.rim, heard: within.heard || (_isHeard && !_isNamed), named: block.hasOthers ? block.label.isNotEmpty : within.named && !_isHeard, head: false);
    if (_isLong(style)) {
      final all = block.children;
      return [Many(all, Style(Json({'gap': style.gap, 'alignItems': style.alignItems})), (at) => inner.handing(block.kind, style, all[at], first: at == 0, last: at == all.length - 1), around, grid: block.kind == Kind.grid ? _grid : null)];
    }
    if (_holdsOthers || block.kind == Kind.grid) {
      final columns = widget.within.columns, all = block.children;
      final shown = block.kind == Kind.row && columns != null ? [for (final at in columns.shown) if (at < all.length) (all[at], letters.align.isEmpty ? inner.and(letters: Letters(size: letters.size, weight: letters.weight, family: letters.family, italic: letters.italic, height: letters.height, spacing: letters.spacing, align: columns.align[at], tabular: letters.tabular, color: letters.color)) : inner)]
        : [for (final (at, one) in all.indexed) (one, inner.handing(block.kind, style, one, first: at == 0, last: at == all.length - 1))];
      final made = [for (final (one, own) in shown) _child(one, own)];
      _made = {for (final one in made) one.block.mark: one};
      return made;
    }
    return switch (block.kind) {
      Kind.table => [TableView(block, style, inner, around)],
      Kind.scroll => [Scrolls(block, style, inner, around)],
      Kind.image => [Picture(block.it, stage.media)],
      Kind.input => [Typed(block, letters, around)],
      Kind.switches || Kind.slider || Kind.choice => [Chosen(block, letters, around)],
      Kind.piece => [Asked(child: _filled(Builder(builder: (context) => stage.pieces[block.it['name'].text]!(context, Piece(block, inner, around, _reads)))))],
      _ => const [],
    };
  }

  /// It is drawn again when what it is told is something else.
  Widget _filled(Widget piece) { for (final name in block.told) { _goesBy(stage.entries.entry(name), null); } if (block.slips) _goesBy(stage.note, null); return piece; }

  // ---- what can be done with it ------------------------------------------------------------------
  /// Whoever hears the screen stands at it: at words, at a button, at what has a name, and not at the box around them.
  bool get _isHeard => block.name == null && (block.kind == Kind.text || block.label.isNotEmpty || !block.press.isNull || !block.hold.isNull);
  /// It has a name, and something in it can be pressed or typed: whoever hears the screen is told where they are, and gets at each of these.
  bool get _isNamed => block.label.isNotEmpty && block.press.isNull && block.hold.isNull && block.role != 'image' && block.role != 'none' && block.children.any((it) => it.role != 'none' && it.acts);
  /// What somebody hears who does not see it.
  Widget _spoken(Widget it, {required bool presses, required bool off, required Within within}) {
    if (block.role == 'none' || (within.named && !block.acts)) return ExcludeSemantics(child: it);
    if (block.role == 'image') return Semantics(label: block.label, image: true, excludeSemantics: true, child: it);
    // On a button it is one of its words.
    if (block.role == 'heading' && !presses) return within.heard ? it : MergeSemantics(child: Semantics(header: true, child: it));
    if (presses) {
      // Of one of several it is said as well that it is not the chosen one: an iPhone knows only "selected" for that, as with Flutter's own.
      final one = block.role == 'radio', chosen = _isChosen, others = block.hasOthers;
      final said = Semantics(
        container: others, button: !one, inMutuallyExclusiveGroup: one, checked: one ? chosen : null, selected: one ? (defaultTargetPlatform == TargetPlatform.iOS ? chosen : null) : chosen ? true : null,
        enabled: !off, label: block.label.isEmpty ? null : block.label, excludeSemantics: !others && block.label.isNotEmpty, onTap: off ? null : _press, child: it);
      // What else can be pressed in it is heard by itself, after it.
      return others ? said : MergeSemantics(child: said);
    }
    if (block.label.isEmpty || block.name != null) return it;
    if (_isNamed) return Semantics(container: true, explicitChildNodes: true, label: block.label, child: it);
    return Semantics(label: block.label, button: block.role == 'button' ? true : null, excludeSemantics: block.children.isNotEmpty, child: it);
  }
  /// Told anew when something else is chosen, also where nothing of it looks another way then.
  bool get _isChosen { for (final (name, _) in block.press['put'].entries) { _goesBy(stage.entries.entry(name), null); } return stage.isChosen(block.press); }
  void _press() => stage.does(block.press);
  Widget _touched(Widget it, Look look, {required bool presses, required bool holds, required bool off}) {
    if (presses || holds) {
      it = GestureDetector(
        behavior: HitTestBehavior.opaque, excludeFromSemantics: true,
        onTapDown: off || !presses ? null : (_) => setState(() => _pressed = true), onTapUp: off || !presses ? null : (_) => setState(() => _pressed = false), onTapCancel: off || !presses ? null : () { if (_pressed) setState(() => _pressed = false); },
        onTap: off || !presses ? null : _press, onLongPress: off || !holds ? null : () { if (stage.has(block)) stage.does(block.hold); }, child: it);
      it = FocusableActionDetector(enabled: !off, actions: {ActivateIntent: CallbackAction<ActivateIntent>(onInvoke: (_) => presses ? _press() : null)}, onShowHoverHighlight: (it) => setState(() => _hovered = it), child: it);
    } else if (_states.contains(Doing.hover)) { it = MouseRegion(onEnter: (_) => setState(() => _hovered = true), onExit: (_) => setState(() => _hovered = false), child: it); }
    return _states.contains(Doing.focused) ? Focus(canRequestFocus: false, skipTraversal: true, onFocusChange: (it) => setState(() => _focused = it), child: it) : it;
  }
}

/// How a block looks, on its way from how it looked: it comes and goes too, in as long as its block says.
class Looks extends StatefulWidget {
  const Looks(this.look, this.takes, this.draw, {super.key, required this.there});
  final Look look; final Duration takes; final Widget Function(Look) draw; final bool there;
  @override State<Looks> createState() => _LooksState();
}
class _LooksState extends State<Looks> with TickerProviderStateMixin {
  late final _way = AnimationController(vsync: this, value: 1), _seen = AnimationController(vsync: this, value: widget.there ? 1 : 0);
  late Look _from = widget.look, _to = widget.look;
  Look get _now => Look.lerp(_from, _to, Curves.ease.transform(_way.value));
  @override void didUpdateWidget(Looks was) {
    super.didUpdateWidget(was);
    if (widget.look != _to) { _from = _now; _to = widget.look; if (_seen.value == 0 || widget.takes == Duration.zero) { _way.value = 1; } else { _way..duration = widget.takes..forward(from: 0); } }
    if (widget.there != was.there) { if (widget.takes == Duration.zero) { _seen.value = widget.there ? 1 : 0; } else { _seen..duration = widget.takes..animateTo(widget.there ? 1 : 0, curve: Curves.ease); } }
  }
  @override void dispose() { _way.dispose(); _seen.dispose(); super.dispose(); }
  @override Widget build(BuildContext context) => AnimatedBuilder(animation: Listenable.merge([_way, _seen]), builder: (context, _) {
    if (_seen.value == 0 && !widget.there) return _BlockViewState._nothing;
    final it = _now;
    return widget.draw(_seen.value == 1 ? it : Look(opacity: it.opacity * _seen.value, scale: it.scale, rotate: it.rotate, x: it.x, y: it.y, radius: it.radius, strokeWidth: it.strokeWidth, from: it.from, to: it.to, background: it.background, border: it.border, fill: it.fill, stroke: it.stroke, letters: it.letters, width: it.width, height: it.height));
  });
}

/// Tells how far a finger drags the block. It stands behind what moves the block: the finger is asked for where the block is seen.
class Grips extends StatefulWidget {
  const Grips(this.block, this.style, this.stage, {super.key, required this.child});
  final Block block; final Style style; final Stage stage; final Widget child;
  @override State<Grips> createState() => _GripsState();
}
class _GripsState extends State<Grips> {
  List<Dragged> get _all => widget.block.drag;
  Motion get _motion => widget.stage.motion;
  @override void initState() { super.initState(); _says(); }
  @override void didUpdateWidget(Grips was) { super.didUpdateWidget(was); if (identical(was.block, widget.block)) return; for (final one in was.block.drag) { if (!_all.any((it) => it.name == one.name)) _motion.ends(one.name); } _says(); }
  @override void dispose() { final all = _all, motion = _motion; WidgetsBinding.instance.addPostFrameCallback((_) { for (final one in all) { motion.ends(one.name); } }); super.dispose(); }
  void _says() { final all = _all; WidgetsBinding.instance.addPostFrameCallback((_) { if (mounted) { for (final one in all) { _motion.takesHold(one, () => _unit(one)); } } }); }

  /// How many points one of its number is. Where it goes to the finger, the block's padding is beside the way.
  double _unit(Dragged says) {
    if (!says.ofSize) return 1;
    final box = mounted ? context.findRenderObject() : null; if (box is! RenderBox || !box.hasSize) return 300;
    final padding = widget.style.padding, long = says.across ? box.size.width - (says.jump ? padding.horizontal : 0) : box.size.height - (says.jump ? padding.vertical : 0);
    return long > 0 ? long : 300;
  }
  double _under(Dragged says, Offset finger) => (says.across ? finger.dx - widget.style.padding.left : finger.dy - widget.style.padding.top) / _unit(says);
  var _began = <String, double>{}; Offset _start = Offset.zero; bool _caught = false; Duration _last = Duration.zero;
  final _clock = Stopwatch()..start();

  void _down(DragDownDetails it) { _caught = [for (final one in _all) _motion.stops(one.name)].any((it) => it); }
  void _takes(DragStartDetails it) { _start = it.globalPosition; _began = {for (final one in _all) one.name: _motion.takes(one.name)}; _last = _clock.elapsed; _goes(it.globalPosition, it.localPosition); }
  void _goes(Offset seen, Offset here) { _last = _clock.elapsed; final by = seen - _start; for (final one in _all) { _motion.moves(one, one.jump ? _under(one, here) : (_began[one.name] ?? 0) + (one.across ? by.dx : by.dy) / _unit(one)); } }
  // (A finger that stays where it is says nothing any more: whoever holds still before they let go does not throw it.)
  void _ends(DragEndDetails it) { final still = _clock.elapsed - _last > const Duration(milliseconds: 40), speed = still ? Offset.zero : it.velocity.pixelsPerSecond; for (final one in _all) { _motion.letsGo(one, speed: (one.across ? speed.dx : speed.dy) / 1000 / _unit(one)); } }
  void _cancels() { if (_caught) { for (final one in _all) { _motion.letsGo(one); } } }
  void _tapped(TapUpDetails it) { for (final one in _all) { if (one.jump) _motion.letsGo(one, at: one.within(_under(one, it.localPosition))); } }

  @override Widget build(BuildContext context) {
    final x = _all.any((it) => it.across), y = _all.any((it) => !it.across), both = x && y;
    void moves(DragUpdateDetails it) => _goes(it.globalPosition, it.localPosition);
    final stops = {for (final one in _all) for (final stop in one.stops) if (stop.label.isNotEmpty) CustomSemanticsAction(label: stop.label): () => _motion.chosen(one, stop)};
    return Semantics(
      customSemanticsActions: stops.isEmpty || stops.length > 6 ? null : stops,
      child: GestureDetector(
        behavior: HitTestBehavior.opaque, excludeFromSemantics: true, dragStartBehavior: DragStartBehavior.start, onTapUp: _all.any((it) => it.jump) ? _tapped : null,
        onHorizontalDragDown: x && !both ? _down : null, onHorizontalDragStart: x && !both ? _takes : null, onHorizontalDragUpdate: x && !both ? moves : null, onHorizontalDragEnd: x && !both ? _ends : null, onHorizontalDragCancel: x && !both ? _cancels : null,
        onVerticalDragDown: y && !both ? _down : null, onVerticalDragStart: y && !both ? _takes : null, onVerticalDragUpdate: y && !both ? moves : null, onVerticalDragEnd: y && !both ? _ends : null, onVerticalDragCancel: y && !both ? _cancels : null,
        onPanDown: both ? _down : null, onPanStart: both ? _takes : null, onPanUpdate: both ? moves : null, onPanEnd: both ? _ends : null, onPanCancel: both ? _cancels : null,
        child: widget.child),
    );
  }
}

/// What the device keeps for itself at an edge of the screen, the keyboard too: it is painted by whoever reaches it, and stays empty otherwise.
class Rimmed extends StatelessWidget {
  const Rimmed(this.rim, {super.key, required this.child});
  final Rim rim; final Widget child;
  @override Widget build(BuildContext context) {
    final keeps = MediaQuery.viewPaddingOf(context), keys = MediaQuery.viewInsetsOf(context).bottom;
    return Padding(padding: EdgeInsets.only(top: rim.top ? keeps.top : 0, bottom: rim.bottom ? (keys > keeps.bottom ? keys : keeps.bottom) : 0), child: child);
  }
}

/// (What can be typed in or chosen from comes from Material, which wants one of these around it.)
Widget onNothing(Widget child) => Material(type: MaterialType.transparency, child: child);
