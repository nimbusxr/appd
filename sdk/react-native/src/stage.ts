// What the blocks of one panel go by: the names on the screen, what was refused, and what moves. A block hears of what it goes by, and is drawn
// again only where that makes a difference.
import type { Action, Panel, Place } from "@nimbusxr/appd-web";
import type { Theme } from "@nimbusxr/appd-web/blocks/look";
import { about, agrees, type Block, ends, INPUTS, kindOf, list, meets, named, number, SCREEN, slips, states, tells, whys, within, written } from "@nimbusxr/appd-web/blocks/says";
import type { ComponentType, ReactNode } from "react";
import { Animated, Easing } from "react-native";
import { way } from "./entered.ts";
import type { Scrolled } from "./scrolled.tsx";

export type { Block };
/** What is asked of the panel that the blocks are in. */
export type On = Pick<Panel, "id" | "place" | "put" | "given" | "heeds" | "more" | "sees" | "away" | "owner" | "asked" | "handed" | "takes">;
/** What a piece of the application's own is given. */
export interface Told {
  /** What its component tells it. What stands under a name there (`{ "$value": "code" }`) is that value. */
  says: any;
  /** Something happened, `happened("found", { code })`: these values stand under their names as what somebody chose, and what the component
   *  said for that (`"on": { "found": … }`) is done, if it said something. */
  happened(name: string, values?: Record<string, unknown>): void;
  /** What a name on the screen has, and to change it. It is drawn again when what stands under `says.name` changes, or under a name that it is told. */
  value(name: string): unknown;
  put(name: string, value: unknown): void;
  /** A colour that its component said, as React Native has them: the application's words, on a device that is set to light or to dark. Nothing where nobody knows the word. */
  color(said: unknown): string | undefined;
  /** It cannot be here after all: its `fallback` is drawn. */
  cannot(): void;
  /** Draws blocks in it: what is pressed or typed there works as everywhere. Each is as large as the place they are drawn in, or, `free`, only as
   *  large as it would like to be: for what stands somewhere on a map. */
  draw(blocks: readonly Block[], free?: boolean): ReactNode;
}
export interface Around {
  /** What draws a `piece` among the blocks, by the name that components call it. */
  pieces?: Record<string, ComponentType<Told>>;
  go?: (place: Place) => void;
  /** Where pictures are that are named by a key, and where one is whose address says no host. */
  media?: string;
  host?: string;
  /** What goes with a request to that one. */
  says?: Record<string, string>;
  /** The screen itself, where that scrolls. */
  page?: Scrolled;
  theme?: Theme;
  /** Say why something was refused that no block here says. */
  tell?: (why: string) => void;
  /** How far the screen was scrolled. */
  top?: Moving;
}

export const between = (v: number, least: number, most: number): number => Math.min(Math.max(v, least), most);
/**
 * A number that others go along with, on every frame and without anybody being asked, in points, `size` of which are 1 of it: where it rests or is
 * on its way (`raw`), and what a finger adds to that (`pull`). What is set here is reported back a moment later, when it may be so many points to
 * one that are others: so only what moves it just now is listened to (`by`), and nothing sets out before it is known how large it is (`there`).
 */
export class Moving {
  readonly raw = new Animated.Value(0);
  readonly pull = new Animated.Value(0);
  private readonly range = new Animated.Value(1);
  private readonly whole = Animated.divide(Animated.add(this.raw, this.pull), this.range);
  /** What others go by: no further than where it ends, however far a finger goes. */
  at: Animated.AnimatedDivision | Animated.AnimatedInterpolation<number> = this.whole;
  size = 1;
  /** How far somebody can drag it, where they can. */
  ends?: [number, number];
  /** Where a finger's own number begins, in points, where this goes to where the finger is. */
  edge?: number;
  /** What takes it somewhere else, where that is not by itself: what is scrolled. */
  to?: (value: number) => void;
  /** Whoever goes by a condition on it hears of it. */
  heard?: string;
  /** What moves it, just now. */
  by?: "finger" | "itself";
  /** Has it set out by itself, or go on, and where that ends. */
  goes?: () => void;
  goal?: number;
  /** What can be dragged is on the screen, and it is known how large it is. */
  there = false;
  private base = 0;
  private pulled = 0;
  /** Is it so many points to one now, and was not before? */
  sized(size: number): boolean { if (!(size > 0) || size === this.size) return false; this.range.setValue(size); this.size = size; return true; }
  within([least, most]: [number, number]): void {
    if (this.ends?.[0] === least && this.ends[1] === most) return;
    this.ends = [least, most];
    const low = Number.isFinite(least) ? least : Math.min(most, 0) - 1, high = Number.isFinite(most) ? Math.max(most, low) : Math.max(low, 0) + 1, from = [low, high > low ? high : low + 1];
    this.at = this.whole.interpolate({ inputRange: from, outputRange: [low, high], extrapolateLeft: low === least ? "clamp" : "extend", extrapolateRight: high === most || high === low ? "clamp" : "extend" });
  }
  /** It is there, in points. A finger adds to that from nought, so that nothing jumps when one comes down; what goes to where the finger is has all of it from there. */
  rests(at: number): void {
    const pulled = this.edge !== undefined ? at + this.edge : this.by === "finger" ? this.pulled : 0;
    this.is(at - pulled, pulled);
  }
  /** The finger is gone: it goes on by itself from where it is. */
  frees(): void { this.is(this.value() * this.size, 0); }
  private is(base: number, pulled: number): void { this.base = base; this.pulled = pulled; this.raw.setValue(base); if (this.ends) this.pull.setValue(pulled); }
  /** What it is, now that this is where it is on its way, or what the finger added. */
  moved(base: number): number { this.base = base; return this.value(); }
  adds(pulled: number): number { this.pulled = pulled; return this.value(); }
  private value(): number { return between((this.base + this.pulled) / this.size, ...this.ends ?? [-Infinity, Infinity] as [number, number]); }
}
/** What is pressed, that a block's states go by: its own, or that of what it is in. */
export interface Actor { press?: Block; down: boolean }

/** Names that are nobody's: how wide the panel is, what has the focus, what was refused, and the time. */
const WIDE = "/wide", FOCUS = "/focus", REFUSED = "/refused", CLOCK = "/clock";
/** Somebody is being asked something, or is not any more. */
export const ASKED = "$asked";
const inside = new WeakMap<Block, Set<string>>();
/** The names of the inputs that a block is or has in it. */
function inputs(block: Block): Set<string> {
  let all = inside.get(block);
  if (!all) { const kind = kindOf(block) ?? ""; inside.set(block, all = new Set(INPUTS.has(kind) ? [String(block[kind].name)] : within(block).flatMap((kid) => (kid ? [...inputs(kid)] : [])))); }
  return all;
}

/** What a block, and all that is in it, says before anybody sees it. */
interface Says {
  /** What can be dragged. */
  drags: [string, Block][];
  /** What names begin with, the one that counts last: an input's own value, or else the one said for its name beside it or around it. */
  first: [string, unknown][];
  /** And what an input is that nobody said anything of. */
  rest: [string, unknown][];
  /** What somebody types. */
  typed: string[];
}
const learned = new WeakMap<Block, Says>();
function says(block: Block): Says {
  let it = learned.get(block);
  if (!it) {
    const kind = kindOf(block) ?? "", body = block[kind], all = [...within(block), block.fallback].filter((one) => one && typeof one === "object").map(says);
    learned.set(block, it = {
      drags: [block.drag?.x, block.drag?.y].flatMap((one): [string, Block][] => (typeof one?.name === "string" ? [[one.name, one]] : [])).concat(all.flatMap((one) => one.drags)),
      first: Object.entries(block.values ?? {}).concat(INPUTS.has(kind) && (body.value ?? null) !== null ? [[body.name, body.value]] : [], all.flatMap((one) => one.first)),
      rest: (INPUTS.has(kind) ? [[body.name, kind === "switch" ? false : kind === "slider" ? way(body).least : kind === "choice" ? list(body.options)[0]?.value : undefined] as [string, unknown]] : []).concat(all.flatMap((one) => one.rest)),
      typed: (kind === "input" ? [String(body.name)] : []).concat(all.flatMap((one) => one.typed)),
    });
  }
  return it;
}

export class Stage {
  panel!: On;
  around: Around = {};
  private refused = new Map<string, string>();
  private focus = "";
  private wide = 0;
  private by = new Map<string, Set<() => void>>();
  private moves = new Map<string, Moving>();
  /** What components said that names have. */
  private said = new Map<string, unknown>();
  /** What somebody types into a field, and does not choose. */
  private fields = new Set<string>();
  /** The refusals that some text here says. */
  readonly tells = new Map<string, number>();
  /** Pieces that found they cannot be here. */
  cannot = new Set<string>();
  /** The one that is moved by us, just now. */
  private ours = "";

  begin(): () => void {
    const off = this.panel.heeds((name) => this.heard(name)), clock = setInterval(() => this.heard(CLOCK), 10_000);
    return () => { off(); clearInterval(clock); };
  }
  named(name: string): string { return name.includes("/") ? name : `${this.panel.id}/${name}`; }
  /** Hears whenever one of these is another. */
  hears(names: readonly string[]): (tell: () => void) => () => void {
    return (tell) => {
      for (const name of names) { this.by.get(name)?.add(tell) ?? this.by.set(name, new Set([tell])); const it = this.moves.get(name); if (it) this.listens(name, it); }
      return () => { for (const name of names) this.by.get(name)?.delete(tell); };
    };
  }
  private later?: Set<string>;
  private heard(name: string): void {
    const it = this.moves.get(name), now = this.panel.given(name);
    if (it && name !== this.ours && number(now)) { it.goes = undefined; this.stays(name, it); }
    // (Something may be put while others are being drawn: they hear of it afterwards.)
    if (this.later) return void this.later.add(name);
    this.later = new Set([name]);
    void Promise.resolve().then(() => this.spreads());
  }
  private spreads(): void { const all = this.later; this.later = undefined; for (const tell of new Set([...all ?? []].flatMap((one) => [...this.by.get(one) ?? []]))) tell(); }
  /** Somebody typed or chose this. Whatever goes by it is drawn with it, and not a moment later: told its old value in between, a field would lose a letter. */
  takes(name: string, value: unknown): void { this.panel.put(name, value); this.spreads(); }
  width(now: number): void { if (now !== this.wide) { this.wide = now; this.heard(WIDE); } }
  focused(name: string, yes: boolean): void { if (yes || this.focus === name) { this.focus = yes ? name : ""; this.heard(FOCUS); } }

  // ---- what a block goes by ------------------------------------------------------------------------
  /** What of a block can be drawn here: itself, or what is said to be there instead. */
  known(block: Block, kinds: ReadonlySet<string>): [string, Block] | null {
    for (let it: any = block, n = 0; it && typeof it === "object" && n < 9; it = it.fallback, n++) {
      const kind = kindOf(it);
      if (kind && kinds.has(kind) && (kind !== "piece" || (Object.hasOwn(this.around.pieces ?? {}, it.piece.name) && !this.cannot.has(it.piece.name)))) return [kind, it];
    }
    return null;
  }
  /** The names it goes by. */
  heeds(block: Block, it: Block, kind: string, press?: Block): string[] {
    const body = it[kind], all = new Set<string>(), add = (name: unknown): void => { if (typeof name === "string") all.add(this.named(name)); }, hands = (id?: string): void => { if (id !== undefined) all.add(about(id)); };
    for (const one of [...list(it.states), it.show, block.show]) if (one) {
      add(named(one));
      if (number(one.minWidth) || number(one.maxWidth)) all.add(WIDE);
      if (one.state === "focused") all.add(FOCUS); if (one.state === "refused") all.add(REFUSED);
    }
    if (kind === "text") for (const one of [body, ...list(body.spans)]) { add(named(one)); hands(agrees(one)); if (whys(one)) all.add(REFUSED); if (one?.format === "relative") all.add(CLOCK); }
    if (INPUTS.has(kind)) add(body.name);
    if (kind === "piece") { add(body.says?.name); for (const one of Object.values(body.says ?? {})) { add(named(one)); hands(slips(one)); } }
    for (const name in press?.put ?? {}) add(name);
    return [...all];
  }
  /** All that it goes by, as it is now: is it the same words as before, it looks the same. */
  so(block: Block, it: Block, kind: string, actor?: Actor): string {
    const body = it[kind], show = block.show ?? it.show, why = kind === "text" && whys(body), agreed = kind === "text" ? agrees(body) : undefined, told = kind === "piece" && this.told(body.says);
    if ((agreed !== undefined && !this.panel.handed(agreed).agrees) || (why && !this.refused.has(this.named(why))) || (show && !this.holds(show, it, actor))) return "";
    const says = kind === "text" ? [body, ...list(body.spans)].map((one) => this.text(one ?? {})) : INPUTS.has(kind) ? this.panel.given(body.name) ?? null : kind === "piece" ? [this.panel.given(body.says?.name ?? "") ?? null, told === body.says ? 0 : Object.values(told)] : 0;
    return JSON.stringify([states(it).map((one) => (one && this.holds(one, it, actor) ? 1 : 0)), says]);
  }
  /** Is it so, now? All that a condition says has to be, and what nobody here knows is not. */
  private holds(one: Block, it: Block, actor?: Actor): boolean {
    const { state, $value, minWidth, maxWidth } = one, press = actor?.press;
    let says = false;
    if (state !== undefined && state !== null) {
      says = true;
      if (!(state === "away" ? this.panel.away : state === "pressed" ? actor?.down : state === "sending" ? press?.sending : state === "disabled" ? !!actor && (!press || !!press.disabled) : state === "focused" ? inputs(it).has(this.focus)
        : state === "refused" ? [...inputs(it)].some((name) => this.refused.has(this.named(name))) : false)) return false;
    }
    if (typeof $value === "string") { says = true; if (!meets(one, this.panel.given($value))) return false; }
    if (number(minWidth) || number(maxWidth)) { says = true; if (this.wide < (minWidth ?? 0) || this.wide > (maxWidth ?? Infinity)) return false; }
    return says;
  }
  /** What a text says: what the component wrote, what somebody chose, or why something was refused. */
  text(one: Block): string {
    const name = named(one), why = whys(one), agreed = agrees(one), says = why ? this.refused.get(this.named(why)) : agreed !== undefined ? this.panel.handed(agreed).agrees : name ? this.panel.given(name) : number(one.number) || number(one.time) || typeof one.date === "string" ? written(one) : one.value;
    return says === undefined || says === null ? "" : String(says);
  }
  /** What a piece is told. */
  told(says: any): any { return tells(says, (name) => this.panel.given(name), (id) => this.panel.handed(id).slip); }
  refuses(name: string): boolean { return this.refused.has(this.named(name)); }
  /** What a component says a name has, it has until somebody changes it; and again when the component says something else. */
  private begins(name: string, value: unknown): void {
    if (this.panel.given(name) === undefined || (this.said.has(name) && this.said.get(name) !== value)) this.panel.put(name, value);
    this.said.set(name, value);
  }
  /** Nobody drags it any more: it is what the component said again, if it said something. */
  anew(name: string): void { const it = this.moving(this.named(name)); it.there = false; it.goes = it.by = undefined; this.panel.put(name, this.said.get(name)); }
  isnt(piece: string): void { this.cannot.add(piece); this.heard(CANNOT); }

  // ---- what moves ----------------------------------------------------------------------------------
  /** All blocks of a panel, before any of them is drawn, also those that nobody sees yet: what a component says names have, and how far each can be
   *  dragged. `more`: these come to what is there, and what was said there still holds. */
  learns(blocks: readonly Block[], more = false): void {
    const all = blocks.filter((block) => block && typeof block === "object").map(says), first = new Map(all.flatMap((one) => one.first));
    for (const [name, value] of all.flatMap((one) => one.rest)) if (!first.has(name) && !(more && this.said.has(name))) first.set(name, value);
    for (const [name, value] of first) this.begins(name, value);
    for (const name of all.flatMap((one) => one.typed)) this.fields.add(name);
    for (const [short, says] of all.flatMap((one) => one.drags)) {
      const name = this.named(short), it = this.moving(name), began = !it.ends;
      it.within(ends(says));
      if (began) { this.stays(name, it); this.listens(name, it); }
    }
  }
  /** The number with this name (with its panel's before it), to go along with. */
  moving(name: string): Moving {
    if (name === SCREEN && this.around.top) return this.around.top;
    let it = this.moves.get(name);
    if (!it) {
      this.moves.set(name, it = new Moving());
      const now = this.panel.given(name); if (number(now)) it.raw.setValue(now);
      if (this.by.get(name)?.size) this.listens(name, it);
    }
    return it;
  }
  /** Some block has a condition on it, or somebody can drag it: that is looked at on every frame. */
  private listens(name: string, it: Moving): void {
    if (it.heard) return;
    it.heard = name;
    it.raw.addListener(({ value }) => {
      if (!it.ends) { if (this.by.get(name)?.size) this.puts(name, value / it.size); return; }
      if (it.by !== "itself") return;
      // (That it has arrived is said once it has: what is only there on the way would be gone before that.)
      const at = it.moved(value); if (at !== it.goal) this.puts(name, at);
    });
    it.pull.addListener(({ value }) => { if (it.by === "finger") this.puts(name, it.adds(value)); });
  }
  private puts(name: string, value: number): void { this.ours = name; if (this.panel.given(name) !== value) this.panel.put(name, value); this.ours = ""; }
  /** It is where the name says. */
  private stays(name: string, it: Moving): void { const now = this.panel.given(name); if (it.by === "itself") it.by = undefined; it.rests((number(now) ? now : 0) * it.size); }
  /** It goes there, where something goes along with it. */
  private goes(name: string, value: unknown): boolean {
    const it = this.moves.get(name), now = this.panel.given(name) ?? 0;
    if (!it || !number(value) || !number(now) || now === value) return false;
    if (it.to) { it.to(value); return true; }
    // On its way it is at neither end: what is there only in between is seen to come and to go.
    const begins = now + (value - now) / 1000;
    this.puts(name, begins); if (!it.ends || it.there) this.stays(name, it);
    this.on(name, it, () => Animated.timing(it.raw, { toValue: value * it.size, duration: 280, easing: Easing.out(Easing.cubic), useNativeDriver: true }), value);
    return true;
  }
  private on(name: string, it: Moving, way: () => Animated.CompositeAnimation, to: number, over?: () => void): void {
    const arrives = (): void => { it.goes = it.by = undefined; it.rests(to * it.size); this.puts(name, to); over?.(); };
    const goes = it.goes = (): void => { it.by = "itself"; it.goal = to; way().start(({ finished }) => { if (finished && it.goes === goes) arrives(); }); };
    // What only comes with it has to be on the screen before it can move. If it never is, there is nothing to be seen.
    if (!it.ends || it.there) goes(); else setTimeout(() => { if (it.goes === goes && !it.there) arrives(); }, 500);
  }
  /** What can be dragged is there, is so large, and a finger's number begins there. What was on its way goes on. */
  sized(name: string, size: number, edge?: number): void {
    const it = this.moving(name), other = it.edge !== edge, first = !it.there;
    it.edge = edge; it.there = true;
    if (it.sized(size) || other || first) { this.stays(name, it); it.goes?.(); }
  }
  /** A finger came down on it. Was it on its way? Then it stays where it is. */
  catches(name: string): boolean {
    const it = this.moving(name), was = it.by === "itself";
    if (was) { it.goes = undefined; it.raw.stopAnimation(); this.stays(name, it); }
    it.by = "finger";
    return was;
  }
  /** The finger is gone, having added so much. */
  lets(name: string, added?: number): void { const it = this.moving(name); if (added !== undefined) this.puts(name, it.adds(added)); it.by = undefined; }
  /** It comes to rest there, from as fast as it was, as a spring that does not swing. */
  runs(name: string, to: number, speed: number, over: () => void): void {
    const it = this.moving(name);
    if (it.by !== "itself") it.frees();
    this.on(name, it, () => Animated.spring(it.raw, { toValue: to * it.size, velocity: speed * it.size * 1000, stiffness: 324, damping: 36, mass: 1, overshootClamping: true, restDisplacementThreshold: 0.3, restSpeedThreshold: 5, useNativeDriver: true }), to, over);
  }

  // ---- what people do ------------------------------------------------------------------------------
  /** What becomes of it, where somebody is asked. */
  async does(press: Block): Promise<string | void> {
    if (press.disabled) return;
    const { to, put } = press, { panel } = this;
    // (What is sent asks for the device's owner itself.)
    if (typeof press.owner === "string" && typeof press.press !== "function" && !await panel.owner(press.owner)) return;
    if (typeof to === "string") return this.around.go?.(to as Place);
    if (put && typeof put === "object") for (const name in put) if (!this.goes(this.named(name), put[name])) panel.put(name, put[name]);
    if (typeof press.press !== "function") return;
    const typed = list(press.asks).filter((name) => this.fields.has(name)).map((name) => [name, panel.given(name)] as const);
    this.refuse({});
    const { what, fields } = await (press as unknown as Action).press();
    if (fields) this.refuse(fields);
    // What was typed for something that is done now, or on its way, is as the component says it again. (What was chosen stays chosen.)
    if (!press.looks && (what === "done" || what === "kept")) for (const [name, value] of typed) if (panel.given(name) === value) panel.put(name, this.said.get(name));
    return what;
  }
  /** Why something was refused, for each input that is wrong. It is said beside them, or where no block here does, wherever the application says such things. */
  private refuse(fields: Record<string, string | undefined>): void {
    if (!this.refused.size && !Object.keys(fields).length) return;
    this.refused = new Map(Object.entries(fields).filter((one): one is [string, string] => !!one[1]).map(([name, why]) => [this.named(name), why]));
    this.heard(REFUSED);
    const unsaid = [...this.refused].filter(([name]) => !this.tells.get(name));
    if (unsaid.length) this.around.tell?.(unsaid.map(([, why]) => why).join(" "));
  }
}
export const CANNOT = "/cannot";
