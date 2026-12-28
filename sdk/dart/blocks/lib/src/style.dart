import 'dart:math';
import 'dart:ui' show PathMetric;

import 'package:appd/appd.dart' show Json, same;
import 'package:flutter/foundation.dart';
import 'package:flutter/rendering.dart';

// The part of CSS that a component may use, with the meaning it has there.

/// A colour as it was said: "#1b3a4b", with how much of it is seen ("#1b3a4b80"), a word of the theme, or one of these for light and one for
/// dark, "light-dark(#f6f3ec, #23211c)".
@immutable
final class Tint {
  const Tint._(this._light, this._dark);
  final (Color?, String) _light, _dark;

  /// Nothing is painted where nobody knows the word.
  Color color(Theme theme, bool dark) { final (it, word) = dark ? _dark : _light; return it ?? theme.color(word, dark) ?? const Color(0x00000000); }
  /// The colour itself, for a theme, whose words do not go by other words.
  Color? plain(bool dark) => (dark ? _dark : _light).$1;

  static Tint? of(Json said) {
    final text = said.word;
    if (text == null) return null;
    if (!text.startsWith('light-dark(') || !text.endsWith(')')) { final it = _one(text); return it == null ? null : Tint._(it, it); }
    final both = [for (final one in text.substring(11, text.length - 1).split(',')) _one(one.trim())];
    return switch (both) { [final light?, final dark?] => Tint._(light, dark), _ => null };
  }
  static (Color?, String)? _one(String text) {
    if (text == 'transparent') return (const Color(0x00000000), '');
    if (!text.startsWith('#')) return RegExp(r'^[A-Za-z]+$').hasMatch(text) ? (null, text) : null;
    var digits = text.substring(1);
    if (digits.length == 3) digits = digits.split('').map((it) => '$it$it').join();
    if (digits.length == 6) digits += 'ff';
    final all = digits.length == 8 ? int.tryParse(digits, radix: 16) : null;
    // Flutter has the part that is seen in front.
    return all == null ? null : (Color((all >> 8) | ((all & 0xff) << 24)), '');
  }
  @override bool operator ==(Object other) => other is Tint && other._light == _light && other._dark == _dark;
  @override int get hashCode => Object.hash(_light, _dark);
}

/// The application's words for colours and for letters: `{ "ink": "#111111", "paper": "light-dark(#ffffff, #141412)", "textStyle": { "title":
/// { "fontFamily": "serif", "fontSize": 26 } } }`, as a shell's configuration has them under `theme`, with its `accent` beside. What it does
/// not say is as it always is.
@immutable
final class Theme {
  Theme([this._said = const Json(null), this._accent = '']) {
    _colors = {for (final (word, one) in [..._usual.entries, if (_accent.isNotEmpty) ('accent', Json(_accent)), ..._said.entries]) if (Tint.of(one) case final it?) word: it};
    final own = _said['textStyle'];
    letters = {for (final word in {..._sizes.keys, for (final (word, _) in own.entries) word}) word: Style(Json({...?_sizes[word], ...?(own[word].value as Map?)}))};
  }
  final Json _said;
  final String _accent;
  late final Map<String, Tint> _colors;
  late final Map<String, Style> letters;

  /// The colour it has for a word, none where it has none. `onAccent` is for letters on the accent, and follows from it where the
  /// application says nothing: black or white, whichever is read better there.
  Color? color(String word, bool dark) {
    final it = _colors[word]?.plain(dark), accent = word == 'onAccent' && it == null ? _colors['accent']?.plain(dark) : null;
    return it ?? (accent == null ? null : accent.computeLuminance() > 0.179 ? const Color(0xff000000) : const Color(0xffffffff));
  }

  @override bool operator ==(Object other) => other is Theme && _accent == other._accent && same(_said.value, other._said.value);
  @override int get hashCode => _accent.hashCode;

  static const _usual = Json({
    'ink': 'light-dark(#111111, #f4f3f0)', 'soft': 'light-dark(#6a6a6a, #a3a09a)', 'paper': 'light-dark(#ffffff, #141412)',
    'line': 'light-dark(#e8e6e3, #34322d)', 'accent': 'light-dark(#1d4ed8, #7ea2ff)', 'danger': 'light-dark(#c6362c, #ff8a80)',
  });
  /// The sizes of the device's own letters, and as heavy as everywhere.
  static final _sizes = defaultTargetPlatform == TargetPlatform.iOS
    ? {'largeTitle': _size(34, 700), 'title': _size(28, 700), 'headline': _size(17, 600), 'body': _size(17, 400), 'caption': _size(12, 400)}
    : {'largeTitle': _size(32, 700), 'title': _size(24, 700), 'headline': _size(16, 600), 'body': _size(16, 400), 'caption': _size(12, 400)};
  static Map<String, Object?> _size(int size, int weight) => {'fontSize': size, 'fontWeight': weight};
}

/// How letters look. What a block does not say is as in the block around it, as in CSS.
@immutable
final class Letters {
  Letters({double? size, this.weight = 400, this.family = '', this.italic = false, this.height, this.spacing = 0, this.align = '', this.tabular = false, Tint? color})
    : size = size ?? 16, color = color ?? Tint.of(const Json('ink'))!;
  final double size, spacing; final int weight; final String family, align; final bool italic, tabular; final double? height; final Tint color;

  /// `textStyle` is what the theme has under that word, and what is said beside it counts more.
  Letters within(Style style, Theme theme) {
    final word = theme.letters[style.textStyle], it = word == null ? this : within(word, theme);
    return Letters(
      size: style.fontSize ?? it.size, weight: style.fontWeight?.round() ?? it.weight, family: style.fontFamily ?? it.family, italic: style.italic ?? it.italic, height: style.lineHeight ?? it.height,
      spacing: style.letterSpacing ?? it.spacing, align: style.textAlign ?? it.align, tabular: style.tabular || it.tabular, color: style.color ?? it.color,
    );
  }

  TextStyle style(Color color, {TextDecoration? decoration, Color? ground}) {
    final apple = defaultTargetPlatform == TargetPlatform.iOS;
    // (Nothing comes from the app's own look: Material has its letters wider apart, and its lines taller.)
    return TextStyle(
      inherit: false, color: color, fontSize: size, fontWeight: FontWeight.values[(weight / 100).round().clamp(1, 9) - 1], fontStyle: italic ? FontStyle.italic : FontStyle.normal, letterSpacing: spacing + (apple && !const {'serif', 'mono', 'monospace'}.contains(family) ? _apart(size) : 0),
      fontFamily: switch (family) {
        'serif' => apple ? '.AppleSystemUIFontSerif' : 'serif',
        'mono' || 'monospace' => apple ? 'Menlo' : 'monospace',
        _ => apple ? (size < 20 ? 'CupertinoSystemText' : 'CupertinoSystemDisplay') : 'Roboto',
      },
      // Half of what is between two lines is over the first and under the last, as in CSS.
      height: height, leadingDistribution: TextLeadingDistribution.even, fontFeatures: tabular ? const [FontFeature.tabularFigures()] : null,
      decoration: decoration ?? TextDecoration.none, decorationColor: color, backgroundColor: ground, textBaseline: TextBaseline.alphabetic,
    );
  }
  /// On an iPhone the system's letters stand closer or further apart by their size, and Flutter leaves that to whoever draws them. By how much
  /// is from the same words beside each other, drawn by SwiftUI and by Flutter 3.38 on iOS 27.2 (its small letters below 20, its large ones above).
  static double _apart(double size) {
    const small = [0.23, 0.18, 0.13, 0.06, 0.0, -0.07, -0.13, -0.24, -0.29, -0.34], large = [0.62, 0.59, 0.56, 0.56, 0.57, 0.6, 0.63, 0.65, 0.69];
    final all = size < 20 ? small : large, at = (size - (size < 20 ? 10 : 20)).clamp(0, all.length - 1), low = at.floor(), next = min(low + 1, all.length - 1);
    return all[low] + (all[next] - all[low]) * (at - low);
  }
  TextAlign get textAlign => switch (align) { 'center' => TextAlign.center, 'end' => TextAlign.end, _ => TextAlign.start };

  @override bool operator ==(Object o) => o is Letters && size == o.size && weight == o.weight && family == o.family && italic == o.italic && height == o.height && spacing == o.spacing && align == o.align && tabular == o.tabular && color == o.color;
  @override int get hashCode => Object.hash(size, weight, family, italic, height, spacing, align, tabular, color);
}

final class Shade { const Shade(this.x, this.y, this.blur, this.color); final double x, y, blur; final Tint color; }

/// What a block says of how it looks, read once.
final class Style {
  Style(this.all);
  factory Style.of(Json said) => said.isObject ? Style(said) : none;
  static final none = Style(const Json({}));
  final Json all;

  double? _number(String name) => all[name].number;
  /// The narrower word wins: `paddingLeft` over `paddingX` over `padding`.
  EdgeInsets _edges(String name) {
    final it = _number(name) ?? 0, x = _number('${name}X') ?? it, y = _number('${name}Y') ?? it;
    return EdgeInsets.fromLTRB(_number('${name}Left') ?? x, _number('${name}Top') ?? y, _number('${name}Right') ?? x, _number('${name}Bottom') ?? y);
  }

  // The box.
  late final width = _number('width'), height = _number('height');
  /// How much of what it stands in, where that is what its width says: 0.8 for "80%".
  late final double? share = switch (RegExp(r'^(\d{1,3})%$').firstMatch(all['width'].word ?? '')) { final it? when it[1] != '0' && int.parse(it[1]!) <= 100 => int.parse(it[1]!) / 100, _ => null };
  late final minWidth = _number('minWidth'), maxWidth = _number('maxWidth'), minHeight = _number('minHeight'), maxHeight = _number('maxHeight');
  late final flex = _number('flex'), aspectRatio = _number('aspectRatio');
  late final padding = _edges('padding'), margin = _edges('margin');
  late final left = _number('left'), top = _number('top'), right = _number('right'), bottom = _number('bottom');
  late final gap = _number('gap') ?? 0;
  late final alignItems = all['alignItems'].word ?? 'stretch', justifyContent = all['justifyContent'].word ?? 'start';
  /// Where it is a row of a table: a cell stands in the middle, as in a browser.
  late final alignCells = all['alignItems'].word ?? 'center';
  late final alignSelf = all['alignSelf'].word, justifySelf = all['justifySelf'].word;
  late final wraps = all['flexWrap'].word == 'wrap';
  /// It is somewhere by itself, and nothing around it is larger for it.
  late final free = left != null || top != null || right != null || bottom != null;
  /// Nothing says how high it is, so it is as high as what is in it, and has nothing to scroll by itself.
  bool get isAsHighAsItsContent => height == null && maxHeight == null && flex == null && (top == null || bottom == null);

  // How it looks.
  late final clips = all['overflow'].word == 'hidden';
  late final background = Tint.of(all['background']), borderColor = Tint.of(all['borderColor']);
  late final (List<Tint>, double)? gradient = all['gradient'].isNull ? null : ([for (final one in all['gradient']['colors'].list) ?Tint.of(one)], all['gradient']['angle'].number ?? 180);
  late final borderWidth = _number('borderWidth') ?? 0, radius = _number('borderRadius') ?? 0;
  late final Shade? shadow = all['boxShadow'].isNull ? null : Shade(all['boxShadow']['x'].number ?? 0, all['boxShadow']['y'].number ?? 0, all['boxShadow']['blur'].number ?? 0, Tint.of(all['boxShadow']['color']) ?? Tint.of(const Json('#00000033'))!);
  late final opacity = _number('opacity') ?? 1, rotate = _number('rotate') ?? 0, scale = _number('scale') ?? 1;
  late final translateX = _number('translateX') ?? 0, translateY = _number('translateY') ?? 0, zIndex = _number('zIndex') ?? 0;

  // The letters in it, and what a path is filled and drawn with.
  late final color = Tint.of(all['color']), fill = Tint.of(all['fill']), stroke = Tint.of(all['stroke']);
  late final fontFamily = all['fontFamily'].word, textAlign = all['textAlign'].word, textStyle = all['textStyle'].word;
  late final fontSize = _number('fontSize'), fontWeight = _number('fontWeight'), lineHeight = _number('lineHeight'), letterSpacing = _number('letterSpacing');
  late final bool? italic = all['fontStyle'].isNull ? null : all['fontStyle'].word == 'italic';
  late final tabular = all['fontVariantNumeric'].word == 'tabular-nums';
  late final TextDecoration? decoration = switch (all['textDecoration'].word) { 'underline' => TextDecoration.underline, 'line-through' => TextDecoration.lineThrough, _ => null };
  late final strokeWidth = _number('strokeWidth') ?? 1;
  late final cap = switch (all['strokeLinecap'].word) { 'round' => StrokeCap.round, 'square' => StrokeCap.square, _ => StrokeCap.butt };

  /// It is painted, and seen as something by itself.
  bool get isGround => background != null || gradient != null || borderWidth > 0;
  /// The box of what scrolls, and what is in that: its padding moves with it.
  late final bare = _only((name) => !name.startsWith('padding')), inside = _only((name) => name.startsWith('padding') || name == 'gap' || name == 'alignItems');
  Style _only(bool Function(String) which) => Style(Json({for (final (name, it) in all.entries) if (which(name)) name: it.value}));

  @override bool operator ==(Object other) => identical(this, other) || other is Style && same(all.value, other.all.value);
  @override int get hashCode => (all.value as Map).length;
}

/// How a block looks now, on its way from how it looked.
@immutable
final class Look {
  const Look({required this.opacity, required this.scale, required this.rotate, required this.x, required this.y, required this.radius, required this.strokeWidth, required this.from, required this.to, required this.background, required this.border, required this.fill, required this.stroke, required this.letters, this.width, this.height});
  final double opacity, scale, rotate, x, y, radius, strokeWidth, from, to; final Color background, border, fill, stroke, letters; final double? width, height;

  static Look lerp(Look a, Look b, double t) {
    if (t >= 1) return b;
    double n(double a, double b) => a + (b - a) * t;
    Color c(Color a, Color b) => Color.lerp(a, b, t)!;
    double? size(double? a, double? b) => a == null || b == null ? b : n(a, b);
    return Look(opacity: n(a.opacity, b.opacity), scale: n(a.scale, b.scale), rotate: n(a.rotate, b.rotate), x: n(a.x, b.x), y: n(a.y, b.y), radius: n(a.radius, b.radius), strokeWidth: n(a.strokeWidth, b.strokeWidth), from: n(a.from, b.from), to: n(a.to, b.to),
      background: c(a.background, b.background), border: c(a.border, b.border), fill: c(a.fill, b.fill), stroke: c(a.stroke, b.stroke), letters: c(a.letters, b.letters), width: size(a.width, b.width), height: size(a.height, b.height));
  }
  List<Object?> get _all => [opacity, scale, rotate, x, y, radius, strokeWidth, from, to, background, border, fill, stroke, letters, width, height];
  @override bool operator ==(Object other) => other is Look && listEquals(_all, other._all);
  @override int get hashCode => Object.hashAll(_all);
}

/// Its colour, its line, and its shadow: around it and never in it, also where it has no ground of its own that would hide it.
final class Ground extends CustomPainter {
  const Ground(this.look, {this.gradient = const [], this.angle = 180, this.line = 0, this.shadow, this.shade});
  final Look look; final List<Color> gradient; final double angle, line; final Shade? shadow; final Color? shade;

  @override void paint(Canvas canvas, Size size) {
    final box = Offset.zero & size, round = Radius.circular(min(look.radius, size.shortestSide / 2)), shape = RRect.fromRectAndRadius(box, round);
    if (shadow case final it?) {
      canvas.save();
      if (look.background.a < 1) canvas.clipPath(Path.combine(PathOperation.difference, Path()..addRect(box.inflate(it.blur * 3 + it.x.abs() + it.y.abs())), Path()..addRRect(shape)));
      canvas.drawRRect(shape.shift(Offset(it.x, it.y)), Paint()..color = shade!..maskFilter = it.blur > 0 ? MaskFilter.blur(BlurStyle.normal, it.blur / 2) : null);
      canvas.restore();
      return;
    }
    if (look.background.a > 0) canvas.drawRRect(shape, Paint()..color = look.background);
    if (gradient.length > 1) {
      // From one colour to the next, as CSS has it: 0 is upwards, 90 to the right, and the first and the last colour are just in the corners.
      final turn = angle * pi / 180, x = sin(turn), y = -cos(turn), half = ((size.width * x).abs() + (size.height * y).abs()) / 2, by = Offset(x * half, y * half);
      canvas.drawRRect(shape, Paint()..shader = LinearGradient(colors: gradient, begin: _at(-by, size), end: _at(by, size)).createShader(box));
    }
    if (line > 0) canvas.drawRRect(RRect.fromRectAndRadius(box.deflate(line / 2), Radius.circular(max(0, round.x - line / 2))), Paint()..color = look.border..style = PaintingStyle.stroke..strokeWidth = line);
  }
  static Alignment _at(Offset by, Size size) => Alignment(size.width == 0 ? 0 : by.dx / (size.width / 2), size.height == 0 ? 0 : by.dy / (size.height / 2));
  @override bool shouldRepaint(Ground old) => old.look != look || old.angle != angle || old.line != line || !listEquals(old.gradient, gradient) || !identical(old.shadow, shadow) || old.shade != shade;
}

/// The line of a `path` in its box: whole and in the middle, over all of it, or drawn out to fill it. Its box is a window, as in SVG.
final class Line extends CustomPainter {
  const Line(this.path, this.box, this.fit, this.look, {required this.fills, required this.strokes, required this.cap});
  final Path path; final Rect box; final String fit; final Look look; final bool fills, strokes; final StrokeCap cap;

  @override void paint(Canvas canvas, Size size) {
    if (box.isEmpty) return;
    final x = size.width / box.width, y = size.height / box.height, even = fit == 'cover' ? max(x, y) : min(x, y); final (sx, sy) = fit == 'fill' ? (x, y) : (even, even);
    canvas..save()..clipRect(Offset.zero & size);
    final there = Matrix4.translationValues(size.width / 2 - box.center.dx * sx, size.height / 2 - box.center.dy * sy, 0)..scaleByDouble(sx, sy, 1, 1);
    final drawn = _part().transform(there.storage);
    if (fills) canvas.drawPath(drawn, Paint()..color = look.fill);
    if (strokes) canvas.drawPath(drawn, Paint()..color = look.stroke..style = PaintingStyle.stroke..strokeWidth = look.strokeWidth * even..strokeCap = cap);
    canvas.restore();
  }
  /// Only the part of it from here to there.
  Path _part() {
    if (look.from <= 0 && look.to >= 1) return path;
    final all = path.computeMetrics().toList(), long = all.fold(0.0, (sum, PathMetric it) => sum + it.length), part = Path(); var gone = 0.0;
    for (final one in all) { final from = max(0.0, look.from * long - gone), to = min(one.length, look.to * long - gone); if (to > from) part.addPath(one.extractPath(from, to), Offset.zero); gone += one.length; }
    return part;
  }
  @override bool shouldRepaint(Line old) => !identical(old.path, path) || old.look != look || old.fit != fit || old.box != box || old.fills != fills || old.strokes != strokes || old.cap != cap;
}
