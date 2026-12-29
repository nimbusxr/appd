import 'package:flutter/rendering.dart';

/// Where something begins and ends, in points from the beginning of the page.
typedef Stand = (double top, double bottom);

/// What somebody looks at stays where it is on the glass when a panel comes late, or goes: by how much the page is to be scrolled for that. [was] and [now]
/// are where each panel is, [top] how far somebody had scrolled, [room] how much is in view. [gone]: what lists in it have scrolled it by for themselves,
/// each with where its panel began. [inside]: how much further down in the panel that goes on above what is in view that is which somebody reads there, as
/// after a row came at the top of its list.
///
/// What is under a new one stays, and what is above it makes room, for the button that somebody is about to press is there. At the
/// top of a page it is nothing: what is new is seen there.
double stays<Name>(Map<Name, Stand> was, Map<Name, Stand> now, double top, double room, [List<(double at, double more)> gone = const [], double? inside]) {
  if (top <= 0) return 0;
  final seen = [for (final MapEntry(key: name, value: it) in was.entries) if (now[name] case final now? when it.$2 > top && it.$1 < top + room) (it, now)]..sort((a, b) => a.$1.$1.compareTo(b.$1.$1));
  if (seen.isEmpty) return 0;
  // What changed above all of that, and what came or went between two of them.
  final (first, end) = seen.first.$1; var by = seen.first.$2.$1 - first;
  for (var i = 1; i < seen.length; i++) { final (it, now) = seen[i]; final (above, over) = seen[i - 1]; by += (now.$1 - over.$2) - (it.$1 - above.$2); }
  for (final (at, more) in gone) { if (at < first || inside != null && at < end) by -= more; }
  return by + (inside ?? 0);
}

/// What somebody reads in something that begins above what is in [view]: the first in it that does not begin above that too, or the innermost that goes on in view.
RenderBox? reads(RenderObject of, RenderObject view) {
  RenderBox? found;
  of.visitChildren((it) {
    if (found != null) return;
    if (it is! RenderBox) { found = reads(it, view); return; }
    final high = it.hasSize ? it.size.height : 0.0; if (high == 0) return;
    final top = it.localToGlobal(Offset.zero, ancestor: view).dy;
    // (Where something is that is scrolled by itself in there says nothing of where the page is.)
    if (top + high > 0) found = top >= 0 || it is RenderAbstractViewport ? it : reads(it, view) ?? it;
  });
  return found;
}
/// How far down one is in another, or null if it is in that no more.
double? within(RenderObject it, RenderObject of) {
  var y = 0.0;
  for (RenderObject? one = it; one != null; one = one.parent) { if (one == of) return y; if (one.parentData case BoxParentData(:final offset)) y += offset.dy; }
  return null;
}
