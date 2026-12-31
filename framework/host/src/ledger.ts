// The ledger: one Durable Object per application, for what there is one of in it.
//
// The numbers that are handed out in order, and which node was given which block of them; whose passes were withdrawn
// and which consents were used; and which nodes asked for what they should hold. None of it is asked for with
// every request. What became of each change is kept in sixteen parts (changes.ts).
import { DurableObject } from "cloudflare:workers";
import type { Withdrawn } from "./core.gen.ts";
import { requestOf, WHOLE_MS } from "./changes.ts";
import type { Env } from "./runtime.ts";

/** What a change was given of numbers, by sequence, in order: every run of it is given the same. */
interface Kept {
  given: Record<string, (number | Ran)[]>;
  /** How many of each a run has been handed. */
  at: Record<string, number>;
  /** What the enrolled node that passed it on said it is to be given (framework/core/src/once.rs), and which of
   *  them were. */
  promised?: { node: string; numbers: Record<string, unknown[]> };
  took?: Record<string, number[]>;
}
/** A number that a node said it gave where the change ran first: `from` that node, or the one that had asked it. */
interface Ran { from: string; by?: string; n: unknown }
/** How often a node that says nothing new is written down as having asked. */
const CONTACT_EVERY_MS = 60_000;
/** The devices remembered as having asked: for how long, and how many at most. */
const DEVICES_KEPT_MS = 30 * 24 * 3_600_000;
const DEVICES_KEPT = 5000;

/** The nodes that asked for what they should hold: see `Ledger.contacts`. `has` is the
 *  generation of the composition a node said it had when it last asked; `says`, what a node
 *  calls itself. The operator enrolled some, by key. The rest are people's own, and nobody's
 *  to list: they are counted, by what they call themselves. */
export interface Contacts {
  enrolled: Record<string, { says: string | null; has: number | null; first: number; asked: number; problem?: string }>;
  own: { says: string | null; known: number; lately: number; latest: number | null; has: Record<string, number> }[];
}

export class Ledger extends DurableObject<Env> {
  constructor(ctx: DurableObjectState, env: Env) {
    super(ctx, env);
    ctx.storage.sql.exec("CREATE TABLE IF NOT EXISTS sequences (key TEXT PRIMARY KEY, last INTEGER)");
    ctx.storage.sql.exec("CREATE TABLE IF NOT EXISTS leases (key TEXT, node TEXT, lo INTEGER, hi INTEGER, at INTEGER)");
    ctx.storage.sql.exec("CREATE TABLE IF NOT EXISTS consents (node TEXT, id TEXT, request TEXT, at INTEGER, PRIMARY KEY (node, id))");
    ctx.storage.sql.exec("CREATE INDEX IF NOT EXISTS leases_of ON leases (key, node)");
    ctx.storage.sql.exec("CREATE TABLE IF NOT EXISTS withdrawn (what TEXT, who TEXT, at INTEGER, by TEXT, PRIMARY KEY (what, who))");
    ctx.storage.sql.exec("CREATE TABLE IF NOT EXISTS numbered (id TEXT PRIMARY KEY, at INTEGER, kept TEXT)");
    ctx.storage.sql.exec("CREATE INDEX IF NOT EXISTS numbered_at ON numbered (at)");
    ctx.storage.sql.exec("CREATE TABLE IF NOT EXISTS asked (key TEXT PRIMARY KEY, enrolled INTEGER, says TEXT, generation INTEGER, first INTEGER, seen INTEGER)");
    // (An earlier appd made that table without the last one.)
    if (![...ctx.storage.sql.exec("PRAGMA table_info(asked)")].some(({ name }) => name === "problem")) ctx.storage.sql.exec("ALTER TABLE asked ADD COLUMN problem TEXT");
  }
  /** The last number of a sequence that was given out. */
  private last(key: string): number {
    const row = this.ctx.storage.sql.exec("SELECT last FROM sequences WHERE key = ?", key).toArray()[0];
    return row ? (row.last as number) : 0;
  }

  /** Is this a number of a block that node was given? */
  private leased(key: string, node: string, n: unknown): boolean {
    return typeof n === "number" && this.ctx.storage.sql.exec("SELECT 1 FROM leases WHERE key = ? AND node = ? AND lo <= ? AND hi > ?", key, node, n, n).toArray().length > 0;
  }

  // Numbers handed out in order (framework/core/src/sequence.rs). One counter for each sequence, here.
  // An enrolled node is given blocks of them ahead of time, and which node holds which block
  // is written down: a number that comes back with a request that node ran is taken only if
  // it is from one of its blocks.

  /** The next number of a sequence. A run is handed what other runs of its request were. If
   *  it ran at an enrolled node first, that is the number it was given there, if that node had
   *  it to give, or the node that had asked it (`by`). */
  number(run: string | null, key: string): number {
    const next = (): number => {
      const n = this.last(key) + 1;
      this.ctx.storage.sql.exec("INSERT INTO sequences (key, last) VALUES (?, ?) ON CONFLICT (key) DO UPDATE SET last = excluded.last", key, n);
      return n;
    };
    if (!run) return next();
    const id = requestOf(run), kept = this.kept(id), given = (kept.given[key] ??= []), mine = `${run.slice(id.length + 1)}|${key}`, at = kept.at[mine] ?? 0;
    if (at >= given.length) {
      const promised = kept.promised?.numbers[key]?.shift();
      if (promised === undefined || !this.leased(key, kept.promised!.node, promised)) given.push(next());
      else { ((kept.took ??= {})[key] ??= []).push(promised as number); given.push(promised as number); }
    }
    kept.at[mine] = at + 1;
    this.keep(id, kept);
    const one = given[at];
    if (typeof one === "number") return one;
    if (typeof one.n !== "number" || ![one.from, one.by ?? one.from].some((node) => this.leased(key, node, one.n))) throw new Error(`[409] ${JSON.stringify(one.n)} is not a number this node was given to hand out`);
    return one.n;
  }
  /** What a change was given of numbers. */
  private kept(id: string): Kept {
    const row = this.ctx.storage.sql.exec("SELECT kept FROM numbered WHERE id = ?", id).toArray()[0];
    return row ? JSON.parse(row.kept as string) : { given: {}, at: {} };
  }
  private keep(id: string, kept: Kept): void {
    const sql = this.ctx.storage.sql, now = Date.now();
    // (With each new one, some go that nobody asks about any more: no run of a change is begun after its day.)
    sql.exec("DELETE FROM numbered WHERE id IN (SELECT id FROM numbered WHERE at < ? LIMIT 20)", now - WHOLE_MS);
    sql.exec("INSERT INTO numbered (id, at, kept) VALUES (?, ?, ?) ON CONFLICT (id) DO UPDATE SET kept = excluded.kept", id, now, JSON.stringify(kept));
  }
  /** The numbers a change is to be given: those it was given at the node where it `ran`, or those the node that
   *  passes it on `promised` it. What was said of it first stands. */
  expects(id: string, { ran, promised }: { ran?: { node: string; by?: string; numbers: Record<string, unknown[]> }; promised?: Kept["promised"] }): void {
    const kept = this.kept(id);
    if (promised) kept.promised ??= promised;
    for (const [key, values] of Object.entries(ran?.numbers ?? {})) {
      if (!Array.isArray(values)) continue;
      const had = (kept.given[key] ??= []);
      had.push(...values.slice(had.length).map((n) => ({ from: ran!.node, by: ran!.by, n })));
    }
    this.keep(id, kept);
  }
  /** Which of the numbers it was promised a change used: the node has the others back. */
  took(id: string): Record<string, number[]> { return this.kept(id).took ?? {}; }

  /** Give a node the next `size` numbers of a sequence. */
  lease(key: string, node: string, size: number): { key: string; from: number; to: number } {
    const sql = this.ctx.storage.sql;
    const last = this.last(key);
    const block = { key, from: last + 1, to: last + 1 + size };
    sql.exec("INSERT INTO sequences (key, last) VALUES (?, ?) ON CONFLICT (key) DO UPDATE SET last = excluded.last", key, last + size);
    sql.exec("INSERT INTO leases (key, node, lo, hi, at) VALUES (?, ?, ?, ?, ?)", key, node, block.from, block.to, Date.now());
    return block;
  }

  // What somebody's own node showed someone who could not ask this host (framework/core/src/present.rs)
  // is checked again here, with the two things nobody there could know: whether the
  // pass was withdrawn since it was given, and whether the consent was used before.

  /** Withdraw the passes of an account ("subject": the ones given until now) or of a device
   *  ("node": every one, and it is given no more). */
  withdraw(what: "subject" | "node", who: string, by: string): { what: string; who: string; at: number; by: string } {
    const at = Date.now();
    this.ctx.storage.sql.exec("INSERT INTO withdrawn (what, who, at, by) VALUES (?, ?, ?, ?) ON CONFLICT (what, who) DO UPDATE SET at = excluded.at, by = excluded.by", what, who, at, by);
    return { what, who, at, by };
  }
  /** A node asked for what it should hold: note that it did, when, what it calls itself,
   *  which composition it says it has, and what is wrong where an operator has to see to it (an earlier appd says nothing of that). A node asks every few seconds; one that says nothing
   *  new is written down at most once a minute. A node the operator did not enrol is
   *  anybody's, so those kept are bounded: the ones that asked in the last thirty days, and of
   *  those the latest few thousand. */
  contact(key: string, enrolled: boolean, says: string | null, generation: number | null, now: number, problem: string | null = null): void {
    const sql = this.ctx.storage.sql;
    const had = sql.exec("SELECT enrolled, says, generation, seen, problem FROM asked WHERE key = ?", key).toArray()[0];
    if (had && !!had.enrolled === enrolled && had.says === says && had.generation === generation && had.problem === problem && now - (had.seen as number) < CONTACT_EVERY_MS) return;
    if (had) { sql.exec("UPDATE asked SET enrolled = ?, says = ?, generation = ?, seen = ?, problem = ? WHERE key = ?", enrolled ? 1 : 0, says, generation, now, problem, key); return; }
    sql.exec("INSERT INTO asked (key, enrolled, says, generation, first, seen, problem) VALUES (?, ?, ?, ?, ?, ?, ?)", key, enrolled ? 1 : 0, says, generation, now, now, problem);
    sql.exec("DELETE FROM asked WHERE enrolled = 0 AND seen < ?", now - DEVICES_KEPT_MS);
    sql.exec("DELETE FROM asked WHERE enrolled = 0 AND key NOT IN (SELECT key FROM asked WHERE enrolled = 0 ORDER BY seen DESC LIMIT ?)", DEVICES_KEPT);
  }
  /** The nodes that asked: each one the operator enrolled, and the rest counted by what they
   *  call themselves: how many, when the last one asked, and which composition they have. */
  contacts(now: number): Contacts {
    const sql = this.ctx.storage.sql;
    const enrolled: Contacts["enrolled"] = {};
    for (const r of sql.exec("SELECT key, says, generation, first, seen, problem FROM asked WHERE enrolled = 1")) enrolled[r.key as string] = { says: (r.says as string | null) ?? null, has: (r.generation as number | null) ?? null, first: r.first as number, asked: r.seen as number, ...(r.problem ? { problem: r.problem as string } : {}) };
    const own = new Map<string, Contacts["own"][number]>();
    for (const r of sql.exec("SELECT says, generation, COUNT(*) AS n, MAX(seen) AS latest, SUM(CASE WHEN seen >= ? THEN 1 ELSE 0 END) AS lately FROM asked WHERE enrolled = 0 GROUP BY says, generation", now - 3_600_000)) {
      const says = (r.says as string | null) ?? null, one = own.get(says ?? "") ?? { says, known: 0, lately: 0, latest: null, has: {} };
      one.known += r.n as number;
      one.lately += (r.lately as number | null) ?? 0;
      one.latest = Math.max(one.latest ?? 0, r.latest as number);
      one.has[r.generation === null ? "nothing" : String(r.generation)] = r.n as number;
      own.set(says ?? "", one);
    }
    return { enrolled, own: [...own.values()].sort((a, b) => (a.says ?? "").localeCompare(b.says ?? "")) };
  }
  /** A node that is enrolled again after it was removed. */
  restore(what: "subject" | "node", who: string): void {
    this.ctx.storage.sql.exec("DELETE FROM withdrawn WHERE what = ? AND who = ?", what, who);
  }
  withdrawn(what: "subject" | "node", who: string): number | null {
    return (this.ctx.storage.sql.exec("SELECT at FROM withdrawn WHERE what = ? AND who = ?", what, who).toArray()[0]?.at as number | undefined) ?? null;
  }
  withdrawals(): unknown[] {
    return this.ctx.storage.sql.exec("SELECT what, who, at, by FROM withdrawn ORDER BY at").toArray();
  }
  /** What was withdrawn since a time, for the enrolled nodes: whose, and when. */
  lately(since: number): Withdrawn {
    const out = { subjects: {} as Record<string, number>, nodes: {} as Record<string, number> };
    for (const r of this.ctx.storage.sql.exec("SELECT what, who, at FROM withdrawn WHERE at >= ?", since)) out[r.what === "node" ? "nodes" : "subjects"][r.who as string] = r.at as number;
    return out;
  }
  /** What this host knows of a presentation: until when passes like its one were withdrawn
   *  (a device's: for good), and the request its consent was used for. `use`: this request
   *  takes the consent, if nobody has. */
  shown(node: string, subject: string, id: string, request: string, use: boolean): { revoked: number | null; usedBy: string | null } {
    const sql = this.ctx.storage.sql;
    const revoked = this.withdrawn("node", node) !== null ? Number.MAX_SAFE_INTEGER : this.withdrawn("subject", subject);
    if (use && revoked === null) sql.exec("INSERT OR IGNORE INTO consents (node, id, request, at) VALUES (?, ?, ?, ?)", node, id, request, Date.now());
    return { revoked, usedBy: (sql.exec("SELECT request FROM consents WHERE node = ? AND id = ?", node, id).toArray()[0]?.request as string | undefined) ?? null };
  }


}
