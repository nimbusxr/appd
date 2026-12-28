// An answer for a screen, read against the last one. Mostly one thing in it is another, and all the rest need neither be parsed again
// nor compared: it is the same object as before. What comes out is always what `JSON.parse` says of the text.

/** A text and what was in it. */
interface Read { text: string; said: any }

/** Shorter than this, reading all of it is as quick. */
const LONG = 4096;
const BLOCKS = '{"blocks":';

/** For how many characters two texts are alike, of at most so many. (The browser compares pieces of them much faster than we could one by one.) */
const alike = (most: number, same: (from: number, to: number) => boolean): number => {
  let at = 0;
  for (let step = 8192; step >= 1; ) if (at + step <= most && same(at, at + step)) at += step; else step >>= 1;
  return at;
};
/** Where the string is over that begins there. */
const over = (text: string, at: number): number => {
  for (;;) {
    at = text.indexOf('"', at + 1); if (at < 0) return text.length;
    let n = at; while (text.charCodeAt(n - 1) === 92) n--;
    if (!((at - n) & 1)) return at;
  }
};
/** Where the object or the list is over that begins there. */
const ends = (text: string, from: number): number => {
  for (let i = from, open = 0; i < text.length; i++) {
    const c = text.charCodeAt(i);
    if (c === 34) i = over(text, i); else if (c === 91 || c === 123) open++; else if ((c === 93 || c === 125) && !--open) return i + 1;
  }
  return text.length;
};
/** The objects and lists that are open at a place, the innermost last: where each begins, and which of its own the place is in (the
 *  number, or where its name is written). */
interface Open { from: number; at: number; name?: [number, number] }
const opens = (text: string, to: number): Open[] => {
  const all: Open[] = []; let last: [number, number] = [0, 0];
  for (let i = 0; i < to; i++) {
    const c = text.charCodeAt(i);
    if (c === 34) last = [i, (i = over(text, i)) + 1];
    else if (c === 58) all.at(-1)!.name = last; else if (c === 44) all.at(-1)!.at++;
    else if (c === 91 || c === 123) all.push({ from: i, at: 0 }); else if (c === 93 || c === 125) all.pop();
  }
  return all;
};

/** What is in a text, of which the last one is mostly the same: only the smallest object or list with all of the difference in it is parsed. */
function against({ text: was, said }: Read, text: string): any {
  if (text === was) return said;
  const most = Math.min(text.length, was.length), front = alike(most, (a, b) => text.slice(a, b) === was.slice(a, b));
  const back = alike(most - front, (a, b) => text.slice(text.length - b, text.length - a) === was.slice(was.length - b, was.length - a));
  const open = opens(text, front);
  for (let deep = open.length - 1; deep > 0; deep--) {
    const { from } = open[deep]!, to = ends(text, from), left = text.length - to;
    if (to - from > text.length / 2) break;
    if (left > back || ends(was, from) !== was.length - left) continue;
    // Whatever it is in is a new object as well, with everything else in it as it was.
    const all = [said]; let on: any = all, next: string | number = 0;
    for (const { at, name } of open.slice(0, deep)) { on = on[next] = Array.isArray(on[next]) ? [...on[next]] : { ...on[next] }; next = name ? JSON.parse(text.slice(...name)) as string : at; }
    on[next] = JSON.parse(text.slice(from, to));
    return all[0];
  }
  return JSON.parse(text);
}

/** The panels in an answer: it is a screen, or what became of a press with the screen behind it. */
const panels = (all: any): any[] => { const { panels } = all?.then ?? all ?? {}; return Array.isArray(panels) ? panels : []; };
/** What an answer says behind the blocks of a panel: whose they are, its title and so on. (Its version is another each time.) */
const behind = ({ blocks: _, same: __, version: ___, ...rest }: any): string => `,${JSON.stringify(rest).slice(1, -1)},"version":`;

/** An answer whose blocks are taken out as text, a number in the place of each: those of the panels that these stand behind. What is
 *  left is little. It throws where that does not come out even: then something else in it only looked like a panel. */
function taken(text: string, behinds: string[]): { all: any; shown: { panel: any; behind: string; text: string }[] } {
  const shown: { behind: string; text: string }[] = []; let around = "", at = 0;
  for (let from; (from = text.indexOf(BLOCKS, at) + BLOCKS.length) >= BLOCKS.length; ) {
    let to = Infinity, next = "";
    for (const one of behinds) { const i = text.indexOf(one, from); if (i >= 0 && i < to) { to = i; next = one; } }
    if (!next) break;
    around += text.slice(at, from) + shown.length; shown.push({ behind: next, text: text.slice(from, to) }); at = to;
  }
  const all = JSON.parse(around + text.slice(at)), where = panels(all).filter(({ blocks }) => typeof blocks === "number");
  if (where.length !== shown.length) throw new Error("not even");
  return { all, shown: where.map((panel) => ({ panel, ...shown[panel.blocks]! })) };
}

/** Reads what comes for one screen. */
export class Reader {
  /** What each panel showed last, by what stood behind it. */
  private had = new Map<string, Read>();
  forget(): void { this.had.clear(); }

  /** What is in an answer. It throws where that is no JSON. */
  read(text: string): any {
    if (text.length < LONG) return JSON.parse(text);
    let all: any;
    try {
      const it = taken(text, [...this.had.keys()]);
      for (const { panel, behind, text } of it.shown) panel.blocks = against(this.had.get(behind)!, text);
      all = it.all;
    } catch { all = JSON.parse(text); }
    this.keep(text, panels(all));
    return all;
  }
  private keep(text: string, now: any[]): void {
    if (!now.length) return;
    const had = new Map<string, Read>(), there = new Map<string, any>();
    for (const panel of now) { const by = behind(panel), was = this.had.get(by); if (!panel.same) there.set(by, panel.blocks); else if (was) had.set(by, was); }
    try { for (const { behind, text: its } of taken(text, [...there.keys()]).shown) had.set(behind, { text: its, said: there.get(behind) }); } catch { /* read as a whole the next time as well */ }
    this.had = had;
  }
}
