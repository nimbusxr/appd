import 'dart:math';

import 'package:appd/appd.dart' show Json;
import 'package:flutter/foundation.dart';
import 'package:flutter/scheduler.dart';

/// The columns of a table, as far as they are known.
@immutable
final class Columns {
  const Columns._(this.widths, this.align, this.shown, this.measures);
  final List<double> widths; final List<String> align;
  /// Which of them there is room for: the one with the highest `rank` goes first, one without stays.
  final List<int> shown; final Measures measures;

  factory Columns.of(List<Json> said, Measures measures, double gap) {
    final (known, room) = measures.value; final widest = [for (var at = 0; at < said.length; at++) at < known.length ? known[at] : 0.0], shown = [for (var at = 0; at < said.length; at++) at];
    double needs() => shown.fold(0.0, (sum, it) => sum + widest[it]) + gap * max(0, shown.length - 1);
    while (room > 0 && needs() > room + 0.5) {
      final ranked = [for (final at in shown) if (said[at]['rank'].number != null) at]; if (ranked.isEmpty) break;
      shown.remove(ranked.reduce((a, b) => said[b]['rank'].number! > said[a]['rank'].number! ? b : a));
    }
    if (room > 0) { for (final (i, wide) in shared([for (final at in shown) widest[at]], room - gap * max(0, shown.length - 1)).indexed) { widest[shown[i]] = wide; } }
    return Columns._(widest, [for (final one in said) one['align'].text], shown, measures);
  }

  /// How wide each cell of one row is. Until the columns are known a row goes by its own: so it is as high at once as it will be.
  List<double> alone(List<double> own, double room) {
    if (widths.any((it) => it > 0)) return [for (final at in shown.take(own.length)) widths[at]];
    return shared(own, room);
  }

  /// What is left is shared by all of them. What is missing is taken from the widest, so that a narrow one keeps what it has, as in a browser.
  static List<double> shared(List<double> own, double room) {
    final left = room - own.fold(0.0, (sum, it) => sum + it); var rest = room, most = 0.0;
    if (left >= 0) return [for (final it in own) it + left / own.length];
    for (final (i, one) in ([...own]..sort()).indexed) { most = max(0.0, rest) / (own.length - i); if (one > most) break; rest -= one; }
    return [for (final it in own) min(it, most)];
  }
  @override bool operator ==(Object o) => o is Columns && identical(o.measures, measures) && listEquals(o.widths, widths) && listEquals(o.align, align) && listEquals(o.shown, shown);
  @override int get hashCode => Object.hash(Object.hashAll(widths), Object.hashAll(shown));
}

/// What the rows found out while they were laid out: how wide the widest thing in each column is, and how much room a row has for all of them.
final class Measures extends ChangeNotifier {
  (List<double>, double) value = (const [], 0);
  final _rows = <String, Map<int, double>>{};
  bool _tells = false, _over = false;

  void note(String row, Map<int, double> cells, double room) { final had = _rows[row]; if (room == value.$2 && had != null && cells.entries.every((it) => had[it.key] == it.value)) return; (_rows[row] ??= {}).addAll(cells); _tell(room); }
  void keep(Set<String> ids) { final was = _rows.length; _rows.removeWhere((id, _) => !ids.contains(id)); if (_rows.length != was) _tell(value.$2); }
  void _tell(double room) {
    final many = _rows.values.expand((it) => it.keys).fold(-1, max) + 1, next = [for (var at = 0; at < many; at++) _rows.values.fold(0.0, (most, it) => max(most, it[at] ?? 0))];
    if (room == value.$2 && listEquals(next, value.$1)) return;
    value = (next, room);
    // (It is found out while a frame is laid out: the next one goes by it.)
    if (!_tells) { _tells = true; SchedulerBinding.instance.addPostFrameCallback((_) { _tells = false; if (!_over) notifyListeners(); }); }
  }
  @override void dispose() { _over = true; super.dispose(); }
}
