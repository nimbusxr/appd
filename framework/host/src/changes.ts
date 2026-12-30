// The changes of an application: what became of each request that changed something, by its id.
//
// Such a request has an id its sender gave it, or the node it was made at while that could not reach this host.
// This remembers what became of it, so a request sent twice (the answer to the first was lost on
// the way) is applied once; and it finishes what was begun and left. And it keeps every request that could not
// be applied: a component refused it, or broke down over it each time, or whoever made it can no longer sign in. Those
// are claims. Something may have happened in the world on the strength of them (something was handed over), so they are
// never dropped: a person settles them, or has them carried out again (ADR 127).
//
// Every change goes by here, twice. So an application has sixteen of these (runtime.ts, `changesOf`), and a change's id
// says which has it: all that is known of one is in one place, and written in one step (ADR 99).
//
// All of that is kept for a day. Of the changes before only a few bytes are left: which one it was, what it asked for
// and how it ended (`past`, ADR 104).
import { DurableObject } from "cloudflare:workers";
import { words } from "./again.ts";
import { ask } from "./core.ts";
import type { AskedOutside, Counted, End, Event, Promised, Recalled, Standing } from "./core.gen.ts";
import { clockOf, ledgerOf, nth, published, SILENT_MS } from "./runtime.ts";
import type { Env, Handing } from "./runtime.ts";
import type { Undo } from "./outside.ts";

export interface Replayed {
  id: string;
  /** applied: done. refused: a component said no. failed: it broke down over it, each time. held: nobody it could be done as. */
  state: "applied" | "refused" | "failed" | "held";
  subject: string | null;
  scope: string;
  method: string;
  path: string;
  body: string;
  /** When the node says the request was made: its clock, its claim. */
  madeAt: number;
  node: string | null;
  receivedAt: number;
  status: number;
  answer: string;
  reason: string | null;
  settledAt?: number | null;
  settledBy?: string | null;
  /** The node whose count of it stands (framework/core/src/replay.rs): who sends it next hears that. */
  counted: string | null;
  /** What waits to be undone until a person says whether it is to be (`settles`). */
  undoes?: { component: string; entrypoint: string }[];
}

/** What is known of one for whoever sends it again: when it was `receivedAt`, for a day. `running`: it is a claim, and is being
 *  carried out again right now. */
type Seen = Pick<Replayed, "state" | "status" | "answer" | "counted" | "settledAt"> & Partial<Pick<Replayed, "node">> & { receivedAt?: number; running: boolean };
/** What a claim came with from its node, and who this host was told was asking then: with that it can be carried out again. Nobody
 *  is shown it. */
export interface Brought { url: string; headers: [string, string][]; as: string | null }

/** What a request can be given where it runs, and is given again when it is run again: the
 *  time, a new id, and what a record that is settled by merge answered (that record's copy at the node
 *  carries what was done to it). The numbers of a sequence are kept where the sequence is (ledger.ts). */
const INPUTS = ["now", "uuid", "merged"] as const;
type Input = (typeof INPUTS)[number];
/** Each kind, by who was given it (a component, an entity's operation), in order. */
interface Kept {
  /** When it was begun, and a seed for its ids (runtime.ts). */
  base: Handing["base"];
  given: Record<Input, Record<string, unknown[]>>;
  /** How many of each a run has been handed. What was given is kept, and what is asked for
   *  beyond it is made and kept too, so that every run of a request is handed the same. */
  at: Record<string, number>;
  /** The enrolled node that passed this on said what it is to be given (framework/core/src/once.rs), and hears
   *  which of its numbers were: of which application, and whether there are any. */
  promised?: { app: string; numbers: boolean };
  /** How often what serves it broke down over it, where it was run again after that (framework/core/src/replay.rs). */
  failed?: number;
  carried?: Handing["carried"];
  /** How many runs of its attempt have begun and not said that they are over. */
  runs?: number;
  /** When the last of them began. */
  begun?: number;
  /** A run of its attempt was stopped after it had begun: what it asked for last may have been done. */
  half?: true;
  /** What was published when its attempt began (`generation`): each run of it goes by that as long as it can (`goesBy` in runtime.ts).
   *  Null: it is not known. */
  within?: number | null;
  /** What the runs of its attempt promised to undo that were stopped half way, and said so. */
  left?: Undo[];
  /** What is to be undone of its attempt if a person says so, and not before (`stays`). */
  settles?: Undo[];
  /** A person said that what it did stays, all of it. */
  whole?: true;
  /** What was to be undone of the attempts before, by name. */
  owed?: string[];
  /** Some of that could not be undone, and is a person's: so is what becomes of the change. */
  stuck?: true;
  /** What it was told of systems outside where it ran before, `from` which machine that is, and which of it was undone here with an attempt that came to
   *  nothing: that is asked anew. (The first that brings it is the one. What another was told is seen to in index.ts.) `over`: as in `Tally`. */
  outside?: AskedOutside[]; from?: string | null; undid?: number[]; over?: string | null;
  /** A run of its attempt had begun before that was brought, and had had these questions asked by these machines. */
  unheard?: Record<string, string[]>;
  /** The questions of its attempt that went to enrolled machines, by their names: which of these may have been asked, the last one at the end, and which runs
   *  had it asked. */
  gaveTo?: Record<string, { to: string[]; runs: string[] }>;
  /** Those of which a run was told that nobody is there to ask them, why, and which runs those are. */
  nobody?: Record<string, { why: string; runs: string[] }>;
}
/** What is to be done about a change that is to happen once. `run`: run it, under that name.
 *  `first`: when it was first begun, if it was before and is still not answered. `failed`: as in `Kept`. */
type Begin = ({ state: "run"; run: string; first: number | null; failed: number } & Handing) | { state: "done"; status: number; answer: string; headers: Record<string, string> } | { state: Exclude<Standing, "new" | "again" | "done"> | "large" };
/** A run is named `<id>#<attempt>.<a name of its own>`. Runs of one attempt go on where others
 *  stopped. One that got to its end and failed is followed by another attempt, from the start.
 */
export const requestOf = (run: string) => run.slice(0, run.lastIndexOf("#"));
/** Why it is a claim, where an earlier run of an attempt that came to nothing may have done more than the last one got to. */
export const halfKnown = (why: string | null) => `${why ?? "it came to nothing"}. An earlier run of it did not get to its end: if that one did more than this one, it is not undone, and nobody knows of it`;
/** The same, where it was refused by another composition than that one ran in: perhaps for what that one had done. */
export const stays = (why: string | null) => `${why ?? "it came to nothing"}. The application had been changed, and an earlier run of it did not get to its end: that one may have done all of it, or a part. So nothing is undone before somebody has looked, and says "stands" or "undo" when they settle it. Where it is carried out again, it is undone first`;
/** What whoever sent that hears. */
const UNSURE: Said = { status: 409, answer: JSON.stringify({ error: { code: "HALF_DONE", message: "this was begun, and how far it got is not known: a person has to look" } }) + "\n", headers: { "content-type": "application/json" } };
/** What of that is undone with these. */
const undid = (kept: Kept | undefined, undo: Undo[]): Pick<Kept, "undid"> => { const all = undo.flatMap(({ brought }) => brought ?? []); return all.length ? { undid: [...new Set([...kept?.undid ?? [], ...all])] } : {}; };
/** Which machines may have done each question of its attempt. */
const passed = ({ gaveTo = {} }: Partial<Kept>): Record<string, string[]> => Object.fromEntries(Object.entries(gaveTo).map(([name, { to }]) => [name, to]));
const nothing = (): Kept => ({ base: { at: Date.now(), seed: crypto.randomUUID() }, given: { now: {}, uuid: {}, merged: {} }, at: {} });
/** A request as it came, kept until it is answered: should whatever runs it die, and whoever
 *  sent it not ask again, it is finished from here. */
export interface Sent { app: string; method: string; url: string; scope: string; path: string; headers: [string, string][]; body: string; generation: number }
/** For how long somebody who gave no key is kept while something cannot be reached. Meanwhile it is tried again and again (`once` in index.ts),
 *  and between two tries no run is under way. */
export const TRIED_MS = 8_000;
/** When a request nobody has answered is taken to be left: its sender would have asked again, and if they are still here, they have
 *  long been told that it is being finished. So it is more than TRIED_MS, by as long as the last try may take to begin. (It counts from when
 *  the request first came, too: where a run stopped, `began` is 0, and whoever sent it is about to try again.) */
const LEFT_MS = TRIED_MS + 7_000;
/** For how long after the last change the clock goes on looking here, at least. */
const LATELY_MS = 30 * 60_000;
/** How much is kept of one: workerd's store takes 8 MB in one row. JSON always fits (framework/core/src/carries.rs). */
const KEPT_BYTES = (8 << 20) - 1024;
/** What stands once a run is over: what it said, or another before it; "next": nothing yet, and another run goes on. `took`: which of the
 *  numbers it was promised were used. `half`: an earlier run may have done what nobody knows of; "stays": and nothing is undone. `left`: what was left over (`Tally`)
 *  is written down. */
interface Stands { stands: "this" | "next" | Said | null; took: string | null; half?: boolean | "stays"; left?: true }
/** How a request was answered. */
export interface Said { status: number; answer: string; headers: Record<string, string> }
/** What is counted of a request that is over: when it was made, which component served it, and what its
 *  components counted. And the `events`: what they said happened, for others to hear of. `within`: the composition it ran in, unless
 *  it was told something that another run may be told otherwise. `moved`: that is another than its attempt began in, or was for a part of it. `line`: it was connected to a system where nothing is known to be done once.
 *  `left`: a claim, for what was done outside where it ran before and comes to nothing here. `over`: the same of a change that was refused, in words, or that there is none. */
export interface Tally { left?: Replayed; over?: string | null; at: number; within?: number; moved?: true; line?: true; served?: Counted; said?: { name: string; amount: number; counted: Counted }[]; events?: Happened }
/** What happened in an application. */
export interface Happened { app: string; all: Event[] }
/** How the host's own counts are named: a request that came to something, one that was refused
 *  and one that failed. No component can name one so. */
const ENDED = { answered: "$answered", refused: "$refused", failed: "$failed" } as const;
/** Counts are kept by the minute for two days, and by the hour for as long as anybody looks. */
const MINUTE = 60_000, MINUTES_KEPT = 2 * 24 * 60, HOURS_KEPT = 400 * 24 * 60;
/** What one component counted: under each name, how many in all, by the version that counted,
 *  and by what the request was given of each split component. */
interface Count { total: number; versions: Record<string, number>; arms: Record<string, Record<string, number>>; when?: Record<string, number> }
type Counts = Record<string, Record<string, Count>>;
/** What the ids of changes begin with that nobody gave a key. */
export const UNNAMED = "unnamed:";
/** And of those that the clock begins, because their time has come (ADR 78). */
export const TIMED = "every:";
const HOUR = 3_600_000, DAY = 24 * HOUR;
/** How long all of a change is kept: its answer, and what it was given. After that no run of it is begun again
 *  (framework/core/src/once.rs), and whatever it changed has forgotten its runs (`SAID_KEPT_MS` there). */
export const WHOLE_MS = 28 * HOUR;
/** For how many days it is known that there was one: for longer than anybody asks again. One that was made at a node that
 *  was cut off is known for good: nobody can say how long a device will be away. */
const KNOWN_DAYS = 30;
/** With how many new changes it is looked whose day is over, and for how many of them at once. */
const TIDIED_WITH = 16, TIDIED = 32;
/** A name of a few bytes, as the database takes it. */
const bytes = (of: number[]): ArrayBuffer => new Uint8Array(of).buffer;

export class Changes extends DurableObject<Env> {
  constructor(ctx: DurableObjectState, env: Env) {
    super(ctx, env);
    ctx.storage.sql.exec("CREATE TABLE IF NOT EXISTS changes (id TEXT PRIMARY KEY, print TEXT, attempt INTEGER, first INTEGER, began INTEGER, at INTEGER, ended INTEGER, status INTEGER, answer TEXT, headers TEXT, sent TEXT)");
    ctx.storage.sql.exec("CREATE INDEX IF NOT EXISTS changes_at ON changes (at)");
    // Every few seconds somebody looks which of all these are not done with: those few have an index of their own. The
    // same for whatever else is looked for among all that is kept here.
    ctx.storage.sql.exec("CREATE INDEX IF NOT EXISTS changes_left ON changes (at) WHERE sent IS NOT NULL AND ended IS NULL");
    // What is left of those whose day is over, in the order of what names them: there is no index beside it, which
    // would take as much again. `day`: when it was; none: it is known for good. `counted`: as in `replays`.
    ctx.storage.sql.exec("CREATE TABLE IF NOT EXISTS past (id BLOB PRIMARY KEY, print INTEGER, how INTEGER, day INTEGER, counted TEXT) WITHOUT ROWID");
    ctx.storage.sql.exec("CREATE TABLE IF NOT EXISTS undos (id TEXT PRIMARY KEY, what TEXT, since INTEGER, tried INTEGER)");
    ctx.storage.sql.exec(`CREATE TABLE IF NOT EXISTS replays (id TEXT PRIMARY KEY, state TEXT, subject TEXT, scope TEXT, method TEXT, path TEXT, body TEXT,
      made_at INTEGER, node TEXT, received_at INTEGER, status INTEGER, answer TEXT, reason TEXT, settled_at INTEGER, settled_by TEXT, counted TEXT)`);
    ctx.storage.sql.exec("CREATE INDEX IF NOT EXISTS replays_open ON replays (settled_at) WHERE settled_at IS NULL");
    ctx.storage.sql.exec("CREATE INDEX IF NOT EXISTS replays_over ON replays (state, settled_at) WHERE settled_at IS NOT NULL");
    ctx.storage.sql.exec("CREATE TABLE IF NOT EXISTS counts (minute INTEGER, by TEXT, version TEXT, name TEXT, split TEXT, arm TEXT, n INTEGER, PRIMARY KEY (minute, by, version, name, split, arm)) WITHOUT ROWID");
    // What happened, in the order in which it was written down (ADR 135). Whoever reads this reads it in the bucket, and nothing else that is
    // here: its name and its columns stay as they are. A number is one more than the last, and the last one stays (`tidy`): none is given twice, and
    // whoever finds one missing came too late.
    ctx.storage.sql.exec("CREATE TABLE IF NOT EXISTS events (n INTEGER PRIMARY KEY, id TEXT, kept INTEGER, at INTEGER, app TEXT, by TEXT, kind TEXT, key TEXT, data TEXT)");
    this.looked = (ctx.storage as any).kv.get("looked") ?? 0;
    void ctx.blockConcurrencyWhile(async () => { this.rings = await ctx.storage.getAlarm(); });
  }

  private read(r: Record<string, unknown>): Replayed {
    return {
      id: r.id as string, state: r.state as Replayed["state"], subject: (r.subject as string | null) ?? null, scope: r.scope as string, method: r.method as string, path: r.path as string,
      body: r.body as string, madeAt: r.made_at as number, node: (r.node as string | null) ?? null, receivedAt: r.received_at as number, status: r.status as number, answer: r.answer as string,
      reason: (r.reason as string | null) ?? null, settledAt: (r.settled_at as number | null) ?? null, settledBy: (r.settled_by as string | null) ?? null, counted: (r.counted as string | null) ?? null,
      ...(r.settled_at === null && this.asked(r.id as string)),
    };
  }
  /** Of a claim that is nobody's to undo by itself: what a person has to say of it. */
  private asked(id: string): Pick<Replayed, "undoes"> | undefined {
    const { settles } = ((this.ctx.storage as any).kv.get(`inputs:${id}`) as Kept | undefined) ?? {};
    return settles?.length ? { undoes: settles.map(({ by, entrypoint }) => ({ component: by, entrypoint })) } : undefined;
  }

  // A change that is to happen once, however often it is sent: one a client gave a key, or
  // one that was made at a node while it was cut off.

  /** Begin a run of it, if the core says so. A run that died is followed by another, which is
   *  handed what that one was given; what it had done already is not done again (shim.js.txt).
   *  `ran`: it ran at an enrolled node. The clock readings, ids and numbers it was given there
   *  are what it is given here, in the same order, so that what it made there (a session's
   *  token, when it began) is what it makes here. If the node had passed it on and it had
   *  been begun here, it goes on as it began here. `carried`: the scopes that node is enrolled for, where this host may have to
   *  finish it without that node. `promised`: what that node would be given if
   *  it had to run it after all, so that it is the same here. `again`: it is a claim, and somebody who looks after the
   *  application says that it is to be done after all. `tells`: whoever begins it tells it again what it was told outside (`beginTold`). */
  begin(id: string, print: string, sent?: Sent | null, ran?: (Partial<Record<Input, Record<string, unknown[]>>> & Pick<Kept, "carried" | "outside" | "from"> & { generation: number }) | null, promised?: (Promised & { app: string }) | null, again = false, tells = false): Begin {
    // An older appd, while servers are given a new one, would ask all of it once more. The node sends it again.
    if (ran?.outside?.length && !tells) return { state: "running" };
    const sql = this.ctx.storage.sql, kv = (this.ctx.storage as any).kv, now = Date.now();
    // What it came to stands no longer: it goes from the start, as one that came to nothing. (One that was done stays done:
    // a node may have passed it on, not heard so, and sent it once more when nobody was signed in.)
    const stood = again && this.waits(id) && sql.exec("SELECT 1 FROM changes WHERE id = ? AND print = ? AND ended IS NOT NULL AND status >= 400", id, print).toArray().length > 0;
    if (stood) this.settled(id);
    if (stood && this.unsettled(id, now, true)) return { state: "running" };
    if (stood) sql.exec("UPDATE changes SET attempt = attempt + 1, first = NULL, began = 0, ended = NULL, status = NULL, answer = NULL, headers = NULL WHERE id = ?", id);
    const row = sql.exec("SELECT print, attempt, first, began, ended, status, answer, headers FROM changes WHERE id = ?", id).toArray()[0] as any, past = row ? null : this.recalled(id, print);
    const state = row ? this.stands(id, row, print) : past?.standing ?? "new";
    if (state === "done") return row ? { state, status: row.status, answer: row.answer, headers: JSON.parse(row.headers) } : { state, status: past!.said!.status, answer: past!.said!.body, headers: { "content-type": past!.said!.type } };
    if (state !== "new" && state !== "again") return { state };
    // Another attempt is given the same ids as the last one. What is still undone of that one would be undone of this one.
    const next = row?.first === null, had = kv.get(`inputs:${id}`) as Kept | undefined;
    if (next && had?.stuck && !again) return { state: "lost" };
    if (next && !stood && this.unsettled(id, now, false)) return { state: "running" };
    const text = sent ? JSON.stringify(sent) : null;
    if (text && new TextEncoder().encode(text).byteLength > KEPT_BYTES) return { state: "large" };
    const attempt = row?.attempt ?? past?.attempt ?? 0;
    if (state === "new") {
      if (++this.begun % TIDIED_WITH === 0) this.tidy(TIDIED);
      if (past) sql.exec("DELETE FROM past WHERE id = ?", past.id);
      sql.exec("INSERT INTO changes (id, print, attempt, first, began, at) VALUES (?, ?, ?, ?, ?, ?)", id, print, attempt, now, now, now);
    } else sql.exec("UPDATE changes SET first = COALESCE(first, ?), began = ?, at = ? WHERE id = ?", now, now, now, id);
    if (text) sql.exec("UPDATE changes SET sent = ? WHERE id = ?", text, id);
    if (text) this.leaves(sent!.app, id); else this.wake(now + HOUR);
    const kept = had ?? nothing();
    if (promised && !kept.promised) Object.assign(kept, { promised: { app: promised.app, numbers: Object.keys(promised.numbers).length > 0 }, base: { at: promised.at, seed: promised.seed } });
    if (ran) {
      if (ran.carried) kept.carried = ran.carried;
      for (const kind of INPUTS) for (const [by, values] of Object.entries(ran[kind] ?? {})) {
        if (!Array.isArray(values)) continue;
        const had = (kept.given[kind][by] ??= []);
        had.push(...values.slice(had.length));
      }
      if (ran.outside?.length && !kept.outside) Object.assign(kept, { outside: ran.outside, from: ran.from ?? null, ...(row && !next && { unheard: passed(kept) }) });
    }
    Object.assign(kept, { runs: (next ? 0 : kept.runs ?? 0) + 1, begun: now });
    if (next) for (const was of ["left", "stuck", "half", "within", "whole", "gaveTo", "nobody", "unheard", "over"] as const) delete kept[was];
    if (kept.within === undefined) kept.within = sent?.generation ?? ran?.generation ?? null;
    kv.put(`inputs:${id}`, kept);
    const run = `${id}#${attempt}.${crypto.randomUUID().slice(0, 8)}`;
    this.newest.set(id, run);
    this.asking.delete(id);
    return { state: "run", run, first: row?.first ?? null, failed: kept.failed ?? 0, base: kept.base, given: { now: kept.given.now, uuid: kept.given.uuid }, carried: kept.carried, within: kept.within,
      ...(kept.outside && { outside: kept.outside, from: kept.from, undid: kept.undid, unheard: kept.unheard }), ...(kept.gaveTo && { passed: Object.fromEntries(Object.entries(passed(kept)).map(([name, to]) => [name, to.at(-1)!])) }) };
  }
  /** The same, of a change that a system outside was asked something for where it ran before. (It has a name of its own: one that runs in an older appd does not know
   *  it, and would keep nothing of that.) */
  beginTold(id: string, print: string, sent: Sent | null, ran: Parameters<Changes["begin"]>[3], again = false): Begin { return this.begin(id, print, sent, ran, null, again, true); }
  private stands(id: string, row: any, print: string): Standing {
    const now = Date.now();
    return ask({ op: "onceStanding", known: { print: row.print, first: row.first ?? now, began: row.began, asked: this.asking.get(id) ?? 0, ended: row.ended !== null }, print, now });
  }
  /** Is anything of the last attempt still to be undone, or is somebody running it who may still do something? `ended`: it was
   *  answered, and the run that did so is over, but did not write that down. */
  private unsettled(id: string, now: number, ended: boolean): boolean {
    const kept = (this.ctx.storage as any).kv.get(`inputs:${id}`) as Kept | undefined;
    if ((kept?.runs ?? 0) > (ended ? 1 : 0) && now - Math.max(kept!.begun ?? 0, this.heard.get(id) ?? this.since) < SILENT_MS) return true;
    return this.ctx.storage.sql.exec("SELECT id FROM undos WHERE id >= ? AND id < ?", `${id}~`, `${id}~\uffff`).toArray().some((u: any) => /^\d+~[0-9a-f.]+$/.test(u.id.slice(id.length + 1)));
  }
  /** The run asks a system outside, now. (It is not kept: where it is forgotten, another run may begin beside it a few
   *  seconds sooner.) */
  asks(run: string): void { const id = requestOf(run), now = Date.now(); this.heard.set(id, now); if (this.newest.get(id) === run) this.asking.set(id, now); }
  /** When a run of a change last gave a sign, as far as this has heard: since when it is here. It stays until the change is answered,
   *  and longer than its attempt: the next one waits by it for whoever is still running the last. (Of a change that came to nothing and
   *  is not sent again it stays for as long as this is here.) */
  private heard = new Map<string, number>();
  private since = Date.now();
  /** Is this run still the one to say what became of its request? Not if another answered it
   *  first, or came to nothing and was undone. `nothing`: that is what became of its attempt, so whatever this run did is undone
   *  too. `late`: so it is, and another attempt has begun since, or its day is over and nobody knows. */
  private holds(run: string): { id: string; row: Record<string, any> | undefined; same: boolean; holds: boolean; nothing: boolean; late: boolean } {
    const id = requestOf(run), attempt = Number(run.slice(id.length + 1).split(".")[0]);
    const row = this.ctx.storage.sql.exec("SELECT attempt, first, ended, status, answer, headers FROM changes WHERE id = ?", id).toArray()[0] as any;
    const same = row?.attempt === attempt;
    return { id, row, same, holds: same && row.ended === null, nothing: !!row && (same ? row.ended !== null && row.status >= 400 : row.attempt > attempt), late: !row || (!same && (row.first !== null || row.ended !== null)) };
  }
  /** A run got to its end, and it was no answer: what it had begun is undone. If the request
   *  is sent again, it is from the start. Null: that is not this run's to say any more. `how`: a node sends it again, as what serves it
   *  broke down ("again", and that is counted), or once whoever made it has signed in ("held"). Then the attempt may not be over: "next". */
  over(run: string, undo: Undo[] = [], how?: "again" | "held"): "this" | "next" | null {
    const { id, holds } = this.holds(run), kv = (this.ctx.storage as any).kv;
    if (!holds) { this.gone(run, undo); return null; }
    const kept = kv.get(`inputs:${id}`) as Kept | undefined;
    if (how && this.goesOn(run, undo, kept, how)) return "next";
    if (this.further(kept, 401)) this.unknown(id, 401, "", halfKnown("it was not let in any more"));
    this.nothing(id, undo, kept && { ...kept, runs: (kept.runs ?? 1) - 1, ...(how === "again" && { failed: (kept.failed ?? 0) + 1 }) });
    return "this";
  }
  /** Its attempt came to nothing. */
  private nothing(id: string, undo: Undo[], kept: Kept | undefined): void {
    const left = kept?.left ?? [];
    this.newest.delete(id); this.asking.delete(id);
    this.owe(undo); this.owe(left, true);
    if (kept) (this.ctx.storage as any).kv.put(`inputs:${id}`, { ...kept, ...undid(kept, [...undo, ...left]), owed: [...new Set([...kept.owed ?? [], ...[...undo, ...left].map((u) => u.id)])] });
    this.ctx.storage.sql.exec("UPDATE changes SET attempt = attempt + 1, first = NULL, began = 0, sent = NULL WHERE id = ?", id);
  }
  /** Was there a run in this attempt before this one that did something, and never got to its end? */
  private before(kept: Kept | undefined): boolean { return (kept?.runs ?? 1) > 1 || !!kept?.half; }
  /** And may it have done more than this one got to? Whatever a run is told is what the one before it was told, so it gets at least as far,
   *  and promises the same. Not where it was not let in, broke down, or did not go by the composition the first one began in. */
  private further(kept: Kept | undefined, status: number, within?: number): boolean {
    return this.before(kept) && (status >= 500 || status === 401 || status === 403 || within === undefined || within !== kept!.within);
  }
  /** The attempt is not over although this run is, where an earlier one never got to its end. What that one did nobody knows but a run
   *  that gets as far. So another run goes on. */
  private goesOn(run: string, undo: Undo[], kept: Kept | undefined, how: "again" | "held"): boolean {
    if (!this.before(kept)) return false;
    if (how === "again") (this.ctx.storage as any).kv.put(`inputs:${requestOf(run)}`, { ...kept, failed: (kept!.failed ?? 0) + 1 });
    this.gone(run, undo);
    this.stops(run);
    return true;
  }
  /** Another run may begin at once, if none has. */
  private stops(run: string): void {
    const id = requestOf(run);
    if ((this.newest.get(id) ?? run) === run) this.ctx.storage.sql.exec("UPDATE changes SET began = 0 WHERE id = ?", id);
  }
  private sent(id: string): { sent: string | null; first: number } { return this.ctx.storage.sql.exec("SELECT sent, first FROM changes WHERE id = ?", id).toArray()[0] as any; }
  /** It came to nothing, and an earlier run may have done what nobody knows of. That is a person's to look at. (Where a node sent it, it
   *  is a claim anyway: index.ts says it there.) */
  private unknown(id: string, status: number, answer: string, why: string): void {
    const { sent, first } = this.sent(id);
    if (sent) this.persons(id, JSON.parse(sent), first, status, answer, why);
  }
  private persons(id: string, { scope, method, path, body }: Sent, madeAt: number, status: number, answer: string, reason: string): void {
    this.record({ id, state: status < 500 ? "refused" : "failed", subject: null, counted: null, scope, method, path, body, madeAt, node: null, receivedAt: Date.now(), status, answer, reason });
  }
  /** Does this run still count? It asks that when it has not been heard of for long, before it does anything more. */
  stillCounts(run: string): boolean {
    const { id, holds } = this.holds(run);
    if (holds) this.heard.set(id, Date.now());
    return holds;
  }
  /** A run is over, and what became of its request was said before that, or is still to be said. If its attempt came to nothing,
   *  whoever said so may not have got as far as this one: the rest is undone now. (What both did has one name, and is undone once.)
   *  Where another attempt has begun since, nothing is undone by itself: it was given the same ids, and what it did may be what would
   *  be undone. That is a person's to say. `half`: it was stopped after it had begun. */
  private gone(run: string, undo: Undo[], half = false): void {
    const { id, row, nothing, late } = this.holds(run), kv = (this.ctx.storage as any).kv, kept = kv.get(`inputs:${id}`) as Kept | undefined;
    const mine = undo.filter((u) => !kept?.owed?.includes(u.id));
    if (late) {
      const past = row ? null : this.recalled(id, null)?.said;
      const stands = row ? `attempt ${row.attempt + 1} ${row.ended === null ? "is under way" : row.status < 400 ? "went well and stands" : "was refused"}` : past ? `it was answered with ${past.status} in the end` : "what became of it is not known any more";
      for (const u of mine) this.unable(u, Date.now(), `attempt ${Number(run.slice(id.length + 1).split(".")[0]) + 1} of ${id} came to nothing, and one run of it was heard of too late for this to be undone by itself: ${stands}, and has the same ids`);
      return;
    }
    if (nothing && kept?.settles) kept.settles = [...kept.settles, ...mine.filter((u) => !kept.settles!.some((had) => had.id === u.id))];
    else if (nothing && !kept?.whole) this.owe(mine, true);
    if (!kept) return;
    if (nothing) Object.assign(kept, !kept.settles && !kept.whole && undid(kept, mine), { owed: [...kept.owed ?? [], ...mine.map((u) => u.id)] });
    else if (row!.ended === null) kept.left = [...kept.left ?? [], ...undo.filter((u) => !kept.left?.some((had) => had.id === u.id))];
    // (Whoever runs it next looks for a machine again.)
    if (kept.nobody) kept.nobody = Object.fromEntries(Object.entries(kept.nobody).map(([name, { why, runs }]) => [name, { why, runs: runs.filter((one) => one !== run) }] as const).filter(([, { runs }]) => runs.length));
    kv.put(`inputs:${id}`, { ...kept, runs: Math.max(0, (kept.runs ?? 1) - 1), ...(half && { half }) });
  }
  /** Something could not be undone, or may not be by itself: it is a claim, for a person. */
  private unable(u: Undo, since: number, reason: string): void {
    this.record({ id: u.id, state: "refused", subject: null, counted: null, scope: u.by.split("/")[0], method: "UNDO", path: `${u.by} ${u.entrypoint}.${u.method}`, body: JSON.stringify(u.args), madeAt: since, node: null, receivedAt: Date.now(), status: 0, answer: "", reason });
  }
  /** What is to be undone is kept with the news that the request came to nothing: there is no
   *  moment at which one is known and the other is not. `now`: nobody else does it meanwhile. */
  private owe(undo: Undo[], now = false): void {
    for (const u of undo) this.ctx.storage.sql.exec("INSERT OR IGNORE INTO undos (id, what, since, tried) VALUES (?, ?, ?, ?)", u.id, JSON.stringify(u), Date.now(), now ? 0 : Date.now());
    if (!undo.length) return;
    if (now) this.wake(Date.now()); else this.leaves(undo[0].app, undo[0].id);
  }
  /** A person has looked, and what waited for that is undone. Or it stays (`whole`), with what a run did that is only heard of later. */
  private settled(id: string, whole = false): void {
    const kv = (this.ctx.storage as any).kv, { settles, ...kept } = (kv.get(`inputs:${id}`) as Kept | undefined) ?? nothing();
    if (!settles) return;
    if (!whole) this.owe(settles, true);
    kv.put(`inputs:${id}`, { ...kept, ...(whole ? { whole } : undid(kept, settles)) });
  }
  undone(id: string): void { this.ctx.storage.sql.exec("DELETE FROM undos WHERE id = ?", id); (this.ctx.storage as any).kv.delete(`inputs:${id}`); }
  /** Until when the clock goes round, as far as this has heard. */
  private looked: number;
  /** What begins here has to be finished, even if whoever began it dies: somebody has to look for it in a few seconds. That is the
   *  clock, which goes round all the lists while people change something (clock.ts). Before it does, this is woken by an alarm of its own, and
   *  asks for a round. Whoever makes that change waits for it: an alarm that is new, or comes nearer, has to be in the bucket before anybody
   *  hears that something has begun (ADR 114). What the clock begins itself is no reason to go round, and nobody waits for it. */
  private leaves(app: string, id: string): void {
    const at = Date.now() + LEFT_MS + 1000;
    // (The clocks of two machines may differ.)
    if (this.looked < at + MINUTE && this.wake(at) && !id.startsWith(TIMED)) this.ctx.waitUntil(clockOf(this.env, app).goesRound(app).catch(() => { /* whoever begins something next asks again */ }));
  }
  /** The clock is here, and goes round until then. Has it any reason to: was something changed lately, or left? */
  look(until: number): boolean {
    const sql = this.ctx.storage.sql, now = Date.now();
    if (this.looked !== until) (this.ctx.storage as any).kv.put("looked", this.looked = until);
    const left = sql.exec("SELECT 1 FROM changes WHERE sent IS NOT NULL AND ended IS NULL AND MAX(began, IFNULL(first, 0)) < ? UNION ALL SELECT 1 FROM undos WHERE tried < ? LIMIT 1", now - LEFT_MS, now - LEFT_MS).toArray().length > 0;
    if (left) this.wake(now);
    return left || sql.exec("SELECT 1 FROM changes WHERE at > ? AND id NOT LIKE ? LIMIT 1", now - LATELY_MS, `${TIMED}%`).toArray().length > 0;
  }
  /** This is to be woken by then. If it is anyway, that stays as it is. */
  private wake(at: number): boolean {
    if (this.rings !== null && this.rings <= at) return false;
    this.rings = at;
    void this.ctx.storage.setAlarm(at);
    return true;
  }
  /** How a run ended. Without an answer (it was stopped half way), another may begin at once,
   *  if none has. With one, what stands from now on: this, or what another run said before it,
   *  or nothing, where another came to nothing and was undone. And which of the numbers it was
   *  promised were used: the node has the others back. `undo`: all that this run promised to undo, if it comes to that. */
  async ended(run: string, answer: Said | null, undo: Undo[] = [], tally: Tally | null = null): Promise<Stands> {
    // Which of its numbers were used is asked first: what follows is one step.
    const has = () => (answer ? (this.ctx.storage as any).kv.get(`inputs:${requestOf(run)}`) as Kept | undefined : undefined), kept = has(), promised = kept?.promised;
    const took = promised ? JSON.stringify(promised.numbers ? await ledgerOf(this.env, promised.app).took(requestOf(run)) : {}) : null;
    // (Another run may have handed over something while this waited.)
    return this.close(run, answer, undo, tally, took, promised ? has() : kept);
  }
  private close(run: string, said: Said | null, undo: Undo[], tally: Tally | null, took: string | null, kept: Kept | undefined): Stands {
    const sql = this.ctx.storage.sql, kv = (this.ctx.storage as any).kv, { id, row, same, holds } = this.holds(run);
    // Not for ever, if each of them breaks down; and not where it was connected to a system that would be told all of it once more.
    if (holds && said && said.status >= 500 && !tally?.line && ask({ op: "onceMore", before: kept?.failed ?? 0 }) && this.goesOn(run, undo, kept, "again")) return { stands: "next", took: null };
    const half = holds && !!said && said.status >= 400 && this.further(kept, said.status, tally?.within);
    // It went by another composition than the one before it, and may be refused for what that one did. Perhaps all of it is done. So what
    // was promised is not undone by itself, and whoever sent it hears that nobody knows.
    const unsure = half && !!tally?.moved && said.status < 500 && said.status !== 401 && said.status !== 403, answer = unsure ? UNSURE : said;
    if (!holds || !answer) this.gone(run, undo, !answer && !!tally?.served);
    else if (unsure) {
      const left = kept!.left ?? [], settles = [...undo, ...left.filter((u) => !undo.some((had) => had.id === u.id))];
      kv.put(`inputs:${id}`, kept = { ...kept!, settles });
      this.unknown(id, said.status, said.answer, stays(`it was answered with ${said.status}`));
    } else if (answer.status >= 400) {
      const all = [...undo, ...kept?.left ?? []];
      this.owe(undo); this.owe(kept?.left ?? [], true);
      // (A run that is heard of later promised the same. A machine is not to do that once more, after another one did.)
      if (kept?.outside || kept?.gaveTo) kv.put(`inputs:${id}`, kept = { ...kept, ...undid(kept, all), over: tally?.over, owed: [...new Set([...kept.owed ?? [], ...all.map((u) => u.id)])] });
      if (half) this.unknown(id, answer.status, answer.answer, halfKnown(`it was answered with ${answer.status}`));
    }
    if (!answer) {
      if (holds) this.stops(run);
      return { stands: null, took: null };
    }
    if (!holds) {
      if (!row?.ended) return { stands: null, took: null };
      // Of one that nobody gave a name only how it ended is kept. Runs of one attempt are handed the same, so
      // where this one ended as that one did, its answer says what that one's said.
      const stood = { status: row.status, answer: row.answer, headers: JSON.parse(row.headers) };
      return { stands: id.startsWith(UNNAMED) && same && (answer.status < 400) === (row.status < 400) ? answer : stood, took: null };
    }
    this.newest.delete(id); this.asking.delete(id); this.heard.delete(id);
    if (tally) this.tally(answer.status, tally);
    if (tally?.events && answer.status < 400) this.happened(tally.at, tally.events);
    const left = tally?.left && !unsure && { left: true as const };
    if (left) this.record(tally!.left!);
    // Nobody can ask for it again by a name that only this host knows: all that is kept is that
    // it is over, for a run that has not heard so.
    const stands = unsure ? answer : "this", as = unsure ? "stays" : half;
    if (id.startsWith(UNNAMED)) {
      const known = unsure ? answer : answer.status < 400 ? { status: 200, answer: '{"done":true}\n' } : { status: 409, answer: '{"error":{"code":"REFUSED","message":"this was refused, and undone"}}\n' };
      sql.exec("UPDATE changes SET ended = ?, status = ?, answer = ?, headers = ?, sent = NULL WHERE id = ?", Date.now(), known.status, known.answer, '{"content-type":"application/json"}', id);
      if (!unsure) kv.delete(`inputs:${id}`);
      return { stands, took: null, half: as };
    }
    const headers = { ...answer.headers, ...(took ? { "x-appd-took": took } : {}) };
    sql.exec("UPDATE changes SET ended = ?, status = ?, answer = ?, headers = ?, sent = NULL WHERE id = ?", Date.now(), answer.status, answer.answer, JSON.stringify(headers), id);
    return { stands: unsure ? { ...answer, headers } : "this", took, half: as, ...left };
  }

  // What this host has an enrolled machine ask, as it has no address for it itself (outside.ts). Such a machine does a question once, however often it is given it.
  // So which one it was is written down before it is given one: nobody else is asked the same, as long as that one may have done it.

  /** This run is about to have a question asked by the machine `to`. Which one is to be asked: that, or the one that may have done it already. `any`: it does no harm if
   *  several are asked. `why`: another run went on without it, for that reason, and so does this one. Null: this run was given up, and does nothing more. */
  passes(run: string, name: string, to: string, any: boolean): string | { why: string } | null {
    const { id, row, holds } = this.holds(run), kv = (this.ctx.storage as any).kv;
    // (What is to be undone is in a list of its own, until it was. Two may be about to do that.)
    if (row ? !holds : !this.ctx.storage.sql.exec("SELECT 1 FROM undos WHERE id = ?", id).toArray().length) return null;
    const kept = (kv.get(`inputs:${id}`) as Kept | undefined) ?? nothing(), there = kept.outside?.find((asked) => asked.name === name)?.heard;
    // (What was asked by that name at the node that brought the change here is that node's, whatever this run has heard of it.)
    const { to: had = there ? [kept.from!] : [], runs = [] } = kept.gaveTo?.[name] ?? {}, nobody = kept.nobody?.[name];
    if (nobody) { this.without(run, name, nobody.why); return { why: nobody.why }; }
    if (there?.is === "refusal" && !runs.length) return { why: there.message };
    if (had.length && !had.includes(to) && !any) return had.at(-1)!;
    kv.put(`inputs:${id}`, { ...kept, gaveTo: { ...kept.gaveTo, [name]: { to: [...had.filter((one) => one !== to), to], runs: [...new Set([...runs, run])] } } });
    this.asks(run);
    return to;
  }
  /** That machine was certainly not asked: it says so itself (`sure`), or it never took the question, as far as this run knows. (Of what another run
   *  heard this one knows nothing.) Is there now none that may have done it? */
  frees(run: string, name: string, of: string, sure: boolean): boolean {
    const id = requestOf(run), kv = (this.ctx.storage as any).kv, kept = kv.get(`inputs:${id}`) as Kept | undefined, had = kept?.gaveTo?.[name];
    if (!had) return true;
    const to = sure || had.runs.every((one) => one === run) ? had.to.filter((one) => one !== of) : had.to, { [name]: _, ...others } = kept!.gaveTo!;
    if (to.length < had.to.length) kv.put(`inputs:${id}`, { ...kept!, gaveTo: to.length ? { ...others, [name]: { ...had, to } } : others });
    return !to.length;
  }
  /** This run is about to go on without it, as nobody is there to ask it. From then on no other run of its attempt has it asked, while this one may still be the one that
   *  counts. False: a machine may have done it, and it does not go on. */
  without(run: string, name: string, why: string): boolean {
    const { id, row, holds } = this.holds(run), kv = (this.ctx.storage as any).kv, kept = kv.get(`inputs:${id}`) as Kept | undefined;
    if (kept?.gaveTo?.[name]) return false;
    // (What is to be undone is tried until somebody is there.)
    if (row && holds) kv.put(`inputs:${id}`, { ...kept!, nobody: { ...kept!.nobody, [name]: { why, runs: [...new Set([...kept!.nobody?.[name]?.runs ?? [], run])] } } });
    return true;
  }
  /** What is known of the systems outside that were asked for a change: in which attempt it is, what a node asked before it was brought here, and which
   *  machines have asked for it since. */
  outsideOf(id: string): { attempt: number; from: string | null; names: string[]; undid: number[]; over?: string | null; passed: Record<string, string[]> } | null {
    const row = this.ctx.storage.sql.exec("SELECT attempt FROM changes WHERE id = ?", id).toArray()[0], kept = (this.ctx.storage as any).kv.get(`inputs:${id}`) as Kept | undefined;
    return row ? { attempt: row.attempt as number, from: kept?.from ?? null, names: (kept?.outside ?? []).flatMap(({ name, heard }) => (heard.is === "refusal" ? [] : [name])), undid: kept?.undid ?? [], over: kept?.over, passed: passed(kept ?? {}) } : null;
  }
  // What is left of a change whose day is over (framework/core/src/once.rs).

  /** What is known of one of which only that is left. `print`: none where a node sends what it made. */
  private recalled(id: string, print: string | null): (Recalled & { id: ArrayBuffer; offline: boolean; counted: string | null }) | null {
    const short = ask({ op: "onceShort", id }), row = this.ctx.storage.sql.exec("SELECT print, how, day, counted FROM past WHERE id = ?", bytes(short)).toArray()[0] as any;
    return row ? { ...ask({ op: "onceRecalled", past: { id: short, print: row.print, how: row.how }, print }), id: bytes(short), offline: row.day === null, counted: row.counted } : null;
  }
  /** How many were begun here, for whoever goes by that. */
  private begun = 0;
  /** Of some of those whose day is over, the oldest first, only a few bytes are kept from now on. Are there more? */
  private tidy(most: number): boolean {
    const sql = this.ctx.storage.sql, kv = (this.ctx.storage as any).kv, now = Date.now(), first = Math.floor(now / DAY) - KNOWN_DAYS;
    // (Not of one that is still to be finished: it will be, or it is a person's. Nor of a person's while it waits for them: they
    // may have it carried out again, and it is given what it was given.)
    const over = sql.exec("SELECT id, print, attempt, first, ended, status, at FROM changes WHERE at < ? AND sent IS NULL AND id NOT IN (SELECT id FROM replays WHERE settled_at IS NULL) ORDER BY at LIMIT ?", now - WHOLE_MS, most).toArray() as any[];
    // Nobody can ask for one again that nobody gave a name.
    const named = over.filter((c) => !c.id.startsWith(UNNAMED) && c.at >= first * DAY);
    const how = (c: any): End => (c.ended !== null ? { answered: c.status } : c.first === null ? { nothing: c.attempt } : "halfDone");
    ask({ op: "oncePast", aged: named.map((c) => ({ id: c.id, print: c.print, end: how(c) })) }).forEach((past, i) =>
      sql.exec("INSERT INTO past (id, print, how, day) VALUES (?, ?, ?, ?) ON CONFLICT DO UPDATE SET print = excluded.print", bytes(past.id), past.print, past.how, Math.floor(named[i].at / DAY)));
    for (const { id } of over) { sql.exec("DELETE FROM changes WHERE id = ?", id); kv.delete(`inputs:${id}`); }
    const latest = Math.floor((named.at(-1)?.at ?? 0) / DAY);
    if (latest > (kv.get("latest") ?? 0)) kv.put("latest", latest);
    // The same of what was made at a node, once it is applied, or a month after a person has dealt with it.
    const made = [...sql.exec("SELECT id, method, path, body, state, status, counted FROM replays WHERE state = 'applied' AND settled_at < ? LIMIT ?", now - WHOLE_MS, most), ...sql.exec("SELECT id, method, path, body, state, status, counted FROM replays WHERE state IN ('refused', 'failed', 'held') AND settled_at < ? LIMIT ?", first * DAY, most)] as any[];
    const became = (r: any): End => (r.state === "held" || r.state === "failed" ? "settled" : r.status === 0 ? "halfDone" : { answered: r.status });
    ask({ op: "oncePast", aged: made.map((r) => ({ id: r.id, print: ask({ op: "oncePrint", id: r.id, method: r.method, path: r.path, body: r.body }), end: became(r) })) }).forEach((past, i) => {
      sql.exec("INSERT INTO past (id, print, how, counted) VALUES (?, ?, ?, ?) ON CONFLICT DO UPDATE SET how = excluded.how, day = NULL, counted = excluded.counted", bytes(past.id), past.print, past.how, made[i].counted);
      sql.exec("DELETE FROM replays WHERE id = ?", made[i].id);
    });
    // (They are in the order of their time: those that are read are those that go. Of the last one its number stays, for the next to go on from.)
    const events = sql.exec("SELECT max(n) AS n FROM (SELECT n, kept FROM events WHERE n > 0 ORDER BY n LIMIT ?) WHERE kept < ?", most, now - WHOLE_MS).one().n;
    if (events !== null) {
      sql.exec("DELETE FROM events WHERE n < ? OR (n = ? AND n < (SELECT max(n) FROM events))", events, events);
      sql.exec("UPDATE events SET id = '', kept = NULL, at = NULL, app = '', by = '', kind = '', key = '', data = '' WHERE n = ?", events);
    }
    this.sweep(now, first);
    return over.length === most || made.length >= most;
  }
  private swept = 0;
  /** All that is left is gone through once a day, by the clock: at each time of day another part of it. What is
   *  from before `first` goes. */
  private sweep(now: number, first: number): void {
    const place = (at: number) => Math.floor(((at % DAY) / DAY) * 0x10000), edge = (n: number) => bytes(n < 0x10000 ? [n >> 8, n & 0xff] : Array(13).fill(0xff));
    const from = place(Math.max(this.swept, now - 2 * HOUR)), until = place(now) + 1;
    for (const [a, b] of from < until ? [[from, until]] : [[from, 0x10000], [0, until]]) this.ctx.storage.sql.exec("DELETE FROM past WHERE id >= ? AND id < ? AND day < ?", edge(a), edge(b), first);
    this.swept = now;
  }
  /** Is there anything here whose time will come? `latest`: the last day of which something is left. (When its time has
   *  come, it is another day until all of it was gone through.) */
  private ages(): boolean {
    return ((this.ctx.storage as any).kv.get("latest") ?? 0) >= Math.floor(Date.now() / DAY) - KNOWN_DAYS - 2
      || this.ctx.storage.sql.exec("SELECT 1 FROM changes WHERE at > 0 AND id NOT IN (SELECT id FROM replays WHERE settled_at IS NULL) UNION ALL SELECT 1 FROM replays WHERE state IN ('applied', 'refused', 'failed', 'held') AND settled_at > 0 UNION ALL SELECT 1 FROM events WHERE n = (SELECT max(n) FROM events) AND kept > 0 LIMIT 1").toArray().length > 0;
  }

  /** What happened is there from the moment the change is over, and for as long as all of that is kept. */
  private happened(at: number, events: Happened): void {
    const now = Date.now(), rows = events.all.map(({ by, kind, key, data }) => [crypto.randomUUID(), now, at, events.app, by, kind, key, data]);
    // (One statement takes so many values.)
    for (let i = 0; i < rows.length; i += 12) {
      const some = rows.slice(i, i + 12);
      this.ctx.storage.sql.exec(`INSERT INTO events (id, kept, at, app, by, kind, key, data) VALUES (?, ?, ?, ?, ?, ?, ?, ?)${", (?, ?, ?, ?, ?, ?, ?, ?)".repeat(some.length - 1)}`, ...some.flat());
    }
  }

  // What was counted. It is written down with the news that its request is over, and only the
  // one run whose answer stands says so: a request that is run again, sent again, or finished
  // here after its host died is counted once, like everything else it did.

  private tally(status: number, { at, served, said }: Tally): void {
    const now = Date.now(), minute = Math.floor(Math.min(now, Math.max(at, now - KNOWN_DAYS * DAY)) / MINUTE);
    const add = (by: Counted, name: string, n: number) => {
      const put = (split: string, arm: string) => this.ctx.storage.sql.exec("INSERT INTO counts (minute, by, version, name, split, arm, n) VALUES (?, ?, ?, ?, ?, ?, ?) ON CONFLICT DO UPDATE SET n = n + excluded.n", minute, by.by, by.version, name, split, arm, n);
      put("", "");
      for (const [split, arm] of Object.entries(by.arms)) put(split, arm as string);
    };
    if (served) add(served, status < 400 ? ENDED.answered : status < 500 ? ENDED.refused : ENDED.failed, 1);
    // What came to nothing did not happen, whatever was counted on the way.
    if (status < 400) for (const { name, amount, counted } of said ?? []) add(counted, name, amount);
    this.fold(Math.floor(now / MINUTE));
  }
  private folded = 0;
  /** Minutes that are long past become hours, now and then. */
  private fold(now: number): void {
    if (now - this.folded < 60) return;
    this.folded = now;
    const sql = this.ctx.storage.sql, until = Math.floor((now - MINUTES_KEPT) / 60) * 60;
    sql.exec("INSERT INTO counts (minute, by, version, name, split, arm, n) SELECT minute - minute % 60, by, version, name, split, arm, SUM(n) FROM counts WHERE minute < ? AND minute % 60 != 0 GROUP BY 1, 2, 3, 4, 5, 6 ON CONFLICT DO UPDATE SET n = n + excluded.n", until);
    sql.exec("DELETE FROM counts WHERE (minute < ? AND minute % 60 != 0) OR minute < ?", until, now - HOURS_KEPT);
  }
  /** What was counted from one time until another. `step`: also how many in each so many
   *  minutes. */
  counts(from: number, until: number, step: number | null): Counts {
    const out: Counts = {};
    for (const r of this.ctx.storage.sql.exec(`SELECT by, version, name, split, arm, ${step ? "minute - minute % ?" : "0 * ?"} AS slot, SUM(n) AS n FROM counts WHERE minute >= ? AND minute <= ? GROUP BY 1, 2, 3, 4, 5, 6 ORDER BY 1, 3, 2, 4, 5, 6`, step ?? 1, Math.floor(from / MINUTE), Math.floor(until / MINUTE)) as Iterable<any>) {
      const one = ((out[r.by] ??= {})[r.name] ??= { total: 0, versions: {}, arms: {}, ...(step ? { when: {} } : {}) });
      if (r.split) { const arms = (one.arms[r.split] ??= {}); arms[r.arm] = (arms[r.arm] ?? 0) + r.n; continue; }
      one.total += r.n;
      one.versions[r.version] = (one.versions[r.version] ?? 0) + r.n;
      if (step) { const at = new Date(r.slot * MINUTE).toISOString(); one.when![at] = (one.when![at] ?? 0) + r.n; }
    }
    return out;
  }
  /** When this is woken next; null: never. While it is awake for that, when that was. */
  private rings: number | null = null;
  /** The newest run of each request that is being run, as far as this knows. */
  private newest = new Map<string, string>();
  /** When that run last asked a system outside. */
  private asking = new Map<string, number>();
  /** Finish what was left half done: the first of two things and not the second is not how it stays
   *  because a process died and the person closed the page. Every few seconds while there is any. And where nothing is
   *  left, see to those whose day is over: every hour, until there are none. */
  async alarm(): Promise<void> {
    const sql = this.ctx.storage.sql, kv = (this.ctx.storage as any).kv, finisher = (this.ctx as any).exports.Finisher({ props: {} });
    const left = sql.exec("SELECT id, print, first, sent FROM changes WHERE sent IS NOT NULL AND ended IS NULL AND MAX(began, IFNULL(first, 0)) < ? ORDER BY at LIMIT 20", Date.now() - LEFT_MS).toArray() as any[];
    await Promise.all(left.map(async ({ id, print, first, sent }) => {
      const request = JSON.parse(sent) as Sent, within = await published(this.env, request.app).catch(() => null);
      const known = this.begin(id, print, null, within && { generation: within.generation });
      if (known.state === "run") return finisher.finish(id, known, request, first).catch(() => {});
      if (known.state !== "lost") return;
      // For a day it could not be finished: it is a claim, for a person.
      sql.exec("UPDATE changes SET sent = NULL WHERE id = ?", id);
      this.persons(id, request, first, 0, "", "it was begun and could not be finished for a day: how far it got is not known");
    }));
    // And what is still to be undone, until it is; for a day, and then it is a person's.
    for (const { id, what, since } of sql.exec("SELECT id, what, since FROM undos WHERE tried < ? ORDER BY since LIMIT 20", Date.now() - LEFT_MS).toArray() as any[]) {
      const u = JSON.parse(what) as Undo, now = Date.now();
      sql.exec("UPDATE undos SET tried = ? WHERE id = ?", now, id);
      const why = await finisher.undo(u).then(() => null, words);
      if (why === null || now - since < 24 * 3_600_000) continue;
      this.undone(id);
      const kept = kv.get(`inputs:${u.undoes}`) as Kept | undefined;
      if (kept) kv.put(`inputs:${u.undoes}`, { ...kept, stuck: true });
      this.unable(u, since, `a request came to nothing, and this could not be undone for a day: ${why}`);
    }
    // (What is to be undone at once may have come while this was at something else.)
    const undos = sql.exec("SELECT MIN(tried) AS tried FROM undos").toArray()[0].tried as number | null;
    const some = undos !== null || sql.exec("SELECT 1 FROM changes WHERE sent IS NOT NULL AND ended IS NULL LIMIT 1").toArray().length > 0, more = !some && this.tidy(200);
    const next = undos === 0 ? 0 : some || more ? LEFT_MS / 3 : this.ages() ? HOUR : null;
    this.rings = next === null ? null : Date.now() + next;
    if (this.rings !== null) await this.ctx.storage.setAlarm(this.rings);
  }
  /** What was run every so often, or after a change, by a name for each time: only the last one is of any use. (And, for its day,
   *  one of which another run is still not heard of: how it ended says what becomes of what that one did.) */
  slept(name: string, but: string): void {
    const kv = (this.ctx.storage as any).kv;
    for (const { id } of this.ctx.storage.sql.exec("SELECT id FROM changes WHERE id >= ? AND id < ? AND id != ? AND ended IS NOT NULL", name, name + "\uffff", but).toArray()) {
      const kept = kv.get(`inputs:${id}`) as Kept | undefined;
      if ((kept?.runs ?? 0) > 1 || kept?.settles) continue;
      this.ctx.storage.sql.exec("DELETE FROM changes WHERE id = ?", id);
      kv.delete(`inputs:${id}`);
    }
  }
  /** What a run is handed next: what other runs of the same request were, or a new one. */
  private again<T>(run: string, what: string, list: (kept: Kept) => unknown[], make: ((kept: Kept, n: number) => T) | null): T | null {
    const kv = (this.ctx.storage as any).kv, key = `inputs:${requestOf(run)}`;
    const kept = (kv.get(key) as Kept | undefined) ?? nothing();
    const { at } = kept, mine = `${run.slice(requestOf(run).length + 1)}|${what}`, given = list(kept), n = at[mine] ?? 0;
    if (n >= given.length) { if (!make) return null; given.push(make(kept, n)); }
    at[mine] = n + 1;
    kv.put(key, kept);
    return given[n] as T;
  }

  /** What became of one that was made at a node, if this has heard of it. After its day, only how it ended. */
  seen(id: string): Seen | null {
    const row = this.ctx.storage.sql.exec("SELECT * FROM replays WHERE id = ?", id).toArray()[0];
    if (row) {
      const run = row.settled_at === null && this.ctx.storage.sql.exec("SELECT print, first, began, ended FROM changes WHERE id = ?", id).toArray()[0] as any;
      return { ...this.read(row), running: !!run && this.stands(id, run, run.print) === "running" };
    }
    const past = this.recalled(id, null);
    if (!past?.offline || !past.said) return null;
    return { running: false, state: past.state === "settled" ? "held" : (past.state as "applied" | "refused"), settledAt: past.state === "settled" ? 1 : null, status: past.said.status, answer: past.said.body, counted: past.counted };
  }

  /** A node has these in its records, as another one did them. Which of them were done `here`, and no node ever said that it had; and which are `not`
   *  known at all, or are being done right now. Of the others a node has told. */
  askedHere(ids: string[]): { here: string[]; not: string[] } {
    const out = { here: [] as string[], not: [] as string[] }, one = (query: string, id: string) => this.ctx.storage.sql.exec(query, id).toArray()[0] as any;
    for (const id of ids) {
      if (one("SELECT 1 FROM replays WHERE id = ?", id)) continue;
      const row = one("SELECT ended, status FROM changes WHERE id = ?", id), past = row ? null : this.recalled(id, null);
      if (past?.offline) continue;
      const status = row ? row.ended === null ? null : row.status : past?.said?.status ?? null;
      if (status === null) out.not.push(id); else if (status < 400) out.here.push(id);
    }
    return out;
  }

  /** What became of a request. One that was a claim and is now applied is settled by that, and nobody who had asked before
   *  makes it one again. `brought`: none where it is not to be kept. */
  record(r: Replayed, brought: Brought | null = null): void {
    const kv = (this.ctx.storage as any).kv;
    if (this.claim(r.id)?.claim.state === "applied") return;
    // (What is done again is what somebody was shown, and that came first, whatever was sent under this id after it.)
    if (brought && r.state !== "applied") kv.put(`brought:${r.id}`, { ...brought, ...kv.get(`brought:${r.id}`), as: brought.as }); else kv.delete(`brought:${r.id}`);
    this.ctx.storage.sql.exec(
      `INSERT INTO replays (id, state, subject, scope, method, path, body, made_at, node, received_at, status, answer, reason, settled_at, settled_by, counted) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
       ON CONFLICT (id) DO UPDATE SET state = excluded.state, subject = excluded.subject, status = excluded.status, answer = excluded.answer, reason = excluded.reason, received_at = excluded.received_at,
         settled_at = excluded.settled_at, settled_by = excluded.settled_by, counted = excluded.counted`,
      r.id, r.state, r.subject, r.scope, r.method, r.path, r.body, r.madeAt, r.node, r.receivedAt, r.status, r.answer, r.reason, r.state === "applied" ? Date.now() : null, r.state === "applied" ? "applied" : null, r.counted);
  }

  /** The next thing of a kind that a run is handed, for `by`; null: there is none, do it. */
  next(run: string, kind: Input, by: string): unknown {
    return this.again<unknown>(run, `${kind}|${by}`, (k) => (k.given[kind][by] ??= []),
      kind === "now" || kind === "uuid" ? (kept, n) => nth(kept, kind, by, n) : null);
  }

  /** The requests that could not be applied and that nobody has settled, in the order they
   *  first arrived: the order they were made in at their node. */
  claims(): Replayed[] {
    return this.ctx.storage.sql.exec("SELECT * FROM replays WHERE state != 'applied' AND settled_at IS NULL ORDER BY rowid").toArray().map((r) => this.read(r));
  }

  private waits(id: string): boolean { return this.ctx.storage.sql.exec("SELECT 1 FROM replays WHERE id = ? AND settled_at IS NULL", id).toArray().length > 0; }
  /** One that is, or was, and what it came with if it can be carried out again. */
  claim(id: string): { claim: Replayed; brought: Brought | null } | null {
    const row = this.ctx.storage.sql.exec("SELECT * FROM replays WHERE id = ?", id).toArray()[0];
    return row ? { claim: this.read(row), brought: (this.ctx.storage as any).kv.get(`brought:${id}`) ?? null } : null;
  }

  /** A person has dealt with a claim: it stays on record, and is no longer waiting. But one that waited for somebody to sign in, and was
   *  begun, comes to nothing now, and waits for them to look how far it got. `how`: where something waits to be undone, they say whether what
   *  was done `stands`, or is to be `undo`ne. Without that nothing happens, and they are asked. */
  settle(id: string, by: string, how?: "stands" | "undo"): Replayed | { not: { code: string; message: string; undoes: NonNullable<Replayed["undoes"]> } } | null {
    const sql = this.ctx.storage.sql, kv = (this.ctx.storage as any).kv, held = sql.exec("SELECT reason FROM replays WHERE id = ? AND state = 'held' AND settled_at IS NULL", id).toArray()[0];
    if (held && sql.exec("SELECT 1 FROM changes WHERE id = ? AND first IS NOT NULL AND ended IS NULL", id).toArray().length > 0) {
      this.nothing(id, [], kv.get(`inputs:${id}`) as Kept | undefined);
      sql.exec("UPDATE replays SET state = 'failed', reason = ? WHERE id = ?", halfKnown(held.reason as string), id);
      return this.claim(id)!.claim;
    }
    const { settledAt, undoes = [] } = this.claim(id)?.claim ?? {};
    if (undoes.length && !how) return { not: { code: "SAY_HOW", undoes, message: `${undoes.map(({ component, entrypoint }) => `${component} (${entrypoint})`).join(", ")} would undo what this did, and nobody knows how much that was. Look, and say which: "stands" (--stands): what was done stays, and nothing is undone; or "undo" (--undo)` } };
    if (how && !undoes.length && !settledAt) return { not: { code: "NOTHING_TO_UNDO", undoes, message: "nothing of this waits to be undone: it is settled as it is, without saying that" } };
    if (how && settledAt) return this.claim(id)!.claim;
    this.settled(id, how === "stands");
    kv.delete(`brought:${id}`);
    sql.exec("UPDATE replays SET settled_at = ?, settled_by = ? WHERE id = ? AND state != 'applied'", Date.now(), by, id);
    this.wake(Date.now() + HOUR);
    return this.claim(id)?.claim ?? null;
  }
}

/** What all parts counted, as one. */
export function added(all: Counts[]): Counts {
  const out: Counts = {}, more = (to: Record<string, number>, from: Record<string, number>) => { for (const [k, n] of Object.entries(from)) to[k] = (to[k] ?? 0) + n; };
  const inOrder = <T>(of: Record<string, T>): Record<string, T> => Object.fromEntries(Object.entries(of).sort(([a], [b]) => (a < b ? -1 : 1)));
  for (const counts of all) for (const [by, names] of Object.entries(counts)) for (const [name, one] of Object.entries(names)) {
    const sum = ((out[by] ??= {})[name] ??= { total: 0, versions: {}, arms: {}, ...(one.when ? { when: {} } : {}) });
    sum.total += one.total;
    more(sum.versions, one.versions);
    for (const [split, arms] of Object.entries(one.arms)) more(sum.arms[split] ??= {}, arms);
    if (one.when) more(sum.when!, one.when);
  }
  return inOrder(Object.fromEntries(Object.entries(out).map(([by, names]) => [by, inOrder(Object.fromEntries(Object.entries(names).map(([name, one]) => [name, { ...one, versions: inOrder(one.versions), ...(one.when ? { when: inOrder(one.when) } : {}) }])))])));
}
/** The claims of all parts, in the order they were made. */
export const together = (all: Replayed[][]): Replayed[] => all.flat().sort((a, b) => a.madeAt - b.madeAt || a.receivedAt - b.receivedAt);
