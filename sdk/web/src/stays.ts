// What somebody looks at stays where it is on the glass when a panel comes late, or goes: the page is scrolled by as much. What is under the new one stays, and
// what is above it makes room, for the button that somebody is about to press is further down than what they have read. By how much that is, is said here for
// whoever draws a page, in numbers alone; the starters that are written in Swift, Kotlin and Dart have the same rule. (React Native
// has `maintainVisibleContentPosition` for this, which keeps the uppermost that is in view, and pushes that button down.)

/** Where each panel begins and ends, in points from the beginning of the page. */
export type Stands = ReadonlyMap<string, readonly [top: number, bottom: number]>;

/** By how much the page is to be scrolled. `top`: how far somebody had scrolled, `room`: how much is in view. `gone`: what lists in it have scrolled it by
 *  for themselves, each with where it begins. At the top of a page it is nothing: what is new is seen there. */
export function stays(was: Stands, now: Stands, top: number, room: number, gone: readonly (readonly [at: number, more: number])[] = []): number {
  if (top <= 0) return 0;
  const seen = [...was].flatMap(([name, it]) => { const is = now.get(name); return is && it[1] > top && it[0] < top + room ? [{ it, is }] : []; }).sort((a, b) => a.it[0] - b.it[0]), first = seen[0];
  if (!first) return 0;
  // What changed above all of that, and what came or went between two of them.
  let by = first.is[0] - first.it[0];
  for (const [i, { it, is }] of seen.entries()) if (i) { const above = seen[i - 1]!; by += is[0] - above.is[1] - (it[0] - above.it[1]); }
  for (const [at, more] of gone) if (at < first.it[0]) by -= more;
  return by;
}
