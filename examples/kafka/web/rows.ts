// Rows of which there are more than anybody sends at once: those that were asked for so far, those that came new, and how one goes on.
import type { Action } from "@nimbusxr/appd-web";
import type { Cell, Column, Fact, Feed, Filled, Note, Row, Rows } from "./said.ts";
import type { Left } from "./table.tsx";

/** So many are there before anybody scrolls to them; where they have to be searched for, only a few. */
const AHEAD = 600, FOUND_AHEAD = 40;
/** So many new ones are kept for whoever stands still. With more than that, one begins anew. */
const NEWER = 5000;

/** Where a row belongs, by one of its cells. */
const at = (cell: Cell | undefined): number => Number(typeof cell === "object" ? cell?.is : cell) || 0;
const alike = (a: Column[], b: Column[]): boolean => a.length === b.length && a.every((one, i) => one.name === b[i]!.name);

export class Growing {
  rows: Row[] = [];
  /** New ones that nobody has seen yet, the newest first. */
  newer: Row[] = [];
  facts: Fact[] = [];
  notes: Note[] = [];
  /** Another number each time something is another way here. */
  turn = 0;
  /** `first`: nothing is there yet. `more`: those after the last are on their way. */
  asks: "" | "first" | "more" = "first";
  failed = "";
  /** Something is looked for, and not everything shown. */
  looks = false;
  stopped = false;
  /** New ones come in by themselves. */
  follows = false;
  filled: Filled;
  readonly left: Left = { y: 0, at: null };
  private next: string | null = null;
  private live: string | null = null;
  private era = 0;
  private upTo = 0;
  private hears = false;
  /** Somebody asked for the first of them. */
  private begun = false;
  private listeners = new Set<() => void>();
  ask: Action;
  /** Those that the rows here have a cell for. A team may add one, or take one away, while somebody looks. */
  columns: Column[];
  /** Those that there are now, which the next rows have a cell for. */
  private said: Column[];
  private readonly by: string | undefined;

  constructor(it: Feed) { this.columns = this.said = it.columns; this.by = it.order; this.ask = it.ask; this.filled = it.filled ?? {}; if (it.first) { this.begun = true; this.asks = ""; this.take(it.first); } }
  /** What its component says of it now. */
  heeds(it: Feed): void { this.ask = it.ask; this.said = it.columns; if (alike(this.columns, this.said)) this.columns = this.said; }
  /** Somebody looks at it, or it has other columns. What nobody asked for yet is asked for, the rows that lack a cell are asked for anew, and what
   *  was given up when they last left goes on. */
  comes(): void { if (!this.begun || !alike(this.columns, this.said)) void this.fill(this.filled, this.follows); else if (this.failed) this.on(); }
  subscribe = (changed: () => void): (() => void) => { this.listeners.add(changed); return () => this.listeners.delete(changed); };
  private say(): void { this.turn++; for (const changed of this.listeners) changed(); }
  /** Which cell says where a row belongs, if they are put in an order here; else -1. */
  private get order(): number { return this.columns.findIndex((c) => c.name === this.by); }
  /** There are more after these. */
  get goesOn(): boolean { return !!this.next; }

  private take({ rows, next, live, facts, looks, notes }: Rows): void {
    // (Pushed one by one: a page of rows is too many for the arguments of one call in some browsers.)
    if (this.order >= 0) this.rows = [...this.rows, ...rows].sort((a, b) => at(a.cells[this.order]) - at(b.cells[this.order]));
    else for (const row of rows) this.rows.push(row);
    for (const one of notes ?? []) if (!this.notes.some((was) => was.title === one.title && was.text === one.text)) this.notes.push(one);
    this.next = next ?? null; this.live ??= live ?? null; this.looks = !!looks;
    this.facts = (facts ?? []).map((f, i) => { const was = this.facts[i]; return was && f.stays ? was : was && f.adds ? { ...f, is: Number(was.is) + Number(f.is) } : f; });
  }
  /** Somebody sees as far as this row. */
  wants(upTo: number): void { this.upTo = upTo; if (!this.asks && this.next && !this.stopped && (this.order >= 0 || upTo > this.rows.length - (this.looks ? FOUND_AHEAD : AHEAD))) void this.more(); }
  private async more(): Promise<void> {
    const { era } = this; this.asks = "more"; this.say();
    const r = await this.ask.press({ ...this.filled, after: this.next! });
    if (era !== this.era) return;
    this.asks = ""; this.failed = r.what === "done" ? "" : r.said ?? "…";
    if (r.what === "done") this.take(r.answer); else this.stopped = true;
    this.say(); this.wants(this.upTo);
  }
  /** Go on, after it was stopped or something went wrong. */
  on(): void { this.stopped = false; this.failed = ""; this.say(); if (!this.rows.length && !this.next) void this.fill(this.filled, this.follows); else this.wants(this.rows.length); }
  stop(): void { this.stopped = true; this.say(); }

  /** Other ones: from somewhere else, or only some of them. */
  async fill(filled: Filled, follows = false): Promise<void> {
    const era = ++this.era, columns = this.said;
    Object.assign(this, { begun: true, filled, follows, asks: "first", failed: "", stopped: false }); this.say();
    const r = await this.ask.press(filled);
    if (era !== this.era) return;
    this.asks = ""; this.columns = alike(columns, this.said) ? this.said : columns; this.rows = []; this.newer = []; this.facts = []; this.notes = []; this.next = this.live = null; Object.assign(this.left, { y: 0, at: null });
    if (r.what === "done") this.take(r.answer); else { this.failed = r.said ?? "…"; this.stopped = true; }
    this.say(); this.wants(this.upTo);
  }

  /** What has come since. `in`: put them on top, since somebody looks at the top. */
  async hear(into: boolean): Promise<void> {
    if (!this.live || this.hears || this.asks === "first" || this.newer.length >= NEWER) return;
    const { era } = this; this.hears = true;
    const r = await this.ask.press({ ...this.filled, after: this.live });
    this.hears = false;
    if (era !== this.era || r.what !== "done") return;
    const { rows, live } = r.answer as Rows;
    this.live = live ?? this.live;
    if (!rows.length) return;
    this.newer = [...rows, ...this.newer];
    if (into && this.follows && this.left.y < 4) this.shows(); else this.say();
  }
  /** The new ones, on top. */
  shows(): void {
    if (this.newer.length >= NEWER) return void this.fill(this.filled, this.follows);
    this.rows = [...this.newer, ...this.rows]; this.newer = []; this.left.y = 0; this.say();
  }
  follow(yes: boolean): void { this.follows = yes; if (yes) this.shows(); else this.say(); }
}
