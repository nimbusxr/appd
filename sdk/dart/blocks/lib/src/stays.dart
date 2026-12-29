/// Where something begins and ends, in points from the beginning of the page.
typedef Stand = (double top, double bottom);

/// What somebody looks at stays where it is on the glass when a panel comes late, or goes: by how much the page is to be scrolled for that. [was] and [now]
/// are where each panel is, [top] how far somebody had scrolled, [room] how much is in view. [gone]: what lists in it have scrolled it by for themselves,
/// each with where its panel began.
///
/// What is under a new one stays, and what is above it makes room, for the button that somebody is about to press is there. (A browser keeps the uppermost
/// that is in view.) At the top of a page it is nothing: what is new is seen there.
double stays<Name>(Map<Name, Stand> was, Map<Name, Stand> now, double top, double room, [List<(double at, double more)> gone = const []]) {
  if (top <= 0) return 0;
  final seen = [for (final MapEntry(key: name, value: it) in was.entries) if (now[name] case final now? when it.$2 > top && it.$1 < top + room) (it, now)]..sort((a, b) => a.$1.$1.compareTo(b.$1.$1));
  if (seen.isEmpty) return 0;
  // What changed above all of that, and what came or went between two of them.
  final first = seen.first.$1.$1; var by = seen.first.$2.$1 - first;
  for (var i = 1; i < seen.length; i++) { final (it, now) = seen[i]; final (above, over) = seen[i - 1]; by += (now.$1 - over.$2) - (it.$1 - above.$2); }
  for (final (at, more) in gone) { if (at < first) by -= more; }
  return by;
}
