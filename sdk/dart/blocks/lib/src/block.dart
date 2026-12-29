import 'dart:ui';

import 'package:appd/appd.dart' show Json, same;
import 'package:path_parsing/path_parsing.dart';

import 'follow.dart';
import 'style.dart';

enum Kind {
  row, column, layers, grid, scroll, table,
  /// It lies over the whole screen.
  over,
  text, image, path, input, switches('switch'), slider, choice,
  /// An app's own piece, by its name.
  piece,
  /// A block that was invented after this app was built.
  unknown('');
  const Kind([this._word]);
  final String? _word;
  String get word => _word ?? name;
  /// Where it says what is in it.
  String get holds => this == table ? 'rows' : 'children';
  /// Something is typed or chosen in it.
  bool get takes => this == input || this == switches || this == slider || this == choice;
  static final _words = {for (final it in values) if (it != unknown) it.word: it};
  static Kind? of(String word) => _words[word];
}

/// One that leads to a screen that is not there says nothing: that is no press.
Json does(Json said) => said['path'].isNull && said['put'].isNull && said['to'].place == null ? const Json(null) : said;

/// One block as its component said it, and those in it, read once. It is the same object as before where nothing in it is another, however
/// often a component says it again, and then nothing of it is drawn anew.
final class Block {
  Block._(this.json, this.id, Block? was) : mark = was?.mark ?? Object() {
    kind = [for (final (word, said) in json.entries) if (!said.isNull) ?Kind.of(word)].firstOrNull ?? Kind.unknown;
    it = json[kind.word];
    _before = was?._made ?? was?._before ?? const [];
    fallback = json['fallback'].isNull ? null : of(json['fallback'], 'fallback', was?.fallback);
    drawing = kind != Kind.path ? null : was?.drawing != null && identical(was!.it.value, it.value) ? was.drawing : Drawing(it);
  }
  final Json json; final String id;
  /// The same for as long as it is there, however often its component says something else of it.
  final Object mark;
  late final Kind kind;
  /// What is said under its name.
  late final Json it;
  late List<Block> _before;
  List<Block>? _made;
  /// Read when somebody asks for them.
  List<Block> get children => _made ??= all(it[kind.holds].list, _before);
  /// What is drawn where the app has nothing for it.
  late final Block? fallback;
  late final Drawing? drawing;
  /// How it looks while something is so. What is pressed looks pressed at once, also where its component says nothing of that: it is fainter until there is an
  /// answer. (Not where each press counts: nobody waits for the last one there.)
  late final states = () {
    final all = [for (final one in json['states'].list.take(30)) (Condition(one), one['style'])], press = json['press'];
    final sends = !press['path'].isNull && !press['each'].isTrue && json['style']['opacity'].number == null && !all.any((one) => one.$1.state == Doing.sending);
    return sends ? [_sent, ...all] : all;
  }();
  static final _sent = (Condition(const Json({'state': 'sending'})), const Json({'opacity': 0.6}));
  late final Condition? show = json['show'].isNull ? null : Condition(json['show']);
  late final press = does(json['press']), hold = does(json['hold']);
  /// What of it goes by a number on the screen, and which numbers say how far somebody dragged it.
  late final follow = Follower.all(json['follow']);
  late final drag = Dragged.all(json['drag']);
  /// What is done when something happens in a piece, by what the piece calls it.
  late final on = {if (kind == Kind.piece) for (final (name, said) in json['on'].entries) if (!does(said).isNull) name: does(said)};
  /// How long it takes until a change of it is there, in milliseconds.
  late final int? motion = json['transition'].whole;
  /// What a button is called stands beside the block, or with what it does.
  late final label = [json['label'], press['name'], press['label']].map((it) => it.text).firstWhere((it) => it.isNotEmpty, orElse: () => '');
  late final role = json['role'].text;
  /// It stays at the upper edge of what is scrolled while what it is in is in sight.
  late final sticky = json['sticky'].isTrue;
  /// What is typed or chosen in it is called that.
  late final String? name = kind.takes ? it['name'].text : null;
  /// It says why what is in that input was refused, and is not there as long as nothing is to be said.
  late final String? explains = kind == Kind.text ? it[r'$refusal'].word : null;
  /// It says the sentence that somebody said yes to on their own device, and is not there while this one does not know it.
  late final String? agreed = kind == Kind.text ? it[r'$agreed'].word : null;
  /// The names whose values a piece is told, and whether it is told something of what was handed over.
  late final told = {if (kind == Kind.piece) for (final (_, one) in it['says'].entries) ?one[r'$value'].word};
  late final slips = kind == Kind.piece && it['says'].entries.any((one) => !one.$2[r'$slip'].isNull);
  /// Whether somebody can do something with it, or in it: they have to get at that by itself.
  late final bool acts = !press.isNull || !hold.isNull || kind.takes || drag.isNotEmpty || kind == Kind.piece || children.any((it) => it.role != 'none' && it.acts) || (fallback?.acts ?? false);
  /// It is a button, and in it are others, or something to type in.
  late final bool hasOthers = !press.isNull && name == null && children.any((it) => it.role != 'none' && it.acts);
  /// The inputs that are in it.
  late final Set<String> inputs = {?name, for (final one in children) ...one.inputs};
  /// Whether that one is it, or in it, however deep.
  bool has(Object mark) => identical(this.mark, mark) || children.any((it) => it.has(mark)) || (fallback?.has(mark) ?? false);

  final _styles = <int, Style>{};
  /// Its style while these of its states hold, one bit for each. Later ones win.
  Style style(int holding) => _styles[holding] ??= holding == 0 ? Style.of(json['style']) : Style(Json({...?(json['style'].value as Map?), for (final (at, (_, said)) in states.indexed) if (holding & (1 << at) != 0) ...?(said.value as Map?)}));

  /// `was`: what was in its place before.
  static Block of(Json json, String id, Block? was) => was != null && was.id == id && (identical(was.json.value, json.value) || same(was.json.value, json.value)) ? was : Block._(json, id, was?.id == id ? was : null);
  static List<Block> all(List<Json> list, List<Block> was) {
    final before = {for (final one in was) one.id: one}, taken = <String>{};
    return [for (final (at, one) in list.indexed) () { final key = one['key'].text, id = key.isEmpty || !taken.add(key) ? '#$at' : key; return of(one, id, before[id]); }()];
  }
}

/// How a block is doing, for its `states`.
enum Doing { pressed, hover, focused, disabled, sending, refused, away }

/// What must be so for something to be there, or to look as it says: how a block is doing, what a value on the screen is, how much room the
/// panel has. Where several are said, all of them.
final class Condition {
  Condition(Json said)
    : state = Doing.values.asNameMap()[said['state'].text], name = said[r'$value'].word, equals = said['equals'].isNull ? null : said['equals'], atLeast = said['atLeast'].number, below = said['below'].number,
      minWidth = said['minWidth'].number, maxWidth = said['maxWidth'].number {
    final words = {for (final (word, it) in said.entries) if (!it.isNull) word};
    unknown = words.any((it) => !_words.contains(it)) || (state == null && words.contains('state')) || (state == null && name == null && minWidth == null && maxWidth == null);
  }
  final Doing? state; final String? name; final Json? equals; final double? atLeast, below, minWidth, maxWidth;
  /// It says something that this app does not know, or nothing: it never holds.
  late final bool unknown;
  static const _words = {'state', r'$value', 'equals', 'atLeast', 'below', 'minWidth', 'maxWidth', 'style'};

  /// All that is said of these. Compared with nothing, it is not so.
  bool holds(Object? value) {
    final number = value is num ? value.toDouble() : null;
    if (equals == null && atLeast == null && below == null) return false;
    return (equals == null || same(value, equals!.value)) && (atLeast == null || (number ?? double.negativeInfinity) >= atLeast!) && (below == null || (number ?? double.infinity) < below!);
  }
}

/// The line of a `path`, as SVG writes it. What cannot be read is not drawn.
final class Drawing {
  Drawing(Json said) {
    try { writeSvgPathDataToPath(said['d'].text, _Pen(path)); } catch (_) { path.reset(); }
    final it = [for (final one in said['viewBox'].list) ?one.number];
    box = it.length == 4 ? Rect.fromLTWH(it[0], it[1], it[2], it[3]) : path.getBounds();
  }
  final path = Path();
  late final Rect box;
}
class _Pen extends PathProxy {
  _Pen(this.path);
  final Path path;
  @override void close() => path.close();
  @override void cubicTo(double x1, double y1, double x2, double y2, double x3, double y3) => path.cubicTo(x1, y1, x2, y2, x3, y3);
  @override void lineTo(double x, double y) => path.lineTo(x, y);
  @override void moveTo(double x, double y) => path.moveTo(x, y);
}
