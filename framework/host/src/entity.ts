// The host of one business entity, e.g. note/42 or count/north/lamps.
//
// The entity's identity and its stored state belong to this Durable Object. Its behaviour
// belongs to whichever component currently implements its kind, and runs here as a facet with a
// database of its own. Replacing the component swaps the facet's class and keeps the database.
//
// Whose the entity is, and whether an episode may still touch it, is the core's to say
// (framework/core/src/entity.rs): ownership is fenced by episode number, per variant.
//
// Nothing is stored here for somebody who only looks: whose the entity is, is written down with the first
// thing that is stored in it. When everything in it was deleted, or its kind has an end, this wakes itself to
// see whether its time is over (`alarm`), which is the core's to say as well; then all that was ever kept here
// goes. (workerd itself keeps a file of 246 bytes for each object it opens: who has it.)
//
// A component may say of a kind what is run after one of its entities was changed (framework/core/src/after.rs). That a run is
// owed is stored here before the change itself, and this wakes itself to have it run, until it is over.
//
// An entity of a kind that is settled by merge (framework/core/src/merge.rs) has, beside its state, a
// record of who wrote what: the `doc`. The component's side notes what each operation wrote
// and keeps the record, so that the two are stored together; here the notes are read into it as
// this host's writes, when somebody asks for it or there are many. A copy written at an enrolled
// node is merged in with `$settle`, and the state then is whatever the merged record says.
import { DurableObject } from "cloudflare:workers";
import { ask } from "./core.ts";
import { away } from "./again.ts";
import { says, wrong } from "./logs.ts";
import { ALONG, changesOf, gathers, loadedAs, propsOf, published, using, workerFor, wrote } from "./runtime.ts";
import type { Env, Who } from "./runtime.ts";
import type { Doc, EpisodeView, Found, InLine, Keeps, Owed, Owner, Ran, Stored } from "./core.gen.ts";
import type { Seen } from "./watch.ts";

/** Who operates on an entity: the episode whose component implements its kind. `merge`: how
 *  the kind's keys merge, where it is settled by merge. `carried`: the request already ran at
 *  a node whose own copy of this entity carries what it did. */
export interface By { app: string; episode: EpisodeView; kind: string; live: boolean; merge?: Record<string, string> | null; carried?: boolean }

/** This host, as a writer of records that are settled by merge. */
const ME = "origin";
/** How many operations may be noted before they are read into the record. */
const MANY = 64;
/** All that was kept of an entity is deleted, and so much later once more. A follower that was cut off may still be
 *  bringing a bucket what it held of it; by then it looks first what is there (`LATE` in framework/relay/src/upload.rs). */
const ONCE_MORE_MS = 5 * 60_000;
/** Whether its time is over could not be seen: it is tried again. */
const LATER_MS = 10 * 60_000;
/** Whoever waits for so long from within other records looks whether somebody they wait for waits for them, and again after as long. */
const LOOKED_MS = 2_000;
/** What a node has of an entity that is settled by merge, and the form it is in. */
export interface Theirs { schema: number | null; doc: Doc }
/** What the component's side says of an operation (shim.js.txt). `there`: an enrolled node did it.
 *  `noted`: how many operations are not in the record yet. */
interface Said { value?: unknown; failed?: string; wrote: boolean; put?: boolean; there?: boolean; noted?: number }
/** Or it is done, and is stored once this host has kept what belongs to that. `found`: what there is then. `wrote`: it changes
 *  the entity, and something is to be run after that. */
interface Held { found: Pick<Found, "any" | "said">; wrote: boolean; store: () => Promise<Said> }
/** Which entity this is, for when it wakes by itself. */
interface Named { app: string; scope: string; kind: string; id: string }
/** What is kept for the record, and what it does not say yet. */
interface Recorded { doc: Doc | null; noted: { n: number; request: string | null; keys: { key: string; value?: unknown }[]; at: number }[]; counted: Record<string, number>[]; state: Stored[] }
type Counted = { request: string; wrote: Record<string, number>; at: number };
/** An operation that came: which one it is, and for one that was asked for from within other records, which wait for it, how
 *  whoever looks for a ring sees it (framework/core/src/circles.rs). `facet`: it was handed over there. `off`: it is not to be.
 *  `put`: it put something into the record or took it out, be it what was so already. */
interface Came { n: number; line?: InLine; facet?: any; off?: boolean; put?: boolean }

export class EntityHost extends DurableObject<Env> {
  // The component does one operation at a time, in the order they came. Here nothing waits for
  // the one before it to be on disk: that takes as long as it takes to reach another region's
  // machines, and something everybody wants (the last of a kind) would be given out once in that time.
  // An operation goes on from what the one before it left, and is written after it; and workerd
  // lets no answer out before what it rests on is kept. So many share one wait.
  /** Until the last operation that came has been handed to the component. */
  private handed: Promise<unknown> = Promise.resolve();
  /** Those that were handed over and have not come back. */
  private going = new Set<Promise<unknown>>();
  /** How many operations came, and those of them that were asked for from within other records and are not done. */
  private came = 0;
  private nested = new Map<number, Came & { line: InLine }>();
  /** Whether their notes are being read into the record. */
  private reading = false;
  /** The name the facet's component was loaded under when the facet started. */
  private loaded: string | null = null;
  /** After which change of the secrets that it is given it started (`renewed` in framework/engine/src/views.rs). */
  private renewed = 0;
  /** Whose the entity is, and its facet, as long as nothing has gone wrong there: until another episode comes, there is
   *  nothing to ask anybody. */
  private mine: { episode: string; facet: any } | null = null;
  /** The same, while nothing was ever stored in the entity. */
  private unsaved: Owner | null = null;
  /** How long what is kept of it stays, as its owner says. */
  private keeps!: Keeps;
  /** The run after its changes that is owed since this life of the object began, and has not begun. */
  private waits: number | null = null;
  /** This life of the object, and how often the entity was written in it: whoever watches it hears of the writes they
   *  have not seen (watch.ts). */
  private life = crypto.randomUUID().slice(0, 8);
  private writes = 0;

  /** Whoever is about to operate on this entity will find it here, and its component's (ahead.ts). */
  ready(by: By, id: string): Promise<void> {
    const owned = this.handed.then(() => this.own(by, id)).then(() => {});
    this.handed = owned.catch(() => {});
    return owned;
  }

  async invoke(by: By, id: string, method: string, args: unknown[], who?: Who | null): Promise<unknown> {
    return this.unlessCrossed(who, async (one) => (await this.hand(by, id, method, args, who, one)).done);
  }
  /** The same, for a request that reads for a watch: how much of the entity it has seen is said with the answer,
   *  which may be that it was refused. And for one whose node takes copies with the answer (runtime.ts, `gathers`): whether it
   *  put anything into it, and which other records it asked in turn that are to go along. (Where that was there already nothing was
   *  written, but the node may have an older copy, in which it is not.) */
  async watched(by: By, id: string, method: string, args: unknown[], who?: Who | null): Promise<{ seen: Seen; wrote: boolean; asked?: string[]; value?: unknown; failed?: string }> {
    if (who?.watch === ALONG) return gathers(who.replay ?? who.look ?? "", new Set(), async (names) => ({ ...await this.seen(by, id, method, args, who), asked: [...names] }));
    return this.seen(by, id, method, args, who);
  }
  private seen(by: By, id: string, method: string, args: unknown[], who?: Who | null): Promise<{ seen: Seen; wrote: boolean; value?: unknown; failed?: string }> {
    return this.unlessCrossed(who, async (one) => {
      const { done, seen } = await this.hand(by, id, method, args, who, one), wrote = () => !!one.put || this.writes > seen[1];
      try { const value = await done; return { seen, wrote: wrote(), value }; } catch (e) { if (away(e)) throw e; return { seen, wrote: wrote(), failed: (e as Error).message ?? String(e) }; }
    });
  }
  // Two requests may cross: each is in the record that the other one waits for. No host sees that by itself, and
  // nobody is asked about it beforehand, which would keep everybody who does not cross. Whoever has waited for some
  // seconds looks for it: which records are asked, and who gives way, is the core's to say (framework/core/src/circles.rs).

  /** An operation that waits for its turn, until it is the one to give way. Then nothing of it is done. */
  private async unlessCrossed<T>(who: Who | null | undefined, does: (one: Came) => Promise<T>): Promise<T> {
    const n = ++this.came;
    if (!who?.within || !who.around?.length) return does({ n });
    const run = who.replay ?? who.look ?? "", line = { changes: !!who.replay, name: run.slice(run.lastIndexOf(".") + 1), records: [...who.around, who.within] }, one = { n, line }, app = who.within.split("/")[0];
    this.nested.set(n, one);
    let timer: number | null = null;
    const crossed = new Promise<never>((_, refuse) => {
      const looks = async () => {
        // (Where somebody cannot be reached just now, the next look will tell.)
        const way = await this.crossed(one).catch((e: unknown) => { if (!away(e)) says("warn", `whether requests wait for each other could not be seen: ${wrong(e)}`, { app }); return null; });
        if (way) refuse(new Error(`crossed: ${way}`)); else if (this.nested.has(n)) timer = setTimeout(looks, LOOKED_MS);
      };
      timer = setTimeout(looks, LOOKED_MS);
    });
    try { return await Promise.race([does(one), crossed]); } finally { this.nested.delete(n); clearTimeout(timer); }
  }
  /** Whether this one is to give way: how it goes round. It is called off then, unless it has begun meanwhile. */
  private async crossed(one: Came & { line: InLine }): Promise<string | null> {
    const seen: Record<string, InLine[]> = {}, { ENTITY } = this.env;
    if (!(await this.inLine()).includes(one)) return null;
    for (let found; (found = ask({ op: "crossing", me: one.line, seen })).is !== "none"; ) {
      if (found.is === "ring") {
        if (!found.gives || (one.facet && !(await one.facet.off(one.n)))) return null;
        one.off = true;
        says("warn", `requests wait for each other, and one of them is told to ask again: ${found.way}`, { app: one.line.records[0].split("/")[0] });
        return found.way;
      }
      await Promise.all(found.records.map(async (name) => { seen[name] = await ENTITY.get(ENTITY.idFromName(name)).waiting(); }));
    }
    return null;
  }
  private async inLine(): Promise<(Came & { line: InLine })[]> {
    const all = [...this.nested.values()], facet = all.findLast((one) => one.facet)?.facet, line: number[] = facet ? await facet.waiting() : [];
    return all.filter((one) => !one.facet || line.includes(one.n));
  }
  /** Who waits here from within other records, for whoever looks for a ring. */
  async waiting(): Promise<InLine[]> { return (await this.inLine()).map(({ line }) => line); }

  /** Hands an operation to the component. `seen`: what was written before that, it sees. */
  private hand(by: By, id: string, method: string, args: unknown[], who: Who | null | undefined, one: Came): Promise<{ done: Promise<unknown>; seen: Seen }> {
    // These read and change the state as a whole, with nothing else going on.
    const alone = method === "$settle" || method === "$takeBack" || !!(by.merge && by.carried && who?.replay);
    const handing = this.handed.then(async () => {
      // (All: what is over may have begun reading the notes.)
      while (alone && this.going.size) await Promise.all(this.going);
      const facet = await this.own(by, id), seen: Seen = [this.life, this.writes];
      if (one.off) throw new Error("crossed: it was called off");
      one.facet = facet;
      const done = using(this.env, by.episode, () => alone ? this.whole(facet, by, id, method, args, who, one) : this.one(facet, by, id, method, args, who, one));
      const over = done.then(() => {}, () => { this.mine = null; });
      this.going.add(over);
      void over.then(() => this.going.delete(over));
      if (alone) await over;
      return { done, seen };
    });
    this.handed = handing.catch(() => {});
    return handing;
  }

  /** The component that implements this entity, as its owner now. It changes hands only
   *  between operations. */
  private async own(by: By, id: string): Promise<any> {
    const renewed = by.episode.renewed ?? 0;
    if (this.mine?.episode === by.episode.key && this.loaded === loadedAs(this.env, by.episode) && renewed <= this.renewed) return this.mine.facet;
    this.mine = null;
    const facets = (this.ctx as any).facets, declared = by.episode.entities[by.kind];
    // (Where nothing is stored there is no form to be able to read.)
    const had = this.unsaved ? { ...this.unsaved, schema: declared.schema } : this.owner();
    const owned = ask({ op: "own", owner: had, by: {
      episode: by.episode.key, entry: by.episode.entry, seq: by.episode.seq, artifact: `${by.episode.artifact.name}@${by.episode.artifact.version}`, schema: declared.schema, reads: declared.reads, keep: declared.keep, live: by.live, entity: `${by.kind}/${id}`,
    } });
    if (owned.owner) {
      while (this.going.size) await Promise.all(this.going);
      // (Nobody's: but this object may have slept since somebody looked, and that one's component still be there. It would answer for this one.)
      if (owned.superseded || !had) facets.abort("state", new Error(`superseded by ${by.episode.key}`));
      if (this.unsaved || !had) this.unsaved = owned.owner; else this.save(owned.owner);
    }
    this.keeps = owned.keeps;
    // Its component's isolate was unloaded (runtime.ts), or it has another one, as it may take more now, or less: the facet starts again.
    // Whoever was in the middle of something there does, too.
    const loaded = loadedAs(this.env, by.episode);
    if (this.loaded !== null && this.loaded !== loaded) facets.abort("state", new Error("moving: its component was unloaded"));
    this.loaded = loaded;
    // It is given a secret that was changed since: it starts again with that, once it is done with whatever it is in the middle of.
    // (This object may have slept, and does not know then what its component was started with.)
    if (renewed > this.renewed) {
      while (this.going.size) await Promise.all(this.going);
      facets.abort("state", new Error("moving: a secret that it is given was changed"));
      this.renewed = renewed;
    }
    const exports = (this.ctx as any).exports;
    const facet = facets.get("state", async () => ({ class: workerFor(this.env, by.episode).getDurableObjectClass("Entity", { props: { ...await propsOf(this.env, by.app, by.episode), SAID: owned.keeps.said, NOTED: owned.keeps.noted, AFTER: !!declared.after, CTX: exports.ComponentContext({ props: { app: by.app, episode: by.episode.key } }) } }) }));
    this.mine = { episode: by.episode.key, facet };
    return facet;
  }

  /** Whose it is, on disk before anything that is stored in it from now on. Nobody has to wait for that. */
  private save(owner: Owner): void {
    this.unsaved = null;
    void this.ctx.storage.put("owner", owner, { allowUnconfirmed: true });
  }
  /** Its owner is about to store something: from then on the entity is in that one's form. Until then it was only looked at. */
  private stores(by: By): void {
    const owner = this.unsaved ?? this.owner(), { schema } = by.episode.entities[by.kind];
    if (owner && (this.unsaved || owner.schema !== schema)) this.save({ ...owner, schema });
  }
  /** Before something is stored: whose it is, when it is to be looked after, and what is to be run after it. Whether any of
   *  that is new: then it is on disk only once somebody waited for it, whatever was stored since. */
  private async before(by: By, id: string, { found: { any, said }, wrote }: Held, who: Who | null | undefined): Promise<boolean> {
    this.stores(by);
    const { storage } = this.ctx, { scope } = by.episode, { kind } = by, now = Date.now(), at = any ? this.keeps.ends && now + this.keeps.ends : said ? said + this.keeps.said : now;
    const had = this.owed(), owes = wrote ? ask({ op: "changed", owed: had, begun: had?.n !== this.waits, run: who?.replay ?? null, followed: who?.followed ?? [], record: `${by.app}/${scope}/${kind}/${id}`, now }) : null;
    if (at === null && !owes) return false;
    if (!this.named()) void storage.put("named", { app: by.app, scope, kind, id } satisfies Named, { allowUnconfirmed: true });
    const set = had ? had.over : await storage.getAlarm(), over = at === null || (set !== null && set <= at) ? set : at;
    if (!owes && over === set) return false;
    if (owes && had?.at == null) this.waits = owes.n;
    await this.wakes(over, owes ?? had);
    return true;
  }
  /** What is owed of runs after its changes. Null: there was never any. */
  private owed(): Owed | null {
    return ((this.ctx.storage as any).kv.get("owed") as Owed | undefined) ?? null;
  }
  /** It wakes for whichever comes first: to be looked after (`over`), or for a run that is owed. */
  private async wakes(over: number | null, owed: Owed | null): Promise<void> {
    const { storage } = this.ctx, at = Math.min(over ?? Infinity, owed?.at ?? Infinity), later = { allowUnconfirmed: true };
    if (owed) void storage.put("owed", { ...owed, over } satisfies Owed, later);
    await (at === Infinity ? storage.deleteAlarm(later) : storage.setAlarm(at, later));
  }
  /** The component's side has done an operation, and waits for this host before it stores that. Should this process end
   *  meanwhile, a change is run again, and finds out that this was not done. To anything else nobody comes back. */
  private async stored(by: By, id: string, held: Held, who: Who | null | undefined): Promise<Said> {
    const { storage } = this.ctx, again = !!who?.replay;
    try {
      const anew = await this.before(by, id, held, who);
      if (anew && !again) await storage.sync();
      const said = await held.store();
      if (anew && again) await storage.sync();
      return said;
    } catch (e) {
      // It may be waiting still.
      (this.ctx as any).facets.abort("state", e);
      throw e;
    } finally { (held as any)[(Symbol as any).dispose]?.(); }
  }

  /** It is time for what is to be run after its changes, or to see whether the entity's is over. */
  async alarm(): Promise<void> {
    const named = this.named();
    try {
      if (named && this.owed()?.at != null && await this.runs(named)) return;
      if (named) await published(this.env, named.app);
      const looked = this.handed.then(async () => {
        while (this.going.size) await Promise.all(this.going);
        await this.over(named);
      });
      this.handed = looked.catch(() => {});
      await looked;
    } catch (e) {
      says("warn", `whether its time is over could not be seen: ${wrong(e)}`, named ? { app: named.app, record: `${named.scope}/${named.kind}/${named.id}` } : { record: String(this.ctx.id) });
      await this.wakes(Date.now() + LATER_MS, this.owed());
    }
  }
  /** The run that is owed after its changes, if it is time for that. Operations go on meanwhile: it asks for some of them.
   *  Whether there is nothing else to be done now. */
  private async runs({ app, scope, kind, id }: Named): Promise<boolean> {
    const { at, n } = this.owed()!;
    if (at! <= Date.now()) {
      this.waits = null;
      // Were its number forgotten with this process, another would begin beside it.
      await this.ctx.storage.sync();
      const how: Ran = await (this.ctx as any).exports.Finisher({ props: {} }).after(app, scope, kind, id, n).catch((e: unknown) => {
        if (!away(e)) says("error", `what is run after a change could not be: ${wrong(e)}`, { app, scope, after: `${kind}/${id}` });
        return { is: "unknown" };
      });
      await this.ran(n, how);
    }
    // (Also where this was woken a moment too soon.)
    const owed = this.owed()!;
    await this.wakes(owed.over, owed);
    return owed.over === null || owed.over > Date.now();
  }
  /** That came of the nth. What was changed meanwhile was noted meanwhile. */
  async ran(n: number, how: Ran, followed = false): Promise<void> {
    const was = this.owed();
    if (was?.n !== n) return;
    const owed = ask({ op: "ran", owed: was, how, followed, now: Date.now() });
    if (owed.n !== n) this.waits = owed.n;
    await this.wakes(owed.over, owed);
  }
  /** A node that was cut off made a run after a change here, and brings it in the request `by`. Which one it is, if it is
   *  owed: whoever asked makes it now, and says here what came of it (`ran`). Should they not, this host goes on with it. */
  async brings(by: string): Promise<number | "later" | "no"> {
    const owed = this.owed(), said = ask({ op: "brings", owed, by, begun: owed?.n !== this.waits, now: Date.now() });
    if (said.is !== "run") return said.is;
    this.waits = null;
    await this.wakes(said.owed.over, said.owed);
    await this.ctx.storage.sync(); // (as in `runs`)
    return said.owed.n;
  }
  /** Nothing else is going on, and nothing begins until this is over. */
  private async over(named: Named | null): Promise<void> {
    const { storage, facets, exports } = this.ctx as any, why = new Error("its host looks after it");
    this.mine = this.loaded = null;
    if (!this.owner()) { // it is gone, and nobody has used it since
      facets.delete("state");
      return storage.deleteAll();
    }
    if (!named) return;
    // Its component is not asked, and may be here no more.
    facets.abort("state", why);
    const left = facets.get("state", async () => ({ class: exports.Remains }));
    try {
      const { app, scope, kind, id } = named, now = Date.now(), found = (await left.found()) as Found, fate = ask({ op: "fate", app, scope, kind, found, now });
      let owed = this.owed();
      if (fate.is === "stays") return owed ? await this.wakes(null, owed) : undefined;
      // That its time is over changes it too. What is to be run after that is noted first, as always.
      const ends = found.any && fate.is !== "until", follows = ends && ask({ op: "after", app, scope, kind, id, n: 0 }).is === "run";
      if (follows) {
        owed = ask({ op: "changed", owed, begun: owed?.n !== this.waits, run: null, followed: [], record: `${app}/${scope}/${kind}/${id}`, now }) ?? owed;
        await this.wakes(now, owed);
        await storage.sync();
      }
      if (fate.is === "goes" && owed?.at != null) {
        // What is owed would be forgotten with the rest.
        if (ends) await left.end();
        await this.wakes(now + LATER_MS, owed);
      } else if (fate.is === "goes") {
        facets.delete("state");
        const gone = storage.deleteAll();
        await storage.setAlarm(now + ONCE_MORE_MS); // (both or neither)
        await gone;
      } else {
        if (fate.is === "ends") await left.end();
        // It was written before its kind had an end, and its time begins now.
        else if (found.any && found.changed === null) await left.changed(now);
        await this.wakes(fate.at, owed);
      }
      if (fate.is !== "until" && found.any) this.tell(named);
    } finally { facets.abort("state", why); }
  }

  /** Whoever is watching this entity hears that it was written. An operation that failed may
   *  have written before it did, so they hear of that too. */
  private tell({ app, scope, kind, id }: Named): void {
    this.ctx.waitUntil(wrote(this.env, app, `${app}/${scope}/${kind}/${id}`, [this.life, ++this.writes]));
  }
  /** The record with everything noted since read into it, as this host's writes. To be kept:
   *  `upto`, and what each request counted. */
  private async record(facet: any, by: By, request: string | null): Promise<{ had: Recorded; doc: Doc; upto: number; counted: Counted[] }> {
    const had = (await facet.invoke(by.kind, "", "$record", [request], null)).value as Recorded, policies = by.merge ?? {}, counted: Counted[] = [];
    const begun = ask({ op: "join", mine: had.doc, theirs: null, me: ME }), state = new Map(begun.state.map(({ key, value }) => [key, value] as [string, Stored["value"]]));
    const absorb = (doc: Doc, now: number): Doc => ask({ op: "absorb", doc, policies, state: [...state].map(([key, value]) => ({ key, value })), me: ME, now });
    let doc = begun.doc;
    for (const { request, keys, at } of had.noted) {
      for (const one of keys) "value" in one ? state.set(one.key, one.value as Stored["value"]) : state.delete(one.key);
      const after = absorb(doc, at), wrote = request ? ask({ op: "wrote", before: doc, after, me: ME }) : {};
      if (Object.keys(wrote).length) counted.push({ request: request!, wrote, at });
      doc = after;
    }
    // Written while the kind was not settled by merge: nobody noted it.
    state.clear();
    for (const { key, value } of had.state) state.set(key, value);
    return { had, doc: absorb(doc, Date.now()), upto: had.noted.at(-1)?.n ?? 0, counted };
  }
  private async read(facet: any, by: By): Promise<void> {
    await this.keep(facet, by, await this.record(facet, by, null));
  }
  private async keep(facet: any, by: By, { doc, upto, counted, state, there }: { doc: Doc; upto: number; counted: Counted[]; state?: Stored[] | null; there?: string }): Promise<void> {
    if (this.unsaved) this.save(this.unsaved);
    await facet.invoke(by.kind, "", "$keep", [{ doc, upto, counted, state, there }], null);
  }

  private async one(facet: any, by: By, id: string, method: string, args: unknown[], who: Who | null | undefined, came: Came, own = false): Promise<unknown> {
    const named = { app: by.app, scope: by.episode.scope, kind: by.kind, id };
    let said: Said;
    try {
      const did = (await facet.invoke(by.kind, id, method, args, who ?? null, by.merge ? { own } : null, came.n)) as Said | Held;
      said = "store" in did ? await this.stored(by, id, did, who) : did;
    } catch (e) { // the component's side itself broke: how far it got is not known
      this.tell(named);
      throw e;
    }
    // This run of the request was left behind: an enrolled node did it meanwhile.
    if (said.there) return this.carried(facet, by, id, method, args, who, came);
    came.put = said.put;
    if (said.wrote) this.tell(named);
    if ((said.noted ?? 0) >= MANY && !this.reading) {
      // Nobody's answer waits for this, and operations go on; only what changes the record does.
      this.reading = true;
      const read = using(this.env, by.episode, () => this.read(facet, by)).catch(() => { this.mine = null; }).finally(() => { this.reading = false; this.going.delete(read); });
      this.going.add(read);
      this.ctx.waitUntil(read);
    }
    if (said.failed !== undefined) throw new Error(said.failed);
    return said.value;
  }

  /** The request ran at an enrolled node already, and that node's copy of this entity carries
   *  what it did here. What the entity answered there is the answer; nothing is done twice.
   *  Where this run asks something that one did not, it is done here, as this host's own. */
  private async carried(facet: any, by: By, id: string, method: string, args: unknown[], who: Who | null | undefined, came: Came): Promise<unknown> {
    const kept = (await changesOf(this.env, by.app, who!.replay!).next(who!.replay!, "merged", `${by.app}/${by.episode.scope}/${by.kind}/${id}#${method}`)) as { ok?: unknown; error?: string } | null;
    if (!kept) return this.one(facet, by, id, method, args, who, came, true);
    if (typeof kept.error === "string") throw new Error(kept.error);
    return kept.ok ?? null;
  }

  /** What is done to the state as a whole. */
  private async whole(facet: any, by: By, id: string, method: string, args: unknown[], who: Who | null | undefined, came: Came): Promise<unknown> {
    const named = { app: by.app, scope: by.episode.scope, kind: by.kind, id };
    // A copy of this entity that a node wrote, to be merged into this one; or no copy, only
    // the question of what this one holds.
    if (method === "$settle") {
      const theirs = args[0] as Theirs | null, form = theirs?.schema ?? null, { schema, reads } = by.episode.entities[by.kind];
      // (Whoever released a version by force that cannot read it left it where it is, until there is one that can.)
      if (form !== null && !ask({ op: "canRead", schema, reads, form })) throw new Error(`a node has ${by.kind}/${id} at schema ${form}, which ${by.episode.artifact.name}@${by.episode.artifact.version} cannot read`);
      const { had, doc, upto, counted } = await this.record(facet, by, null);
      const joined = ask({ op: "join", mine: doc, theirs: theirs?.doc ?? null, me: ME }), owner = this.unsaved ?? this.owner();
      // It is in the newest form that anything in it came in.
      if (joined.changed && owner && form !== null && (this.unsaved || form > owner.schema)) this.save({ ...owner, schema: form });
      if (upto || JSON.stringify(joined.doc) !== JSON.stringify(had.doc)) await this.keep(facet, by, { doc: joined.doc, upto, counted, state: joined.changed ? joined.state : null });
      if (joined.changed) this.tell(named);
      return { state: joined.state, doc: joined.doc };
    }
    // A request that was counted here, or may still be, was counted at an enrolled node as well,
    // and that one's count stands: it is what somebody was told of.
    if (method === "$takeBack") {
      const request = args[0] as string, { had, doc, upto, counted } = await this.record(facet, by, request);
      const mine = [...had.counted, ...counted.filter((c) => c.request === request).map((c) => c.wrote)];
      const back = mine.reduce<{ doc: Doc; state: Stored[] | null }>((now, wrote) => ask({ op: "takeBack", doc: now.doc, wrote, me: ME }), { doc, state: null });
      await this.keep(facet, by, { doc: back.doc, upto, counted: counted.filter((c) => c.request !== request), state: back.state, there: request });
      if (mine.length) this.tell(named);
      return mine.length > 0;
    }
    return this.carried(facet, by, id, method, args, who, came);
  }

  /** A copy of this entity for a node, asked for in one go. One that is settled by merge is
   *  merged with the node's own (`theirs`) and given with its record. None: there is nothing of it
   *  here. `owed`: when something is to be run after its last change. `at`: how much was written before it was made, for whoever
   *  has two of them that crossed on the way (framework/core/src/nodes.rs, `newer`). Merged, it does not matter which comes first. */
  async copy(by: By, id: string, theirs: Theirs | null): Promise<{ schema: number | null; state: Stored[]; doc?: Doc; owed?: number | null; at?: Seen } | null> {
    const owner = this.owner();
    if (!owner && !theirs) return null;
    if (!by.merge) {
      const { done, seen } = await this.hand(by, id, "$dump", [], null, { n: ++this.came }), state = (await done) as Stored[];
      return { schema: owner?.schema ?? null, state, owed: this.owed()?.at, at: seen };
    }
    const { state, doc } = (await this.invoke(by, id, "$settle", [theirs])) as { state: Stored[]; doc: Doc };
    return { schema: this.owner()?.schema ?? null, state, doc };
  }

  /** Who last took ownership of this entity, for operators and tests. None: nothing is stored in it. */
  owner(): Owner | null {
    return ((this.ctx.storage as any).kv.get("owner") as Owner | undefined) ?? null;
  }
  private named(): Named | null {
    return ((this.ctx.storage as any).kv.get("named") as Named | undefined) ?? null;
  }
}

/** What an entity's component stored, and what was kept beside that (shim.js.txt), without the component. */
export class Remains extends DurableObject<Env> {
  private rows(table: string, what: string): any[] {
    const { sql } = this.ctx.storage as any;
    return sql.exec("SELECT 1 FROM sqlite_master WHERE name = ?", table).toArray().length ? sql.exec(`SELECT ${what} FROM ${table}`).toArray() : [];
  }
  found(): Found {
    return {
      any: !(this.ctx.storage as any).kv.list({ limit: 1 })[Symbol.iterator]().next().done,
      record: this.rows("record", "1").length > 0,
      changed: this.rows("changed", "at")[0]?.at ?? null,
      said: this.rows("did", "max(at) AS at")[0]?.at ?? null,
    };
  }
  changed(now: number): void {
    const { sql } = this.ctx.storage as any;
    sql.exec("CREATE TABLE IF NOT EXISTS changed (one INTEGER PRIMARY KEY, at INTEGER)");
    sql.exec("INSERT OR REPLACE INTO changed (one, at) VALUES (1, ?)", now);
  }
  /** Deletes everything its component stored, and what was kept for it beside that but for what its operations said. */
  end(): void {
    const { kv, sql } = this.ctx.storage as any;
    this.ctx.storage.transactionSync(() => {
      for (const [key] of [...kv.list()]) kv.delete(key);
      for (const table of ["changed", "record", "noted", "counted", "there"]) sql.exec(`DROP TABLE IF EXISTS ${table}`);
    });
  }
}
