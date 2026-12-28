// Who is looking at what: eight Durable Objects per application, each with some of the connections.
//
// A client that wants to hear when what it shows has changed opens a WebSocket here and is told
// its watch id, which says which of the eight has it (runtime.ts). Each read it then makes with `x-watch:
// <id>/<view>;n=<which read of this client this is>` is noted: every business entity the request read, anywhere along
// the calls it caused, and how much of it that read has seen. When one of those entities is written, the client is
// told which of its views are stale, and reads them again. Whatever is on a screen is made of what is installed, too:
// a new generation of the composition is told to everyone who does not show it yet.
//
// What a read touched is told once, when it is over, and what is written is told in bundles, twenty times a second by
// each thread that writes (ADR 99). So a write may be told here before the read that did not see it, or long after
// one that did. Neither matters: an entity counts its writes, a read says how many it had seen, and a
// client hears of those it has not. One that changed something and has read it since hears nothing.
//
// A client may read one thing after another in the same view, and the answer of the first may be the last to be
// ready: only the read with the highest number counts, here and at the client.
//
// An answer that goes on has a watch here too (follows.ts), and is counted: there is room for so many of each who asks,
// and in all (framework/core/src/follows.rs). All of one person's are in one of the eight. How many there are in all
// this asks the others, but only once it has more than its eighth of what there is room for.
//
// Nothing is stored: a watch lasts as long as its connection, and a client that reconnects reads
// again and is noted again. While nothing happens this leaves memory, and the connections stay open: what each of them
// shows is kept with it, and is there again when something does (ADR 123).
import { DurableObject } from "cloudflare:workers";
import { nap } from "./again.ts";
import { written } from "./answers.ts";
import { ask } from "./core.ts";
import type { Answer, Follower } from "./core.gen.ts";
import { ALONE_MS } from "./promised.ts";
import { allWatches, type Env } from "./runtime.ts";

/** How much of an entity there was: which life of the object that has it, and how many writes in that life. */
export type Seen = [life: string, writes: number];
/** Did whoever saw this much see that write? What was seen in another life says nothing of this one. */
const sees = (seen: Seen, write: Seen): boolean => seen[0] === write[0] && seen[1] >= write[1];

/** `made`: with which generation of the composition, once that is known. `more`: than what it says was read, and nobody
 *  knows any more what. */
interface View { of: Watcher; name: string; n: number; made: number; read: Map<string, Seen>; more: boolean }
/** `follows`: it is an answer's that goes on, and whose. */
interface Watcher { id: string; socket: WebSocket | null; views: Map<string, View>; follows?: Follower["whose"] }
/** What is kept with a connection. */
interface Kept { id: string; follows?: Follower["whose"]; views: Omit<View, "of">[] }

const parse = (watch: string): { id: string; view: string; n: number } => {
  const [, id, view = "", n = "0"] = /^([^/]*)(?:\/(.*?))?(?:;n=(\d{1,9}))?$/s.exec(watch)!;
  return { id, view, n: Number(n) };
};
/** Where the front says the id of a new watch: it chose the part. */
export const NEW_WATCH = "x-appd-new-watch";
/** And that it is for an answer that goes on, and whose (`Follower`, in JSON). */
export const FOLLOWER = "x-appd-follower";
/** For so long the parts are waited for that are asked how many they have, and for so long what they said stands where there was no more room. */
const HEARD_MS = 1_000;
/** How long a write is remembered for reads that were under way and did not see it. */
const LATELY_MS = 20_000;
/** When a view is read again that was made with a composition which is not the last: whoever made it could not ask
 *  the supervisor just then (promised.ts), and may not be able to right now either. */
const AGAIN_MS = 1_000;

export class Watch extends DurableObject<Env> {
  private watchers = new Map<string, Watcher>();
  /** The views that show an entity, and those of which that is not known. */
  private shown = new Map<string, Set<View>>();
  private unsure = new Set<View>();
  /** What was written lately, the one written longest ago first. */
  private lately = new Map<string, { write: Seen; at: number }>();
  /** The last generation of the composition this was told of. */
  private latest = 0;
  /** How many answers that go on the other parts had. */
  private heard = { all: 0, at: 0 };

  constructor(ctx: DurableObjectState, env: Env) {
    super(ctx, env);
    // These were open while this slept.
    for (const socket of ctx.getWebSockets()) {
      const { id, follows, views } = socket.deserializeAttachment() as Kept, of: Watcher = { id, socket, views: new Map(), follows };
      this.watchers.set(id, of);
      for (const view of views) this.show({ of, ...view });
    }
  }

  async fetch(request: Request): Promise<Response> {
    if (request.headers.get("upgrade")?.toLowerCase() !== "websocket") {
      return new Response(JSON.stringify({ error: { code: "UPGRADE", message: "a watch is a WebSocket" } }) + "\n", { status: 426, headers: { "content-type": "application/json" } });
    }
    const said = request.headers.get(FOLLOWER), follower: Follower | null = said && JSON.parse(said), others = follower ? await this.others(follower) : 0;
    // (Nothing is waited for from here on, or two would have the last place.)
    const no = follower && this.oneMore(follower, others);
    if (no) return written(no.body, no.type, no.status, no.headers);
    const pair = new WebSocketPair();
    const [client, server] = [pair[0], pair[1]];
    const id = request.headers.get(NEW_WATCH)!;
    this.ctx.acceptWebSocket(server);
    const watcher: Watcher = { id, socket: server, views: new Map(), follows: follower?.whose };
    this.watchers.set(id, watcher);
    this.keep(watcher);
    server.send(JSON.stringify({ watch: id }));
    return new Response(null, { status: 101, webSocket: client });
  }
  webSocketError(socket: WebSocket): void { this.leave((socket.deserializeAttachment() as Kept).id); }
  /** (workerd does not answer for a connection that may sleep: without this the client waits for the end until it gives up.) */
  webSocketClose(socket: WebSocket): void { this.webSocketError(socket); socket.close(); }

  /** How many answers that go on are here: all of them, or whoever's. */
  following(whose?: string): number { return [...this.watchers.values()].filter(({ follows }) => (whose ? follows === whose : follows !== undefined)).length; }
  /** And how many the other parts have, as far as that matters: not while this one has less than its share of the room, nor
   *  where there is no more of it for whoever asks. A part that heard that there is none goes by that for a moment. */
  private async others(follower: Follower): Promise<number> {
    const name = this.ctx.id.name!, at = name.lastIndexOf("#"), parts = allWatches(this.env, name.slice(0, at)), own = Number(name.slice(at + 1)), { all } = follower.room;
    if (this.following() < Math.floor(all / parts.length) || this.oneMore(follower, 0)) return 0;
    if (Date.now() - this.heard.at < HEARD_MS && this.following() + this.heard.all >= all) return this.heard.all;
    const each = await Promise.all(parts.map((part, n) => (n === own ? 0 : Promise.race([part.following(), nap(HEARD_MS).then(() => 0)]).catch(() => 0) as Promise<number>)));
    this.heard = { all: each.reduce((sum, n) => sum + n, 0), at: Date.now() };
    return this.heard.all;
  }
  private oneMore({ whose, room }: Follower, others: number): Answer | null {
    return ask({ op: "oneMore", room, mine: whose ? this.following(whose) : 0, all: this.following() + others });
  }

  /** Start noting what some reads touch, with no connection to tell: for whoever is about to
   *  take a copy of what those reads read (a node that will have to answer them by itself). */
  collect(id: string): void {
    this.watchers.set(id, { id, socket: null, views: new Map() });
    this.stay();
  }

  /** Everything the reads made under this id touched. The id is then forgotten. */
  collected(id: string): string[] {
    const watcher = this.watchers.get(id);
    this.leave(id);
    return watcher ? [...new Set([...watcher.views.values()].flatMap(({ read }) => [...read.keys()]))] : [];
  }

  /** A read for a view touched these. `made`: that is all, it is over, and that is the generation of the composition it
   *  was made with. (What it touched by way of another process is told from there, before.) */
  noted(watch: string, touched: [string, Seen][], made?: number): void {
    const { id, view: name, n } = parse(watch), watcher = this.watchers.get(id), had = watcher?.views.get(name);
    // Nobody is there any more, or this is not what they show any more.
    if (!watcher || (had?.n ?? 0) > n) return;
    const view: View = had?.n === n ? had : { of: watcher, name, n, made: Infinity, read: new Map(), more: false };
    if (had && view !== had) this.drop(had);
    let late = false;
    for (const [key, seen] of touched) {
      // (The same read again: its answer was lost. Within one read, what it saw first counts.)
      if (made !== undefined || !view.read.has(key)) view.read.set(key, seen);
      const written = this.lately.get(key);
      late ||= !!written && !sees(view.read.get(key)!, written.write);
    }
    if (made !== undefined) view.made = made;
    this.show(view);
    this.keep(watcher);
    this.stay();
    if (late) this.tell(watcher, { changed: [name] });
    if (made === undefined) return;
    if (!late && made < this.latest) setTimeout(() => { if (watcher.views.get(name) === view) this.tell(watcher, { changed: [name] }); }, AGAIN_MS);
  }

  /** These entities were written. */
  changed(written: [string, Seen][]): void {
    const now = Date.now(), stale = new Set(this.unsure);
    for (const [key, write] of written) {
      this.lately.delete(key);
      this.lately.set(key, { write, at: now });
      for (const view of this.shown.get(key) ?? []) if (!sees(view.read.get(key)!, write)) stale.add(view);
    }
    for (const [key, { at }] of this.lately) { if (at > now - LATELY_MS) break; this.lately.delete(key); }
    for (const [watcher, views] of Map.groupBy(stale, ({ of }) => of)) this.tell(watcher, { changed: views.map(({ name }) => name) });
    this.stay();
  }

  /** This is the generation of the composition now. */
  published(generation: number): void {
    this.latest = Math.max(this.latest, generation);
    for (const watcher of this.watchers.values()) {
      const views = [...watcher.views.values()];
      if (!views.length || views.some(({ made }) => made < generation)) this.tell(watcher, { generation });
    }
    // (For so long somebody may go by the one before, and then read.)
    this.stay(ALONE_MS + LATELY_MS);
  }

  private tell(watcher: Watcher, message: object): void {
    if (!watcher.socket) return;
    try { watcher.socket.send(JSON.stringify(message)); } catch { this.leave(watcher.id); }
  }
  private leave(id: string): void {
    for (const view of this.watchers.get(id)?.views.values() ?? []) this.drop(view);
    this.watchers.delete(id);
  }
  /** Somebody shows this now. */
  private show(view: View): void {
    view.of.views.set(view.name, view);
    if (view.more) this.unsure.add(view);
    for (const key of view.read.keys()) {
      const all = this.shown.get(key);
      if (all) all.add(view); else this.shown.set(key, new Set([view]));
    }
  }
  private drop(view: View): void {
    this.unsure.delete(view);
    for (const key of view.read.keys()) { const all = this.shown.get(key); all?.delete(view); if (!all?.size) this.shown.delete(key); }
  }
  /** What a connection shows is kept with it, as far as there is room: 16 KB. If it is more, and this has slept, its client reads
   *  again whatever is written. */
  private keep({ id, socket, views, follows }: Watcher): void {
    const all = [...views.values()].map(({ of, ...view }) => view), keep = (views: Kept["views"]) => socket?.serializeAttachment({ id, follows, views } satisfies Kept);
    try { keep(all); } catch { keep(all.map((view) => ({ ...view, read: new Map(), more: true }))); }
  }

  /** Until when this stays awake. */
  private until = 0;
  /** What was written lately, and which generation was the last, is known only here: this does not sleep while a read may be under way
   *  that has to be told. */
  private stay(ms = LATELY_MS): void {
    const waits = this.until > Date.now();
    this.until = Math.max(this.until, Date.now() + ms);
    if (!waits) this.ctx.waitUntil((async () => { while (this.until > Date.now()) await new Promise((on) => setTimeout(on, this.until - Date.now())); })());
  }
}
