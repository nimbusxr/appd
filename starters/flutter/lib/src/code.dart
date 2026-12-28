import 'dart:convert';
import 'dart:math';

import 'package:appd_blocks/appd_blocks.dart' show Piece;
import 'package:flutter/widgets.dart';

/// The piece `code`: it holds up a text as a QR code, for another device's camera (`sdk/pieces.md`).
///
///     pieces: {'code': (_, piece) => QRCode(piece)}
///
/// `text` is what is held up, and `below` a block that stands under it. While there is no text nothing is drawn, neither the one nor the other.
/// A text that is more than a QR code can carry cannot be here: the block's `fallback` is drawn.
class QRCode extends StatefulWidget {
  const QRCode(this.piece, {super.key});
  final Piece piece;
  @override State<QRCode> createState() => _QRCodeState();
}
class _QRCodeState extends State<QRCode> {
  String _text = ''; List<String> _rows = const [];
  @override Widget build(BuildContext context) {
    final piece = widget.piece, says = piece.says, text = says['text'].text;
    if (text != _text) { _text = text; _rows = text.isEmpty ? const [] : qr(text, low: true); if (text.isNotEmpty && _rows.isEmpty) WidgetsBinding.instance.addPostFrameCallback((_) => piece.cannot()); }
    if (_rows.isEmpty) return const SizedBox.shrink();
    return Column(mainAxisSize: MainAxisSize.min, crossAxisAlignment: CrossAxisAlignment.stretch, spacing: 10, children: [
      // Dark on white whatever the screen is, with the white edge that a camera needs.
      AspectRatio(aspectRatio: 1, child: CustomPaint(painter: _Squares(_rows))),
      if (!says['below'].isNull) piece.draw(says['below']),
    ]);
  }
}
class _Squares extends CustomPainter {
  const _Squares(this.rows);
  final List<String> rows;
  @override void paint(Canvas canvas, Size size) {
    final cell = size.width / (rows.length + 8), dark = Paint()..color = const Color(0xff000000)..isAntiAlias = false;
    canvas.drawRRect(RRect.fromRectAndRadius(Offset.zero & size, const Radius.circular(12)), Paint()..color = const Color(0xffffffff));
    for (final (y, row) in rows.indexed) {
      // (What is dark side by side is drawn in one, so that no line shows in between.)
      for (final run in RegExp('1+').allMatches(row)) { canvas.drawRect(Rect.fromLTRB((run.start + 4) * cell, (y + 4) * cell, (run.end + 4) * cell, (y + 5) * cell), dark); }
    }
  }
  @override bool shouldRepaint(_Squares was) => !identical(was.rows, rows);
}

// The squares of a QR code of some text (ISO/IEC 18004), as `../web/src/qr.ts` makes them: its structure follows Project Nayuki's QR Code generator
// (MIT), whose tables these are.
const _medium = (level: 0, perBlock: [10, 16, 26, 18, 24, 16, 18, 22, 22, 26, 30, 22, 22, 24, 24, 28, 28, 26, 26, 26, 26, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28], blocks: [1, 1, 1, 2, 2, 4, 4, 4, 5, 5, 5, 8, 9, 9, 10, 10, 11, 13, 14, 16, 17, 17, 18, 20, 21, 23, 25, 26, 28, 29, 31, 33, 35, 37, 38, 40, 43, 45, 47, 49]);
const _low = (level: 1, perBlock: [7, 10, 15, 20, 26, 18, 20, 24, 30, 18, 20, 24, 26, 30, 22, 24, 28, 30, 28, 28, 28, 28, 30, 30, 26, 28, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30], blocks: [1, 1, 1, 1, 1, 2, 2, 2, 2, 4, 4, 4, 4, 4, 6, 6, 6, 6, 7, 8, 8, 9, 9, 10, 12, 12, 12, 13, 14, 15, 16, 17, 18, 19, 19, 20, 21, 22, 24, 25]);
/// The letters of which two go into eleven bits.
const _close = r'0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ $%*+-./:';
final _masks = <bool Function(int x, int y)>[
  (x, y) => (x + y).isEven, (_, y) => y.isEven, (x, _) => x % 3 == 0, (x, y) => (x + y) % 3 == 0,
  (x, y) => (x ~/ 3 + y ~/ 2).isEven, (x, y) => x * y % 2 + x * y % 3 == 0, (x, y) => (x * y % 2 + x * y % 3).isEven, (x, y) => ((x + y) % 2 + x * y % 3).isEven,
];

int _times(int x, int y) { var z = 0; for (var i = 7; i >= 0; i--) { z = (z << 1) ^ ((z >> 7) * 0x11d); z ^= ((y >> i) & 1) * x; } return z; }
List<int> _correction(List<int> data, int degree) {
  final divisor = List.filled(degree, 0)..[degree - 1] = 1;
  for (var i = 0, root = 1; i < degree; i++, root = _times(root, 2)) { for (var j = 0; j < degree; j++) { divisor[j] = _times(divisor[j], root) ^ (j + 1 < degree ? divisor[j + 1] : 0); } }
  final rest = List.filled(degree, 0, growable: true);
  for (final b in data) { final factor = b ^ rest.removeAt(0); rest.add(0); for (var i = 0; i < degree; i++) { rest[i] ^= _times(divisor[i], factor); } }
  return rest;
}
/// How many squares carry data, in one of this version's size.
int _room(int version) {
  var all = (16 * version + 128) * version + 64;
  if (version >= 2) { final n = version ~/ 7 + 2; all -= (25 * n - 10) * n - 55; if (version >= 7) all -= 36; }
  return all;
}

/// The rows of a QR code of [text], "1" where one is dark; none, if it is more than one can hold. [low]: with the least correction, for a long text
/// on a screen.
List<String> qr(String text, {bool low = false}) {
  final (:level, :perBlock, blocks: many) = low ? _low : _medium;
  final close = text.isNotEmpty && text.split('').every(_close.contains);
  final said = close ? [for (final letter in text.split('')) _close.indexOf(letter)] : utf8.encode(text), long = close ? said.length ~/ 2 * 11 + said.length % 2 * 6 : said.length * 8;
  int holds(int version) => _room(version) ~/ 8 - perBlock[version - 1] * many[version - 1];
  var version = 1;
  int counts() => close ? (version < 10 ? 9 : version < 27 ? 11 : 13) : version < 10 ? 8 : 16;
  while (version <= 40 && 4 + counts() + long > holds(version) * 8) { version++; }
  if (version > 40) return const [];

  // The text as bits, filled up; in blocks, each with its correction, one after the other.
  final bits = <int>[], capacity = holds(version) * 8;
  void add(int value, int n) { for (var i = n - 1; i >= 0; i--) { bits.add((value >> i) & 1); } }
  add(close ? 2 : 4, 4); add(said.length, counts());
  if (close) { for (var i = 0; i < said.length; i += 2) { if (i + 1 < said.length) { add(said[i] * 45 + said[i + 1], 11); } else { add(said[i], 6); } } } else { for (final b in said) { add(b, 8); } }
  add(0, min(4, capacity - bits.length)); add(0, (8 - bits.length % 8) % 8);
  for (var pad = 0xec; bits.length < capacity; pad ^= 0xec ^ 0x11) { add(pad, 8); }
  final bytes = [for (var i = 0; i < bits.length; i += 8) bits.sublist(i, i + 8).fold(0, (v, b) => (v << 1) | b)];
  final count = many[version - 1], degree = perBlock[version - 1], whole = _room(version) ~/ 8, short = count - whole % count, size = whole ~/ count - degree;
  final blocks = <(List<int>, List<int>)>[];
  for (var i = 0, at = 0; i < count; i++) { final n = size + (i < short ? 0 : 1), data = bytes.sublist(at, at + n); at += n; blocks.add((data, _correction(data, degree))); }
  final all = [for (var i = 0; i <= size; i++) for (final (data, _) in blocks) if (i < data.length) data[i], for (var i = 0; i < degree; i++) for (final (_, more) in blocks) more[i]];

  // What is the same in every code of this size: how a camera finds it, and which way up it is.
  final n = version * 4 + 17, dark = [for (var y = 0; y < n; y++) List.filled(n, false)], fixed = [for (var y = 0; y < n; y++) List.filled(n, false)];
  void set(int x, int y, bool on) { dark[y][x] = on; fixed[y][x] = true; }
  for (var i = 0; i < n; i++) { set(6, i, i.isEven); set(i, 6, i.isEven); }
  for (final (cx, cy) in [(3, 3), (n - 4, 3), (3, n - 4)]) {
    for (var dy = -4; dy <= 4; dy++) {
      for (var dx = -4; dx <= 4; dx++) { final x = cx + dx, y = cy + dy, far = max(dx.abs(), dy.abs()); if (x >= 0 && x < n && y >= 0 && y < n) set(x, y, far != 2 && far != 4); }
    }
  }
  if (version > 1) {
    final lined = version ~/ 7 + 2, step = (version * 8 + lined * 3 + 5) ~/ (lined * 4 - 4) * 2, at = [6, for (var i = lined - 2; i >= 0; i--) n - 7 - i * step];
    for (final (i, x) in at.indexed) {
      for (final (j, y) in at.indexed) {
        if ((i == 0 && j == 0) || (i == 0 && j == lined - 1) || (i == lined - 1 && j == 0)) continue;
        for (var dy = -2; dy <= 2; dy++) { for (var dx = -2; dx <= 2; dx++) { set(x + dx, y + dy, max(dx.abs(), dy.abs()) != 1); } }
      }
    }
  }
  if (version >= 7) {
    var rest = version; for (var i = 0; i < 12; i++) { rest = (rest << 1) ^ ((rest >> 11) * 0x1f25); }
    final said = (version << 12) | rest;
    for (var i = 0; i < 18; i++) { final on = (said >> i) & 1 == 1, a = n - 11 + i % 3, b = i ~/ 3; set(a, b, on); set(b, a, on); }
  }
  // Which mask it is, twice, with the level of correction in the two bits before it.
  void format(int which) {
    final mask = (level << 3) | which; var rest = mask; for (var i = 0; i < 10; i++) { rest = (rest << 1) ^ ((rest >> 9) * 0x537); }
    final said = ((mask << 10) | rest) ^ 0x5412; bool bit(int i) => (said >> i) & 1 == 1;
    for (var i = 0; i <= 5; i++) { set(8, i, bit(i)); }
    set(8, 7, bit(6)); set(8, 8, bit(7)); set(7, 8, bit(8));
    for (var i = 9; i < 15; i++) { set(14 - i, 8, bit(i)); }
    for (var i = 0; i < 8; i++) { set(n - 1 - i, 8, bit(i)); }
    for (var i = 8; i < 15; i++) { set(8, n - 15 + i, bit(i)); }
    set(8, n - 8, true);
  }
  format(0);

  // The bits, up and down two columns at a time from the right.
  var i = 0;
  for (var right = n - 1; right >= 1; right -= 2) {
    if (right == 6) right = 5;
    for (var v = 0; v < n; v++) {
      for (var j = 0; j < 2; j++) {
        final x = right - j, y = (right + 1) & 2 == 0 ? n - 1 - v : v;
        if (!fixed[y][x] && i < all.length * 8) { dark[y][x] = (all[i >> 3] >> (7 - (i & 7))) & 1 == 1; i++; }
      }
    }
  }
  void flip(int mask) { for (var y = 0; y < n; y++) { for (var x = 0; x < n; x++) { if (!fixed[y][x] && _masks[mask](x, y)) dark[y][x] = !dark[y][x]; } } }
  var best = 0; int? least;
  for (var mask = 0; mask < 8; mask++) { format(mask); flip(mask); final bad = _penalty(dark); if (least == null || bad < least) { best = mask; least = bad; } flip(mask); }
  format(best); flip(best);
  return [for (final row in dark) [for (final on in row) on ? '1' : '0'].join()];
}

/// How hard it would be to read: runs of one colour, blocks of it, and what looks like a corner.
int _penalty(List<List<bool>> dark) {
  final n = dark.length; var sum = 0;
  for (final turned in const [false, true]) {
    for (var a = 0; a < n; a++) {
      var colour = false, run = 0; final runs = List.filled(7, 0, growable: true);
      void push(int length) { if (runs[0] == 0) length += n; runs..removeLast()..insert(0, length); }
      int corners() { final m = runs[1], core = m > 0 && runs[2] == m && runs[3] == m * 3 && runs[4] == m && runs[5] == m; return (core && runs[0] >= m * 4 && runs[6] >= m ? 1 : 0) + (core && runs[6] >= m * 4 && runs[0] >= m ? 1 : 0); }
      for (var b = 0; b < n; b++) {
        final on = turned ? dark[b][a] : dark[a][b];
        if (on == colour) { run++; if (run == 5) { sum += 3; } else if (run > 5) { sum++; } } else { push(run); if (!colour) sum += corners() * 40; colour = on; run = 1; }
      }
      if (colour) { push(run); run = 0; }
      push(run + n); sum += corners() * 40;
    }
  }
  for (var y = 0; y < n - 1; y++) { for (var x = 0; x < n - 1; x++) { if (dark[y][x] == dark[y][x + 1] && dark[y][x] == dark[y + 1][x] && dark[y][x] == dark[y + 1][x + 1]) sum += 3; } }
  final on = dark.fold(0, (sum, row) => sum + row.where((it) => it).length);
  return sum + (((on * 20 - n * n * 10).abs() / (n * n)).ceil() - 1) * 10;
}
