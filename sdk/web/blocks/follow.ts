// What goes along with a finger, and with how far somebody scrolled. A component says it beforehand, and it is done here on every
// frame: nobody is asked while the finger is down.
//
//   drag    how far somebody dragged a block is a number, under a name on the screen, and it comes to rest at one of its `stops`
//   scroll  so is how far a `scroll` was scrolled that has a `name`
//   sight   and how much of a block is in sight of the `scroll` that it is in
//   follow  where a block is, how large, how turned and how faint, by such a number: straight from one point to the next, held at the ends
//
// Only these five words can follow (`WORDS`): a browser moves what is drawn already, and lays nothing out again. What follows a scroll is
// handed to the browser once, and runs beside the page's own code, where there is a `ScrollTimeline`.
import type { Node, On } from "./index.ts";
import { along, type Block, ends, type Line, lines, nearest, number, seen, SCREEN, SIGHT, stops, WORDS, type Word } from "./says.ts";
import { colour } from "./look.ts";

type Axis = "x" | "y";
/** A block that can be dragged one way, and what is said of that. */
interface Grip { node: Node; axis: Axis; says: Block; name: string }
/** A finger that is down: where it began, or where it took hold, and what it has hold of. */
interface Hand { id: number; x: number; y: number; at: Element; grips: Grip[]; holds: Held[] | null; pulls?: Pulled; caught: boolean }
/** What a mouse scrolls across, with its button down: a finger does that without us. */
interface Pulled { node: Node; from: number; went: [number, number][] }
interface Held extends Grip { size: number; began: number; edge: number; went: [number, number][] }
interface Run { from: number; to: number; speed: number; begun: number; size: number; over?: () => void }
/** What this asks of whoever draws. */
export interface With {
  nodes: WeakMap<Element, Node>;
  top: HTMLElement;
  panel(): On;
  /** With the panel's name before it. */
  named(name: string): string;
  /** A finger took hold: it is no press any more. */
  held(): void;
  /** Does what is said at a stop. False: it was refused, or could not be asked for. */
  does(press: Block): Promise<boolean>;
}

const STILL = matchMedia("(prefers-reduced-motion:reduce)");
const across = ({ it }: Node): boolean => it.scroll.direction === "row";
const between = (v: number, least: number, most: number): number => Math.min(Math.max(v, least), most);
const short = (v: number): number => Math.round(v * 1000) / 1000;
/** How far it was scrolled, in points. */
const went = (node: Node): number => (across(node) ? node.el.scrollLeft : node.el.scrollTop);
/** Where it begins in what is scrolled, and how long it is there: as it was laid out, wherever it has been moved to since. */
function place(el: HTMLElement, scroll: Node): [number, number] {
  const row = across(scroll);
  // (A drawing has no such place of its own.)
  if (el.offsetWidth === undefined) { const at = el.getBoundingClientRect(), all = scroll.el.getBoundingClientRect(); return row ? [at.x - all.x + went(scroll), at.width] : [at.y - all.y + went(scroll), at.height]; }
  let begin = 0;
  for (let one: HTMLElement | null = el; one && one !== scroll.el; one = one.offsetParent as HTMLElement | null) begin += row ? one.offsetLeft : one.offsetTop;
  return [begin, row ? el.offsetWidth : el.offsetHeight];
}
/** Is there something in it to press that is called this? */
const pressed = (node: Node, label: string): boolean => node.kids.some((kid) => (kid.press && (kid.it.label ?? kid.it.text?.value) === label) || pressed(kid, label));
export class Follow {
  /** What follows, by name, and what each block of it says. */
  private by = new Map<string, Set<Node>>();
  private says = new Map<Node, { lines: Line[]; x: number; y: number }>();
  /** What can be dragged, by name, and what is scrolled. */
  private grips = new Map<string, Grip>();
  private scrolls = new Map<string, Node>();
  /** What goes by a scroll, in points of that: `goes`, where the browser moves it by itself. */
  private driven = new Map<Node, { scroll: Node; says: Line[]; lines: Line[]; is: string; at: [number, number]; goes?: Animation[] }>();
  /** How far those were scrolled that a block is in which goes by how much of it is in sight. */
  private sights = new Map<Node, number>();
  /**
   * What was measured of a scroll. All this is asked for once the browser has laid out what was drawn, and before anybody sees it: `sizes` is told then. It is kept
   * until something else is so large that others stand somewhere else for it, or was moved or given another style (`stale`: one in a scroll, or a scroll with all that is in it).
   */
  private known = new Map<Node, { unit: number; room: number }>();
  private stale = new Set<Node>();
  /** Whose size is watched, and whether it was laid out. */
  private watched = new WeakMap<Element, boolean>();
  private sizes = new ResizeObserver((all) => {
    for (const { target } of all) {
      // (What an app scrolls its screens in is no block.)
      const node = this.on.nodes.get(target) ?? this.scrolls.get(SCREEN);
      this.watched.set(target, true);
      if (node && (node.kind === "scroll" || !node.up)) this.stale.add(node);
      if (node?.up) this.stale.add(node.up.kind === "scroll" ? node.up : this.among(node));
    }
    this.measures();
  });
  /** It is to be looked at again before the next frame. */
  private due = false;
  private runs = new Map<string, Run>();
  /** Where each was when it last came to rest. */
  private rests = new Map<string, number>();
  private frame = 0;
  private hand?: Hand;
  private actions = new Map<Node, HTMLElement>();
  /** Those of a block that are seen now. */
  private shown?: [Node, HTMLElement];
  private readonly on: With;
  constructor(on: With, over: AbortSignal) {
    this.on = on;
    const { top } = on, hears = (name: string, does: (e: any) => void, where: EventTarget = top, more = {}): void => where.addEventListener(name, does, { signal: over, ...more });
    hears("pointerdown", (e) => this.down(e)); hears("pointermove", (e) => this.moves(e));
    for (const name of ["pointerup", "pointercancel"]) hears(name, (e) => this.lets(e), window);
    hears("dragstart", (e) => { if (this.hand) e.preventDefault(); });
    hears("scroll", ({ target }) => {
      for (const [name, node] of this.scrolls) if (node.el === target || (target === document && node.el === document.scrollingElement)) this.tells(name, node);
      for (const node of this.sights.keys()) if (node.el === target) { this.sights.set(node, went(node)); this.heard(SIGHT, node); }
      this.places();
    }, window, { capture: true, passive: true });
    hears("change", () => { for (const node of this.says.keys()) { this.stops(node); this.write(node); } this.measures(); }, STILL);
    over.addEventListener("abort", () => { cancelAnimationFrame(this.frame); this.sizes.disconnect(); });
  }

  // ---- what blocks say -----------------------------------------------------------------------------
  /** What a block says now of all this. */
  learn(node: Node): void {
    const { it, el, kind } = node, now = lines(it.follow, (name) => this.on.named(name)), was = this.says.get(node);
    for (const { name } of was?.lines ?? []) this.by.get(name)?.delete(node);
    if (now.length) { this.says.set(node, { lines: now, x: number(it.style?.translateX) ? it.style.translateX : 0, y: number(it.style?.translateY) ? it.style.translateY : 0 }); for (const { name } of now) this.by.get(name)?.add(node) ?? this.by.set(name, new Set([node])); } else this.says.delete(node);
    if (now.some(({ name }) => name === SCREEN)) this.screen();
    for (const [name, grip] of this.grips) if (grip.node === node) this.grips.delete(name);
    for (const axis of ["x", "y"] as const) {
      const says = it.drag?.[axis];
      if (typeof says?.name !== "string") continue;
      const name = this.on.named(says.name);
      this.grips.set(name, { node, axis, says, name });
      if (!number(this.value(name))) this.on.panel().put(name, between(0, ...ends(says)));
      if (!this.runs.has(name) && !this.hand?.holds) this.rests.set(name, this.at(name));
    }
    this.offer(node);
    const scroll = kind === "scroll" && typeof it.scroll.name === "string" ? this.on.named(it.scroll.name) : undefined;
    for (const [name, one] of this.scrolls) if (one === node && name !== scroll) { this.scrolls.delete(name); this.unwatch(el); }
    if (scroll && this.scrolls.get(scroll) !== node) { this.scrolls.set(scroll, node); this.watch(el); if (!it.scroll.ofAll && !number(this.value(scroll))) this.on.panel().put(scroll, 0); }
    if (now.length || was || scroll) this.again();
  }
  /** Those in it stand somewhere else now, or it looks otherwise; and those `beside` it. */
  moved(node: Node, beside = false): void {
    if (!this.scrolls.size && !this.by.size) return;
    if (beside && node.up) node = node.up;
    if (node.kind === "scroll") this.stale.add(node);
    for (let at: Node | undefined = node; at?.up; at = at.up) if (at.up.kind === "scroll") this.stale.add(at);
    this.again();
  }
  private again(): void { if (!this.due) { this.due = true; queueMicrotask(() => { this.due = false; this.measures(); }); } }
  private watch(el: Element): void { if (!this.watched.has(el)) { this.watched.set(el, false); this.sizes.observe(el); } }
  private unwatch(el: Element): void { this.watched.delete(el); this.sizes.unobserve(el); }
  private measures(): void {
    for (const node of this.stale) this.known.delete(node);
    for (const [name, node] of this.scrolls) if (node.it.scroll.ofAll) { for (const { el } of node.kids) this.watch(el); if (this.stale.has(node) && this.watched.get(node.el)) this.tells(name, node); }
    for (const node of this.says.keys()) this.drive(node);
    this.stale.clear();
    for (const scroll of this.sights.keys()) if (!scroll.el.isConnected) this.sights.delete(scroll);
  }
  /** What is known of a scroll, or nothing before it was laid out. */
  private size(scroll: Node): { unit: number; room: number } | undefined {
    if (!this.known.has(scroll)) {
      this.watch(scroll.el);
      if (!this.watched.get(scroll.el)) return;
      this.known.set(scroll, { unit: this.unit(scroll), room: across(scroll) ? scroll.el.clientWidth : scroll.el.clientHeight });
    }
    return this.known.get(scroll);
  }
  /** How far it is scrolled. Of all there is to scroll, where it counts that, and nothing where all of it fits. */
  private tells(name: string, node: Node): void {
    const unit = this.unit(node), far = Math.max(0, went(node));
    // (A browser rounds how much there is to scroll, and how far it was scrolled, each by itself.)
    const at = !unit ? undefined : !node.it.scroll.ofAll ? short(far / unit) : unit - far < 1 ? 1 : Math.round((far / unit) * 1e5) / 1e5;
    if (this.value(name) !== at) this.on.panel().put(name, at);
  }
  /** Somebody goes by how far the screen was scrolled: the page, or whatever an app scrolls its screens in. */
  screen(): void {
    if (this.scrolls.has(SCREEN)) return;
    let el = this.on.top.parentElement;
    while (el && !(el !== document.body && /auto|scroll/.test(getComputedStyle(el).overflowY))) el = el.parentElement;
    const at = el ?? document.scrollingElement as HTMLElement;
    this.scrolls.set(SCREEN, { el: at, it: { scroll: {} } } as unknown as Node); this.watch(at); this.on.panel().put(SCREEN, at.scrollTop);
  }
  /** It is not there any more, and neither is how far it was dragged: whoever comes under that name begins anew. */
  forget(node: Node): void {
    for (const { name } of this.says.get(node)?.lines ?? []) this.by.get(name)?.delete(node);
    this.unwatch(node.el);
    this.driven.delete(node); this.says.delete(node); this.actions.delete(node);
    for (const [name, one] of this.grips) if (one.node === node) { this.grips.delete(name); this.runs.delete(name); this.on.panel().put(name, undefined); }
    for (const [name, one] of this.scrolls) if (one === node) { this.scrolls.delete(name); this.unwatch(node.el); }
  }
  /** Does this change on every frame, while somebody's finger is down? */
  quick(name: string): boolean { return this.grips.has(name) || this.scrolls.has(name); }
  /** Said by a press: it goes there, and is seen to. False: that is no number. */
  goes(name: string, to: unknown): boolean {
    const grip = this.grips.get(name), scroll = this.scrolls.get(name);
    if (!number(to)) return false;
    if (!grip && !scroll) {
      const was = this.value(name);
      this.on.panel().put(name, to);
      // What can be dragged came with it: a sheet comes up, from where it was to where it is to be. (Where it was, exactly, it may not be there.)
      const came = this.grips.get(name);
      if (came && number(was) && was !== to && !STILL.matches) { this.rests.set(name, to); this.on.panel().put(name, to + (was - to) * 0.999); this.run(came, between(to, ...ends(came.says)), 0, () => this.offers(came.node)); }
    } else if (grip) this.run(grip, between(to, ...ends(grip.says)), 0, () => this.rests.set(name, to));
    else scroll!.el.scrollTo({ [across(scroll!) ? "left" : "top"]: to * this.unit(scroll!), behavior: STILL.matches ? "instant" : "smooth" });
    return true;
  }

  // ---- what follows --------------------------------------------------------------------------------
  private value(name: string): unknown { return this.on.panel().given(name); }
  private at(name: string): number { const value = this.value(name); return number(value) ? value : 0; }
  /** Another number under this name. */
  heard(name: string, scroll?: Node): void {
    for (const node of this.by.get(name) ?? []) { const by = this.driven.get(node); if ((!scroll || by?.scroll === scroll) && (!by?.goes || this.hides(by.lines))) this.write(node); }
  }
  /** It may come to be seen by nobody: that it is not to be pressed then, a browser that moves it by itself does not know. */
  private hides(lines: Line[]): boolean { return lines.some(({ word, to }) => word === "opacity" && to!.includes(0)); }
  /** What a word is now. Whoever wants less motion sees a block at one of its points and nowhere between them, unless it is under their finger. */
  private now(node: Node, line: Line, i: number): number {
    const { from, to, name, word } = line;
    // (By how much of it is in sight: then all of it is.)
    if (name === SIGHT) { const by = this.driven.get(node); return by && !(STILL.matches && word !== "opacity") ? along(by.lines[i]!, this.sights.get(by.scroll) ?? 0) : along(line, 0); }
    const at = this.at(name), still = STILL.matches && from && word !== "opacity" && !this.hand?.holds?.some((one) => one.name === name);
    return along({ from, to }, still ? from.reduce((best, one) => (Math.abs(one - at) < Math.abs(best - at) ? one : best)) : at);
  }
  private write(node: Node): void {
    const all = this.look(node), { style } = node.el;
    for (const name in all) if (style.getPropertyValue(name) !== all[name]) style.setProperty(name, all[name]!);
  }
  /** What a block that follows is now, in CSS's words. */
  look(node: Node): Record<string, string> {
    const { lines, x, y } = this.says.get(node) ?? { lines: [], x: 0, y: 0 }, all: Record<string, string> = {};
    let across = `${x}px`, down = `${y}px`;
    for (const [i, line] of lines.entries()) {
      const v = this.now(node, line, i), far = line.share ? `${short(v * 100)}%` : `${short(v)}px`;
      if (line.word === "translateX") across = far; else if (line.word === "translateY") down = far; else all[line.word] = line.word === "rotate" ? `${short(v)}deg` : `${short(v)}`;
      // What nobody sees is neither pressed nor heard.
      if (line.word === "opacity") all.visibility = v > 0 ? "inherit" : "hidden";
    }
    if (lines.some(({ word }) => WORDS[word] === "translate")) all.translate = `${across} ${down}`;
    return all;
  }
  /** What it is told besides: that nothing smooths what follows, and which way a finger is the page's own. */
  css(node: Node): string {
    const { drag, transition } = node.it, words = new Set((this.says.get(node)?.lines ?? []).map(({ word }) => WORDS[word]));
    let all = Object.entries(this.look(node)).map(([name, value]) => `${name}:${value};`).join("");
    if (words.size) all += `transition:${[...(number(transition) ? [`all ${transition}ms ease`] : []), ...[...words].map((word) => `${word} 0s`)].join()};`;
    if (drag) all += `${node.face ? "" : "cursor:grab;"}touch-action:${drag.x ? (drag.y ? "none" : "pan-y") : "pan-x"};user-select:none;-webkit-user-select:none;`;
    return all;
  }
  private stops(node: Node): void { for (const one of this.driven.get(node)?.goes ?? []) one.cancel(); this.driven.delete(node); }
  /** The one in a scroll that a block is, or is in. */
  private among(node: Node): Node { while (node.up && node.up.kind !== "scroll") node = node.up; return node; }
  /** What follows a scroll, and nothing else, the browser does by itself: it is told all the points, once, and again when they are others. */
  private drive(node: Node): void {
    const { lines, x, y } = this.says.get(node)!, among = lines.some(({ name }) => name === SIGHT) ? this.among(node) : undefined, sight = among?.up, was = this.driven.get(node);
    // (Outside of any scroll all of it is in sight.)
    const scrolls = new Set(lines.flatMap(({ name }) => (name === SIGHT ? sight ?? [] : [this.scrolls.get(name)]))), scroll = sight ?? [...scrolls].find((one) => one);
    if (!scroll) { if (was) { this.stops(node); this.write(node); } return; }
    const same = was?.scroll === scroll && !this.stale.has(scroll) && !(among && this.stale.has(among));
    if (same && was.says === lines) return;
    // Where it stands goes by how large those beside it are, and those beside what it is in.
    if (sight) for (let at = node; at !== sight; at = at.up!) for (const { el } of at.up!.kids) this.watch(el);
    const size = this.size(scroll);
    if (!size || (sight && !this.watched.get(node.el))) return;
    const { unit, room } = size, at = same ? was.at : sight ? place(node.el as HTMLElement, scroll) : [0, 0] as [number, number], [begin, long] = at;
    if (sight && !(same && this.sights.has(sight))) this.sights.set(sight, went(sight));
    const now = lines.map((line) => (line.name === SIGHT ? { ...line, ...(sight ? seen(line, begin, long, room) : { from: [0], to: [along(line, 0)] }) } : line.from ? { ...line, from: line.from.map((at) => at * unit) } : line));
    // (What goes by two scrolls, or by a finger as well, is moved here.)
    const alone = scrolls.size === 1 && unit > 0 && !STILL.matches && "ScrollTimeline" in window && now.every(({ from }) => from), is = alone ? JSON.stringify(now) : "";
    if (is && was?.goes && was.is === is && was.scroll === scroll) { was.says = lines; was.at = at; return; }
    this.stops(node); this.driven.set(node, { scroll, says: lines, lines: now, is, at });
    if (!alone) return this.write(node);
    const timeline = new (window as any).ScrollTimeline({ source: scroll.el, axis: across(scroll) ? "x" : "y" });
    this.driven.get(node)!.goes = [...new Set(now.map(({ word }) => WORDS[word]))].map((word) => {
      // (Across and down are one word in CSS. What jumps at a point is there twice; and one point more before the first, for a jump there.)
      const all = now.filter((line) => WORDS[line.word] === word), points = [...new Set(all.flatMap(({ from }) => [from![0]! - 1, ...from!]))].sort((a, b) => a - b), first = points[0]!, far = points.at(-1)! - first;
      const says = (at: number): string => {
        const goes = (which: Word, still: number): string => { const line = all.find((one) => one.word === which); return line ? (line.share ? `${along(line, at) * 100}%` : `${along(line, at)}px`) : `${still}px`; };
        return word === "translate" ? `${goes("translateX", x)} ${goes("translateY", y)}` : `${along(all[0]!, at)}${word === "rotate" ? "deg" : ""}`;
      };
      const frames = points.flatMap((at) => [...(all.some(({ from }) => from!.filter((one) => one === at).length > 1) ? [at - 1e-6] : []), at].map((one) => ({ offset: (one - first) / far, [word]: says(one) })));
      return node.el.animate(frames, { timeline, fill: "both", rangeStart: `${first}px`, rangeEnd: `${first + far}px` } as KeyframeAnimationOptions);
    });
    if (this.hides(now)) this.write(node);
  }
  /** How many points one of its number is: of all there is to scroll, where it counts that. */
  private unit({ it: { scroll }, el }: Node): number {
    const row = scroll.direction === "row";
    if (scroll.ofAll) { const more = row ? el.scrollWidth - el.clientWidth : el.scrollHeight - el.clientHeight; return more > 1 ? more : 0; }
    return scroll.ofSize ? (row ? el.clientWidth : el.clientHeight) || 1 : 1;
  }

  // ---- a finger ------------------------------------------------------------------------------------
  private down(e: PointerEvent): void {
    if (e.button || !e.isPrimary) return;
    const grips: Grip[] = [];
    let pulls: Pulled | undefined;
    for (let el = e.target as Element | null; el && el !== this.on.top; el = el.parentElement) {
      if (/^(input|select|textarea)$/.test(el.localName)) return;
      const node = this.on.nodes.get(el);
      if (node) for (const grip of this.grips.values()) if (grip.node === node && !grips.some((one) => one.axis === grip.axis)) grips.push(grip);
      if (e.pointerType === "mouse" && node?.kind === "scroll" && across(node) && !pulls && !grips.some(({ axis }) => axis === "x") && el.scrollWidth > el.clientWidth) pulls = { node, from: el.scrollLeft, went: [] };
    }
    if (!grips.length && !pulls) return;
    // What is on its way stays under the finger.
    const caught = grips.filter(({ name }) => this.runs.delete(name)).length > 0;
    this.hand = { id: e.pointerId, x: e.clientX, y: e.clientY, at: e.target as Element, grips, holds: null, pulls, caught };
  }
  private moves(e: PointerEvent): void {
    const { hand } = this;
    if (hand?.id !== e.pointerId) return;
    if (!hand.holds) {
      const x = e.clientX - hand.x, y = e.clientY - hand.y;
      if (Math.hypot(x, y) < 6) return;
      const first = hand.grips.find(({ axis }) => axis === (Math.abs(x) > Math.abs(y) ? "x" : "y"));
      if (hand.pulls && Math.abs(x) > Math.abs(y)) {
        // (While it stops at each, it would stop at each on every frame.)
        const { el } = hand.pulls.node as { el: HTMLElement };
        el.style.scrollSnapType = "none"; el.setPointerCapture(e.pointerId); hand.holds = [];
      } else {
        if (!first || (e.pointerType === "touch" && this.inside(hand.at, first))) return this.lets(e, true);
        hand.holds = hand.grips.filter(({ node }) => node === first.node).map((grip) => this.holds(grip));
        first.node.el.setPointerCapture(e.pointerId); this.lifts(hand.holds, true);
      }
      this.on.held();
      // (Without the way that it took to be sure, or what is dragged would jump by it. A browser says a finger moved only after some 15 points.)
      hand.x += between(x, -16, 16); hand.y += between(y, -16, 16);
    }
    if (hand.pulls && !hand.holds.length) {
      const { node: { el }, from, went } = hand.pulls;
      el.scrollLeft = from - (e.clientX - hand.x); went.push([e.timeStamp, el.scrollLeft]);
      if (went.length > 6) went.shift();
    }
    for (const one of hand.holds) {
      const far = (one.axis === "x" ? e.clientX - (one.says.jump ? one.edge : hand.x) : e.clientY - (one.says.jump ? one.edge : hand.y)) / one.size, at = between((one.says.jump ? 0 : one.began) + far, ...ends(one.says));
      one.went.push([e.timeStamp, at]);
      if (one.went.length > 6) one.went.shift();
      this.on.panel().put(one.name, at);
    }
  }
  private holds(grip: Grip): Held {
    const { left, top } = grip.node.el.getBoundingClientRect(), { offsetWidth, offsetHeight } = grip.node.el as HTMLElement, x = grip.axis === "x";
    // (What jumps to the finger counts from inside its padding: beside its edge there is still something to press.)
    const [before, after] = grip.says.jump ? [x ? "paddingLeft" : "paddingTop", x ? "paddingRight" : "paddingBottom"].map((side) => parseFloat(getComputedStyle(grip.node.el)[side as "paddingLeft"]) || 0) as [number, number] : [0, 0];
    return { ...grip, size: grip.says.ofSize ? (x ? offsetWidth : offsetHeight) - before - after || 300 : 1, began: this.at(grip.name), edge: (x ? left : top) + before, went: [] };
  }
  /** Is there something under the finger, inside of what is dragged, that scrolls the same way? Then that is what moves. */
  private inside(from: Element, { node, axis }: Grip): boolean {
    for (let el: Element | null = from; el && el !== node.el; el = el.parentElement) if (this.on.nodes.get(el)?.kind === "scroll" && (axis === "x" ? el.scrollWidth > el.clientWidth : el.scrollHeight > el.clientHeight)) return true;
    return false;
  }
  private lets(e: PointerEvent, no = false): void {
    const { hand } = this;
    if (hand?.id !== e.pointerId) return;
    this.hand = undefined;
    if (!hand.holds) {
      // (Touched and let go: what jumps goes there, and what was on its way goes on.)
      const jumps = !no && e.type === "pointerup" ? hand.grips.filter(({ says }) => says.jump) : [];
      for (const grip of hand.caught || jumps.length ? hand.grips : []) { const held = this.holds(grip); this.rest(held, jumps.includes(grip) ? ((grip.axis === "x" ? e.clientX : e.clientY) - held.edge) / held.size : this.at(grip.name), 0); }
      return;
    }
    const speed = (went: [number, number][]): number => { const recent = went.filter(([time]) => e.timeStamp - time < 80), [first] = recent, last = recent.at(-1); return first && last && last[0] > first[0] && e.type === "pointerup" ? (last[1] - first[1]) / (last[0] - first[0]) : 0; };
    if (hand.pulls && !hand.holds.length) this.pulled(hand.pulls.node, speed(hand.pulls.went));
    for (const one of hand.holds) this.rest(one, e.type === "pointerup" ? this.at(one.name) : this.rests.get(one.name) ?? one.began, speed(one.went));
  }
  /** Where a mouse lets go of what it scrolled, it goes on as far as it was fast, and stops at one where it stops at each. */
  private pulled({ el, kids, it }: Node, speed: number): void {
    const { left } = el.getBoundingClientRect(), room = parseFloat(getComputedStyle(el).scrollPaddingLeft) || 0, to = el.scrollLeft + speed * 200;
    // (Those that begin past the end are all reached there.)
    const last = el.scrollWidth - el.clientWidth, all = kids.filter(({ el }) => el.isConnected).map((kid) => Math.min(last, el.scrollLeft + kid.el.getBoundingClientRect().left - left - room));
    const over = (): void => { (el as HTMLElement).style.scrollSnapType = `x ${it.scroll.snap ? "mandatory" : "none"}`; };
    el.addEventListener("scrollend", over, { once: true });
    el.scrollTo({ left: it.scroll.snap ? all.reduce((best, one) => (Math.abs(one - to) < Math.abs(best - to) ? one : best), all[0] ?? to) : to, behavior: STILL.matches ? "instant" : "smooth" });
  }
  /** It comes to rest at the stop where it would have got to, and what that one says is done. Where that is refused, it goes back. */
  private rest(one: Held, at: number, speed: number): void {
    const { says, name } = one, was = this.rests.get(name) ?? one.began, stop = nearest(stops(says), at + speed * 150);
    this.run(one, stop ? stop.at : between(at + speed * 100, ...ends(says)), speed, () => this.rested(one, stop, was));
  }
  private rested(one: Grip, stop: Block | undefined, was: number): void {
    this.rests.set(one.name, this.at(one.name)); this.offers(one.node);
    if (stop?.press && stop.at !== was) void this.on.does(stop.press).then((yes) => { if (!yes && this.grips.has(one.name)) this.run(one, was, 0, () => this.rests.set(one.name, was)); });
  }
  /** As a spring that does not swing, from as fast as it was: a third of a second. */
  private run(grip: Grip, to: number, speed: number, over: () => void): void {
    const from = this.at(grip.name), { size } = this.holds(grip);
    if (STILL.matches || Math.abs(to - from) * size < 0.5) { this.runs.delete(grip.name); this.on.panel().put(grip.name, to); this.lifts([grip], false); return over(); }
    this.lifts([grip], true);
    this.runs.set(grip.name, { from, to, speed, begun: performance.now(), size, over });
    this.frame ||= requestAnimationFrame((now) => this.step(now));
  }
  private step(now: number): void {
    this.frame = 0;
    for (const [name, { from, to, speed, begun, size, over }] of [...this.runs]) {
      const time = Math.max(0, now - begun), off = from - to, left = (off + (speed + STIFF * off) * time) * Math.exp(-STIFF * time), grip = this.grips.get(name);
      // (Thrown hard it would go beyond where it is to be: there it stops.)
      const done = Math.abs(left) * size < 0.3 || left * off < 0;
      if (done) this.runs.delete(name);
      this.on.panel().put(name, done ? to : to + left);
      if (done) { if (grip) this.lifts([grip], false); over?.(); }
    }
    if (this.runs.size) this.frame ||= requestAnimationFrame((then) => this.step(then));
  }
  /** What moves is drawn by itself while it does. */
  private lifts(grips: Grip[], up: boolean): void { for (const { name } of grips) for (const { el } of this.by.get(name) ?? []) el.classList.toggle("appd-lifted", up); }

  // ---- who does not drag ---------------------------------------------------------------------------
  /** What there is to do for whoever goes by keys, by ear or by voice: each stop that has a label, unless the component has a button of its own for it in the same block. */
  private labelled(node: Node): { stop: Block; name: string }[] {
    return (["x", "y"] as const).flatMap((axis) => { const says = node.it.drag?.[axis]; return typeof says?.name === "string" ? stops(says).filter((one) => one.label && !pressed(node, one.label)).map((stop) => ({ stop, name: this.on.named(says.name) })) : []; });
  }
  /** A button for each of them. Seen while one is focused, and then above all else on the screen, beside the block and not on it. */
  private offer(node: Node): void {
    const all = this.labelled(node);
    let at = this.actions.get(node);
    if (!all.length) { at?.remove(); this.actions.delete(node); return; }
    if (!at) {
      this.actions.set(node, (at = document.createElement("div"))); at.className = "appd-stops"; at.setAttribute("role", "toolbar"); at.popover = "manual";
      at.addEventListener("keydown", (e) => {
        const all = [...at!.children] as HTMLElement[], i = all.indexOf(e.target as HTMLElement), next = { ArrowRight: i + 1, ArrowDown: i + 1, ArrowLeft: i - 1, ArrowUp: i - 1, Home: 0, End: all.length - 1 }[e.key];
        if (next === undefined) return;
        e.preventDefault(); all[next]?.focus();
        // Where nothing is done but to go there, the arrows go there: along a chart, say.
        if (all[next]?.dataset.goes) all[next]!.click();
      });
      at.addEventListener("click", (e) => {
        e.stopPropagation();
        const { stop, name } = this.labelled(node)[[...at!.children].indexOf(e.target as Element)] ?? {}, grip = this.grips.get(name!);
        if (stop && grip) this.run(grip, stop.at, 0, () => this.rested(grip, stop, this.rests.get(name!) ?? NaN));
      });
      at.addEventListener("focusin", () => { if (!at!.matches(":popover-open")) at!.showPopover(); this.shown = [node, at!]; this.places(); });
      at.addEventListener("focusout", (e) => { if (at!.contains(e.relatedTarget as Element | null)) return; this.shown = undefined; if (at!.matches(":popover-open")) at!.hidePopover(); });
    }
    if (node.it.label) at.setAttribute("aria-label", node.it.label);
    // (Drawn again, they stay the same buttons, or whoever is on one of them would be nowhere.)
    const now = all.map(({ stop, name }) => `${name} ${stop.at}`);
    while (at.children.length > now.length) at.lastElementChild!.remove();
    now.forEach((is, i) => {
      const button = (at!.children[i] ?? at!.appendChild(document.createElement("button"))) as HTMLButtonElement, { label, press } = all[i]!.stop;
      button.type = "button"; if (button.textContent !== label) button.textContent = label; button.dataset.at = is; if (press) delete button.dataset.goes; else button.dataset.goes = "1";
    });
    if (at.parentElement !== node.el) node.el.append(at);
    this.offers(node);
  }
  /** Under the block, or over it where there is no room below. */
  private places(): void {
    if (!this.shown) return;
    const [{ el }, at] = this.shown, block = el.getBoundingClientRect(), { offsetWidth: wide, offsetHeight: high } = at, below = block.bottom + 8 + high <= innerHeight;
    at.style.left = `${between(block.left, 8, Math.max(8, innerWidth - wide - 8))}px`; at.style.top = `${between(below ? block.bottom + 8 : block.top - 8 - high, 8, innerHeight - high - 8)}px`;
  }
  /** Which of them it is at. */
  private offers(node: Node): void {
    const all = [...this.actions.get(node)?.children ?? []] as HTMLElement[], at = all.find(({ dataset }) => { const [name, stop] = dataset.at!.split(" "); return this.rests.get(name!) === Number(stop); });
    for (const one of all) { one.tabIndex = one === (at ?? all[0]) ? 0 : -1; if (one === at) one.setAttribute("aria-current", "true"); else one.removeAttribute("aria-current"); }
  }
}
/** What moves, and the buttons for whoever does not drag. They are seen while one of them is focused, with a line around the block they are of; of many, only that one. */
export const STOPS = `
:has(>.appd-stops:popover-open){outline:2px solid ${colour("accent")};outline-offset:-2px}
.appd-lifted{will-change:translate,scale,rotate,opacity}
.appd-stops{position:fixed;inset:auto;margin:0;display:flex;flex-wrap:wrap;gap:4px;padding:6px;border:0;border-radius:12px;background:${colour("paper")};color:${colour("ink")};box-shadow:0 2px 12px #0004}
.appd-stops:not(:popover-open){position:absolute;width:1px;height:1px;padding:0;overflow:hidden;clip-path:inset(50%)}
.appd-stops>button{font:inherit;font-size:.875rem;font-weight:500;line-height:1.2;padding:8px 12px;border:0;border-radius:8px;color:inherit;background:none}
.appd-stops>button:focus{outline:2px solid ${colour("accent")}}.appd-stops:has(>:nth-child(6))>button:not(:focus){position:absolute;clip-path:inset(50%)}
`;
/** How hard the spring pulls, for each millisecond. */
const STIFF = 0.018;
