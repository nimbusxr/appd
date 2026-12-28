// What many need to know for every request, and one object decides: it is not asked each time.
//
// One durable object does one thing at a time. If each step of each request asked it whether what it said
// before is still so, everybody would wait for that one, however many threads and machines there are. So it
// answers with a promise: this is so, and stays so for as long. Whoever asked goes by it until then, for
// every request, and asks nobody. When it is to change, the object gives no promise that lasts longer than
// those it has given, waits until the last of them has run out, and then it is changed for everybody at
// once: nobody is told the old after somebody was told the new (ADR 98).
//
// A promise is short where it is seldom asked for (a change waits a twentieth of a second), and up to a
// second long where one request follows the other. Whoever asked counts from before they asked, whoever
// answered from when they did, and a tenth more: how long the answer was on its way, and that two clocks do not go at
// the same speed, only makes it safer. A clock that was set back is noticed by whoever looks at it.
//
// While nobody answers, whoever changes something waits. Whoever only looks goes on with what was last heard,
// for 20 seconds at most (`alone`). That is where the old may be shown after the new: if it was changed, and whoever decides it
// died before everybody had asked again.

/** The longest promise, and the shortest. */
const LONGEST_MS = 1_000;
export const SHORTEST_MS = 50;
/** With less than this left of the last promise, whoever asks waits for what comes after it. */
const NEARLY_MS = 15;
/** An object that lives somewhere for the first time does not know what was promised elsewhere before. It ran
 *  out by then, and by then whoever went on alone (below) has asked again. */
const BEFORE_MS = 2_000;
const spare = (ms: number): number => Math.ceil(ms * 1.1) + 5;
/** Until when what was promised here last holds, by what it is about: an object that nobody asks for a while is
 *  taken out of memory, and is another when it is asked again, in the same thread. */
const given = new Map<string, number>();

/** What a durable object promised about something it decides. */
export class Promises {
  private about: string;
  private most: number;
  private seen = 0;
  private turn: { at: number; over: Promise<void> } | null = null;
  /** `about`: what it is, and whose. `born`: since when this object lives, if something may have been promised in an
   *  earlier life of it. `most`: its longest promise. */
  constructor(about: string, born: number | null, most = LONGEST_MS) {
    this.about = about;
    this.most = most;
    if (!given.has(about)) given.set(about, born === null ? 0 : born + BEFORE_MS);
  }

  /** Somebody asks, and would go by the answer for `long`. For how long they may. To be called before the
   *  answer is looked up: where it is about to change, this waits until it has. */
  async give(long: number): Promise<number> {
    let holds = Math.min(Math.max(0, Math.floor(Number(long) || 0)), this.most);
    if (this.turn) {
      const now = Date.now(), left = now < this.seen ? 0 : Math.floor((this.turn.at - now) / 1.1) - 6;
      this.seen = now;
      if (left < NEARLY_MS) await this.turn.over; else holds = Math.min(holds, left);
    }
    given.set(this.about, Math.max(given.get(this.about)!, Date.now() + spare(holds)));
    return holds;
  }
  /** Do `change` when nobody goes by what was so before. One at a time. */
  async changes<T>(change: () => T): Promise<T> {
    while (this.turn) await this.turn.over;
    // (Never longer than the longest: a clock that was set back would have everybody wait.)
    const left = Math.min(given.get(this.about)! - Date.now(), Math.max(spare(LONGEST_MS), BEFORE_MS));
    if (left <= 0) return change();
    let over = () => {};
    this.seen = Date.now();
    this.turn = { at: this.seen + left, over: new Promise<void>((on) => { over = on; }) };
    try {
      await new Promise((on) => setTimeout(on, left));
      return change();
    } finally { this.turn = null; over(); }
  }
}

/** What a thread knows of something another object decides. */
interface Known<T> {
  value: T;
  /** The promise: until when, how long a one was asked for, and from when on somebody asks for the next. */
  until: number; long: number; half: number;
  /** When somebody last asked, when it was last confirmed, and since when nobody answers (0: they do). */
  asked: number; heard: number; silent: number;
  /** The latest anybody here saw the clock say. */
  seen: number;
}
/** Whoever asks for the next promise is given so long, before another does: they may have left. */
const ASKING_MS = 250;
/** Whoever only looks goes on without an answer after this, and one of them asks again so often. */
const SILENT_MS = 1_000;
/** For so long after it was last confirmed. Until then nobody else can have taken the object over that decides it, and so nobody
 *  has changed it: its process keeps a lease for as long (framework/relay/workerd). Or somebody saw that process end and said
 *  so (framework/relay/src/gone.rs): then another has it a moment later, and answers, and changes nothing before whoever went on alone
 *  has asked it (`BEFORE_MS`). */
export const ALONE_MS = 20_000;

/** What `ask` says, for as long as that was promised to stay so. `ask` is given what is known (none: null) and
 *  for how long whoever asks would go by it, and answers with null for the value if it is still what is known.
 *  `newer`: is this one later than that? `alone`: whoever asks only looks. If nobody answers, they go on for
 *  a while with what was last heard: what they are shown may be a moment old, and that is all. */
export class Answers<T> {
  private known = new Map<string, Known<T>>();
  private newer: (a: T, b: T) => boolean;
  private lost: (e: unknown) => boolean;
  private most: number;
  constructor(newer: (a: T, b: T) => boolean, lost: (e: unknown) => boolean, most = 5_000) { this.newer = newer; this.lost = lost; this.most = most; }

  async get(of: string, alone: boolean, ask: (known: T | null, long: number) => Promise<{ value: T | null; holds: number }>, took: (value: T) => void = () => {}): Promise<T> {
    const had = this.known.get(of), now = Date.now();
    if (had) {
      // The clock was set back: how long ago anything was is no longer known.
      if (now < had.seen) had.until = had.heard = 0;
      had.seen = now;
      if (now < had.until && (now < had.half || now - had.asked < ASKING_MS)) return had.value;
      if (had.silent && alone && now - had.heard < ALONE_MS) {
        if (now - had.silent < SILENT_MS) return had.value;
        had.silent = now;
      }
      had.asked = now;
    }
    // One request after the other: a longer promise each time. After a pause it begins anew.
    const long = had && now < had.until + had.long ? Math.min(had.long * 2, LONGEST_MS) : SHORTEST_MS;
    const goesOn = had && alone && now - had.heard < ALONE_MS;
    let said: { value: T | null; holds: number };
    try {
      const asked = ask(had?.value ?? null, long);
      said = goesOn ? await within(SILENT_MS, asked) : await asked;
    } catch (e) {
      if (!goesOn || !(e instanceof Silent || this.lost(e))) throw e;
      // (Since it was asked, not since there was no answer: so nobody goes on for longer than a second once it is
      // answered again. And others may have asked since.)
      had.silent = Math.max(had.silent, now);
      return had.value;
    }
    const value = said.value ?? had!.value, latest = this.known.get(of);
    // Somebody who asked at the same time may have heard of a later one.
    if (latest && latest !== had && this.newer(latest.value, value)) return latest.value;
    if (said.value !== null) took(value);
    if (!had && this.known.size >= this.most) this.known.clear();
    this.known.set(of, { value, until: now + said.holds, long, half: now + said.holds / 2, asked: 0, heard: now, silent: 0, seen: Math.max(now, latest?.seen ?? 0) });
    return value;
  }
}

class Silent extends Error {}
async function within<T>(ms: number, asked: Promise<T>): Promise<T> {
  let timer: number | null = null;
  try {
    return await Promise.race([asked, new Promise<never>((_, no) => { timer = setTimeout(() => no(new Silent("nobody answers")), ms); })]);
  } finally { clearTimeout(timer); }
}
