// Blocks: what a component draws itself, out of small parts, with the page's own elements.
//
//   draw(element, blocks, panel, { href, go, pieces: { scanner: (at, piece) => … } });
//   room(main, screen.view);   // where main has an element for each of the screen's panels
//
// Called again with what is there now, it brings the element up to date: a block that is the same object as before is left alone, one that is
// another is changed in place, and one with a `key` is found again wherever it is now. So a field that somebody types into stays that field.
// What has a `press` is a real button or a link, and an input is a real input. What is `null` is the same as not there. A block that nothing here knows, and a piece that the
// application has nothing for (`pieces`), is replaced by its `fallback`, or left out. One that cannot be drawn takes no other with it.
import type { Action, Panel, Place, ScreenView } from "../src/index.ts";
// (Loaded with the rest, a quarter of it all: it also says where things rest, so a screen that needs it would wait for a file of its own before anything is drawn.)
import { Follow, STOPS } from "./follow.ts";
import { BASE, css, dress, wide, type Style, type Theme } from "./look.ts";
import { about, acts, agrees, type Block, called, doing, INPUTS, kindOf, list, meets, named, number, offers, read, SCREEN, states, tells, which, whys, within, written } from "./says.ts";

export { colour, dress } from "./look.ts";
export type { Block } from "./says.ts";
/** What is asked of the panel that the blocks are in. */
export type On = Pick<Panel, "id" | "place" | "put" | "given" | "heeds" | "more" | "sees" | "away" | "owner" | "asked" | "handed" | "takes">;
/** What a piece of the application's own is given. */
export interface Told {
  /** What its component tells it. What stands under a name there (`{ "$value": "code" }`) is that value. */
  readonly says: any;
  /** Draws blocks in it: what is pressed or typed there works as everywhere. None: whoever called is done with that element. */
  draw(at: HTMLElement, blocks: readonly Block[]): void;
  /** Something happened, `happened("found", { code })`: these values stand under their names as what somebody chose, and what the component
   *  said for that (`"on": { "found": … }`) is done, if it said something. */
  happened(name: string, values?: Record<string, unknown>): void;
  /** What a name on the screen has, and to change it. */
  value(name: string): unknown;
  put(name: string, value: unknown): void;
  /** It cannot be here after all: its `fallback` is drawn, until the screen is opened again. */
  cannot(): void;
}
/** An application's own piece among the blocks: called to draw it into the element, and again with the same two whenever its component tells it something
 *  else, or something else stands under a name that it is told, or under the `name` that it says (`says.name`). How large it is the block's `style` says; where that says no height, the piece does, by what it puts
 *  into the element: the element's own `style` is the block's, and what a piece writes there does not stay. What it returned last is called when it is gone. */
export type PieceView = (at: HTMLElement, piece: Told) => (() => void) | void;
export interface Around {
  /** What draws a `piece` among the blocks, by the name that components call it. */
  pieces?: Record<string, PieceView>;
  /** The address of a place, and how to go there: the app's. */
  href?: (place: string) => string;
  go?: (place: Place) => void;
  /** Where pictures are that are named by a key. */
  media?: string;
  theme?: Theme;
  /** Say why something was refused that no block here says. */
  tell?: (why: string) => void;
}

/** A block, and the element that it is drawn as. @internal */
export interface Node {
  /** As it came, and what of it is drawn: itself, or what is in its `fallback`. */
  block: Block; it: Block; kind: string; tag: string;
  el: HTMLElement | SVGElement;
  /** What is pressed: the element itself, or what lies under everything in it, where there is more to press. */
  face?: Element;
  up?: Node; kids: Node[];
  /** What a press does, where it does something. */
  press?: Block;
  shown: boolean; pressed: boolean; focused: boolean; hover: boolean;
  /** Its class without its look and with it, and what stands on the element itself. */
  is?: string; worn?: string; css: string;
  /** The names of what was put, and of what was refused, that it goes by. */
  names: string[];
  /** Which of its conditions hold, where one of them goes by something that changes on every frame. */
  so?: string;
  /** It keeps those beside it at a distance of its own. */
  apart?: boolean;
  /** It can be dragged, is scrolled under a name, or goes along with something that is. */
  follows?: boolean;
  /** What the component said these names have. */
  said?: Map<string, unknown>;
  ends?: (() => void) | void;
  /** What a piece of the application's own was told, and the places in it where there are blocks. */
  told?: { says: any } & Omit<Told, "says">;
  /** It is told what stands under a name. */
  fills?: boolean;
  places?: Map<HTMLElement, readonly Block[]>;
  /** How high those of its children are thought to be that nobody saw yet. */
  far?: string;
  /** How many of a table's columns have no room. */
  less?: number;
}

const TAGS: Record<string, string> = { row: "div", column: "div", layers: "div", over: "dialog", grid: "div", scroll: "div", table: "div", text: "div", image: "img", path: "svg", input: "input", switch: "input", slider: "input", choice: "select", piece: "div" };
const SVG = "http://www.w3.org/2000/svg";
/** Where it begins and ends in the window, down it or across. */
const edges = ({ el }: Node, down: boolean): [number, number] => { const { top, bottom, left, right } = el.getBoundingClientRect(); return down ? [top, bottom] : [left, right]; };
/** Which of these, that stand one after the other, are between two places in the window: the first, and the one after the last. */
const between = (kids: readonly Node[], down: boolean, from: number, to: number): [number, number] => {
  let low = 0, high = kids.length;
  while (low < high) { const mid = (low + high) >> 1; if (edges(kids[mid]!, down)[1] <= from) low = mid + 1; else high = mid; }
  let end = low;
  while (end < kids.length && edges(kids[end]!, down)[0] < to) end++;
  return [low, end];
};
/** What may be long, and leaves to the browser what is far down it. (Not a table: how wide its columns are goes by every row.) */
const LONG = new Set(["", "column", "grid", "scroll"]);
/** What stays in sight or goes along with a finger, and what may be seen beyond a thing's edges when it is inside it. */
const REACHES = /"(sticky|over|follow|drag|boxShadow|rotate|translate[XY]|margin\w*)":|"scale":(?!0\.|[01]\b(?!\.))/;
/** Would something of it be cut off, or be missing, where only what is near is laid out? (Its own shadow is not, nor itself as it changes its size.) */
const reaches = ({ style, states, ...rest }: Block): boolean => REACHES.test(JSON.stringify(rest));
const STILL = matchMedia("(prefers-reduced-motion:reduce)");
const roots = new WeakMap<Element, Root>();
let dressed = false, ids = 0;

function based(): void { if (dressed) return; const sheet = new CSSStyleSheet(); sheet.replaceSync(BASE + STOPS); document.adoptedStyleSheets.push(sheet, looks = new CSSStyleSheet()); dressed = true; }
let looks: CSSStyleSheet;
const classes = new Map<string, string>();
/** The class for a look, from the second block on that has it: a browser reads it once then, and not for each. Where there are very many looks, the later ones have none. */
function classed(look: string): string | undefined {
  const had = classes.get(look);
  if (had !== "") { if (had === undefined && look && classes.size < 2000) classes.set(look, ""); return had; }
  const name = `appd-look-${looks.cssRules.length}`;
  // (Its name four times: it counts more than all that is so before a component says anything.)
  looks.insertRule(`${`.${name}`.repeat(4)}{${look}}`, looks.cssRules.length); classes.set(look, name);
  return name;
}
/** A shape that was drawn is copied for whoever has the same: a star is there two hundred times. */
const shapes = new Map<string, Element>();
function shape({ viewBox, fit, d }: Block): SVGElement {
  const key = `${viewBox} ${fit} ${d}`;
  let one = shapes.get(key);
  if (!one) {
    one = document.createElementNS(SVG, "svg"); one.appendChild(document.createElementNS(SVG, "path")); outlined(one, { viewBox, fit, d });
    if (shapes.size >= 200) shapes.clear();
    shapes.set(key, one);
  }
  return one.cloneNode(true) as SVGElement;
}
function outlined(svg: Element, { viewBox, fit, d }: Block): void {
  const path = svg.firstElementChild!;
  set(svg, "viewBox", list(viewBox).map(Number).join(" ")); set(svg, "preserveAspectRatio", fit === "fill" ? "none" : fit === "cover" ? "xMidYMid slice" : undefined); set(path, "d", d); set(path, "pathLength", 1);
}
/** The room that a screen has around its panels, as whose it is said, in the element that has one for each of them, in their order. Where nobody said any, it is as the page has it. */
export function room(at: HTMLElement, { gap, padding, panels }: Pick<ScreenView, "gap" | "padding" | "panels">): void {
  based();
  at.classList.toggle("appd-room", number(gap) || number(padding));
  for (const [name, much] of [["--appd-gap", gap], ["--appd-padding", padding]] as const) at.style.setProperty(name, `${much ?? 0}px`);
  panels.forEach(({ edge }, i) => at.children[i]?.classList.toggle("appd-edge", !!edge));
}
/** Draws these blocks in an element, or brings what is there up to date. */
export function draw(at: HTMLElement, blocks: readonly Block[], panel: On, around: Around = {}): void {
  based();
  let root = roots.get(at);
  if (!root) roots.set(at, (root = new Root(at)));
  root.draw(blocks, panel, around);
}
/** Nothing of it is shown any more. */
export function end(at: HTMLElement): void { roots.get(at)?.ends(); roots.delete(at); }

/** The name under which more is heard of what was agreed to. */
const heard = (one: Block): string | undefined => { const id = agrees(one); return id === undefined ? undefined : about(id); };
const set = (el: Element, name: string, value: unknown): void => { if (value === undefined || value === null || value === false || value === "") el.removeAttribute(name); else if (el.getAttribute(name) !== String(value)) el.setAttribute(name, String(value)); };
const NONE: string[] = [];
/** What of a kind decides how it looks, beside its style. */
const OF: Record<string, string[]> = { grid: ["columns", "minColumn"], scroll: ["direction", "snap"], image: ["fit"], path: ["viewBox"] };
/** The columns of a table that have no room, if so many have none: whoever has the highest `rank` goes first. */
const without = ({ it, less = 0 }: Node): Set<number> => new Set(list(it.table.columns).map((one, i) => [one?.rank, i] as const).filter(([rank]) => number(rank)).sort(([a], [b]) => b - a).slice(0, less).map(([, i]) => i));
/** The page's events that somebody has seen to already: there may be blocks in a piece in a block. */
const seen = new WeakSet<Event>();

class Root {
  private top: Node;
  private nodes = new WeakMap<Element, Node>();
  private heeds = new Map<string, Set<Node>>();
  private panel!: On;
  private around!: Around;
  private off?: () => void;
  private drawn = false;
  /** Why what is in an input was refused, by its name: until something is pressed again. */
  private refused = new Map<string, string>();
  /** The inputs that is about, and what is around them. */
  private wrong = new Set<Node>();
  /** What says how long ago something was goes on counting. */
  private counts = new Set<Node>();
  private clock = setInterval(() => { for (const node of this.counts) if (node.el.isConnected) this.words(node); else this.counts.delete(node); }, 10_000);
  /** Lists that go on, or did. */
  private lists = new Set<Node>();
  private tables = new Set<Node>();
  /** Those that say something else since they were drawn. */
  private said = new Set<Node>();
  /** While it is drawn, what was put waits. */
  private later: Set<string> | null = null;
  /** What is on its way out. */
  private leaving = new Map<Element, Animation>();
  private pieces = new Set<Node>();
  private blocks: readonly Block[] = [];
  private over = new AbortController();
  private held?: Node;
  /** How wide its place is: asked for only where a block goes by that. */
  private wide = -1;
  private sizes?: ResizeObserver;

  private follow: Follow;
  /** What lies over the whole screen. The browser has a layer for that, on which nothing beside it or around it has a hold. */
  private overs = new Set<Node>();
  private lays(): void {
    // (Not over a question of the app's or the device's: it waits until that is answered.)
    if (this.panel.asked()) return;
    for (const { el } of this.overs) if (el.isConnected && !(el as HTMLDialogElement).open) (el as HTMLDialogElement).showModal();
  }
  /** Somebody wants to get out of it. What it says of that is done, and it goes when its `show` says so: never by itself. */
  private closes({ it }: Node, e: Event): void { const close = doing(it.over.close); if (close) void this.does(close, e); }
  /** Pressed beside what is in it: where nothing is drawn, or only what darkens the screen. */
  private beside(el: Element | null, over: Node): boolean {
    for (let node = el ? this.nodes.get(el) : undefined; node !== over; node = node.up) {
      if (!node) return false;
      const { up, kids, kind, press, it } = node, dark = up === over && !kids.length;
      if (press || it.drag || !["row", "column", "layers", "grid"].includes(kind) || (!dark && ["background", "gradient", "borderWidth"].some((word) => it.style?.[word]))) return false;
    }
    return true;
  }

  /** Each that is one of several (`"role": "radio"`). A keyboard comes to all of them once, to the one that is chosen, and its arrows choose another. */
  private choices = new Set<Node>();
  /** What they are in: the nearest around them that has a name. */
  private group({ up }: Node): Node { let at = up; while (at && !(at.it.label && ["row", "column", "grid"].includes(at.kind))) at = at.up; return at ?? up!; }
  private several(group: Node): Node[] {
    return [...this.choices].filter((one) => one.el.isConnected && this.group(one) === group).sort((a, b) => (a.el.compareDocumentPosition(b.el) & Node.DOCUMENT_POSITION_FOLLOWING ? -1 : 1));
  }
  private chooses(): void {
    for (const group of new Set([...this.choices].map((one) => this.group(one)))) {
      const all = this.several(group), at = all.find((one) => this.chosen(one.press!)) ?? all[0];
      if (group.it.label && all.length) set(group.el, "role", "radiogroup");
      for (const one of all) set(one.face!, "tabindex", one === at ? "0" : "-1");
    }
  }
  /** The next one, or the one before: from the last on to the first. */
  private turns(from: Node, by: number, e: Event): void {
    const all = this.several(this.group(from)).filter((one) => one === from || !one.press!.disabled), next = all[(all.indexOf(from) + by + all.length) % all.length]!;
    e.preventDefault();
    if (next === from) return;
    (next.face as HTMLElement).focus(); void this.does(next.press!, e);
  }

  constructor(at: HTMLElement) {
    // (Blocks stand one below the other, as in a column.)
    this.top = this.node({}, "", "", at); at.classList.add("appd-blocks");
    this.follow = new Follow({ top: at, nodes: this.nodes, panel: () => this.panel, named: (name) => this.named(name), held: () => { this.dragged = true; this.lets(); this.down(); }, does: async (press) => { const what = await this.does(press, new Event("press")); return what !== "refused" && what !== "unreachable"; } }, this.over.signal);
    const on = (name: string, does: (e: any) => void, where: EventTarget = at) => where.addEventListener(name, (e) => { if (!seen.has(e)) does(e); }, { signal: this.over.signal });
    on("click", (e) => { const node = this.actor(e); if (node) this.does(node.press!, e); });
    // (A mouse holds with its other button, and keys with the one for a menu.)
    window.addEventListener("scroll", () => { this.frame ||= requestAnimationFrame(() => { this.frame = 0; this.nears(); }); }, { capture: true, passive: true, signal: this.over.signal });
    on("contextmenu", (e) => { const node = this.actor(e, "hold"); if (node) { e.preventDefault(); if (!this.finger) this.does(node.it.hold, e); } });
    on("pointerdown", (e) => { if (!e.button) { this.down(this.actor(e)); this.touched(e); } });
    on("pointermove", (e) => this.drags(e)); at.addEventListener("click", (e) => { if (this.dragged) { e.preventDefault(); e.stopImmediatePropagation(); } }, { capture: true, signal: this.over.signal });
    on("keydown", (e) => this.key(e));
    for (const name of ["pointerup", "pointercancel", "keyup"]) on(name, () => { this.down(); this.lets(); }, window);
    on("pointerover", (e) => { if (e.pointerType === "mouse") this.mark("hover", e.target); }); on("pointerleave", () => this.mark("hover", null));
    on("focusin", (e) => { this.near(e.target as Element); this.mark("focused", e.target); }); on("focusout", (e) => this.mark("focused", e.relatedTarget));
    on("input", (e) => this.typed(this.nodes.get(e.target))); on("change", (e) => this.typed(this.nodes.get(e.target), true));
  }
  private node(block: Block, kind: string, tag: string, el: HTMLElement | SVGElement, up?: Node): Node {
    return { block, it: block, kind, tag, el, up, kids: [], shown: !up, pressed: false, focused: false, hover: false, css: "", names: NONE };
  }

  draw(blocks: readonly Block[], panel: On, around: Around): void {
    // (The same panel of another screen, the next book's: nothing of the last is true of it.)
    if (this.panel && panel.place !== this.panel.place) this.clears();
    if (panel !== this.panel) { this.off?.(); this.off = panel.heeds((name) => this.heard(name)); }
    const cut = !!this.panel && panel.away !== this.panel.away, dressed = around.theme !== this.around?.theme, was = this.drawn;
    if (dressed) { this.looks.clear(); dress(this.top.el as HTMLElement, around.theme); }
    this.panel = panel; this.around = around;
    // (What is moved in a page loses the person's place in it, where the browser has no `moveBefore`.)
    const at = document.activeElement as HTMLInputElement | null, typing = at && this.nodes.get(at), from = at && "selectionStart" in at ? [at.selectionStart, at.selectionEnd] : null;
    this.later = new Set();
    this.fill(this.top, (this.blocks = blocks));
    this.wakes();
    for (const { places } of this.pieces) for (const [place, inside] of places ?? []) draw(place, inside, panel, around);
    const { later } = this; this.later = null; this.drawn = true;
    this.guesses();
    for (const name of later) this.heard(name);
    if (cut) this.touch(this.top);
    if (dressed && was) this.anew(this.top);
    this.about();
    for (const table of this.said) this.columns(table);
    this.said.clear();
    this.nears(); this.lays(); this.chooses();
    // An input that stands in another block now is another element, and whoever was typing goes on in it.
    const now = typing && !at.isConnected && INPUTS.has(typing.kind) ? [...this.heeds.get(this.named(typing.it[typing.kind].name)) ?? []].find((node) => node.kind === typing.kind)?.el as HTMLInputElement | undefined : at;
    if (now && now !== document.activeElement && this.top.el.contains(now)) { now.focus({ preventScroll: true }); if (from?.[0] != null) now.setSelectionRange(from[0], from[1]!); }
  }
  ends(): void { this.over.abort(); cancelAnimationFrame(this.frame); clearInterval(this.clock); this.off?.(); this.sizes?.disconnect(); this.clears(); this.top.el.classList.remove("appd-blocks"); }
  private clears(): void { for (const kid of this.top.kids) this.forget(kid); this.top.kids = []; this.top.el.replaceChildren(); this.leaving.clear(); this.refused.clear(); this.wrong.clear(); this.drawn = false; }

  // ---- which blocks there are ----------------------------------------------------------------------
  /** What these say, in an element. Each is the one it was before. */
  private fill(up: Node, said: readonly Block[]): void {
    const blocks = said.filter((block) => block && typeof block === "object");
    // (Where there was nothing, nothing is found again, and nobody sees anything come.)
    if (!this.drawn && !up.kids.length) {
      up.kids = blocks.flatMap((block) => this.makes(block, up) ?? []);
      this.leaves(up);
      for (const { el, shown } of up.kids) if (shown) up.el.appendChild(el);
      return;
    }
    // Mostly each of them is where it was: then only what is another is looked at.
    let still = blocks.length === up.kids.length && blocks.every((block, i) => { const { block: was } = up.kids[i]!; return block === was || called(block) === called(was); });
    const kids: Node[] = [], were = still ? [] : which(up.kids.map((kid) => kid.block)), by = new Map(were.map((one, i) => [one, up.kids[i]!])), are = still ? [] : which(blocks);
    // What says how long a change takes, and which one it is, is seen to move: where it is in sight, or as far away again.
    let may = this.drawn && !STILL.matches ? up.kids.filter((kid) => kid.block.key && kid.it.transition && kid.shown) : [];
    if (LONG.has(up.kind) && may.length) { const down = up.it.scroll?.direction !== "row", far = down ? innerHeight : innerWidth; may = may.slice(...between(may, down, -far, 2 * far)); }
    const moves = may.map((kid) => [kid, kid.el.getBoundingClientRect()] as const);
    for (const [i, block] of blocks.entries()) {
      const old = are.length ? by.get(are[i]!) : up.kids[i], was = old?.shown, node = this.makes(block, up, old);
      if (node) kids.push(node);
      still &&= node === old && node?.shown === was;
      if (node && old) { by.delete(are[i]!); if (node !== old) { this.forget(old); old.el.remove(); } }
      else if (old) by.set(are[i] ?? `${i}`, old);
    }
    up.kids = kids;
    for (const gone of by.values()) { this.forget(gone); this.leave(gone); }
    if (!still) { this.leaves(up); this.place(up); }
    for (const [{ el, it }, at] of moves) if (el.isConnected && !this.leaving.has(el)) {
      const now = el.getBoundingClientRect(), x = at.left - now.left, y = at.top - now.top;
      if (x || y) el.animate([{ transform: `translate(${x}px,${y}px)` }, { transform: "none" }], { duration: it.transition, easing: "ease" });
    }
  }
  /** Pieces that found they cannot be here. When the screen is opened again they are asked again: by then somebody may have allowed the camera. */
  private cannot = new Set<string>();
  /** What of a block can be drawn here: itself, or what is said to be there instead. */
  private known(block: Block): [string, Block] | null {
    for (let it: any = block, n = 0; it && typeof it === "object" && n < 9; it = it.fallback, n++) {
      const kind = kindOf(it);
      if (kind && (kind !== "piece" || (Object.hasOwn(this.around.pieces ?? {}, it.piece.name) && !this.cannot.has(it.piece.name)))) return [kind, it];
    }
    return null;
  }
  private makes(block: Block, up: Node, old?: Node): Node | null {
    try { return this.make(block, up, old); } catch (e) { console.error("a block that cannot be drawn is left out", block, e); return null; }
  }
  private make(block: Block, up: Node, old?: Node): Node | null {
    if (old?.block === block && !(old.kind === "piece" && this.cannot.has(old.it.piece.name))) return old;
    const known = this.known(block);
    if (!known) return null;
    const [kind, it] = known, press = INPUTS.has(kind) || kind === "piece" ? undefined : doing(it.press), over = press && (acts(it) || offers(it) || up.kind === "table"), does = typeof press?.to === "string" ? "a" : "button";
    const tag = kind === "input" && it.input.kind === "long" ? "textarea" : press && !over ? does : it.role === "heading" && kind !== "image" && kind !== "path" ? "h2" : TAGS[kind]!;
    let node = old;
    if (!node || node.kind !== kind || node.tag !== tag || node.face?.localName !== (press ? does : undefined)) {
      const el = tag === "svg" ? shape(it.path) : document.createElement(tag);
      if (kind === "path" && tag !== "svg") el.appendChild(shape(it.path));
      if (kind === "image" && tag !== "img") el.appendChild(document.createElement("img"));
      node = this.node(block, kind, tag, el, up);
      // Where there is more to press inside, what is pressed lies under it: there is no button in a button.
      if (press) node.face = over ? el.appendChild(document.createElement(does)) : el;
      if (over) node.face!.className = "appd-block appd-cover";
      if (press && does === "button") (node.face as HTMLButtonElement).type = "button";
      this.nodes.set(el, node);
      if (kind === "over") {
        const over = node; let from: Element | null = null;
        el.addEventListener("cancel", (e) => { if (e.target !== el) return; e.preventDefault(); this.closes(over, e); });
        el.addEventListener("pointerdown", (e) => { from = e.target as Element; });
        // (Down and up: letters that somebody marks with a mouse, out over the edge, are no press beside it.)
        el.addEventListener("click", (e) => { if (!seen.has(e) && !this.dragged && this.beside(e.target as Element, over) && this.beside(from, over)) this.closes(over, e); });
      }
    }
    const was = node.press?.sending;
    if (old && node.el.classList.contains("appd-far") && reaches(block)) node.el.classList.remove("appd-far");
    node.block = block; node.it = it; node.up = up; node.press = press ?? (INPUTS.has(kind) ? doing(it.press) : undefined);
    this.says(node);
    if (node.press?.sending !== was) this.touch(node);
    return node;
  }
  /** Everything a block says. */
  private says(node: Node): void {
    const { kind, it, el, block, face } = node, body = it[kind], { role, values } = it, { press } = node, input = INPUTS.has(kind), label = it.label ?? press?.name ?? (kind === "path" || kind === "image" ? press?.label : undefined);
    node.is = `appd-block appd-${kind}${node.up === this.top ? " appd-first" : ""}${body.snap ? " appd-snap" : ""}${face && face !== el ? " appd-faced" : ""}${node.up?.kind === "table" && node.up.it.table.header && node.up.it.table.rows[0] === block ? " appd-top" : ""}`;
    if (face && typeof press!.to === "string") {
      const way = (to: string) => this.around.href?.(to) ?? to, to = way(press!.to);
      set(face, "href", to);
      // Whoever hears the page is told which way leads to where they are.
      set(face, "aria-current", to === way(this.panel.place) && "page");
    }
    // (One of several is that where it can be pressed.)
    const one = role === "radio" && !!face;
    if (one) this.choices.add(node); else if (this.choices.delete(node)) face?.removeAttribute("tabindex");
    if (face && face !== el) set(face, "role", one ? "radio" : undefined);
    set(el, "role", one && face === el ? "radio" : role === "image" ? "img" : role === "button" && !face ? "button" : kind === "table" ? "table" : node.up?.kind === "table" ? "row" : node.up?.up?.kind === "table" && face !== el && !input ? "cell" : undefined);
    set(el, "aria-hidden", role === "none" || (kind === "path" && !label && !face));
    if (!input) set(face ?? el, "aria-label", label);
    const names = !it.states && !it.show && !block.show && !input && !press?.put && (kind !== "text" || !(body.$value || body.$refusal || body.$agreed || body.spans)) ? NONE : [...list(it.states).map(named), named(it.show), named(block.show), ...(kind === "text" ? [body, ...list(body.spans)].flatMap((one) => [named(one), whys(one), heard(one)]) : []), input ? body.name : undefined, ...Object.keys(press?.put ?? {})].filter((name) => typeof name === "string").map((name) => this.named(name));
    if (names !== node.names && String(names) !== String(node.names)) { this.unheed(node); node.names = names; for (const name of names) this.heeds.get(name)?.add(node) ?? this.heeds.set(name, new Set([node])); if (names.includes(SCREEN)) this.follow.screen(); }
    if (kind === "over") { this.overs.add(node); set(el, "closedby", doing(body.close) ? "closerequest" : "none"); }
    if (values && typeof values === "object") for (const name in values) if (!input || name !== body.name) this.begins(node, name, values[name]);
    if (kind === "text") this.words(node);
    else if (kind === "path") { if (node.worn !== undefined) outlined(tagged(el, "svg"), body); }
    else if (kind === "image") this.picture(tagged(el, "img") as HTMLImageElement, body, face ? "" : label, it.style?.width);
    else if (input) this.input(node, label);
    else if (kind === "piece") this.pieces.add(node);
    else this.fill(node, within(it));
    if (kind === "scroll") if (body.more) this.lists.add(node);
    if (kind === "table") { this.tables.add(node); this.said.add(node); }
    if (face && face !== el) set(face, "aria-labelledby", label ? undefined : this.titles(node).join(" ") || undefined);
    if (face) { set(face, "aria-busy", !!press!.sending && !press!.each); set(face, "aria-disabled", press!.disabled); }
    if (node.follows ||= !!(it.follow || it.drag || (kind === "scroll" && body.name))) this.follow.learn(node);
    node.shown = this.shows(node); this.look(node);
  }
  /** What is written on something that is pressed as a whole, which is what it is called, also when that changes. What can be pressed by itself in it has a name of its own. */
  private titles(node: Node): string[] {
    return node.kids.flatMap((kid) => (kid.press || kid.kind === "over" || INPUTS.has(kid.kind) ? [] : kid.kind === "text" || kid.it.label ? [(kid.el.id ||= `appd-${++ids}`)] : this.titles(kid)));
  }
  /** A piece of the application's own is at work while it is on the screen: the camera in a sheet that nobody has opened is off. */
  private wakes(): void {
    for (const node of this.pieces) {
      let at: Node | undefined = node;
      while (at?.shown) at = at.up;
      if (at) this.rests(node); else this.tell(node);
    }
  }
  private rests(node: Node): void {
    if (!node.told) return;
    node.ends?.();
    for (const place of node.places!.keys()) end(place);
    node.told = node.ends = node.places = undefined;
  }
  /** It hears what its component tells it, where that is another now. */
  private tell(node: Node): void {
    const { el, it } = node, { name, says } = it.piece, places = (node.places ??= new Map());
    // (Told the same again, it is not called.)
    const told = tells(says, (one) => this.panel.given(one), (id) => this.panel.handed(id).slip), was = node.told?.says, same = told === was || (told !== says && was && Object.keys({ ...was, ...told }).every((key) => was[key] === told[key]));
    node.fills = told !== says;
    if (same && node.told) return;
    node.told ??= {
      says: told,
      draw: (at, blocks) => { if (!blocks.length) { places.delete(at); return end(at); } places.set(at, blocks); draw(at, blocks, this.panel, this.around); },
      // (What another device handed over is read by this one, whatever the component would have done with it.)
      happened: (what, values = {}) => { if (!node.told || Object.values(values).some((one) => this.panel.takes(one))) return; for (const one in values) this.panel.put(one, values[one]); const press = doing(node.it.on?.[what]); if (press) this.does(press, new Event(what)); },
      value: (one) => this.panel.given(one), put: (one, value) => this.panel.put(one, value),
      cannot: () => { this.cannot.add(node.it.piece.name); queueMicrotask(() => { if (node.told) this.fill(node.up!, node.up === this.top ? this.blocks : within(node.up!.it)); }); },
    };
    node.told.says = told;
    node.ends = this.around.pieces![name]!(el as HTMLElement, node.told) ?? node.ends;
  }
  private words(node: Node): void {
    const { el, it } = node, { spans, lines } = it.text, text = this.text(it.text);
    // (What is cut after so many lines is in an element of its own: the block may be higher than that, beside something else.)
    let at: Element = el;
    if (number(lines)) {
      if (!el.firstElementChild?.classList.contains("appd-lines")) { el.replaceChildren(document.createElement("span")); el.firstElementChild!.className = "appd-lines"; }
      at = el.firstElementChild!;
      (at as HTMLElement).style.webkitLineClamp = String(lines);
    }
    if (Array.isArray(spans)) at.replaceChildren(...spans.map((one) => { const span = document.createElement("span"); span.textContent = this.text(one ?? {}); span.style.cssText = css(one?.style ?? {}, this.around.theme?.textStyle); return span; }));
    else if (at.childElementCount || at.textContent !== text) at.textContent = text;
    if ([it.text, ...list(spans)].some((one) => one?.format === "relative")) this.counts.add(node);
    // Whoever hears the screen hears why with the input it is about.
    const why = whys(it.text);
    if (why) { el.id ||= `appd-${++ids}`; set(el, "role", "alert"); }
  }
  /** What a text says: what the component wrote, what somebody chose, or why something was refused. */
  private text(one: Block): string {
    const name = named(one), why = whys(one), agreed = agrees(one), says = why ? this.refused.get(this.named(why)) : agreed !== undefined ? this.panel.handed(agreed).agrees : name ? this.panel.given(name) : number(one.number) || number(one.time) || typeof one.date === "string" ? written(one) : one.value;
    return says === undefined || says === null ? "" : String(says);
  }
  private picture(img: HTMLImageElement, { source = "" }: Block, label: unknown, width: unknown): void {
    img.alt = String(label ?? "");
    if (img.dataset.of === source) return;
    img.dataset.of = source; img.decoding = "async"; img.loading = "lazy";
    // One that is not there at once comes into sight over what is behind it. Not again when the browser takes a larger file of it, for a wider window.
    const from = performance.now();
    img.onload = () => { img.onload = null; if (performance.now() - from > 50 && !STILL.matches) img.animate([{ opacity: 0 }, { opacity: 1 }], { duration: 200, easing: "ease-out" }); };
    if (/^(https?:|data:image\/|\/)/.test(source)) { img.removeAttribute("srcset"); img.src = source; return; }
    const at = (w: number) => `${this.around.media ?? ""}/${source}-${w}.webp`;
    img.sizes = `auto, ${number(width) ? `${width}px` : "100vw"}`; img.srcset = [320, 640, 1280].map((w) => `${at(w)} ${w}w`).join(", "); img.src = at(640);
  }

  // ---- where they are ------------------------------------------------------------------------------
  /** The next of them after this one, whatever else is among them. */
  private next(el: Element | null): Element | null { while (el && (!this.nodes.has(el) || this.leaving.has(el))) el = el.nextElementSibling; return el; }
  /** Each is where it should be, and what is not to be there is not. */
  private place(node: Node): void {
    const { el: at, kids } = node;
    let moved = false;
    for (const { el, shown } of kids) if (shown && this.leaving.has(el)) { this.leaving.get(el)!.cancel(); this.leaving.delete(el); }
    let cursor = this.next(at.firstElementChild);
    for (const kid of kids) {
      const { el } = kid, there = el.parentNode === at;
      if (!kid.shown) { if (el === cursor) cursor = this.next(el.nextElementSibling); if (there) { moved = true; this.leave(kid); } continue; }
      // (The second: whatever was here is what moved, and has its turn later.)
      if (el === cursor || (there && cursor && this.next(cursor.nextElementSibling) === el)) { cursor = this.next(el.nextElementSibling); continue; }
      moved = true;
      if (there && "moveBefore" in at) (at as any).moveBefore(el, cursor); else at.insertBefore(el, cursor);
      if (!there && this.drawn) { const room = this.room(kid); if (room) el.animate(...room); }
    }
    if (moved) { this.follow.moved(node); if (!this.later) this.wakes(); }
  }
  /** What comes and goes takes its room, and gives it back, for as long as its change is to last. */
  private room({ el, it, kind }: Node): [Keyframe[], KeyframeAnimationOptions] | null {
    if (!it.transition || STILL.matches || !el.isConnected) return null;
    if (kind === "over") return [[{ opacity: 0 }, { opacity: 1 }], { duration: it.transition, easing: "ease" }];
    const { height } = el.getBoundingClientRect(), around = getComputedStyle(el.parentElement!), down = around.flexDirection === "column" && getComputedStyle(el).position !== "absolute";
    return [[{ opacity: 0, ...(down ? { height: "0px", minHeight: "0px", paddingBlock: "0px", borderBlockWidth: "0px", marginBottom: `-${parseFloat(around.rowGap) || 0}px`, overflow: "clip" } : {}) }, { opacity: 1, ...(down ? { height: `${height}px`, overflow: "clip" } : {}) }], { duration: it.transition, easing: "ease" }];
  }
  private leave(kid: Node): void {
    const { el } = kid, room = this.room(kid);
    // (Closed first: that is what gives the focus back to where it was.)
    const goes = (): void => { if (kid.kind === "over") (el as HTMLDialogElement).close(); el.remove(); };
    if (!room) return goes();
    if (this.leaving.has(el)) return;
    const going = el.animate(room[0], { ...room[1], direction: "reverse", fill: "forwards" });
    this.leaving.set(el, going);
    going.onfinish = () => { this.leaving.delete(el); goes(); going.cancel(); };
  }
  private forget(node: Node): void { this.unheed(node); if (this.finger?.on === node) this.lets(); if (node.follows) this.follow.forget(node); this.overs.delete(node); this.choices.delete(node); this.tables.delete(node); this.lists.delete(node); if (this.pieces.delete(node)) this.rests(node); for (const kid of node.kids) this.forget(kid); }
  private unheed(node: Node): void { for (const name of node.names) this.heeds.get(name)?.delete(node); }

  /** What is new far down something long is left to the browser, which lays it out when it comes near. */
  private leaves(up: Node): void {
    // (Hardly a row is lower than this, or narrower: from there on they are out of sight.)
    const sight = Math.max(innerWidth, innerHeight) / 24;
    if (up.kids.length <= sight || !LONG.has(up.kind)) return;
    for (const { el, block } of up.kids.slice(sight)) if (!el.parentNode && !reaches(block)) el.classList.add("appd-far");
    if (!up.far) this.long.add(up);
  }
  private long = new Set<Node>();
  /** Until it is laid out, each is taken to be as high as the first ones are on average: where all are alike, that is how high it will be.
   *  (Nothing is assumed before that: a row with a `transition` would be seen to grow from the one height to the other.) */
  private guesses(): void {
    for (const up of this.long) {
      // (What is in it: the browser adds the room around that.)
      const wide = up.it.scroll?.direction === "row", first = up.kids.slice(0, 20).filter(({ shown }) => shown).map(({ el }) => { const said = getComputedStyle(el); return wide ? el.clientWidth - parseFloat(said.paddingLeft) - parseFloat(said.paddingRight) : el.clientHeight - parseFloat(said.paddingTop) - parseFloat(said.paddingBottom); }).filter((size) => size > 0);
      if (!first.length) continue;
      const size = `auto ${Math.round(first.reduce((sum, one) => sum + one) / first.length)}px`;
      up.far = wide ? `${size} auto none` : `auto none ${size}`;
      if (up.up) this.look(up); else this.top.el.style.setProperty("--appd-far", up.far);
    }
    this.long.clear();
  }
  /** This one is not left to the browser any more: it would cut off the line around what has the focus. */
  private near(at: Element): void { at.closest(".appd-far")?.classList.remove("appd-far"); }
  private frame = 0;
  /** What is in sight of a list that goes on, and whether somebody is near its end: closer than what they see at once. */
  private nears(): void {
    for (const { el, it, kids: all } of this.lists) {
      if (!el.isConnected) continue;
      const kids = all.filter((kid) => kid.shown);
      const box = el.getBoundingClientRect(), down = it.scroll.direction !== "row", [from, to] = down ? [Math.max(box.top, 0), Math.min(box.bottom, innerHeight)] : [Math.max(box.left, 0), Math.min(box.right, innerWidth)];
      this.panel.sees(kids.slice(...between(kids, down, from, to)).filter((kid) => kid.it.key).map((kid) => String(kid.it.key)));
      if (it.scroll.more && (!kids.length || edges(kids.at(-1)!, down)[0] - to < to - from)) void this.panel.more();
    }
  }

  // ---- how they look -------------------------------------------------------------------------------
  /** As many columns of a table as there is room for: one with a `rank` goes before anything in it is broken. */
  private columns(table: Node): void {
    const { el } = table, most = list(table.it.table.columns).filter((one) => number(one?.rank)).length;
    if (most) this.width();
    for (table.less = 0; ; table.less++) {
      this.look(table);
      for (const row of table.kids) for (const cell of row.kids) this.look(cell);
      if (table.less === most || el.scrollWidth <= el.clientWidth) return;
    }
  }
  /** How it looks now. What it goes by is said as words, and worked out once for all that say the same: of two hundred rows, each does. */
  private look(node: Node): void {
    const { kind, it, up, face, press } = node, body = it[kind], { from = 0, to = 1 } = body ?? {}, held = states(it).filter((one) => one && this.holds(one, node)).map((one) => one.style);
    // (In a table it goes by the others too.)
    const by = kind === "table" || up?.up?.kind === "table" ? "" : JSON.stringify([kind, it.style, held, it.transition, it.sticky, up?.kind, OF[kind]?.map((word) => body[word]), to <= from]);
    let all = this.looks.get(by);
    if (all === undefined) { all = this.worked(node, held); if (this.looks.size > 500) this.looks.clear(); if (by) this.looks.set(by, all); }
    let own = kind === "path" && (from || to !== 1) ? `stroke-dasharray:${Math.max(0, to - from)} 1;stroke-dashoffset:${-from};` : "";
    if (node.far) own += `--appd-far:${node.far};`;
    if (node.follows) own += this.follow.css(node);
    this.wear(node, all, own);
    if (face) {
      const one = it.role === "radio", chosen = (one || !!press!.put) && String(this.chosen(press!));
      set(face, "aria-checked", one && chosen); set(face, "aria-pressed", !one && chosen);
    }
  }
  /** What puts something is the one that was chosen while that is so. */
  private chosen({ put }: Block): boolean { return !!put && Object.entries(put).every(([name, value]) => this.panel.given(name) === value); }
  /** All of it in another theme: what is drawn already says the same as before, and looks otherwise. */
  private anew(up: Node): void { for (const node of up.kids) { this.look(node); this.anew(node); } }
  private looks = new Map<string, string>();
  /** A look that several have is a class. What is another for each of them stands on the block itself, and counts more. */
  private wear(node: Node, all: string, own: string): void {
    const { el, is } = node, name = classed(all), said = name ? own : all + own, worn = name ? `${is} ${name}` : is!, apart = /margin/.test(all + own), other = worn !== node.worn || said !== node.css;
    // (A block has other classes too, while it is dragged for one.)
    if (node.worn === undefined) el.setAttribute("class", worn);
    else if (worn !== node.worn) { el.classList.remove(...node.worn.split(" ")); el.classList.add(...worn.split(" ")); }
    node.worn = worn;
    if (said !== node.css) el.style.cssText = node.css = said;
    if (other) this.follow.moved(node, apart || node.apart);
    node.apart = apart;
  }
  private worked(node: Node, held: Style[]): string {
    const { kind, it } = node, body = it[kind], { transition } = it, style: Style = Object.assign({}, it.style, ...held);
    // What says nothing of its place in layers is as large as they are, a shape and a picture too.
    const fills = (node.up?.kind === "layers" || node.up?.kind === "over") && (kind === "path" || kind === "image") && !["left", "top", "right", "bottom", "alignSelf", "justifySelf", "width", "height"].some((word) => style[word] !== undefined && style[word] !== null);
    let all = fills ? "width:100%;height:100%;" : "";
    const row = node.up, rows = row?.up;
    if (kind === "table") {
      const out = without(node), gap = list(body.rows)[0]?.style?.gap;
      all = `grid-template-columns:${list(body.columns).flatMap((one, i) => (out.has(i) ? [] : number(one?.rank) ? "minmax(max-content,auto)" : "auto")).join(" ") || "auto"};${number(gap) ? `column-gap:${gap}px;` : ""}`;
    } else if (rows?.kind === "table") {
      const i = row!.kids.length ? row!.kids.indexOf(node) : -1, align = list(rows.it.table.columns)[i]?.align;
      if (["start", "center", "end"].includes(align)) all += `justify-self:${align};text-align:${align};`;
      if (without(rows).has(i)) return "display:none";
    }
    if (kind === "grid") {
      const fewest = number(body.columns) && body.columns >= 1 ? body.columns : 1, gaps = (fewest - 1) * (number(style.gap) ? style.gap : 0);
      // (A little less than its share, or one of the fewest would be on the next line where a browser rounds up.)
      const share = fewest === 1 ? "100%" : `(100% - ${gaps}px)/${fewest} - .1px`;
      all += `grid-template-columns:repeat(${number(body.minColumn) && body.minColumn > 0 ? `auto-fill,minmax(min(${body.minColumn}px,${share}),1fr)` : `${fewest},minmax(0,1fr)`});`;
    }
    else if (kind === "scroll") {
      if (body.direction === "row") all += "flex-direction:row;";
      // (What it stops at stands where the first one did, and not at the edge.)
      // (One way only: told of both, Chrome went back to the first of them after every swipe.)
      if (body.snap) all += `scroll-snap-type:${body.direction === "row" ? "x" : "y"} mandatory;`;
      if (body.snap) for (const [side, way] of [["Left", "X"], ["Top", "Y"]] as const) { const room = style[`padding${side}`] ?? style[`padding${way}`] ?? style.padding; if (number(room)) all += `scroll-padding-${side.toLowerCase()}:${room}px;`; }
    }
    else if (kind === "image") all += `object-fit:${["contain", "fill"].includes(body.fit) ? body.fit : "cover"};`;
    else if (kind === "path") {
      const [, , w, h] = list(body.viewBox), sizes = fills ? 2 : Number(!!wide(style.width)) + Number(number(style.height));
      all += `fill:none;stroke-width:1;${sizes === 0 ? `width:${Number(w)}px;height:${Number(h)}px;` : sizes === 1 ? `aspect-ratio:${Number(w)}/${Number(h)};` : ""}`;
      // (Of a line that is not there yet, a round end would be a dot.)
      if ((body.to ?? 1) <= (body.from ?? 0)) delete style.strokeLinecap;
    }
    // What stays in sight is on top of what goes by under it.
    if (it.sticky) all += `z-index:1;${css({ ...style, top: undefined }, this.around.theme?.textStyle)}position:sticky;top:${number(style.top) ? style.top : 0}px;`;
    else all += css(style, this.around.theme?.textStyle);
    // What nobody sees is neither pressed nor heard.
    if (style.opacity === 0) all += "visibility:hidden;";
    if (number(transition)) all += `transition:all ${transition}ms ease;`;
    return all;
  }
  /** Is it so, now? All that a condition says has to be, and what nobody here knows is not. */
  private holds(one: Block, node: Node): boolean {
    const { state, $value, minWidth, maxWidth } = one;
    let of: Node | undefined = node, says = false;
    if (state === "away") { says = true; if (!this.panel.away) return false; }
    else if (state !== undefined && state !== null) {
      while (of && !of.press && !of.it.press) of = of.up;
      // (It says a press, and there is none: the shell has no such screen.)
      const off = !!of && (!of.press || !!of.press.disabled);
      says = true;
      if (!(state === "pressed" ? of?.pressed : state === "sending" ? of?.press?.sending : state === "disabled" ? off : state === "hover" ? (of ?? node).hover : state === "focused" ? node.focused : state === "refused" ? this.wrong.has(node) : false)) return false;
    }
    if (typeof $value === "string") { says = true; if (!meets(one, this.panel.given($value))) return false; }
    if (number(minWidth) || number(maxWidth)) { says = true; const wide = this.width(); if (wide < (minWidth ?? 0) || wide > (maxWidth ?? Infinity)) return false; }
    return says;
  }
  private width(): number {
    if (this.wide < 0) {
      const { el } = this.top;
      this.wide = el.clientWidth;
      (this.sizes = new ResizeObserver(() => { if (el.clientWidth !== this.wide) { this.wide = el.clientWidth; this.touch(this.top); for (const table of this.tables) this.columns(table); } })).observe(el);
    }
    return this.wide;
  }
  private shows(node: Node): boolean {
    const { block, it, kind } = node, show = block.show ?? it.show, why = kind === "text" && whys(it.text), agreed = kind === "text" ? agrees(it.text) : undefined;
    return (!why || this.refused.has(this.named(why))) && (agreed === undefined || !!this.panel.handed(agreed).agrees) && (!show || this.holds(show, node));
  }
  /** This one, and whatever is in it, is looked at again. */
  private touch(node: Node): void { if (node.up && states(node.it).length) this.look(node); let other = false; for (const kid of node.kids) { other = this.moved(kid) || other; this.touch(kid); } if (other) this.place(node); }
  /** Is it there now, and was not, or the other way round? */
  private moved(node: Node): boolean { const was = node.shown; return (node.shown = this.shows(node)) !== was; }
  private named(name: string): string { return name.includes("/") ? name : `${this.panel.id}/${name}`; }
  private heard(name: string): void {
    if (this.later) return void this.later.add(name);
    this.follow.heard(name);
    const quick = this.follow.quick(name);
    for (const node of this.heeds.get(name) ?? []) {
      // (On every frame, while a finger is down: a block is looked at again only where a condition holds now that did not, or the other way round.)
      if (quick && node.kind !== "text" && !node.press?.put) { const so = [...list(node.it.states), node.block.show ?? node.it.show].map((one) => !!one && this.holds(one, node)).join(); if (so === node.so) continue; node.so = so; }
      if (INPUTS.has(node.kind)) this.fits(node); else if (node.kind === "text") this.words(node);
      this.look(node);
      if (this.moved(node)) this.place(node.up!);
    }
    for (const node of this.pieces) {
      const { it, el, told } = node;
      if (told && typeof it.piece.says?.name === "string" && this.named(it.piece.says.name) === name) this.around.pieces![it.piece.name]!(el as HTMLElement, told as Told);
      else if (told && node.fills) this.tell(node);
    }
    if (this.overs.size) this.lays();
    if (this.choices.size) this.chooses();
  }
  /** What a component says a name has, it has until somebody changes it; and again when the component says something else. */
  private begins(node: Node, name: string, value: unknown): void {
    const said = (node.said ??= new Map());
    if (this.panel.given(name) === undefined || (said.has(name) && said.get(name) !== value)) this.panel.put(name, value);
    said.set(name, value);
  }

  // ---- what people do ------------------------------------------------------------------------------
  /** What is pressed there. Something of the application's own that can be pressed itself is not ours. */
  private actor({ target }: Event, what = "press"): Node | undefined {
    for (let el = target as Element | null; el && el !== this.top.el; el = el.parentElement) {
      const node = this.nodes.get(el);
      if (node) { if (INPUTS.has(node.kind)) return; if (what === "press" ? node.press : doing(node.it.hold)) return node; } else if (/^(a|button|input|select|textarea|label)$/.test(el.localName) && !el.classList.contains("appd-cover")) return;
    }
    return;
  }
  /** What becomes of it, where somebody is asked. */
  private does(press: Block, e: Event): Promise<string> | void {
    seen.add(e);
    if (press.disabled) return e.preventDefault();
    const { to, put } = press, { panel } = this, { go } = this.around;
    // (What is sent asks for the device's owner itself.)
    if (typeof press.owner === "string" && typeof press.press !== "function") { e.preventDefault(); return void panel.owner(press.owner).then((yes) => { if (yes) this.does({ to, put }, new Event("press")); }); }
    if (typeof to === "string") { const { metaKey, ctrlKey, shiftKey } = e as MouseEvent; if (!go || metaKey || ctrlKey || shiftKey) return; e.preventDefault(); return go(to as Place); }
    if (put && typeof put === "object") for (const name in put) if (!this.follow.goes(this.named(name), put[name])) panel.put(name, put[name]);
    if (typeof press.press !== "function") return;
    const typed = list(press.asks).map((name) => [name, panel.given(name)] as const);
    this.refuses({});
    return (press as unknown as Action).press().then(({ what, fields }) => {
      if (fields) this.refuses(fields);
      // What was typed for something that is done now, or on its way, is as the component says it again. (What only looks does not use it up.)
      if (!(press as unknown as Action).looks && (what === "done" || what === "kept")) for (const [name, value] of typed) for (const node of this.heeds.get(this.named(name)) ?? []) if (node.kind === "input" && node.it.input.name === name && panel.given(name) === value) panel.put(name, node.said?.get(name));
      return what;
    });
  }
  /** Why something was refused, for each input that is wrong. It is said beside them, or where no block here does, wherever the application says such things. */
  private refuses(fields: Record<string, string | undefined>): void {
    const { refused } = this, now = Object.entries(fields).filter((one): one is [string, string] => !!one[1]).map(([name, why]) => [this.named(name), why] as const), names = new Set([...refused.keys(), ...now.map(([name]) => name)]);
    this.refused = new Map(now); this.about();
    for (const name of names) this.heard(name);
    const unsaid = now.filter(([name]) => ![...this.heeds.get(name) ?? []].some((node) => node.shown && node.kind === "text" && this.tells(node, name)));
    if (unsaid.length) this.around.tell?.(unsaid.map(([, why]) => why).join(" "));
  }
  /** Which inputs were refused, now. */
  private about(): void {
    const { wrong } = this;
    if (!wrong.size && !this.refused.size) return;
    const now = this.wrong = new Set<Node>();
    for (const name of this.refused.keys()) for (const node of this.heeds.get(name) ?? []) if (INPUTS.has(node.kind)) for (let of: Node | undefined = node; of?.up; of = of.up) now.add(of);
    for (const node of new Set([...wrong, ...now])) if (wrong.has(node) !== now.has(node)) this.touch(node);
  }
  private tells({ it }: Node, name: string): boolean { return [it.text, ...list(it.text.spans)].some((one) => whys(one) && this.named(whys(one)!) === name); }
  private down(node?: Node): void {
    const was = this.held;
    if (node === was) return;
    this.held = node;
    if (was) { was.pressed = false; this.touch(was); }
    if (node) { node.pressed = true; this.touch(node); }
  }
  /** Somebody's finger on something that can be held, and where it came down. */
  private finger?: { on: Node; x: number; y: number; timer: number };
  /** The click that follows a hold is none. */
  private dragged = false;
  private touched(e: PointerEvent): void {
    this.dragged = false;
    const held = e.pointerType === "mouse" ? undefined : this.actor(e, "hold");
    if (held) this.finger = { on: held, x: e.clientX, y: e.clientY, timer: window.setTimeout(() => { this.dragged = true; this.down(); this.does(held.it.hold, e); }, 500) };
  }
  private drags(e: PointerEvent): void {
    const { finger } = this;
    if (finger && Math.hypot(e.clientX - finger.x, e.clientY - finger.y) > 10) this.lets();
  }
  private lets(): void { clearTimeout(this.finger?.timer); this.finger = undefined; }
  private key(e: KeyboardEvent): void {
    this.dragged = false;
    const node = this.nodes.get(e.target as Element), by = /^Arrow(Down|Right)$/.test(e.key) ? 1 : /^Arrow(Up|Left)$/.test(e.key) ? -1 : 0, one = by && !e.ctrlKey && !e.altKey && !e.metaKey && [...this.choices].find(({ face }) => face === e.target);
    if (one) return this.turns(one, by, e);
    if (e.key === "Enter" && node?.tag === "input" && node.kind === "input" && node.press && !e.isComposing) { e.preventDefault(); this.does(node.press, e); } else if (e.key === "Enter" || e.key === " ") this.down(this.actor(e));
  }
  /** Where the person's pointer or their keys are now: there, and in all that is around it. */
  private mark(what: "hover" | "focused", at: Element | null): void {
    const now = new Set<Node>();
    for (let el = at; el && el !== this.top.el; el = el.parentElement) { const node = this.nodes.get(el); if (node) now.add(node); }
    const { marked } = this;
    for (const node of new Set([...marked[what], ...now])) if (node[what] !== now.has(node)) { node[what] = now.has(node); this.touch(node); }
    marked[what] = now;
  }
  private marked = { hover: new Set<Node>(), focused: new Set<Node>() };

  // ---- inputs --------------------------------------------------------------------------------------
  private input(node: Node, label: unknown): void {
    const el = node.el as HTMLInputElement, { kind, it } = node, body = it[kind], { name, placeholder } = body, value = body.value ?? it.values?.[name];
    if (el.name !== name) el.name = String(name);
    set(el, "aria-label", label); set(el, "placeholder", placeholder);
    if (node.tag === "input") {
      const type = kind === "switch" ? "checkbox" : kind === "slider" ? "range" : ["email", "password", "date"].includes(body.kind) ? body.kind : body.kind === "pin" ? "password" : "text";
      if (el.type !== type) el.type = type;
      if (kind === "switch") set(el, "role", "switch");
      else if (kind === "slider") { const least = number(body.min) ? body.min : 0, most = number(body.max) ? body.max : 100; set(el, "min", least); set(el, "max", most); set(el, "step", body.step ?? ((most - least) / 100 || "any")); }
      else { set(el, "inputmode", body.kind === "number" ? "decimal" : ["pin", "digits"].includes(body.kind) ? "numeric" : undefined); set(el, "autocomplete", body.kind === "pin" ? "one-time-code" : type === "password" ? "current-password" : type === "email" ? "username" : "off"); set(el, "enterkeyhint", node.press ? "send" : undefined); }
    } else if (kind === "choice") {
      const options = list(body.options).map((one) => String(one.label ?? one.value));
      if (String([...el.children].map((one) => one.textContent)) !== String(options)) el.replaceChildren(...options.map((text, i) => new Option(text, String(i))));
    }
    // (Nothing is taken from under somebody's hands.)
    const typing = kind === "input" && document.activeElement === el;
    if (!typing || !node.said?.has(name)) this.begins(node, name, value ?? (kind === "switch" ? false : kind === "choice" ? list(body.options)[0]?.value : kind === "slider" ? body.min ?? 0 : undefined));
    this.fits(node);
  }
  /** What an input shows is what its name has. */
  private fits(node: Node): void {
    const { kind, it } = node, input = node.el as HTMLInputElement, { name } = it[kind], now = this.panel.given(name), wrong = this.refused.has(this.named(name));
    set(input, "aria-invalid", wrong);
    set(input, "aria-describedby", wrong && [...this.heeds.get(this.named(name)) ?? []].filter((one) => one.kind === "text" && this.tells(one, this.named(name))).map((one) => one.el.id).join(" "));
    if (kind === "switch") input.checked = !!now;
    else if (kind === "choice") input.value = String(list(it.choice.options).findIndex((one) => one.value === now));
    else if (this.reads(node) !== now) input.value = now === undefined || now === null ? "" : String(now);
  }
  private reads({ kind, it, el }: Node): unknown {
    const input = el as HTMLInputElement, { value } = input, body = it[kind];
    if (kind === "switch") return input.checked;
    if (kind === "choice") return list(body.options)[Number(value)]?.value;
    return kind === "slider" ? Number(value) : read(value, body.kind);
  }
  private typed(node?: Node, over = false): void {
    if (!node || !INPUTS.has(node.kind)) return;
    this.panel.put(node.it[node.kind].name, this.reads(node));
    // (Of a field, when the person says so: Return.)
    if (over && node.kind !== "input" && node.press) this.does(node.press, new Event("change"));
  }
}
/** The element of this kind that a block is, or has in its button. */
function tagged(el: Element, tag: string): Element { return el.localName === tag ? el : el.firstElementChild!; }
