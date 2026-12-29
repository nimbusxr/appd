// One screen: what is at a place, as it is now, for as long as somebody shows it.
import { again, type Answered, type App, type Place } from "./index.ts";
import type { Said } from "./press.ts";
import { Reader } from "./read.ts";
import { handed, Own, type Handed, type Sign } from "./signed.ts";

/** One thing on a screen: an object with a key that says what it is, `{ loans: { … } }`. Whoever draws it knows what is in it; whoever
 *  meets one that they do not know leaves it out. */
export type Piece = Record<string, any>;
/** Which release of its component something is from. Said only where the application's configuration asks for it. */
export interface Release { name: string; version: string }
/** A part of a screen, some component's: `from` says which, and `team` whose, if that was given a name. */
export interface Panel {
  key: string; id: string; from: string; place: Place; team?: string; slot: string; title?: string; version: string; release?: Release;
  /** The component could not say what is on it, just now. It is asked again. */
  failed?: boolean;
  /** It goes to the edge of the screen, whatever room the others have around them (`ScreenView.padding`). */
  edge?: boolean;
  /** There is no connection: what is asked here reaches nobody but this device. */
  away: boolean;
  /** What is on it, top to bottom: an object with one key that says what it is. The buttons in it can be pressed (`Action`). */
  pieces: Piece[];
  /** Something the person chose or typed here, for a button that asks for it: one of this panel (`{ "$value": "colour" }`), or of
   *  another on the screen (`{ "$value": "ink/colour" }`). `undefined`: they did not. The panel is not another one for it. */
  put(name: string, value: unknown): void;
  /** What was put here by that name, or by a panel's and its own. */
  given(name: string): unknown;
  /** Hear of whatever is put on this screen, until what this returns is called. `name`: with the panel's before it. */
  heeds(changed: (name: string) => void): () => void;
  /** Ask the device for its owner, and say what for. Buttons that want that do it by themselves. */
  owner(reason: string): Promise<boolean>;
  /** Is the person being asked something by the app itself, or by the device? Nothing comes to lie over that: a sheet that opens meanwhile waits. (`heeds` tells when
   *  it is over.) */
  asked(): boolean;
  /** What this device knows of something that was handed to it, by the id of what was agreed to. It may be nothing yet: `heeds` tells of more. */
  handed(id: string): Handed;
  /** Something was read, with a camera or in any other way. True: another device handed it over, and this one reads it. It is for no component. */
  takes(value: unknown): boolean;
  /** Ask for more of a list in it that says there is more (`{ "scroll": { "children": […], "more": { … } } }`). What comes stands behind
   *  what is there, in another panel, as with any change. With no connection nothing comes: ask again. */
  more(): Promise<void>;
  /** Which of that list are in sight, by their `key`. Of what was asked for besides, only these are asked for again when something changed. */
  sees(keys: readonly string[]): void;
}
/** A screen, as it is now. */
export interface ScreenView {
  /** `opening`: nobody has said yet. `missing`: no screen is at this place. `away`: some of it, or all, needs a connection, and this
   *  device has none; `panels` is what there is. */
  state: "opening" | "here" | "missing" | "away";
  title: string;
  /** Whose the screen itself is, as with a panel. */
  from?: string; team?: string; release?: Release;
  /** How much room its owner wants between its panels, and around all of them. Not there: whoever draws decides. */
  gap?: number; padding?: number;
  panels: Panel[];
}

/** What stands in a list as it came, with nothing in it that `alive` made another of: where it comes again, there is nothing to look at. */
const plain = new WeakSet<object>();
/** `next`, in which whatever is as it was is the same object as before: whoever draws can tell by looking. */
export function kept(next: any, was: any, alive: (made: any, was: any) => any = (made) => made): any {
  if (!next || typeof next !== "object" || (next === was && plain.has(next))) return next;
  const many = Array.isArray(next), had = was && typeof was === "object" && Array.isArray(was) === many ? was : undefined;
  // Something new is made only from where the first thing is another: mostly nothing is.
  let made: any, n = 0;
  if (many) {
    // What says which one it is among the others is the same wherever it stands now.
    const by = had && next[0]?.key ? new Map(had.map((one: any) => [one?.key, one])) : undefined;
    for (; n < next.length; n++) {
      const one = kept(next[n], by ? by.get(next[n]?.key) : had?.[n], alive);
      if (made) made.push(one); else if (!had || n >= had.length || one !== had[n]) made = [...(had ?? []).slice(0, n), one];
    }
    if (had && n < had.length) made ??= had.slice(0, n);
    const as = made ?? had ?? next;
    // (Not where a page is only looked at again, as it is: then buttons in it are the same as well.)
    const came = next !== had; let whole = true;
    next.forEach((one: any, i: number) => { if (one !== as[i]) whole = false; else if (came && one && typeof one === "object") plain.add(one); });
    return alive(whole && made ? next : as, had);
  }
  const before = (): any => { const all: any = {}; let i = 0; for (const name in next) { if (i++ === n) break; all[name] = had[name]; } return all; };
  for (const name in next) {
    const one = kept(next[name], had?.[name], alive);
    if (made) made[name] = one; else if (had && one === had[name] && name in had) n++; else (made = had ? before() : {})[name] = one;
  }
  if (had && !made) for (const name in had) if (!(name in next)) { made = before(); break; }
  let whole = !!made || !had;
  if (made) for (const name in next) if (next[name] !== made[name]) { whole = false; break; }
  return alive(whole ? next : made ?? had ?? {}, had);
}

/** The list among these that has more, or these with another in its place. */
interface List { said: Piece[]; first: any[]; parts: Part[]; more: any; seen: Set<string>; wanted: boolean }
/** `ask`: what it was asked for with. `stale`: something changed since. */
interface Part { ask: any; blocks: any[]; stale: boolean }
const longer = (it: any): any => { if (!it || typeof it !== "object") return; if (it.scroll?.more) return it; for (const inside of Object.values(it)) { const found = longer(inside); if (found) return found; } };
const instead = (it: any, one: any, other: any): any => (it === one ? other : !it || typeof it !== "object" ? it : Array.isArray(it) ? it.map((inside) => instead(inside, one, other)) : longer(it) === one ? Object.fromEntries(Object.entries(it).map(([name, inside]) => [name, instead(inside, one, other)])) : it);
/** All of a list, each once: the first that says so is right. */
const rows = ({ first, parts }: List): any[] => { const had = new Set(); return [first, ...parts.map((part) => part.blocks)].flat().filter(({ key }) => !key || (!had.has(key) && had.add(key))); };
const drawn = (list: List): Piece[] => { const it = longer(list.said); return instead(list.said, it, { ...it, scroll: { ...it.scroll, children: rows(list), more: list.more } }); };
/** What stood at the end of a part and is not in it any more: the next one has it, until that is asked for again. */
const left = (was: any[], now: any[]): any[] => { const there = new Set(now.map((one) => one.key)); return was.slice(was.findLastIndex((one) => there.has(one.key)) + 1); };
const same = (a: unknown, b: unknown): boolean => JSON.stringify(a) === JSON.stringify(b);
const follows = (part: Part, first: any[], ask: any): void => { part.blocks = [...first, ...part.blocks]; if (!same(part.ask, ask)) { part.ask = ask; part.stale = true; } };
const named = (panel: Pick<Panel, "id">, name: string): string => (name.includes("/") ? name : `${panel.id}/${name}`);

const NOTHING: ScreenView = { state: "opening", title: "", from: undefined, team: undefined, release: undefined, gap: undefined, padding: undefined, panels: [] };

export class Screen {
  /** What there is to draw, now. A new object each time something in it changed. */
  get view(): ScreenView { return this.awake || this.whose === this.app.session ? this.now : NOTHING; }
  private now = NOTHING;
  /** Who was shown what is in it. Whoever comes after them is not. */
  private whose = "";
  private listeners = new Set<() => void>();
  private had = new Map<string, Panel>();
  /** @internal */
  readonly place: Place;
  private readonly app: App;
  /** @internal */
  constructor(app: App, place: Place) { this.app = app; this.place = place; }

  /** Show it: it hears of whatever changes, until nobody shows it any more. Shown again after that, it has what it had, and
   *  is asked for. */
  subscribe = (changed: () => void): (() => void) => {
    this.listeners.add(changed); this.opens();
    if (this.listeners.size === 1) { this.lives(); const { then } = this; this.then = undefined; if (then) queueMicrotask(then); }
    return () => { this.listeners.delete(changed); setTimeout(() => this.shown || this.leaves()); };
  };
  private say(more: Partial<ScreenView>): void { this.now = { ...this.now, ...more }; for (const changed of this.listeners) changed(); }
  /** @internal */
  get shown(): boolean { return this.listeners.size > 0; }
  private then?: () => void;
  /** Does this as soon as somebody shows it: at once, as a rule. @internal */
  whenShown(does: () => void): void { if (this.shown) queueMicrotask(does); else this.then = does; }
  private awake = false;
  /** Somebody shows it, or is about to: it is asked for. (If nobody does in all that time, it was in vain.) @internal */
  opens(): void {
    if (this.awake) return;
    this.awake = true; this.app.opens(this);
    if (this.whose !== this.app.session) { this.had.clear(); this.now = NOTHING; }
    void this.load();
    setTimeout(() => this.shown || this.leaves(), 10_000);
  }
  private leaves(): void {
    if (!this.awake) return;
    this.awake = false;
    this.stops(); this.again = false;
    clearTimeout(this.pending); clearTimeout(this.retrying);
    for (const timer of this.renewals.values()) clearInterval(timer);
    this.renewals.clear(); this.following = null; this.reader.forget();
    this.app.left(this); this.draw();
  }

  /** What a button asks for that nobody handed it: what was put on the screen by that name. @internal */
  given(panel: Pick<Panel, "id">, name: string): unknown { return this.values.get(named(panel, name)); }
  /** What people chose on this screen. Whoever goes back to it finds it there. */
  private values = new Map<string, unknown>();
  private heeding = new Set<(name: string) => void>();
  /** Of these, what the device put there itself. */
  private own = new Own((name, value) => this.sets(name, value), (name) => this.values.get(name));
  private puts(name: string, value: unknown): void { if (!this.own.has(name)) this.sets(name, value); }
  private sets(name: string, value: unknown): void {
    if (this.values.get(name) === value) return;
    if (value === undefined) this.values.delete(name); else this.values.set(name, value);
    this.heard(name);
  }
  /** @internal */
  heard(name: string): void { for (const changed of this.heeding) changed(name); }
  /** What a request may take along of what stands under a name. @internal */
  gives(panel: Pick<Panel, "id">, name: string): unknown { const at = named(panel, name); return this.own.has(at) ? undefined : this.values.get(at); }
  /** The device signed something for a button here. @internal */
  signed(panel: Pick<Panel, "id">, { into, came }: Sign, made: { id: string; code: string; expires: number }): void { this.own.signed(named(panel, into), came && named(panel, came), made); }
  /** Another device answered something. True: it was signed here. @internal */
  answered(id: string, says: string): boolean { return this.own.answered(id, says); }
  /** What was handed to this device and is spoken of here, by its id. */
  private hands = new Set<string>();
  /** The buttons here for which another device may have answered something, also before the page was opened again. */
  private signs = new Map<string, { panel: Panel; said: Said }>();
  /** @internal */
  mayCome(key: string, panel: Panel, said: Said): void { if (said.sign?.came) this.signs.set(key, { panel, said }); }
  private async answers(): Promise<void> {
    const all = [...this.signs.values()];
    if (!all.length || !this.app.shows) return;
    const { values } = this, shown = await this.app.shown().catch(() => []);
    if (values !== this.values) return;
    for (const { panel, said } of all) {
      // (Somebody may have signed the same once more since.)
      const it = shown.find((one) => one.slip && this.app.isFor(one.for, said, (name) => this.gives(panel, name)));
      if (it?.slip) this.own.came(named(panel, said.sign!.came!), it.id, it.slip.says);
    }
  }

  // ---- asking for it ----------------------------------------------------------------------------
  /** What goes with a request made from here. `reads`: the answer has the screen in it. `as`: the property of the answer that has the session of whoever
   *  is here from then on, and the screen is theirs: for them nothing of it is here yet. @internal */
  says({ then, reads, as }: { then?: boolean; reads?: boolean; as?: string }): Record<string, string> {
    const { app } = this, [first, id] = this.place.split("/"), headers: Record<string, string> = {}, theirs = !!as && /^[\w.-]+$/.test(as);
    // What reads a screen is noted: this page hears when something of it changes.
    if (app.watch && (then || theirs || reads)) headers["x-watch"] = `${app.watch}/${app.noted(this)}`;
    if (then) headers["x-then"] = this.address();
    if (theirs) headers["x-then-as"] = `${as} ${this.address([])}`;
    // On the screen of what somebody's own device showed, everything is asked on the strength of it.
    if (id && first === app.view.shell.shown) headers["x-appd-presented"] = decodeURIComponent(id);
    return headers;
  }
  /** What came last, for as long as somebody looks at it: the next answer is mostly the same. */
  private readonly reader = new Reader();
  /** What is in an answer to what was asked from here. @internal */
  reads(text: string): any { return this.awake ? this.reader.read(text) : JSON.parse(text); }
  private address(had: Iterable<Panel> = this.had.values()): string {
    const q = new URLSearchParams(), at = this.app.at;
    const { version } = this.app.view.shell, has = Array.from(had, (p) => `${p.key}=${p.version}`);
    if (version) has.unshift(`shell=${version}`);
    if (has.length) q.set("have", has.join("|"));
    if (at) { q.set("lat", at.lat.toFixed(6)); q.set("lng", at.lng.toFixed(6)); }
    return [[this.app.kind, this.place].filter(Boolean).join("/"), q.toString()].filter(Boolean).join("?");
  }
  /** The read of it that is under way, and how it is given up. */
  private reading: { done: Promise<void>; over: AbortController } | null = null;
  private again = false;
  /** Ask for it again. One read at a time: what is asked for meanwhile happens right after it. */
  async load(quiet = false): Promise<void> {
    if (!this.awake) return;
    if (this.held) { this.owes = true; return; }
    if (this.reading) { this.again = true; return this.reading.done; }
    const over = new AbortController(), by = this.app.stamp(), done = (async () => {
      try {
        const r = await this.app.ask("GET", this.address(), undefined, { on: this, reads: true, over: over.signal, quiet });
        if (over.signal.aborted) return;
        // An address no screen is at is answered as a screen too: one that says so.
        if (r.ok || r.body?.screen) this.take(r.body, r, by); else if (r.away) this.cutOff();
      } catch { if (!over.signal.aborted) this.cutOff(); /* the watch or the next press tries again */ }
    })();
    this.reading = { done, over };
    await done;
    if (over.signal.aborted) return;
    this.reading = null;
    if (this.again) { this.again = false; return this.load(quiet); }
  }
  /** It cannot be asked for. What is there stays, unless it was somebody else's. */
  private cutOff(): void { if (this.view.state === "opening" || this.whose !== this.app.session) this.say({ ...NOTHING, state: "away" }); }
  /** Somebody came back to it from outside, and what they had pressed there is on its way: it may lead somewhere else, or bring the screen along. */
  private held = false;
  private owes = false;
  /** Nobody asks for it until that is over. @internal */
  waitsFor(it: Promise<unknown>): void { this.held = true; void it.then(() => { this.held = false; if (this.owes) void this.load(); }); }
  private pending = 0;
  /** @internal */
  soon(quiet = false): void { clearTimeout(this.pending); this.pending = setTimeout(() => void this.load(quiet), 40); }
  /** Somebody else looks at it from now on: nothing of it is theirs. @internal */
  forget(): void {
    this.stops(); this.again = false; this.had.clear(); this.lists.clear(); this.reader.forget();
    clearTimeout(this.pending); clearTimeout(this.retrying); this.renew([]); this.follow(null);
    this.own.forget(); this.hands.clear(); this.signs.clear();
    for (const name of [...this.values.keys()]) this.sets(name, undefined);
    this.say(NOTHING);
  }

  private retrying = 0;
  private tries = 0;
  /** The screen, as it was `by` then. (Not if it was asked for by somebody else, before they signed in or out: then it is asked for.) @internal */
  take(v: any, { session, alone }: Answered, by: number): boolean {
    if (session !== this.app.session) { void this.load(); return false; }
    this.owes = false;
    clearTimeout(this.retrying);
    // A panel that failed on the way is asked for again: in a second, then less often.
    if (v.panels.some((p: any) => p.failed)) this.retrying = setTimeout(() => void this.load(), again(Math.min(1000 * 2 ** this.tries++, 15_000))); else this.tries = 0;
    const { app } = this, had = this.had, all = new Map<string, Panel>();
    this.signs.clear();
    // What is said to be the same is here no more: it is asked for again, by what is here now.
    if (v.panels.some((p: any) => p.same && !had.has(`${p.from}#${p.id}`)) || (v.shell?.same && v.shell.version !== app.view.shell.version)) { had.clear(); void this.load(); return false; }
    // The application hands out a session only when the request came with none it knows: take it. (Was there one, it is over, and
    // what is here was whoever's that was: it is asked for anew. But a device that is cut off may only not know whose it is.)
    if (v.session?.token && !(alone && session)) { const { who } = app.view; void app.signed(v.session.token); if (who !== app.view.who) return false; this.soon(); }
    app.presses.caughtUp(this, by);
    for (const { blocks, same, ...p } of v.panels) {
      const key = `${p.from}#${p.id}`, was = had.get(key);
      all.set(key, this.alive(same ? was! : { ...p, key, pieces: this.whole(key, blocks ?? []) }, was));
    }
    for (const { parts } of this.lists.values()) for (const part of parts) part.stale = true;
    // What is left out because this device is cut off stays, where it was, if it is on the page already: it is not gone.
    const panels = [...all.values()], order = [...had.keys()];
    let away = false;
    for (const key of (v.screen?.away ?? []) as string[]) {
      const was = had.get(key), now = was && this.alive(was, was);
      if (now) { all.set(key, now); panels.splice(order.indexOf(key), 0, now); } else away = true;
    }
    this.had = all; this.whose = app.session;
    const first = !app.view.ready; app.heard(v);
    this.say({ state: !v.screen?.name ? "missing" : away ? "away" : "here", title: v.screen?.title ?? "", from: v.screen?.from ?? undefined, team: v.screen?.team ?? undefined, release: v.screen?.release, gap: v.screen?.gap, padding: v.screen?.padding, panels });
    for (const key of this.lists.keys()) void this.parts(key);
    // Only now is it known that this is the screen of what a device showed, on whose strength it is asked.
    if (first && app.view.shell.shown && this.place.split("/")[0] === app.view.shell.shown) { void this.load(); return true; }
    if (this.shown) this.lives();
    app.hands.again(this, this.hands); void this.answers();
    return true;
  }
  /** The lists that go on, by their panel. */
  private lists = new Map<string, List>();
  private asks = new Map<string, AbortController>();
  private stops(): void { this.reading?.over.abort(); this.reading = null; for (const over of this.asks.values()) over.abort(); this.asks.clear(); }
  /** What a panel shows: in its list, all that was asked for besides. That goes by `key`: where none is as it was, the list begins anew. */
  private whole(key: string, said: Piece[]): Piece[] {
    const it = longer(said)?.scroll, had = this.lists.get(key);
    if (!it) { this.lists.delete(key); return said; }
    const first: any[] = it.children, there = new Set(first.map((one) => one.key)), goesOn = had && rows(had).some((one) => one.key && there.has(one.key));
    const list: List = goesOn ? had : { said, first, parts: [], more: it.more, seen: new Set(), wanted: false }, [next] = list.parts;
    this.lists.set(key, list);
    if (goesOn) { if (next) follows(next, left(list.first, first), it.more); else list.more = it.more; list.said = said; list.first = first; }
    return drawn(list);
  }
  /** Ask for what is wanted of a list, one part after the other: again for those in sight that may be another way by now, then for the next. */
  private async parts(key: string): Promise<void> {
    if (this.asks.has(key)) return;
    const over = new AbortController(), { app } = this;
    this.asks.set(key, over);
    for (let list; (list = this.lists.get(key)); ) {
      const { parts, seen } = list, i = parts.findIndex((part) => part.stale && part.blocks.some((one) => seen.has(one.key))), part = parts[i], ask = part ? part.ask : list.wanted && list.more;
      if (!ask) break;
      const q = new URLSearchParams({ panel: this.had.get(key)!.id, part: "blocks", more: JSON.stringify(ask) });
      const r = await app.ask("GET", `${[app.kind, this.place].filter(Boolean).join("/")}?${q}`, undefined, { on: this, reads: true, quiet: true, over: over.signal }).catch(() => null);
      if (over.signal.aborted) return;
      // (With no connection nothing comes. What is there stays, and is asked for again when something is heard of.)
      if (!r?.ok || !Array.isArray(r.body)) { list.wanted = false; break; }
      if (this.lists.get(key) !== list || !same(ask, part ? part.ask : list.more)) continue;
      const blocks = r.body.flatMap((piece: Piece) => piece.blocks ?? []), more = r.body.find((piece: Piece) => piece.more)?.more;
      if (!part) { parts.push({ ask, blocks, stale: false }); list.more = more; list.wanted = false; }
      else {
        const next = more && parts[i + 1];
        if (next) follows(next, left(part.blocks, blocks), more); else { parts.length = i + 1; list.more = more; }
        part.blocks = blocks; part.stale = false;
      }
      const was = this.had.get(key)!, now = this.alive({ ...was, pieces: drawn(list) }, was);
      if (now !== was) { this.had.set(key, now); this.say({ panels: this.view.panels.map((panel) => this.had.get(panel.key) ?? panel) }); }
    }
    this.asks.delete(key);
  }
  /** A panel with its buttons as they are now. */
  private alive(panel: Panel, was: Panel | undefined): Panel {
    const pieces = kept(panel.pieces, was?.pieces, (it, had) => (typeof it.method === "string" && typeof it.path === "string" ? this.app.presses.alive(this, panel, it, had) : it));
    const { app } = this, { who, link: { down: away } } = app.view;
    if (was && pieces === was.pieces && was.away === away && (Object.keys(panel) as (keyof Panel)[]).every((name) => name === "pieces" || name === "away" || panel[name] === was[name])) return was;
    return { ...panel, pieces, away, place: this.place, put: (name, value) => { if (who === app.view.who) this.puts(named(panel, name), value); }, given: (name) => this.given(panel, name), owner: (reason) => app.owns(reason), asked: () => app.asked, handed: (id) => { this.hands.add(id); return app.hands.of(this, id); }, takes: (value) => handed(value) && (void app.read(value), true), heeds: (changed) => { this.heeding.add(changed); return () => { this.heeding.delete(changed); }; }, more: () => { const list = this.lists.get(panel.key); if (list) list.wanted = true; return this.parts(panel.key); }, sees: (keys) => { const list = this.lists.get(panel.key); if (list) { list.seen = new Set(keys); void this.parts(panel.key); } } };
  }
  /** Something is another way with a button. @internal */
  draw(): void {
    let same = true;
    for (const [key, was] of this.had) { const now = this.alive(was, was); if (now !== was) { same = false; this.had.set(key, now); } }
    if (!same) this.say({ panels: this.view.panels.map((panel) => this.had.get(panel.key) ?? panel) });
  }

  // ---- while it is shown ------------------------------------------------------------------------
  /** What the pieces on it ask for as long as somebody shows them. */
  private lives(): void {
    const pieces = this.view.panels.flatMap((p) => p.pieces);
    this.follow(pieces.find((p) => p.follow)?.follow ?? null);
    this.renew(pieces.flatMap((p) => p.renew ?? []));
    if (this.app.view.shell.place || this.following) this.app.locate();
    void this.tellPlace();
  }
  private renewals = new Map<string, number>();
  private renew(wanted: { method?: string; path: string; every: number }[]): void {
    const now = new Map(wanted.map((r) => [`${r.method ?? "POST"} ${r.path}`, r]));
    for (const [key, timer] of this.renewals) if (!now.has(key)) { clearInterval(timer); this.renewals.delete(key); }
    for (const [key, r] of now) {
      if (this.renewals.has(key)) continue;
      const once = async () => { if (!this.app.device.seen()) return; try { if ((await this.app.ask(r.method ?? "POST", r.path, {}, { on: this })).ok && !this.app.watch) this.soon(); } catch { /* asked again in its time */ } };
      this.renewals.set(key, setInterval(once, r.every * 1000));
      void once();
    }
  }
  /** @internal */
  following: { method?: string; path: string } | null = null;
  private sent: { lat: number; lng: number } | null = null;
  private telling = false;
  private follow(to: { path: string } | null): void { if (to?.path !== this.following?.path) { this.following = to; this.sent = null; } }
  /** The device is somewhere else, and this screen follows it. @internal */
  async tellPlace(): Promise<void> {
    const { at } = this.app, to = this.following;
    if (!to || !at || this.telling || (this.sent?.lat === at.lat && this.sent.lng === at.lng)) return;
    this.telling = true;
    // What a page changes itself it is not told of, so it reads the screen again once it has said it.
    try { const r = await this.app.ask(to.method ?? "POST", to.path, { lat: +at.lat.toFixed(6), lng: +at.lng.toFixed(6) }, { on: this }); if (r.ok && to === this.following) { this.sent = at; this.soon(); } } catch { /* told when it moves again */ } finally { this.telling = false; }
  }
}
