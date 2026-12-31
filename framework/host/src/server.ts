// An edge server (ADR 87): a node others depend on, in workerd. It is the same node a phone runs
// (framework/edge/, Rust), as a module; what is written here is only where it finds what it needs: a durable
// object keeps it, so that one process of several has it at a time and another goes on for one that
// is gone, and each component runs in an isolate of its own, as it does in the cloud.
//
// It answers what `appd-edge` answers, at the same addresses (framework/edge/src/http.rs says which).
import { DurableObject, WorkerEntrypoint } from "cloudflare:workers";
import MODULE from "./node.wasm";
import GUEST from "./guest.js.txt";
// @ts-expect-error: as text, for the isolates of components
import LIMITS from "../../edge/src/inside/limits.js" with { type: "text" };
import { NoNode, PIECE, rules, start, type Answer, type Around, type Host, type Rules } from "../../edge/src/inside/module.ts";
import { limit } from "../../edge/src/inside/waits.ts";
import { json, misdirected, packing, shown, tooMuch } from "./answers.ts";
import { FOLLOWS, goesOn } from "./follows.ts";
import { says, wrong } from "./logs.ts";
import { carried, taken } from "./taken.ts";
import { none, TELLS } from "./tls.ts";

interface Env {
  NODES: any;
  LOADER: any;
  /** The way out: to the origin, and to the nodes this one is told of. */
  OUTSIDE: any;
  /** The helper beside this server, for systems that are shown a certificate or show one from an authority of the operator's own (tls.ts). */
  TLS: any;
  /** What the node "default" of this server is, if it has one. Lists have commas in them. */
  ORIGIN?: string | null; APP?: string | null; SCOPES?: string | null; SAYS?: string | null; OPERATOR?: string | null;
  PEERS?: string | null; FIRST?: string | null; ALLOW_PLAIN_HTTP?: string | null; AUTHORITY?: string | null;
  /** The folder that has, in `asks.json`, the systems outside that this node asks by itself, by name, with their addresses and keys, as the operator set them on
   *  this server (framework/relay/src/outside.rs, `Set`). It may change at any time. No other node in it is told them. They are written down nowhere, and
   *  nobody who asks this server is shown more than their names. */
  ASKS?: any;
  /** Which release of the image this is. */
  VERSION?: string | null;
  /** The machine or container this process runs in. */
  SERVER?: string | null;
  /** Where this process says whether it may be counted on, where it is installed (framework/server/keeper.sh). */
  READY?: string | null;
}

const COMPATIBILITY_DATE = "2026-12-01";
const DEFAULT = "default";
const LEAVES = "this server was told to leave";
/** How often a node looks whether there is something to do, how often whether its server is to leave, and how often it is seen to
 *  that it does. */
const POLLS = "/_edge/asked", TICK_MS = 400, LEAVES_MS = 100, SEEN_TO_MS = 10_000;
/** How often it looks whether the operator set something else for the systems outside. */
const HEARS_MS = 1_000;
/** How many things that wait for systems outside a node does at the same time. */
const ERRANDS = 4;
/** How much is taken in of an answer. A node is given the code of all that it runs in one (framework/edge/src/wire.rs). */
const ANSWERS = 256 << 20;
const refused = (status: number, code: string, message: string): Response => json({ error: { code, message } }, status);
const failed = (e: unknown): Response => refused(503, "FAILED", `this node could not do that: ${(e as Error)?.message ?? e}`);
const rest = (ms: number): Promise<void> => new Promise((on) => setTimeout(on, ms));

/** Which node a request is for, and what part of it answers. */
function meant(pathname: string): { of: "health" | "control" | "mesh" | "app" | null; name: string; what?: string; path: string } {
  const [first, ...more] = pathname.split("/").filter(Boolean);
  if (first === "_health") return { of: "health", name: DEFAULT, path: pathname };
  if (first === "_edge") return { of: more[0] === "nodes" && more[1] ? "control" : null, name: more[1] ?? "", what: more[2], path: pathname };
  if (first === "_mesh") return { of: more[0] ? "mesh" : null, name: more[0] ?? "", path: pathname };
  if (first?.startsWith("@")) return { of: "app", name: first.slice(1), path: `/${more.join("/")}` };
  return { of: "app", name: DEFAULT, path: pathname };
}

const here = (env: Env, name: string) => env.NODES.get(env.NODES.idFromName(name));
/** Ask the node, wherever it is. The process that had it may be gone, and nobody else has it before the
 *  lease of that one has run out. Or the store stands still, and nothing that the node says gets out before
 *  what changed is kept: that happens to a server that is alone as well. From here the two look the same, so
 *  whoever asks is told that the node does not answer just now, `MOVING` (framework/edge/src/first.rs says what
 *  a device does then). `other`: another node asks. It is told so too while the node starts where it is now: it
 *  would not wait that long.
 *
 *  workerd finds out after ten seconds that a process is gone, and a device takes a node that is silent
 *  for as long to be gone, and decides by itself. So a node that has not answered yet is asked whether it
 *  is there, which it can say whatever it is in the middle of. Missed once, that is asked again: a busy
 *  server is late for everything. Where there is no store at all (`appd` on the machine of whoever develops),
 *  neither can happen, and the node is waited for. */
const PATIENT_MS = 400, THERE_MS = 500;
const moved = new Set<string>();
async function asks(env: Env, name: string, request: Request, other = false): Promise<Response> {
  const node = here(env, name);
  const gone = async (): Promise<boolean> => {
    for (let n = 0; n < 2; n++) {
      const is = await Promise.race([node.there().catch(() => "gone") as Promise<"up" | "starts" | "gone">, rest(THERE_MS)]);
      if (is) return is === "gone" || (other && is === "starts");
    }
    return !!env.READY;
  };
  const moves = (): Response => { moved.add(name); return new Response(JSON.stringify({ error: { code: "MOVING", message: "this node does not answer just now: ask again in a moment" } }), { status: 503, headers: { "content-type": "application/json", "retry-after": "1" } }); };
  if (moved.has(name) && await gone()) return moves();
  moved.delete(name);
  const answer: Promise<Response> = node.fetch(request).catch((e: any) => { says("warn", `it changes hands: ${wrong(e)}`, { node: name }); return moves(); });
  for (;;) {
    const said = await Promise.race([answer, rest(PATIENT_MS)]);
    if (said) return said;
    if (await gone()) return moves();
  }
}
/** This server's own node is there from the start, and not from when somebody first asks it something.
 *  Where several servers are one node: which of them has it, if one does just now. */
const begin = (env: Env): Promise<string | null> => env.ORIGIN ? here(env, DEFAULT).begin().catch(() => null) : Promise.resolve(null);

/** What is the same for every node, and known before there is any (framework/edge/src/inside/mod.rs). */
let same: Promise<Rules> | undefined;
const ours = (): Promise<Rules> => (same ??= rules(MODULE));

/** This machine only: who uses the node, and who looks after it. A browser on it asks whatever a page tells
 *  it to: for one of another address nothing is changed, and no node is started (framework/edge/src/front.rs). */
export default {
  async fetch(request: Request, env: Env): Promise<Response> {
    const { stranger, browsers, isHost } = await ours(), not = misdirected(request, isHost);
    if (not) return shown(not, browsers, request.headers);
    const { pathname } = new URL(request.url), { of, name } = meant(pathname);
    const no = stranger({ method: request.method, path: pathname, headers: [...request.headers] });
    if (no) return new Response(no.body as BodyInit, { status: no.status, headers: no.headers });
    return shown(of === "health" ? json({ ok: true, server: env.SERVER ?? null, has: await begin(env) })
      : of ? await asks(env, name, request, of === "mesh") : refused(404, "NOT_FOUND", "use /_edge/nodes/{node}"), browsers, request.headers);
  },
};

/** Whoever is in the building. Only what nodes say to each other is answered here, and only by the node
 *  this server was started for: nobody starts one here, cuts one off, or reads what it keeps. */
export class Building extends WorkerEntrypoint<Env> {
  async fetch(request: Request): Promise<Response> {
    const { browsers, isHost } = await ours(), not = misdirected(request, isHost);
    if (not) return shown(not, browsers, request.headers);
    const { of, name } = meant(new URL(request.url).pathname);
    if (of === "health") this.ctx.waitUntil(begin(this.env));
    return shown(of === "health" ? json({ ok: true })
      : of === "mesh" && name === DEFAULT ? await asks(this.env, name, request, true) : refused(404, "NOT_FOUND", "only what nodes say to each other is answered here"), browsers, request.headers);
  }
}

// ---- components ----------------------------------------------------------------------------------------

/** The isolates of the components the nodes in this process run, by digest: one for each build, whoever
 *  uses it. It is told nothing of whom it runs for, and an instance is used once. */
interface Loaded { key: string; code: Uint8Array; nodes: number; busy: number }
const loaded = new Map<string, Loaded>();
let loads = 0;
const entry = (env: Env, it: Loaded) => env.LOADER.get(it.key, async () => ({
  compatibilityDate: COMPATIBILITY_DATE, mainModule: "guest.js", modules: { "guest.js": GUEST, "limits.js": LIMITS, "component.wasm": { wasm: it.code } }, env: {}, globalOutbound: null,
})).getEntrypoint("Component", { props: {} });

const components = (env: Env): Pick<Around, "apart" | "compile" | "forget" | "run"> => ({
  apart: true,
  compile(digest, code) {
    const it = loaded.get(digest) ?? { key: `${digest}|${loads++}`, code, nodes: 0, busy: 0 };
    loaded.set(digest, it); it.nodes++;
    return digest;
  },
  forget(digest: string) {
    const it = loaded.get(digest);
    if (!it || --it.nodes > 0) return;
    loaded.delete(digest);
    if (!it.busy) entry(env, it).unload().catch(() => { /* it ends itself in the middle of the call */ });
  },
  async run(digest: string, input, asked, steps) {
    const it = loaded.get(digest)!;
    it.busy++;
    try { return await entry(env, it).run(input, asked, steps); } catch (e) { throw tooMuch(e) ?? e; } finally { it.busy--; }
  },
});

// ---- a node --------------------------------------------------------------------------------------------

/** Somebody who has a page open, or an answer that goes on: told when what they have may be stale. While the origin can be reached,
 *  what the origin says of it is passed on. */
class Watching {
  origin: WebSocket | null = null; opening = false; told = false;
  /** `path`: where the origin has a watch. `over`: they are told nothing any more, for this server leaves. */
  constructor(readonly path: string, readonly tell: (line: string) => void, readonly over: () => void = () => {}) {}
}

export class EdgeNode extends DurableObject<Env> {
  #host: Promise<Host> | null = null;
  #about: Record<string, unknown> | null = null;
  #watching = new Set<Watching>();
  #beating = false;
  /** Its server was told to leave, and nobody else is asked anything from here on. */
  #leaves = false;
  /** What somebody else is asked just now. */
  #asking = new Set<ReturnType<typeof limit>>();
  /** Where it waits at the origin for something to ask: that takes long by itself, and says nothing of a line that is gone. */
  #polls = new Set<ReturnType<typeof limit>>();
  /** It runs, and is not only about to. */
  #up = false;
  /** What it was told last of the systems outside. */
  #heard = "";

  constructor(ctx: DurableObjectState, env: Env) {
    super(ctx, env);
    const { sql, kv } = ctx.storage as any;
    sql.exec("CREATE TABLE IF NOT EXISTS pieces (i INTEGER PRIMARY KEY, piece BLOB NOT NULL)");
    const list = (all?: string | null): string[] | undefined => all?.split(",").map((one) => one.trim()).filter(Boolean);
    // The server's own is what this process was told it is, the others what they were when they were started.
    this.#about = ctx.id.name === DEFAULT && env.ORIGIN && env.APP
      ? { origin: env.ORIGIN, app: env.APP, scopes: list(env.SCOPES), says: env.SAYS || `edge server, appd ${env.VERSION || "dev"}`, operator: env.OPERATOR || undefined, peers: list(env.PEERS), first: list(env.FIRST), plainHttp: env.ALLOW_PLAIN_HTTP === "1" }
      : kv.get("about") ?? null;
  }

  /** The node, started from what was kept if it is not running. */
  async #node(): Promise<Host> {
    const host = await this.#started();
    this.#beat();
    return host;
  }
  #started(): Promise<Host> {
    return (this.#host ??= (async () => {
      const { sql } = this.ctx.storage, name = this.ctx.id.name!;
      const pieces = [...sql.exec<{ piece: ArrayBuffer }>("SELECT piece FROM pieces ORDER BY i")].map((row) => new Uint8Array(row.piece));
      const image = new Uint8Array(pieces.reduce((n, p) => n + p.length, 0));
      pieces.reduce((at, p) => { image.set(p, at); return at + p.length; }, 0);
      const host = await start(MODULE, { ...this.#about, name, server: true }, image, {
        ...components(this.env),
        fetch: (asked, body, whole, silent) => this.#fetch(asked, body, whole, silent),
        // (Whatever is sent after this waits until it is safe: `#kept`.)
        keep: async () => { const host = await this.#host; if (host) await this.#keep(host); },
        log: (line) => says("info", line, { node: name }),
      }, (why) => {
        // What it had in memory is no use. What it had written down is, and the next one starts from that.
        says("error", `it starts again from what was kept: ${why instanceof Error ? why.stack : why}`, { node: name });
        this.#host = null; this.#up = false;
      });
      this.#heard = "";
      // (If it cannot be read just now, a round will.)
      await this.#hears(host).catch((e) => says("warn", wrong(e), { node: name }));
      this.#up = true;
      return host;
    })().catch((e) => { this.#host = null; throw e; }));
  }

  /** What the operator set on this server of the systems outside, if that is another than a moment ago. Whatever was asked by then goes on as it began. */
  async #hears(host: Host): Promise<void> {
    if (!this.env.ASKS || this.ctx.id.name !== DEFAULT) return;
    const file: Response = await this.env.ASKS.fetch("http://asks/asks.json"), set = file.ok ? await file.text() : (await file.body?.cancel(), "");
    if (!set || set === this.#heard) return;
    await host.hears(new TextEncoder().encode(set));
    this.#heard = set;
  }

  /** Said at once, whatever else is under way. Nobody has to have asked it anything: it starts now. */
  there(): "up" | "starts" {
    if (this.#up || !this.#about) return "up";
    this.ctx.waitUntil(this.#node().catch(() => { /* whoever asks it something hears why */ }));
    return "starts";
  }
  /** Started, and seen to. On which server. */
  async begin(): Promise<string> {
    if (this.#about) {
      if (await this.ctx.storage.getAlarm() === null) await this.ctx.storage.setAlarm(Date.now() + SEEN_TO_MS);
      await this.#node();
    }
    return this.env.SERVER || "here";
  }
  /** Wherever the node was when a process went away: it is somewhere, and works. */
  async alarm(): Promise<void> {
    await this.ctx.storage.setAlarm(Date.now() + SEEN_TO_MS);
    await this.#node();
  }

  /** What a machine's background thread does, for as long as there is a node. */
  #beat(): void {
    if (this.#beating) return;
    this.#beating = true; this.#leaves = false;
    let round: Promise<void> | null = null, beside: Promise<void> | null = null, file: Promise<void> | null = null, last = Date.now(), looked = last, heard = last;
    const errands = new Set<Promise<void>>();
    void (async () => {
      while (await this.#stays()) {
        await rest(LEAVES_MS);
        if (this.#host === null) break;
        // (A printer that is slow is waited for in here, and so is the origin, for something that this node is to ask.)
        if (errands.size < ERRANDS && Date.now() - looked >= TICK_MS) {
          looked = Date.now();
          const errand: Promise<void> = this.#round(this.#host, (host) => host.errands()).finally(() => { errands.delete(errand); });
          errands.add(errand);
        }
        if (!file && Date.now() - heard >= HEARS_MS) file = this.#round(this.#host, (host) => this.#hears(host)).finally(() => { file = null; heard = Date.now(); });
        if (round || Date.now() - last < TICK_MS) continue;
        round = this.#round(this.#host, (host) => host.tick()).finally(() => { round = null; last = Date.now(); });
        // (An origin that is slow is waited for in here, and everything else goes on.)
        beside ??= this.#round(this.#host, (host) => host.tells()).finally(() => { beside = null; });
      }
      await this.#ends();
      await Promise.all([round, beside, file, ...errands]);
    })().finally(() => { this.#beating = false; for (const { over } of this.#watching) over(); });
  }
  async #round(starts: Promise<Host>, does: (host: Host) => Promise<void>): Promise<void> {
    try { const host = await starts; await does(host); await this.#keep(host); await this.#tell(host); }
    catch (e) { if (this.#host !== null) says("warn", wrong(e), { node: this.ctx.id.name }); }
  }

  /** A server that is told to leave lets what is under way end before it hands the node over, for four seconds, and nobody is
   *  answered meanwhile. What a node does by itself never ends, and an answer of the cloud may take as long as that. So it ends
   *  here, and whoever has the node next begins it again. Who waits for what the cloud says to something of theirs is told to ask
   *  again, and does so there: under the name it has it is one change (framework/edge/src/node.rs, `stops`). But a printer that was
   *  asked is heard: whether it printed nobody could say afterwards. */
  async #ends(): Promise<void> {
    const host = await this.#host?.catch(() => null);
    if (!host) return;
    this.#leaves = true;
    host.stops();
    for (const over of this.#asking) over.end(LEAVES);
  }

  async #stays(): Promise<boolean> {
    if (!this.env.READY) return true;
    try { const r: Response = await this.env.OUTSIDE.fetch(this.env.READY); await r.body?.cancel(); return r.ok; } catch { return false; }
  }

  // ---- keeping it
  #writing: Promise<void> = Promise.resolve();
  #next: Promise<void> | null = null;
  /** Write down what changed. Nobody hears of anything before it is safe: the durable object sees to that,
   *  which lets out neither an answer nor a request of this one's while a write is on its way.
   *  Several calls that end at the same time are kept in one go. */
  #keep(host: Host): Promise<void> {
    return (this.#next ??= (this.#writing = this.#writing.catch(() => {}).then(async () => {
      this.#next = null;
      const fresh = await host.unkept();
      if (!fresh?.pieces.length) return;
      const { sql } = this.ctx.storage;
      try {
        this.ctx.storage.transactionSync(() => {
          for (const [i, piece] of fresh.pieces) sql.exec("INSERT OR REPLACE INTO pieces (i, piece) VALUES (?, ?)", i, piece.slice().buffer);
          sql.exec("DELETE FROM pieces WHERE i >= ?", Math.ceil(fresh.length / PIECE));
        });
      } catch (e) {
        // The host takes what it handed out for kept, and would never hand it out again: with the next pieces
        // that can be kept, the database would be in part an old one. So all of this starts again, from what was kept.
        says("error", `it starts again from what was kept: ${wrong(e)}`, { node: this.ctx.id.name });
        this.ctx.abort(wrong(e));
      }
    })));
  }

  /** Over when what changed here up to now is kept, which can take seconds while a machine of the building's store comes back.
   *  Until then workerd lets no request out that it is given now. It says so itself: both wait at the one gate that this object has,
   *  for all that was written before. So whoever sends one asks for this in the same breath, and its limits count from here: they
   *  are for whoever is asked, and would be over before they had heard anything. */
  async #kept(): Promise<void> {
    const began = Date.now();
    await this.ctx.storage.sync().catch(() => { /* then nothing leaves here at all */ });
    if (Date.now() - began > 1000) says("warn", `the store took ${Date.now() - began} ms to keep what changed`, { node: this.ctx.id.name });
  }
  /** One request to somebody else. */
  async #fetch({ method, url, headers, stays }: { method: string; url: string; headers: [string, string][]; stays?: boolean }, body: Uint8Array, whole: number, silent: number): Promise<Answer | { lost: string; sent: boolean; ours?: boolean }> {
    // (To wait for it first and to send then is not the same: what is written in between holds the request, and its time runs out in here.)
    if (this.#leaves) return { lost: LEAVES, sent: false };
    const over = limit(whole, silent, this.#kept());
    if (!stays) this.#asking.add(over);
    if (url.endsWith(POLLS)) this.#polls.add(over);
    try {
      // (Where it says how to connect, the helper does that: framework/edge/src/outside.rs.)
      const through = headers.some(([name]) => name === TELLS), r: Response = await (through ? this.env.TLS : this.env.OUTSIDE).fetch(url, { method, headers, redirect: "manual", signal: over.signal, ...(body.length && { body }) });
      const no = through ? await none(r) : null;
      if (no) return { lost: no.why, sent: no.what === "broken", ours: no.what === "ours" };
      const all = await taken(over.hears(r.body), ANSWERS);
      return all ? { status: r.status, headers: said(r.headers), body: all } : { lost: `an answer of more than ${ANSWERS >> 20} MB`, sent: true };
    } catch (e) {
      const lost = (e as Error)?.message ?? String(e);
      return { lost, sent: !NOBODY.test(lost) };
    } finally { over.clear(); this.#asking.delete(over); this.#polls.delete(over); }
  }

  // ---- whoever asks
  async fetch(request: Request): Promise<Response> {
    const first = await this.#asked(request), { pathname } = new URL(request.url);
    if (request.method !== "GET" || !first.headers.has(FOLLOWS)) return first;
    // An answer that goes on is asked for the rest as a page reads again what it shows.
    const { path } = meant(pathname), [app, scope] = path.split("/").filter(Boolean), begun = await this.#begins(path, request).catch(failed);
    if (begun instanceof Response) return begun;
    return goesOn(this.ctx, request, first, {
      hears: (tell, over) => { const ends = this.#watches(new Watching(`/${app}/${scope}/_watch`, tell, over)); return () => { ends(); begun(); }; },
      // (No answer leaves a durable object before what changed is safe. Nobody says that of what is sent on one that is open.)
      rest: async (again) => { const more = await this.#asked(again); await this.ctx.storage.sync(); return more; },
    });
  }
  /** Whoever asked has one open more, until what this gives is called. Or they are told that it is too many. */
  async #begins(path: string, { headers }: Request): Promise<Response | (() => void)> {
    const host = await this.#node(), it = await host.begins({ path, headers: [...headers] });
    return "status" in it ? this.#answered(host, "GET", it) : () => host.ends(it.n);
  }
  async #asked(request: Request): Promise<Response> {
    const url = new URL(request.url), { of, name, what, path } = meant(url.pathname), { method } = request;
    if (of === "control" && method === "PUT" && !what) return this.#put(request);
    if (!this.#about) return refused(404, "NO_NODE", `no node "${name}" is enrolled here`);
    try {
      const host = await this.#node();
      if (of === "app" && path.endsWith("/_watch")) return this.#watch(request, path);
      const may = host.carries(url.pathname), body = host.means(method).carries ? await carried(request, may) : new Uint8Array(0);
      if (!body) return new Response(may.refusal.body, { status: may.refusal.status, headers: { "content-type": may.refusal.type } });
      const answer = of === "control" ? await host.control(method, what ?? null, body) : of === "mesh" ? await host.mesh(method, body)
        : await host.handle({ method, path, query: url.search.slice(1), headers: [...request.headers] }, body);
      return await this.#answered(host, method, answer);
    } catch (e) { return failed(e); }
  }
  async #answered(host: Host, method: string, { status, headers, body }: Answer): Promise<Response> {
    await this.#keep(host);
    await this.#tell(host);
    return new Response(method === "HEAD" || status === 204 || status === 304 ? null : body as BodyInit, { status, headers: [...headers as [string, string][], ...Object.entries(packing(headers.find(([name]) => name === "content-type")?.[1] ?? "", body?.length ?? 0))] });
  }
  async #put(request: Request): Promise<Response> {
    const body = await taken(request.body, 1 << 20), kv = (this.ctx.storage as any).kv;
    if (!body) return refused(413, "TOO_LARGE", "what a node is told of itself is 1 MB at most");
    const had = this.#about;
    try {
      const told = JSON.parse(new TextDecoder().decode(body) || "{}");
      // Whose certificates are believed is the server's (server.capnp), for every node in it.
      if (told.authority && told.authority !== this.env.AUTHORITY) return refused(400, "BAD_NODE", "an edge server believes the authority it was started with, and no node of it another: start it with --authority");
      // And which systems outside are asked from here, with which keys, is set in a file on it.
      if (told.outside !== undefined) return refused(400, "BAD_NODE", "which systems outside an edge server asks by itself, and with which keys, is set in a file on that machine, and by no request");
      if (!this.#host) this.#about = had ?? told;
      const host = await this.#node();
      if (!had) kv.put("about", this.#about);
      await this.begin();
      return await this.#answered(host, "PUT", await host.control("PUT", null, body));
    } catch (e) {
      if (!had) this.#about = null;
      if (e instanceof NoNode) return refused(e.code === "BAD_NODE" ? 400 : 409, e.code, e.message);
      return refused(400, "BAD_NODE", (e as Error)?.message ?? String(e));
    }
  }

  // ---- whoever watches
  #watch(request: Request, path: string): Response {
    if (request.headers.get("upgrade")?.toLowerCase() !== "websocket") return refused(426, "UPGRADE", "a watch is a WebSocket");
    const [theirs, socket] = Object.values(new WebSocketPair()) as [WebSocket, WebSocket];
    socket.accept();
    const ends = this.#watches(new Watching(path, (line) => send(socket, line)));
    socket.addEventListener("close", () => { ends(); close(socket); });
    socket.addEventListener("error", ends);
    return new Response(null, { status: 101, webSocket: theirs } as ResponseInit);
  }
  /** From here on they are told. What this returns ends it. */
  #watches(one: Watching): () => void {
    this.#watching.add(one);
    this.ctx.waitUntil(this.#node().then((host) => this.#tell(host)).catch(() => {}));
    return () => { this.#watching.delete(one); close(one.origin); one.origin = null; };
  }
  /** Pass on what the node said since, and the origin's own word where it can be heard. */
  async #tell(host: Host): Promise<void> {
    const { reaches, said } = await host.said();
    // (The origin is to know at once that nobody is there whom it could give something to ask. And once there is a line again, the node waits on that one.)
    if (!reaches) for (const over of this.#polls) over.end("the origin is out of reach");
    for (const one of this.#watching) {
      for (const line of said) one.tell(line);
      if (!reaches && one.origin) { close(one.origin); one.origin = null; }
      if (reaches && !one.origin && !one.opening) this.ctx.waitUntil(this.#hear(one));
      // No origin to hear from: whoever watches still needs an id to read with.
      if (!reaches && !one.told) { one.told = true; one.tell(JSON.stringify({ watch: `node-${crypto.randomUUID()}` })); }
    }
  }
  async #hear(one: Watching): Promise<void> {
    one.opening = true;
    const over = limit(10_000, 10_000, this.#kept());
    this.#asking.add(over);
    try {
      const r: Response = await this.env.OUTSIDE.fetch(this.#about!.origin + one.path, { headers: { upgrade: "websocket" }, signal: over.signal }), socket = (r as any).webSocket as WebSocket | null;
      if (!socket) throw new Error(`the origin answered ${r.status}`);
      const ended = () => { if (one.origin === socket) one.origin = null; };
      socket.accept();
      if (!this.#watching.has(one)) return close(socket);
      one.origin = socket; one.told = false;
      socket.addEventListener("message", (e) => { if (typeof e.data === "string") one.tell(e.data); });
      socket.addEventListener("close", () => { ended(); close(socket); });
      socket.addEventListener("error", ended);
    } catch {
      if (!one.told) { one.told = true; one.tell(JSON.stringify({ watch: `node-${crypto.randomUUID()}` })); }
    } finally { over.clear(); this.#asking.delete(over); one.opening = false; }
  }
}

/** What workerd says where there was no connection: no such name, no agreement on TLS. That a connection was
 *  refused it says in the words it has for one that broke ("Network connection lost"), and that one may
 *  have carried something: whoever asked is told that it may have been heard. */
const NOBODY = /^Network connection failed/;
/** (Of what was packed for the way, workerd hands over what was in it.) */
const said = (headers: Headers): [string, string][] => [...headers].filter(([name]) => !["content-encoding", "content-length", "transfer-encoding", "connection"].includes(name));
function send(socket: WebSocket, line: string): void { try { socket.send(line); } catch { /* it has gone, and its "close" says so */ } }
function close(socket: WebSocket | null): void { try { socket?.close(); } catch { /* it is closed */ } }
