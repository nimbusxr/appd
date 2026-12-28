// How many columns a grid has, and how wide those of a table are. React Native has no grid: every cell is laid out once as wide as it would like to be, and then as wide as
// its column.
const number = (v: unknown): v is number => typeof v === "number" && Number.isFinite(v);

/**
 * As wide as the widest thing in each, in `room` with a `gap` between them. Where they don't all fit, the one with the highest `rank` goes first,
 * and one without stays: `undefined` is one there is no room for. What is left is shared by all of them. What is missing is taken from the widest, so that a narrow
 * one keeps what it has, as in a browser.
 */
export function columns(ranks: readonly unknown[], widest: readonly number[], gap: number, room: number): (number | undefined)[] {
  const shown = ranks.map((_, i) => i), needs = (): number => shown.reduce((all, i) => all + (widest[i] ?? 0), 0) + gap * Math.max(0, shown.length - 1);
  while (needs() > room + 0.5) {
    const next = shown.filter((i) => number(ranks[i])).sort((a, b) => (ranks[b] as number) - (ranks[a] as number))[0];
    if (next === undefined) break;
    shown.splice(shown.indexOf(next), 1);
  }
  const left = room - needs();
  let rest = room - gap * Math.max(0, shown.length - 1), most = 0;
  for (const [i, own] of shown.map((i) => widest[i] ?? 0).sort((a, b) => a - b).entries()) { most = Math.max(0, rest) / (shown.length - i); if (own > most) break; rest -= own; }
  return ranks.map((_, i) => { const own = widest[i] ?? 0; return !shown.includes(i) ? undefined : left >= 0 ? own + left / shown.length : Math.min(own, most); });
}

/** So many columns has a grid, or where `least` is said as many as fit, each at least that wide, but no fewer than so many. A number that is none counts as not said. */
export function beside(fewest: unknown, least: unknown, gap: number, room: number): number {
  return Math.max(1, number(fewest) ? Math.floor(fewest) : 1, number(least) && least > 0 ? Math.floor((room + gap) / (least + gap)) : 1);
}
