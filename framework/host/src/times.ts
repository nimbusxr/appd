// How long answers took (ADR 82): what this process answered is measured where it is answered
// (index.ts), added up here by the minute, and handed over every ten seconds to one Durable
// Object per application, which keeps it. Not with the changes (changes.ts): a look changes nothing, and
// must not wait for, or hold up, what every change goes through.
//
// The steps a time falls into, how it is added up, how long it is kept and what somebody else
// may see of it are the core's (framework/core/src/times.rs). A process that dies takes what it had not
// handed over with it, ten seconds at most: a time is a measurement, and no fact anybody relies on.
import { DurableObject } from "cloudflare:workers";
import { ask } from "./core.ts";
import type { Counted, Piece, Row, Times as Said } from "./core.gen.ts";
import { timesOf } from "./runtime.ts";
import type { Env } from "./runtime.ts";

const HAND_OVER_MS = 10_000;
/** Whoever began to wait, or to hand over, and has not come back to it for this long, does not. */
const GONE_MS = 60_000;
/** How much is measured before it is added up, and how many rows are handed over at once. */
const ADDED_UP = 500, AT_ONCE = 2000;

/** Which component served a request, and at which address: `serve` says so. */
export interface Served { counted?: Counted; address?: string }
interface One { at: number; counted: Counted; address: string; place: string; status: number; ms: number; late: boolean }

/** What this process has measured of one application and not handed over. `batch` is under way:
 *  it may have been taken without this having heard so, and is sent again as it was. */
interface Gathering { measured: One[]; rows: Row[]; n: number; batch: { n: number; rows: Row[] } | null; waiting: number; handing: number }
const gathering = new Map<string, Gathering>();
/** The name this process numbers its batches under. */
let me = "";

/** The region this process is in ("east" for "east-a-1"), or what it is called where that says
 *  no region. */
const placeOf = (env: Env): string => (env.PLACE || "origin").replace(/-[a-z]-\d+$/, "");

/** A request was answered. `from`: since when somebody waited for it. */
export function measured(env: Env, ctx: ExecutionContext, app: string, served: Served | undefined, status: number, from: number): void {
  if (served?.counted && served.address) add(env, ctx, app, { at: Date.now(), counted: served.counted, address: served.address, place: placeOf(env), status, ms: Math.max(0, Date.now() - from), late: false });
}
/** What was done with no connection has arrived, this long after it was done. */
export function arrived(env: Env, ctx: ExecutionContext, app: string, served: Served | undefined, status: number, ms: number): void {
  if (served?.counted && served.address) add(env, ctx, app, { at: Date.now(), counted: served.counted, address: served.address, place: placeOf(env), status, ms: Math.max(0, Math.floor(ms)), late: true });
}

function add(env: Env, ctx: ExecutionContext, app: string, one: One): void {
  let mine = gathering.get(app);
  if (!mine) gathering.set(app, (mine = { measured: [], rows: [], n: 0, batch: null, waiting: 0, handing: 0 }));
  mine.measured.push(one);
  if (mine.measured.length >= ADDED_UP) addUp(mine);
  // The first since the last were handed over waits, and hands over all that came after it.
  if (Date.now() - mine.waiting > GONE_MS) { mine.waiting = Date.now(); ctx.waitUntil(later(env, app, mine)); }
}
function addUp(mine: Gathering): void {
  if (mine.measured.length) mine.rows = ask({ op: "timesGathered", rows: mine.rows, measured: mine.measured });
  mine.measured = [];
}

/** Hand over in ten seconds. While that cannot be done, more is added up, and it is tried again. */
async function later(env: Env, app: string, mine: Gathering): Promise<void> {
  do {
    mine.waiting = Date.now();
    await new Promise((on) => setTimeout(on, HAND_OVER_MS));
    await handOver(env, app).catch(() => {});
  } while (mine.batch || mine.rows.length || mine.measured.length);
  mine.waiting = 0;
}

/** Hand over what this process has. One at a time: whoever finds another at it leaves it to that
 *  one. */
async function handOver(env: Env, app: string): Promise<void> {
  const mine = gathering.get(app);
  if (!mine || Date.now() - mine.handing < GONE_MS) return;
  me ||= crypto.randomUUID();
  try {
    for (;;) {
      mine.handing = Date.now();
      if (!mine.batch) {
        addUp(mine);
        if (!mine.rows.length) return;
        mine.batch = { n: ++mine.n, rows: mine.rows.splice(0, AT_ONCE) };
      }
      await timesOf(env, app).take(me, mine.batch.n, mine.batch.rows);
      mine.batch = null;
    }
  } finally { mine.handing = 0; }
}

/** What is asked of an application's times. `within`: only how many were answered within so many
 *  milliseconds. `step`: also one step of so many minutes after the other. `look`: only of these
 *  components. */
interface Asked { from: number; until: number; within: number | null; step: number | null; look: string[] | null }
type Took = Record<string, Omit<Said, "when"> & { when?: Record<string, unknown> }>;

/** Raised as NOT_A_STEP where `within` is a time for which it is not known. */
export async function timesFrom(env: Env, app: string, { from, until, within, step, look }: Asked): Promise<Took> {
  const pieces = ask({ op: "timesCover", from, until, most: step, within, now: Date.now() });
  // What this process has not handed over yet is in it. What others have is, within ten seconds.
  await handOver(env, app);
  return timesOf(env, app).read(pieces, within, step, look);
}

/** Of a number in a request: a whole one, or none. */
export const wholeOf = (said: unknown): number | null => { const n = Math.floor(Number(said)); return said !== null && said !== "" && Number.isFinite(n) && n > 0 ? n : null; };

/** How long a sender is remembered: longer than what it hands over may be old. */
const SENDERS_KEPT_MS = 60 * 24 * 3_600_000;

export class Times extends DurableObject<Env> {
  constructor(ctx: DurableObjectState, env: Env) {
    super(ctx, env);
    ctx.storage.sql.exec("CREATE TABLE IF NOT EXISTS times (span INTEGER, minute INTEGER, by TEXT, version TEXT, split TEXT, arm TEXT, place TEXT, what TEXT, PRIMARY KEY (span, minute, by, version, split, arm, place)) WITHOUT ROWID");
    ctx.storage.sql.exec("CREATE TABLE IF NOT EXISTS senders (who TEXT PRIMARY KEY, n INTEGER, at INTEGER)");
  }
  /** Take what somebody measured, once: whoever did not hear that it was taken sends it again
   *  under the same number. */
  take(who: string, n: number, rows: Row[]): void {
    const sql = this.ctx.storage.sql, now = Date.now();
    this.ctx.storage.transactionSync(() => {
      const last = sql.exec("SELECT n FROM senders WHERE who = ?", who).toArray()[0]?.n as number | undefined;
      if (last !== undefined && n <= last) return;
      sql.exec("INSERT INTO senders (who, n, at) VALUES (?, ?, ?) ON CONFLICT DO UPDATE SET n = excluded.n, at = excluded.at", who, n, now);
      const spread = ask({ op: "timesSpread", rows, now });
      const had = spread.rows.flatMap((r) => sql.exec("SELECT * FROM times WHERE span = ? AND minute = ? AND by = ? AND version = ? AND split = ? AND arm = ? AND place = ?", r.span, r.minute, r.by, r.version, r.split, r.arm, r.place).toArray().map(rowOf));
      for (const r of ask({ op: "timesGathered", rows: [...had, ...spread.rows], measured: [] })) {
        sql.exec("INSERT INTO times (span, minute, by, version, split, arm, place, what) VALUES (?, ?, ?, ?, ?, ?, ?, ?) ON CONFLICT DO UPDATE SET what = excluded.what", r.span, r.minute, r.by, r.version, r.split, r.arm, r.place, JSON.stringify(r.what));
      }
      for (const { span, before } of spread.over) sql.exec("DELETE FROM times WHERE span = ? AND minute < ?", span, before);
      sql.exec("DELETE FROM senders WHERE at < ?", now - SENDERS_KEPT_MS);
    });
  }
  read(pieces: Piece[], within: number | null, step: number | null, look: string[] | null): Took {
    const sql = this.ctx.storage.sql;
    /** Some at a time: a month of a large application is more than the core is to be handed at once. */
    const sum = (step: number | null): Row[] => {
      let sum: Row[] = [], some: Row[] = [];
      const add = () => { sum = ask({ op: "timesSummed", rows: [...sum, ...some], step, look }); some = []; };
      for (const p of pieces) {
        for (const r of sql.exec(`SELECT * FROM times WHERE span = ? AND minute >= ? AND minute < ? ${step === null ? "" : "AND split = ''"}`, p.span, p.from, p.until)) { some.push(rowOf(r)); if (some.length >= AT_ONCE) add(); }
      }
      add();
      return sum;
    };
    const said = ask({ op: "timesShown", rows: sum(null), steps: step === null ? null : sum(step), within });
    return Object.fromEntries(Object.entries(said).map(([by, { when, ...all }]) => [by, { ...all, ...(when ? { when: Object.fromEntries(Object.entries(when).map(([at, took]) => [new Date(Number(at)).toISOString(), took])) } : {}) }]));
  }
}
const rowOf = (r: Record<string, unknown>): Row => ({ ...r, what: JSON.parse(r.what as string) }) as Row;
