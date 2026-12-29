// Where each of many is that stand one after the other, whether it is drawn or not: as long as when it was last seen, or, if nobody saw it yet, as
// the first one is that was. A gap belongs to the one before it.
export class Rows {
  private all: readonly string[] = [];
  private long = new Map<string, number>();
  private starts?: number[];
  private usual?: number;
  private gap = 0;
  get count(): number { return this.all.length; }

  /** These are there now, by their names. Says by how many the one `at` which somebody is comes later now, or the next one that is still there. */
  has(all: readonly string[], gap: number, at = 0): number {
    const there = new Set(all), still = this.all.findIndex((one, n) => n >= at && there.has(one)), later = still < 0 ? 0 : all.indexOf(this.all[still]!) - still; for (const one of this.long.keys()) if (!there.has(one)) this.long.delete(one);
    this.all = all; this.gap = gap; this.starts = undefined;
    return later;
  }
  /** One is so long. (It ends on a whole pixel of the screen, and so is a little longer or shorter wherever it stands: that is no other length.) */
  is(one: string, long: number): void { if (Math.abs((this.long.get(one) ?? -1) - long) < 1) return; this.long.set(one, long); this.usual ??= long; this.starts = undefined; }
  private get begins(): number[] { if (!this.starts) { let at = 0; this.starts = [0]; for (const one of this.all) this.starts.push((at += (this.long.get(one) ?? this.usual ?? 0) + this.gap)); } return this.starts; }
  /** Where one begins; the one after the last begins where all of them end, and a gap further. */
  begin(at: number): number { return this.begins[Math.min(at, this.count)]!; }
  /** The room that those take which are not drawn, from this one up to that one. */
  room(from: number, to: number): number { return Math.max(0, this.begin(to) - this.begin(from) - this.gap); }
  /** Which one is there. */
  at(where: number): number { const all = this.begins; let from = 0, to = this.count - 1; while (from < to) { const half = (from + to + 1) >> 1; if (all[half]! <= where) from = half; else to = half - 1; } return Math.max(0, from); }
  /** Which are drawn for somebody who sees what is from `top` to `end`: as much again before and after that. Those that are there stay while they are no
   *  further away than twice that, so that nothing is done for whoever goes back and forth a little. */
  drawn(top: number, end: number, [from, to]: readonly [number, number]): [number, number] {
    const more = end - top, near = this.at(top - more), last = this.at(end + more) + 1, first = this.at(top - 2 * more), far = this.at(end + 2 * more) + 1;
    return from < far && to > first ? [Math.max(Math.min(from, near), first), Math.min(Math.max(to, last), far)] : [near, last];
  }
}
