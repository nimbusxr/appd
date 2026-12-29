// The registry: the list of what was released, by name and version; and what else this host keeps for every
// application: its own key, which teams an application trusts, the nodes its operator enrolled, and secrets.
//
// There is one for all of them, so it has little, and nothing that somebody waits for with each request. An artifact is a
// manifest and one WebAssembly binary, or the files of a web app: the list says what it is and whose, and what came with it is
// in the bucket (builds.ts), under the digest that is here. Versions are immutable, but on a host started for development (`appd dev`).
// Whether one may be on the list is the core's to say (framework/core/src/registry.rs).
import { DurableObject } from "cloudflare:workers";
import { Book } from "./asked.ts";
import type { Asked, Asking } from "./asked.ts";
import { ask } from "./core.ts";
import { Promises } from "./promised.ts";
import { everywhere } from "./regions.ts";
import type { Artifact, ArtifactRef, KnownFile, Enrolled, Problem, Signed as Envelope, TeamKey, Trust } from "./core.gen.ts";
import type { Manifest } from "./engine.gen.ts";
import { b64 } from "./runtime.ts";
import type { Env } from "./runtime.ts";

/** A node the operator enrolled: see framework/core/src/nodes.rs. */
export type Node = Enrolled;

/** What a node is told of an artifact beside its code. */
export interface Shipped { name: string; version: string; digest: string; manifest: string; signer: string | null; signature: string | null }
/** A manifest as its author wrote it: the engine fills in whatever is left out. */
type Authored = Pick<Manifest, "name" | "version"> & Partial<Manifest>;

/** `everywhere`: whether every region has it. */
export type Published = { ok: { artifact: ArtifactRef; created: boolean; bytes: number; signer: string | null; everywhere: boolean } } | { error: Problem };

/** Where something is kept, or is to be, before it is on the list: in every region's bucket, or in this one's only, since the other
 *  region is gone. */
export type Keep = "everywhere" | "here";
/** After how long a region that was gone is tried again. */
const AGAIN_MS = 15_000;

export class Registry extends DurableObject<Env> {
  private book: Book;
  constructor(ctx: DurableObjectState, env: Env) {
    super(ctx, env);
    const sql = ctx.storage.sql;
    sql.exec("CREATE TABLE IF NOT EXISTS released (name TEXT, version TEXT, digest TEXT, manifest TEXT, bytes INTEGER, at INTEGER, signer TEXT, signature TEXT, PRIMARY KEY (name, version))");
    sql.exec("CREATE INDEX IF NOT EXISTS released_digest ON released (digest)");
    // What was released while the other region was gone.
    sql.exec("CREATE TABLE IF NOT EXISTS waiting (digest TEXT PRIMARY KEY)");
    sql.exec("CREATE TABLE IF NOT EXISTS runs (app TEXT PRIMARY KEY, at INTEGER, builds TEXT)");
    sql.exec("CREATE INDEX IF NOT EXISTS runs_at ON runs (at)");
    // What applications have under /.well-known/, and whose each name is at the root (`sure`: 0 while it is about to be).
    sql.exec("CREATE TABLE IF NOT EXISTS files (app TEXT, name TEXT, type TEXT, text TEXT, PRIMARY KEY (app, name))");
    sql.exec("CREATE TABLE IF NOT EXISTS root (name TEXT PRIMARY KEY, app TEXT, sure INTEGER)");
    sql.exec("CREATE INDEX IF NOT EXISTS root_app ON root (app)");
    this.book = new Book(sql);
  }

  // ------------------------------------------------------------------ what was asked here
  asked(a: Asking): number | null { return this.book.begin(a); }
  ended(n: number, status: number, code: string | null): void { this.book.end(n, status, code); }
  whoAsked(): Asked[] { return this.book.lines(); }

  /** Put an artifact that is in order on the list (`publish` in manage.ts), or say where what came with it is to be kept first: of
   *  whatever is on the list, that is there. `team`: the key of the team that asks, where it is no operator. `kept`: where it is. */
  publish(artifact: Artifact, team: string | null, kept: Keep | null): Published | Keep {
    const { name, version, digest, manifest, bytes, signature } = artifact, sql = this.ctx.storage.sql;
    if (team) {
      const latest = sql.exec("SELECT signer FROM released WHERE name = ? ORDER BY at DESC, rowid DESC LIMIT 1", name).toArray()[0];
      const why = ask({ op: "mayNotPublish", key: team, name, signer: artifact.signer, known: !!latest, latest: (latest?.signer as string | null | undefined) ?? null });
      if (why) return { error: { code: "FORBIDDEN", message: why } };
    }
    const had = sql.exec("SELECT digest, signer FROM released WHERE name = ? AND version = ?", name, version).toArray()[0];
    const listed = ask({ op: "listed", artifact, existing: had ? { digest: had.digest as string, signer: (had.signer as string | null) ?? null } : null, development: this.env.DEV_BUILDS === "1" });
    if (!listed.ok) return { error: listed.error! };
    const { created, signer, before } = listed.ok;
    const waits = this.waits() !== null;
    // (While something waits for the other region, nobody who releases more is kept waiting for that.)
    if (created && !kept) return waits ? "here" : "everywhere";
    if (before) sql.exec("UPDATE OR REPLACE released SET version = ? WHERE name = ? AND version = ?", before, name, version);
    if (created) sql.exec("INSERT INTO released (name, version, digest, manifest, bytes, at, signer, signature) VALUES (?, ?, ?, ?, ?, ?, ?, ?)", name, version, digest, manifest, bytes, Date.now(), signer, signature);
    else if (signature) sql.exec("UPDATE released SET signer = ?, signature = ? WHERE name = ? AND version = ?", signer, signature, name, version);
    if (kept === "here") {
      sql.exec("INSERT OR IGNORE INTO waiting (digest) VALUES (?)", digest);
      if (!waits) void this.ctx.storage.setAlarm(Date.now() + AGAIN_MS);
    }
    return { ok: { artifact: { name, version, digest }, created, bytes, signer, everywhere: this.isEverywhere(digest) } };
  }

  private isEverywhere(digest: string): boolean { return !this.ctx.storage.sql.exec("SELECT 1 FROM waiting WHERE digest = ?", digest).toArray().length; }
  /** What waits longest for a region that was gone. */
  private waits(): string | null { return (this.ctx.storage.sql.exec("SELECT digest FROM waiting ORDER BY rowid LIMIT 1").toArray()[0]?.digest as string | undefined) ?? null; }
  /** Bring it there, one after the other, once it is back. */
  async alarm(): Promise<void> {
    for (let digest; (digest = this.waits()); this.ctx.storage.sql.exec("DELETE FROM waiting WHERE digest = ?", digest)) {
      if (!await everywhere(this.env, digest)) return this.ctx.storage.setAlarm(Date.now() + AGAIN_MS);
    }
  }

  describe(name: string, version: string): { artifact: ArtifactRef; manifest: Authored; signer: string | null; everywhere: boolean } | null {
    const row = this.ctx.storage.sql.exec("SELECT digest, manifest, signer FROM released WHERE name = ? AND version = ?", name, version).toArray()[0];
    return row ? { artifact: { name, version, digest: row.digest as string }, manifest: JSON.parse(row.manifest as string), signer: (row.signer as string | null) ?? null, everywhere: this.isEverywhere(row.digest as string) } : null;
  }

  /** What each of these ("name@1.0.0") is, or null, and the keys of the teams this application trusts: in one question, for a composition names many. */
  named(app: string, refs: string[]) {
    return { found: refs.map((ref) => { const at = ref.lastIndexOf("@"); return this.describe(ref.slice(0, at), ref.slice(at + 1)); }), trusted: this.trusted(app) };
  }

  /** The manifest of a web app (ADR 84), as text. Null: this is the digest of none. Anybody may put one into an address. */
  web(digest: string): string | null {
    const row = this.ctx.storage.sql.exec("SELECT manifest FROM released WHERE digest = ?", digest).toArray()[0];
    return row && JSON.parse(row.manifest as string).files ? row.manifest as string : null;
  }

  /** Artifacts as a node receives them, without their code: the manifest is the text that its signature covers. */
  shipped(digests: string[]): Shipped[] {
    // The version is the one its manifest says, which is what the node holds it to: a build that was replaced while somebody writes on it is on the list under another.
    return digests.flatMap((digest) => this.ctx.storage.sql.exec("SELECT name, manifest, signer, signature FROM released WHERE digest = ? ORDER BY at DESC, rowid DESC LIMIT 1", digest).toArray()
      .map((row) => ({ name: row.name as string, version: JSON.parse(row.manifest as string).version as string, digest, manifest: row.manifest as string, signer: (row.signer as string | null) ?? null, signature: (row.signature as string | null) ?? null })));
  }

  /** All that a node's bundle says of this place. */
  bundled(app: string, digests: string[]) { return { shipped: this.shipped(digests), trust: this.trustOf(app), seal: this.sealKey() }; }

  // ------------------------------------------------------------------ what runs here
  /** What an application runs now, as its supervisor says: whoever starts here has it loaded before somebody asks for it. */
  runs(app: string, builds: string[]): void {
    const { sql } = this.ctx.storage, said = JSON.stringify(builds);
    if (sql.exec("SELECT builds FROM runs WHERE app = ?", app).toArray()[0]?.builds !== said) sql.exec("INSERT OR REPLACE INTO runs (app, at, builds) VALUES (?, ?, ?)", app, Date.now(), said);
  }
  /** Whether what this host starts with is published; and the applications that changed last, with what each of them runs. */
  ready(): { ready: boolean; runs: { app: string; builds: string[] }[] } {
    return { ready: (this.ctx.storage as any).kv.get("ready") === true, runs: this.ctx.storage.sql.exec("SELECT app, builds FROM runs ORDER BY at DESC LIMIT 16").toArray().map((r) => ({ app: r.app as string, builds: JSON.parse(r.builds as string) })) };
  }
  markReady(): void { (this.ctx.storage as any).kv.put("ready", true); }

  // ------------------------------------------------------------------ what applications have under /.well-known/ (framework/core/src/wellknown.rs)
  /** An application is about to have files of these names at the root too. Why not, where one of them is another's there. */
  claims(app: string, names: string[]): Problem | null {
    const { sql } = this.ctx.storage;
    for (const name of names) {
      const whose = sql.exec("SELECT app FROM root WHERE name = ?", name).toArray()[0]?.app;
      if (whose && whose !== app) return { code: "OWNED", message: `"/.well-known/${name}" is "${whose}"'s: at the root each name is one application's. With "root": false the file is at "/${app}/.well-known/${name}" only. A load balancer that has a domain for "${app}" can hand on to there what that domain is asked for` };
    }
    for (const name of names) sql.exec("INSERT OR IGNORE INTO root (name, app, sure) VALUES (?, ?, 0)", name, app);
    return null;
  }
  /** It has these now and no others. Null: it was not to be, and it has what it had. */
  puts(app: string, files: Record<string, KnownFile> | null): void {
    const { sql } = this.ctx.storage;
    if (!files) return void sql.exec("DELETE FROM root WHERE app = ? AND sure = 0", app);
    sql.exec("DELETE FROM root WHERE app = ?", app);
    sql.exec("DELETE FROM files WHERE app = ?", app);
    for (const [name, { type, text, root }] of Object.entries(files)) {
      sql.exec("INSERT INTO files (app, name, type, text) VALUES (?, ?, ?, ?)", app, name, type, text);
      if (root) sql.exec("INSERT INTO root (name, app, sure) VALUES (?, ?, 1)", name, app);
    }
  }
  /** One that this application has, or whichever has the name at the root. */
  file(app: string | null, name: string): Pick<KnownFile, "type" | "text"> | null {
    const { sql } = this.ctx.storage, whose = app ?? sql.exec("SELECT app FROM root WHERE name = ? AND sure = 1", name).toArray()[0]?.app;
    return whose ? (sql.exec("SELECT type, text FROM files WHERE app = ? AND name = ?", whose, name).toArray()[0] as Pick<KnownFile, "type" | "text"> | undefined) ?? null : null;
  }

  // ------------------------------------------------------------------ keys, trust, secrets

  /** This host's own key: what it signs bundles and grants with. Made the first time it is
   *  needed, from this host's randomness, and kept with the host's data. It does not leave
   *  this object: what is to be signed comes here. */
  private own(): { key: string; secret: string } {
    const kv = (this.ctx.storage as any).kv;
    let pair = kv.get("origin-key") as { key: string; secret: string } | undefined;
    if (!pair) { pair = ask({ op: "keypair", seed: b64(crypto.getRandomValues(new Uint8Array(32))) }); kv.put("origin-key", pair); }
    return pair;
  }
  originKey(): string { return this.own().key; }
  /** What others seal with, for this host alone to read. It is made from the same secret. */
  sealKey(): string { return (this.seal ??= ask({ op: "sealKey", secret: this.own().secret })); }
  private seal?: string;
  signed(message: string): { signature: string; key: string } {
    const pair = this.own();
    return { signature: ask({ op: "sign", secret: pair.secret, message }), key: pair.key };
  }
  /** The signature of each of these: in one question, for a node may take copies of hundreds of records. */
  signatures(messages: string[]): string[] { return messages.map((message) => this.signed(message).signature); }

  /** Record which teams an application trusts, if the core finds the document in order. */
  trust(app: string, envelope: Envelope): { ok: Trust } | { error: Problem } {
    const kv = (this.ctx.storage as any).kv;
    const checked = ask({ op: "trust", app, envelope: envelope as any, origin: this.originKey(), had: (kv.get(`trust:${app}`) as Envelope | undefined) ?? null });
    if (!checked.ok) return { error: checked.error! };
    kv.put(`trust:${app}`, envelope);
    return { ok: checked.ok };
  }
  trustOf(app: string): Envelope | null { return ((this.ctx.storage as any).kv.get(`trust:${app}`) as Envelope | undefined) ?? null; }
  /** The keys of the teams an application trusts, or null where it has not said. */
  trusted(app: string): string[] | null {
    const envelope = this.trustOf(app);
    return envelope ? Object.values((JSON.parse(envelope.payload) as Trust).teams) : null;
  }

  /** Every team an application here trusts. */
  teams(): TeamKey[] {
    return [...(this.ctx.storage as any).kv.list({ prefix: "trust:" })].flatMap(([, envelope]) => { const { app, teams } = JSON.parse((envelope as Envelope).payload) as Trust; return Object.entries(teams).map(([team, key]) => ({ app, team, key: key as string })); });
  }
  /** Who signed each of these artifacts, by their digests. */
  signers(digests: string[]): Record<string, string | null> {
    return Object.fromEntries(digests.map((digest) => [digest, (this.ctx.storage.sql.exec("SELECT signer FROM released WHERE digest = ?", digest).toArray()[0]?.signer as string | null | undefined) ?? null]));
  }

  /** Read what nodes sealed for this host. Its key does not leave this object. */
  unsealed(sealed: string[]): (string | null)[] {
    const pair = this.own();
    return sealed.map((one) => ask({ op: "unseal", secret: pair.secret, sealed: one }));
  }

  // Which nodes an application's operator enrolled is asked with whatever a node asks. So it is promised to stay as
  // it is (promised.ts), and enrolling one, or removing it, is done once that holds everywhere.
  private born = Date.now();
  private promises = new Map<string, Promises>();
  private promised(app: string): Promises {
    let all = this.promises.get(app);
    if (!all) this.promises.set(app, all = new Promises(`fleet:${app}`, this.born));
    return all;
  }
  private turn(app: string): number { return ((this.ctx.storage as any).kv.get(`fleet:${app}`) as number | undefined) ?? 0; }

  async enrol(app: string, node: Node): Promise<void> {
    await this.promised(app).changes(() => {
      const kv = (this.ctx.storage as any).kv;
      kv.put(`node:${app}:${node.key}`, node);
      kv.delete(`gone:${app}:${node.key}`);
      kv.put(`fleet:${app}`, this.turn(app) + 1);
    });
  }
  /** Take a node away. Its key is remembered: if it asks for anything again it is told that it
   *  was removed, and lets go of what it has. Null: there is none of that name. */
  async unenrol(app: string, name: string, by: string): Promise<{ name: string; keys: string[] } | null> {
    return this.promised(app).changes(() => {
      const kv = (this.ctx.storage as any).kv, keys = this.nodes(app).filter((node) => node.name === name).map((node) => node.key);
      for (const key of keys) { kv.put(`gone:${app}:${key}`, { name, at: Date.now(), by }); kv.delete(`node:${app}:${key}`); }
      if (keys.length) kv.put(`fleet:${app}`, this.turn(app) + 1);
      return keys.length ? { name, keys } : null;
    });
  }
  private nodes(app: string): Node[] { return [...(this.ctx.storage as any).kv.list({ prefix: `node:${app}:` })].map(([, node]) => node as Node); }
  /** The nodes enrolled, and the ones removed. Null: they are still those of this `turn`. */
  async fleet(app: string, turn: number, long: number): Promise<{ fleet: { turn: number; nodes: Node[]; gone: string[] } | null; holds: number }> {
    const holds = await this.promised(app).give(long), now = this.turn(app), prefix = `gone:${app}:`;
    if (turn === now) return { fleet: null, holds };
    return { fleet: { turn: now, nodes: this.nodes(app), gone: [...(this.ctx.storage as any).kv.list({ prefix })].map(([key]) => (key as string).slice(prefix.length)) }, holds };
  }

  setSecret(name: string, value: unknown): void { (this.ctx.storage as any).kv.put(`secret:${name}`, value); }
  secret(name: string): unknown { return (this.ctx.storage as any).kv.get(`secret:${name}`) ?? null; }
  secrets(names: string[]): Record<string, unknown> { return Object.fromEntries(names.map((name) => [name, this.secret(name)])); }

  list() {
    return this.ctx.storage.sql.exec("SELECT name, version, digest, bytes, manifest, signer FROM released ORDER BY name, version").toArray()
      .map((r) => ({ name: r.name, version: r.version, digest: r.digest, bytes: r.bytes, signer: r.signer ?? null, manifest: JSON.parse(r.manifest as string) }));
  }
}
