// The composition supervisor: one Durable Object per application.
//
// It holds the engine's state, persists it after every step, drives the reconciliation loop,
// runs component activations, and publishes a new composition snapshot whenever the system
// settles. Every decision is the engine's (framework/engine/, Rust); this object is what the engine
// cannot be: durable, asynchronous, and able to call components. It is on the control path
// only: business requests read the published snapshot, which it promises to leave as it is for up to a second
// (promised.ts), and then talk to components directly through the context.
//
// Crash safety: a change is persisted before it is begun, its steps are while it goes on, and an
// alarm is armed until it is done. If the supervisor dies in the middle, it is reconstructed from
// storage, any activation that was in flight is routed out through unloading (withdrawing exactly
// what that episode had registered), and the loop resumes. Nobody waits for a step to be confirmed:
// activation is structural only, so whatever a component did after the last step that was kept is
// gone with this object (ADR 95). Before anybody is told of a change, all of it is confirmed.
import { DurableObject, RpcTarget } from "cloudflare:workers";
import { Engine, Refusal } from "./engine.ts";
import type { Activation as ToActivate, Audience, EntrySpec, EpisodeView, Follows, JsonValue, Manifest, Outcome, Request, Results, ScopeSpec, VariantSpec } from "./engine.ts";
import { Book } from "./asked.ts";
import type { Asked, Asking } from "./asked.ts";
import { ask } from "./core.ts";
import type { SteerAsked, Steerer } from "./core.gen.ts";
import { away, words } from "./again.ts";
import { says } from "./logs.ts";
import { allRuns, allWatches, clockOf, componentOf, fingerprint, FINISHING_MS, registry } from "./runtime.ts";
import type { Env, Published } from "./runtime.ts";
import type { Registry } from "./registry.ts";
import { Promises, SHORTEST_MS } from "./promised.ts";
import { several } from "./several.ts";

const ALARM_MS = 1500;
/** How long one try of an activation may take. What a component computes is limited by its steps, and all it
 *  can wait for is the host: one that takes longer waits for a machine that is busy, or for one that is gone. */
const ACTIVATION_TIMEOUT_MS = 10_000;
/** How long an activation is tried again that could not reach what it needs, or was not done in time. */
const PATIENCE_MS = 30_000;
const AGAIN_MS = 500;
/** How many components of an application activate at once. */
const AT_ONCE = 16;
/** The steps of a change that is under way are written down together, this often. */
const TOGETHER_MS = 50;

/** What a component is handed while it activates: the two structural effects it may perform. */
class Activation extends RpcTarget {
  #on: { register(r: any): Promise<null>; install(r: any): Promise<null> };
  constructor(on: { register(r: any): Promise<null>; install(r: any): Promise<null> }) { super(); this.#on = on; }
  register(request: any) { return this.#on.register(request); }
  install(request: any) { return this.#on.install(request); }
}

type Reply<T> = { ok: T } | { error: { code: string; message: string; detail: unknown } };
type VariantInput = { artifact: string; config?: unknown; audience?: unknown };
type EntryInput = string | { artifact: string; config?: unknown; audience?: unknown; variants?: Record<string, VariantInput>; when?: unknown; embed?: unknown; limits?: unknown; web?: unknown };
/** What an entry of a composition may say. Anything else is a word nobody reads, and may have been
 *  meant to keep someone out. */
const SAID = ["artifact", "config", "audience", "variants", "when", "embed", "limits", "web"];
const names = (said: unknown): said is string[] => Array.isArray(said) && said.length > 0 && said.every((name) => typeof name === "string" && name !== "");
const REFERENCE = /^([^@]+)@(\d+\.\d+\.\d+)$/;
/** All that an entry names as "name@1.0.0". */
const namedBy = (input: EntryInput | null | undefined): unknown[] =>
  typeof input === "string" ? [input] : [input?.artifact, input?.web, ...Object.values(input?.variants ?? {}).map((variant) => variant?.artifact)];
type Artifact = NonNullable<ReturnType<Registry["describe"]>>;
/** What a reference names. It throws a refusal where that is nothing this application may run. */
type Finds = (ref: unknown) => Artifact;
interface Fault { on: string; entry?: string; after?: number }
/** A line of the journal: something the engine did, or something this supervisor did around it. */
interface Entry { type: string; fiber?: string | null; entry?: string | null; episode?: number | null; detail?: unknown }
interface Line { at: number; type: string; fiber: string | null; detail: string | null }

/** A component that was asked the same and told the same, and did not do the same: which build of it, and what of it was
 *  asked. Some thread found out (remembered.ts). */
interface Unlike { build: string; artifact: string; component: string; asked: string; how: string }

/** What was published before, and until when changes go by it that began then. Only what was another way in it than in what took its place: the
 *  rest is there already, in what is published now, and a release writes no whole composition more for it. */
interface Before { was: Was; until: number }
/** Of each part of a composition what is to be put back, and what was not there. */
type Was = Record<string, { back: Record<string, unknown>; not: string[] }>;
const wasIn = (old: Published, now: Published): Was => Object.fromEntries(Object.keys(old).filter((part) => part !== "generation").map((part) => {
  const [had, has] = [old, now].map((one) => (one as any)[part] ?? {}) as [Record<string, unknown>, Record<string, unknown>];
  return [part, { back: Object.fromEntries(Object.entries(had).filter(([key, it]) => JSON.stringify(it) !== JSON.stringify(has[key]))), not: Object.keys(has).filter((key) => !(key in had)) }];
}));
const putBack = (now: Published, was: Was): Published => ({ ...now, generation: now.generation - 1, ...Object.fromEntries(Object.entries(was).map(([part, { back, not }]) => {
  const all = { ...(now as any)[part], ...back };
  for (const key of not) delete all[key];
  return [part, all];
})) });
/** How long a departed episode's in-flight work may still reach its capabilities. */
const GRACE_MS = 10_000;
/** How long what another application asked is known by its name: as long as it may ask again. */
const ONCE_KEPT_MS = 30 * 24 * 3_600_000;
/** A try of an activation that was not done in time. */
class Late extends Error {}
/** What the engine or the core refused, as an answer. Anything else went wrong. */
const refusal = (e: unknown): { error: { code: string; message: string; detail: unknown } } => {
  const { code, message, detail = null } = e as Refusal;
  if (typeof code !== "string") throw e;
  return { error: { code, message, detail } };
};

/** An audience as someone wrote it, checked into the shape the engine takes. */
function audience(input: unknown): Audience {
  const a = (input ?? {}) as { percent?: unknown; subjects?: unknown };
  const percent = a.percent ?? 0, subjects = a.subjects ?? [];
  if (typeof input !== "object" || !Number.isInteger(percent) || (percent as number) < 0 || !Array.isArray(subjects) || subjects.some((s) => typeof s !== "string")) {
    throw new Refusal("BAD_AUDIENCE", 'an audience is { "percent": 0 to 100, "subjects": ["..."] }, either part optional');
  }
  return { percent: percent as number, subjects: subjects as string[] };
}

export class Supervisor extends DurableObject<Env> {
  /** The engine, and with it this application's state: only the engine reads or changes that. */
  private held: Engine;
  /** The lines that are not in the journal yet. Those of steps are kept beside the state until then. */
  private lines: Line[];
  private writing: ReturnType<typeof setTimeout> | null = null;
  private published: Published;
  /** Until when others go by what is published. */
  private promises: Promises;
  /** Whether whoever is watching was told what is published, since this object is here. */
  private told = false;
  private app: string;
  private fault: Fault | null;
  private chain: Promise<void> = Promise.resolve();
  /** Set when an injected fault has matched; the next crash point takes the supervisor down. */
  private crashing: string | null = null;
  private book: Book;

  constructor(ctx: DurableObjectState, env: Env) {
    super(ctx, env);
    ctx.storage.sql.exec("CREATE TABLE IF NOT EXISTS journal (n INTEGER PRIMARY KEY AUTOINCREMENT, at INTEGER, type TEXT, fiber TEXT, detail TEXT)");
    ctx.storage.sql.exec("CREATE TABLE IF NOT EXISTS steered (id TEXT PRIMARY KEY, at INTEGER, asked TEXT, did TEXT)");
    this.book = new Book(ctx.storage.sql);
    const kv = (ctx.storage as any).kv;
    this.held = new Engine(kv.get("state"));
    this.published = kv.get("published") ?? { generation: 0, episodes: {}, routes: {}, tables: {}, splits: {}, grace: {} };
    this.app = kv.get("app") ?? "";
    // (Whoever writes an application wants to see each change at once: `appd dev`.)
    this.promises = new Promises(`composition:${ctx.id}`, this.published.generation ? Date.now() : null, env.DEV_BUILDS === "1" ? SHORTEST_MS : undefined);
    this.fault = kv.get("fault") ?? null;
    this.lines = kv.get("lines") ?? [];
    // Whatever was activating when this object last stopped is not activating now.
    this.save(this.engine({ op: "recover" }));
  }

  /** Ask the engine something about, or to do something to, this application's state. */
  private engine<R extends Request>(request: R): Results[R["op"]] {
    try {
      return this.held.ask(request);
    } catch (e) {
      // It stopped in the middle of something: this object goes on from what is kept, as after a crash.
      if (!(e instanceof Refusal)) (this.ctx as any).abort(`the engine stopped: ${(e as Error).message}`);
      throw e;
    }
  }

  // ------------------------------------------------------------------ data path

  /** What was published then, for a change that began by it, and for how long it goes by that still. Null: it goes by what is
   *  published now. */
  before(generation: number): { old: Published; holds: number } | null {
    let old = this.published, holds = 0;
    while (old.generation > generation) {
      const last = (this.ctx.storage as any).kv.get(`before:${old.generation - 1}`) as Before | undefined;
      if (!last) return null;
      old = putBack(old, last.was); holds = last.until - Date.now();
    }
    return holds > 0 ? { old, holds } : null;
  }

  /** The published composition, or null if the caller already has this generation; and for how long it stays so,
   *  if whoever asks would go by it for `long`. `unlike`: the builds of components whose answers nobody is to say again. */
  async snapshot(known: number, long: number): Promise<{ published: Published | null; holds: number; unlike: string[] }> {
    const holds = await this.promises.give(long);
    if (!this.told) this.tell();
    return { published: known === this.published.generation ? null : this.published, holds, unlike: Object.keys(this.unlikes()) };
  }

  /** One such was found. It is kept for as long as it runs here, for its team to see, and for every thread, which hears of
   *  it the next time it asks for the composition. */
  unlike(found: Unlike): void {
    const all = this.unlikes(), runs = new Set(Object.values({ ...this.published.episodes, ...this.published.grace }).map((ep) => ep.artifact.digest));
    if (all[found.build]) return;
    const { build, ...said } = found;
    (this.ctx.storage as any).kv.put("unlike", { ...Object.fromEntries(Object.entries(all).filter(([one]) => runs.has(one))), [build]: { ...said, at: Date.now() } });
    this.save([{ type: "unlike", entry: found.component, detail: said }]);
    says("warn", `it was asked the same and told the same (${found.asked}), and ${found.how} than the last time: from now on it always runs`, { app: this.app, component: found.component, artifact: found.artifact });
  }
  private unlikes(): Record<string, Omit<Unlike, "build"> & { at: number }> { return (this.ctx.storage as any).kv.get("unlike") ?? {}; }

  async hold(entry: string, id: string): Promise<null> {
    this.engine({ op: "hold", entry, id });
    this.save([{ type: "hold", entry, detail: id }]);
    return null;
  }

  async release(entry: string, id: string): Promise<null> {
    this.engine({ op: "release", entry, id });
    this.save([{ type: "release", entry, detail: id }]);
    await this.settle();
    return null;
  }

  // ------------------------------------------------------------------ management

  private async current(app: string): Promise<void> {
    this.name(app);
    if (this.engine({ op: "next" })) await this.settle();
  }

  async status(app: string) {
    await this.current(app);
    this.save([]);
    const journal = this.ctx.storage.sql.exec("SELECT n, type, fiber, detail FROM journal ORDER BY n DESC LIMIT 200").toArray().reverse()
      .map((r) => ({ n: r.n, type: r.type, fiber: r.fiber, detail: r.detail ? JSON.parse(r.detail as string) : null }));
    const runs = new Set(Object.values(this.published.episodes).map((ep) => ep.artifact.digest));
    const alwaysRuns = Object.entries(this.unlikes()).filter(([build]) => runs.has(build)).map(([, { component, artifact, asked, how, at }]) => ({ component, artifact, asked, why: `it was asked the same and told the same, and ${how}: it goes by something it keeps from one request to the next`, since: new Date(at).toISOString() }));
    return { app, generation: this.published.generation, ...(this.engine({ op: "status" }) as Record<string, JsonValue>), ...(alwaysRuns.length ? { alwaysRuns } : {}), journal };
  }

  /** The history-free structure, and a fingerprint of it. */
  async structure(app: string) {
    await this.current(app);
    const { canonical, ...view } = this.engine({ op: "structure" });
    return { app, generation: this.published.generation, ...view, fingerprint: await fingerprint(canonical) };
  }

  /** What it is to be made of, as somebody writes it and can apply it again (`apply`), and a fingerprint of that. */
  async composition(app: string) {
    await this.current(app);
    const { composition, canonical } = this.engine({ op: "composition", of: null });
    return { app, generation: this.published.generation, composition: composition as { scopes: Record<string, JsonValue>; follows?: JsonValue }, fingerprint: await fingerprint(canonical) };
  }

  /** How the components are connected: who uses, extends, owns and serves what, and what waits. */
  async wiring(app: string) {
    await this.current(app);
    return { app, generation: this.published.generation, ...this.engine({ op: "wiring" }) };
  }

  /** Where this application's structure differs from another's. */
  async compare(app: string, other: JsonValue): Promise<string[]> {
    await this.current(app);
    return this.engine({ op: "compare", other }).differences;
  }

  /** One component as an operator sees it: is it running, on what, and what does it own. */
  async component(app: string, scope: string, name: string) {
    await this.current(app);
    return this.engine({ op: "component", entry: `${scope}/${name}` });
  }

  /** app.reconcile(desired): replace the whole composition. `was`: only if it is still the one with this fingerprint, or is this one already. */
  apply(app: string, doc: { scopes: Record<string, { extends?: string; abstract?: boolean; imports?: Record<string, string[]>; components?: Record<string, EntryInput> }>; follows?: unknown }, force: boolean, stop: string[] = [], was?: string) {
    return this.change(app, "apply", async () => {
      const said = doc?.follows as Follows | null | undefined;
      if (said && !(typeof said === "object" && Object.entries(said).every(([of, n]) => (of === "each" || of === "all") && Number.isInteger(n) && n > 0 && n < 2 ** 32))) throw new Refusal("BAD_LIMITS", 'how many answers that go on may be open is "follows": { "each": <for each who asks>, "all": <in all> }, or one of the two');
      const scopes: Record<string, ScopeSpec> = {}, named = await this.named(Object.values(doc?.scopes ?? {}).flatMap((s) => Object.values(s.components ?? {})));
      for (const [scope, s] of Object.entries(doc?.scopes ?? {})) {
        const components: Record<string, EntrySpec> = {};
        for (const [name, input] of Object.entries(s.components ?? {})) components[name] = this.specOf(input, named);
        scopes[scope] = { components, ...(s.extends ? { extends: s.extends } : {}), ...(s.abstract ? { abstract: true } : {}), ...(s.imports ? { imports: s.imports } : {}) };
      }
      const desired = { scopes, ...(said && { follows: said }) }, now = () => this.engine({ op: "composition", of: null }).canonical;
      if (was !== undefined) {
        const had = now(), same = await fingerprint(had) === was || had === this.engine({ op: "composition", of: desired }).canonical;
        // (Somebody may have changed it in between.)
        if (!same || now() !== had) throw new Refusal("CHANGED", `"${app}" was changed since: it is no longer what this change was made to`);
      }
      return this.engine({ op: "setDesired", desired, force, stop });
    });
  }

  scope(app: string, scope: string, def: { extends?: string; abstract?: boolean; imports?: Record<string, string[]> }, force: boolean, stop: string[] = []) {
    return this.change(app, "scope", async () => this.engine({ op: "defineScope", scope, def: def ?? {}, force, stop }));
  }

  // `team`: the key of the team that asks for a change, where it is no operator (framework/core/src/manage.rs). `force`: it is
  // to be made though a version cannot read all that may be stored. `stop`: the components that may stop by it.

  /** app.install("name@version"). */
  install(app: string, scope: string, name: string, input: EntryInput, force: boolean, team?: string, stop: string[] = []) {
    return this.change(app, "install", async () => { const spec = await this.resolve(input); return this.edited(team, scope, name, () => this.engine({ op: "install", scope, name, spec, force, stop })); });
  }

  /** app.replace("name", "version"). `given`: what `input` says; the rest stays. Null: it says all of it. */
  replace(app: string, scope: string, name: string, input: Exclude<EntryInput, string>, given: string[] | null, force: boolean, team?: string, stop: string[] = []) {
    return this.change(app, "replace", async () => {
      // The version stays where only something else of it is said.
      const running = given && !given.includes("artifact") ? this.engine({ op: "said", scope, name })?.artifact : null;
      const spec = await this.resolve(running ? { ...input, artifact: `${running.name}@${running.version}` } : input);
      return this.edited(team, scope, name, () => this.engine({ op: "replace", scope, name, spec, given, force, stop }));
    });
  }

  /** app.remove("name"). */
  remove(app: string, scope: string, name: string, force: boolean, team?: string) {
    return this.change(app, "remove", async () => this.edited(team, scope, name, () => this.engine({ op: "remove", scope, name, force })));
  }

  /** Run a variant of a component beside it, for an audience; or change the one of that name. */
  variant(app: string, scope: string, name: string, variant: string, input: VariantInput, force: boolean, team?: string, stop: string[] = []) {
    return this.change(app, "variant", async () => { const named = await this.named([{ artifact: input?.artifact }]), spec = this.variantOf(variant, input, named, this.engine({ op: "said", scope, name })?.embed); return this.edited(team, scope, name, () => this.engine({ op: "setVariant", scope, name, variant, spec, force, stop })); });
  }

  /** Take a variant away: everyone is back on the component itself. */
  unvariant(app: string, scope: string, name: string, variant: string, team?: string) {
    return this.change(app, "unvariant", async () => this.edited(team, scope, name, () => this.engine({ op: "removeVariant", scope, name, variant })));
  }

  /** Make a variant the component. */
  promote(app: string, scope: string, name: string, variant: string, team?: string, stop: string[] = []) {
    return this.change(app, "promote", async () => this.edited(team, scope, name, () => this.engine({ op: "promote", scope, name, variant, stop })));
  }

  retry(app: string, scope: string, name: string, team?: string) {
    return this.change(app, "retry", async () => {
      // Nothing of it changes, so it is asked whether it could take it away.
      const said = team && this.engine({ op: "said", scope, name });
      const why = said && ask({ op: "notTheirs", key: team, was: said as any, will: null, signers: await registry(this.env).signers([said.artifact.digest]) });
      if (why) throw new Refusal("FORBIDDEN", why);
      return this.engine({ op: "retry", entry: `${scope}/${name}` });
    });
  }

  /** What was asked of this application at the management API (asked.ts). */
  asked(a: Asking): number | null { return this.book.begin(a); }
  ended(n: number, status: number, code: string | null): void { this.book.end(n, status, code); }
  whoAsked(app: string): Asked[] { this.name(app); return this.book.lines(); }

  /** Secrets were changed that components here are given, each by the change with this number (registry.ts): what is given one of them is published
   *  anew, with that number. Whoever waits for this knows that nobody goes by the one before any more. */
  async renews(app: string, turns: Record<string, number>): Promise<void> {
    this.name(app);
    const kv = (this.ctx.storage as any).kv, had = this.turns();
    kv.put("renewed", { ...had, ...Object.fromEntries(Object.entries(turns).map(([name, turn]) => [name, Math.max(turn, had[name] ?? 0)])) });
    await this.settle();
  }
  private turns(): Record<string, number> { return (this.ctx.storage as any).kv.get("renewed") ?? {}; }
  /** These components as they are published: each says which change of a secret that it is given was the last. */
  private renewed(episodes: Record<string, EpisodeView>): Record<string, EpisodeView> {
    const turns = this.turns();
    if (!Object.keys(turns).length) return episodes;
    const last = ask({ op: "renewed", configs: Object.fromEntries(Object.entries(episodes).map(([key, { config }]) => [key, config as any])), turns });
    return Object.fromEntries(Object.entries(episodes).map(([key, ep]) => [key, key in last ? { ...ep, renewed: last[key] } : ep]));
  }

  // ------------------------------------------------------------------ steered by others

  /** Whom the operator let in to look at this application's releases and steer them, by name. */
  steerers(app: string): Record<string, Steerer> { this.name(app); return (this.ctx.storage as any).kv.get("steerers") ?? {}; }
  /** Let one in, change what they may do, or (`null`) shut them out: from this moment on. */
  letIn(app: string, name: string, said: JsonValue | null): Reply<Record<string, Steerer>> {
    const all = this.steerers(app);
    try { if (said === null) delete all[name]; else all[name] = ask({ op: "steerer", said }); } catch (e) { return refusal(e); }
    (this.ctx.storage as any).kv.put("steerers", all);
    this.save([{ type: said === null ? "shut-out" : "let-in", detail: { name, ...(said === null ? {} : all[name]) } }]);
    return { ok: all };
  }
  /** What whoever asks may look at: what runs, and whom it is offered to. */
  async look(app: string, asked: SteerAsked) {
    await this.current(app);
    // What a scope has from a template is steered there, by whoever may do so there.
    const releases = this.engine({ op: "releases" }), said = (entry: string) => (releases[entry].from ? `${releases[entry].from}/${entry.split("/")[1]}` : entry);
    const may = ask({ op: "steering", steerers: Object.values(this.steerers(app)), asked, entries: [...new Set(Object.keys(releases).flatMap((entry) => [entry, said(entry)]))], now: Date.now() });
    const look = may.look.filter((entry) => releases[entry]);
    return { known: may.known, look, nodes: may.nodes, releases: Object.fromEntries(look.map((entry) => [entry, { ...releases[entry], steer: may.steer.includes(said(entry)) }])) };
  }
  /** Do what one that may steer this component asks. What they may do, whether it was done
   *  already and the doing are one step, and are kept in one write: asked again (the answer was
   *  lost, or whoever asked died), it is not done again, whatever was done since. */
  async steer(app: string, asked: SteerAsked, scope: string, name: string, variant: string): Promise<Reply<Record<string, unknown>>> {
    this.name(app);
    const entry = `${scope}/${name}`, sql = this.ctx.storage.sql, now = Date.now();
    let did: Record<string, unknown>;
    try {
      if (!ask({ op: "steering", steerers: Object.values(this.steerers(app)), asked, entries: [entry], now }).steer.length) return { error: { code: "FORBIDDEN", message: `${asked.component} may not steer ${entry} of "${app}"`, detail: null } };
      const id = JSON.stringify([asked.key, asked.component, asked.name]), what = `${asked.path}\n${asked.body}`;
      const known = sql.exec("SELECT asked, did FROM steered WHERE id = ?", id).toArray()[0];
      if (known && known.asked !== what) return { error: { code: "BAD_STEER", message: "something else was asked under this name before", detail: null } };
      if (known) did = JSON.parse(known.did as string);
      else {
        const steer = ask({ op: "steer", body: asked.body });
        const done = steer.do === "pull" ? this.engine({ op: "pullVariant", scope, name, variant, seen: steer.seen })
          : (steer.do === "share" ? this.engine({ op: "offerVariant", scope, name, variant, percent: steer.percent, seen: steer.seen }) : this.engine({ op: "promoteSeen", scope, name, variant, seen: steer.seen }), true);
        did = { entry, variant, ...steer, changed: done };
        sql.exec("DELETE FROM steered WHERE at < ?", now - ONCE_KEPT_MS);
        sql.exec("INSERT INTO steered (id, at, asked, did) VALUES (?, ?, ?, ?)", id, now, what, JSON.stringify(did));
        this.save([{ type: "steer", entry, detail: { ...did, by: asked.component, for: decodeURIComponent(asked.person) } }]);
      }
    } catch (e) { return refusal(e); }
    await this.settle();
    return { ok: { ...did, releases: this.engine({ op: "releases" })[entry] ?? null } };
  }

  /** Test hook: make the supervisor crash right after it persists a matching step. */
  injectFault(app: string, fault: Fault | null): null {
    this.name(app);
    this.fault = fault;
    const kv = (this.ctx.storage as any).kv;
    if (fault) kv.put("fault", fault); else kv.delete("fault");
    return null;
  }

  async alarm(): Promise<void> {
    await this.settle();
  }

  // ------------------------------------------------------------------ internals

  private name(app: string): void {
    if (this.app !== app) { this.app = app; (this.ctx.storage as any).kv.put("app", app); }
  }

  /** What each "name@1.0.0" that these entries say names, if this application may run it. All of it is one question: there is one registry for
   *  all applications, and whoever asked it about one after the other stood in line there for each. */
  private async named(entries: (EntryInput | null | undefined)[]): Promise<Finds> {
    const refs = [...new Set(entries.flatMap(namedBy).map(String).filter((ref) => REFERENCE.test(ref)))];
    const [trusted, ...found] = refs.length ? await several<Registry>()(registry(this.env), [["trusted", this.app], ...refs.map((ref) => ["describe", ...ref.split("@")] as unknown as ["describe", string, string])]) : [null];
    const all = new Map(refs.map((ref, i) => [ref, found[i]]));
    return (ref) => {
      if (!REFERENCE.test(String(ref ?? ""))) throw new Refusal("BAD_REFERENCE", `"${ref}" is not an artifact reference like name@1.0.0`);
      const it = all.get(String(ref));
      if (!it) throw new Refusal("NO_ARTIFACT", `artifact ${ref} has not been published`);
      // Where the application says which teams it trusts, only what one of them signed is run.
      if (trusted && !(it.signer && trusted.includes(it.signer))) {
        throw new Refusal("UNTRUSTED", `artifact ${ref} is ${it.signer ? "signed by a key this application does not trust" : "not signed"}; "${this.app}" runs only what a team it trusts has signed`);
      }
      return it;
    };
  }

  /** Turn "name@1.0.0" into what the engine needs to know about that artifact. */
  private async resolve(input: EntryInput): Promise<EntrySpec> { return this.specOf(input, await this.named([input])); }
  private specOf(input: EntryInput, named: Finds): EntrySpec {
    const ref = typeof input === "string" ? input : input?.artifact, found = named(ref);
    if ((found.manifest as any).files) throw new Refusal("NOT_A_COMPONENT", `${ref} is web files, and runs nothing: a component whose addresses they are for names them, "web": "${ref}"`);
    // The manifest is as its author wrote it; the engine fills in whatever it leaves out.
    const spec: EntrySpec = { artifact: found.artifact, manifest: found.manifest as Manifest, config: typeof input === "string" ? null : (input.config ?? null) as JsonValue };
    if (typeof input === "string") return spec;
    const wrong = ask({ op: "miswritten", config: spec.config as any, manifest: spec.manifest as any, embed: (input.embed ?? null) as any });
    if (wrong) throw new Refusal(wrong.code, wrong.message);
    const unread = Object.keys(input).find((key) => !SAID.includes(key));
    if (unread) throw new Refusal("BAD_ENTRY", `nothing reads "${unread}" of ${ref}: a component of a composition says ${SAID.join(", ")}`);
    if (input.audience !== undefined && input.audience !== null) spec.audience = audience(input.audience);
    // What must hold beside what its team says. A composition adds to that and takes nothing
    // away: the engine sees to it.
    if (input.when !== undefined && input.when !== null) {
      if (!names(input.when)) throw new Refusal("BAD_WHEN", 'what must hold is a list of conditions: "when": ["<condition>", ...]');
      spec.when = input.when;
    }
    if (input.embed !== undefined && input.embed !== null) {
      const said = input.embed as { when?: unknown };
      if (typeof said !== "boolean" && !(typeof said === "object" && Object.keys(said).length === 1 && names(said.when))) throw new Refusal("BAD_EMBED", 'whether a component is embedded is "embed": false, true, or { "when": ["<condition>", ...] }');
      spec.embed = said as EntrySpec["embed"];
    }
    if (input.limits !== undefined && input.limits !== null) {
      const said = input.limits as Record<string, unknown>;
      if (typeof said !== "object" || !Object.entries(said).every(([what, much]) => (what === "steps" || what === "memory") && Number.isInteger(much) && (much as number) > 0)) throw new Refusal("BAD_LIMITS", 'what a component may take for one request is "limits": { "steps": <millions>, "memory": <megabytes> }, or one of the two');
      spec.limits = said as EntrySpec["limits"];
    }
    if (input.web !== undefined && input.web !== null) {
      const web = named(input.web);
      if (!(web.manifest as any).files) throw new Refusal("BAD_WEB", `"web" names files a browser is given, and ${input.web} is a component`);
      spec.web = web.artifact;
    }
    for (const [name, variant] of Object.entries(input.variants ?? {})) (spec.variants ??= {})[name] = this.variantOf(name, variant, named, input.embed);
    return spec;
  }

  private variantOf(name: string, input: VariantInput, named: Finds, embed: unknown): VariantSpec {
    if (input?.audience === undefined || input.audience === null) throw new Refusal("BAD_AUDIENCE", `variant "${name}" needs an audience: who gets it instead of the component itself`);
    const { artifact, manifest, config } = this.specOf({ artifact: input.artifact, config: input.config, embed }, named);
    return { artifact, manifest, config, audience: audience(input.audience) };
  }

  /** An edit of one component, by whoever may make it. What a team changes is judged by what
   *  became of it, in one step with the edit, which is taken back if it was not the team's. */
  private async edited(team: string | undefined, scope: string, name: string, edit: () => object | null): Promise<object | null> {
    if (!team) return edit();
    for (const signers: Record<string, string | null> = {}; ;) {
      const before = this.held.written, said = () => this.engine({ op: "said", scope, name }), was = said(), result = edit(), will = said();
      const named = [was, will].flatMap((spec) => (spec ? [spec, ...Object.values(spec.variants ?? {})].map((v) => v.artifact.digest).concat(spec.web?.digest ?? []) : []));
      const unknown = named.filter((digest) => !(digest in signers));
      const why = unknown.length ? null : ask({ op: "notTheirs", key: team, was: was as any, will: will as any, signers });
      if (!unknown.length && !why) return result;
      this.held = new Engine(before);
      if (why) throw new Refusal("FORBIDDEN", why);
      Object.assign(signers, await registry(this.env).signers(unknown));
    }
  }

  /** Edit the desired composition, then reconcile. An invalid edit changes nothing. */
  private async change(app: string, what: string, edit: () => Promise<object | null>): Promise<Reply<Outcome & { generation: number }>> {
    this.name(app);
    let result: object | null;
    try {
      result = await edit();
    } catch (e) {
      if (e instanceof Refusal) return { error: { code: e.code, message: e.message, detail: e.detail } };
      throw e;
    }
    this.step([{ type: what }]);
    this.write(false);
    await this.settle();
    return { ok: { ...(result ?? {}), generation: this.published.generation, ...this.engine({ op: "outcome" }) } };
  }

  /** Persist the state, and journal what happened: nothing leaves this object before that is confirmed. */
  private save(events: Entry[]): void {
    this.step(events);
    this.write(true);
  }

  /** The same for a step of a change that is under way. Nobody waits for it, and what happens within
   *  a moment is written down together. */
  private step(events: Entry[]): void {
    const line = (type: string, fiber: string | null, detail?: unknown) => this.lines.push({ at: Date.now(), type, fiber, detail: detail === undefined ? null : JSON.stringify(detail) });
    const f = this.fault, kv = (this.ctx.storage as any).kv;
    for (const e of events) {
      const what = e.fiber ?? e.entry ?? null;
      line(e.type, what, e.detail);
      if (!f || this.crashing || e.type !== f.on || (f.entry && !(what ?? "").startsWith(f.entry))) continue;
      if ((f.after ?? 0) > 0) { f.after!--; kv.put("fault", f); continue; }
      this.fault = null;
      kv.delete("fault");
      line("crash", e.fiber ?? null, `injected after ${e.type}`);
      this.crashing = `injected fault: supervisor crashed after ${e.type}`;
    }
    if (this.lines.length) this.writing ??= setTimeout(() => this.write(false), TOGETHER_MS);
  }

  /** Everything here is one atomic write. */
  private write(confirmed: boolean): void {
    if (this.writing) clearTimeout(this.writing);
    this.writing = null;
    if (!this.lines.length) return;
    if (!confirmed) return void this.ctx.storage.put({ state: this.held.written, lines: this.lines }, { allowUnconfirmed: true });
    const { kv, sql } = this.ctx.storage as any;
    kv.put("state", this.held.written);
    for (const l of this.lines) sql.exec("INSERT INTO journal (at, type, fiber, detail) VALUES (?, ?, ?, ?)", l.at, l.type, l.fiber, l.detail);
    this.lines = [];
    kv.delete("lines");
  }

  /** Where an injected fault takes effect: what was saved is made durable, then this object dies
   *  with everything it held in memory, exactly as if its process had been killed. */
  private async crashPoint(): Promise<void> {
    if (!this.crashing) return;
    this.write(true);
    await (this.ctx.storage as any).sync();
    (this.ctx as any).abort(this.crashing);
    throw new Error(this.crashing);
  }

  /** Run the reconciliation loop; calls are serialised, so there is one loop at a time. */
  private settle(): Promise<void> {
    const run = this.chain.then(() => this.loop());
    this.chain = run.catch(() => {});
    return run;
  }

  private async loop(): Promise<void> {
    await this.ctx.storage.setAlarm(Date.now() + ALARM_MS, { allowUnconfirmed: true });
    // No activation is running at this point; one recorded as running was abandoned.
    this.step(this.engine({ op: "recover" }));
    const until = Date.now() + PATIENCE_MS;
    // Components that wait for nothing of each other activate side by side, so many at once.
    const running = new Map<string, Promise<void>>();
    let begun: { fiber: string; episode: number; activation: ToActivate }[] = [];
    for (;;) {
      const taken = this.engine({ op: "advance" });
      if (taken.length) {
        this.step(taken.map(({ event }) => event));
        await this.crashPoint();
      }
      for (const { event, activation } of taken) {
        const { fiber } = event;
        if (activation) begun.push({ fiber, episode: event.episode!, activation });
        // What it still asks for is refused, and nobody waits for it.
        if (event.type === "divert") { running.delete(fiber); begun = begun.filter((one) => one.fiber !== fiber); }
      }
      while (begun.length && running.size < AT_ONCE) {
        const { fiber, episode, activation } = begun.shift()!;
        const done: Promise<void> = this.activate(fiber, episode, activation, until).finally(() => { if (running.get(fiber) === done) running.delete(fiber); });
        running.set(fiber, done);
      }
      if (!running.size) break;
      await Promise.race(running.values());
    }
    this.save([]);
    await this.publish();
    await this.wind();
    // (What changes that had begun go by is gone in time, whether anything is ever released again or not.)
    const ends = this.tidied(Date.now()).map(([, { until }]) => until);
    if (ends.length) await this.ctx.storage.setAlarm(Math.min(...ends), { allowUnconfirmed: true }); else await this.ctx.storage.deleteAlarm();
  }

  /** Tell the clock what is to be run every so often, when that has changed. It is written down
   *  that it knows only once it does: this object dying in between says it again. */
  private async wind(): Promise<void> {
    const due = ask({ op: "due", published: this.published }), said = JSON.stringify(due), kv = (this.ctx.storage as any).kv;
    if (said === (kv.get("wound") ?? "[]")) return;
    await clockOf(this.env, this.app).wind(this.app, due);
    kv.put("wound", said);
  }

  /** One activation: the engine has opened the episode (L-Begin); run the component, reporting
   *  each of its effects to the engine, then L-Finish, or on any error leave by the unloading
   *  route with nothing left behind. Where what it needs could not be reached (its code, or the
   *  component it registers with, was on a process that has gone), or did not come in time, that says
   *  nothing about the component, so it has not failed: `until` then it is abandoned, as in a crash,
   *  and begun again. */
  private async activate(fiber: string, episode: number, activating: ToActivate, until: number): Promise<void> {
    let rejected: string | null = null;
    const guard = async (work: () => Promise<void>): Promise<null> => {
      try { await work(); return null; } catch (e) { rejected ??= (e as Error).message; throw e; }
    };
    const activation = new Activation({
      register: (r) => guard(async () => {
        let target;
        try { target = this.engine({ op: "resolve", fiber, episode, capability: r.capability, operation: r.operation }); } catch (e) {
          // (It goes without that: there is nobody to add anything to. It is begun again when somebody offers it.)
          if (e instanceof Refusal && e.code === "WITHOUT") return;
          throw e;
        }
        let data = r.data ?? null;
        if (target.hook) {
          data = (await componentOf(this.env, this.app, this.renewed({ it: target.provider }).it)
            .hook(target.entrypoint, r.operation, { id: r.id, data, owner: activating.entry, callable: !!r.handler })) ?? null;
        }
        this.engine({ op: "register", fiber, episode, registration: { capability: r.capability, op: r.operation, id: String(r.id), data, handler: r.handler ?? null } });
        this.step([{ type: "register", fiber, episode, detail: { capability: r.capability, operation: r.operation, id: r.id } }]);
        await this.crashPoint();
      }),
      install: (r) => guard(async () => {
        // (Which one, and how it is configured, is all that a component says of another.)
        const beyond = ask({ op: "beyond", own: activating.episode.config as any, given: (r.config ?? null) as any });
        if (beyond) throw new Refusal("FORBIDDEN", beyond);
        const spec = await this.resolve({ artifact: r.artifact, config: r.config ?? null });
        const child = this.engine({ op: "instantiate", fiber, episode, name: r.name, spec });
        this.step([{ type: "instantiate", fiber, episode, detail: child }]);
      }),
    });
    try {
      const running = componentOf(this.env, this.app, activating.episode).activate(activating.entrypoint, activation);
      await Promise.race([running, new Promise((_, reject) => setTimeout(() => reject(new Late(`it was not active after ${ACTIVATION_TIMEOUT_MS / 1000} seconds`)), ACTIVATION_TIMEOUT_MS))]);
      // A component cannot swallow a refused effect: a refusal fails the activation.
      if (rejected) throw new Error(rejected);
      this.engine({ op: "finish", fiber, episode });
      this.step([{ type: "finish", fiber, episode }]);
      await this.crashPoint();
    } catch (e) {
      if (this.crashing) throw e;
      if (e instanceof Refusal && (e.code === "DIVERTED" || e.code === "STALE_EPISODE")) return; // the loop will divert it
      if (Date.now() < until && (e instanceof Late || away(e) || (rejected !== null && away(rejected)))) {
        await new Promise((on) => setTimeout(on, AGAIN_MS));
        const out = this.engine({ op: "abandon", fiber, episode });
        if (out) this.step([out]);
        return;
      }
      const message = words(e);
      try {
        const { reverted } = this.engine({ op: "fail", fiber, episode, message });
        this.step([{ type: "fail", fiber, episode, detail: { message, reverted } }]);
      } catch { /* already routed out */ }
    }
  }

  /** Publish the settled composition as a new generation, if it differs from the last one, once nobody goes by that
   *  one any more: whoever asks after somebody was shown the new is not shown the old. Episodes that just left keep a grace period so work already under way can finish, and with
   *  them what they had registered with others: a request may have found that already. */
  private async publish(): Promise<void> {
    const said = this.engine({ op: "snapshot" }), snap = { ...said, episodes: this.renewed(said.episodes) }, prev = this.published;
    // Field by field: what is said twice the same way is the same, whatever order the fields are in.
    if ((Object.keys(snap) as (keyof typeof snap)[]).every((part) => JSON.stringify(snap[part]) === JSON.stringify(prev[part]))) return;
    await this.promises.changes(() => this.replacing(snap, prev));
    this.tell();
  }
  /** Every screen is made of what is installed: whoever is watching hears of it, if they show another one. Once also when this
   *  object is somewhere anew: who could not ask it before may have been shown what is not the last. The registry is told what
   *  runs now, for whoever starts. */
  private tell(): void {
    this.told = true;
    if (!this.app || !this.published.generation) return;
    for (const part of allWatches(this.env, this.app)) this.ctx.waitUntil(part.published(this.published.generation).catch(() => {}));
    this.ctx.waitUntil(registry(this.env).runs(this.app, allRuns(this.published)).catch(() => { /* it is told with the next */ }));
  }
  /** What was published before and changes still go by. What none does any more is gone. */
  private tidied(now: number): [string, Before][] {
    const kv = (this.ctx.storage as any).kv, all = [...kv.list({ prefix: "before:" })] as [string, Before][];
    for (const [key, { until }] of all) if (until <= now) kv.delete(key);
    return all.filter(([, { until }]) => until > now);
  }
  private replacing(snap: Results["snapshot"], prev: Published): void {
    const now = Date.now();
    const grace: Published["grace"] = {};
    for (const [key, ep] of Object.entries(prev.grace)) if (ep.expiresAt > now && !snap.episodes[key]) grace[key] = ep;
    for (const [key, ep] of Object.entries(prev.episodes)) if (!snap.episodes[key]) {
      const registered = Object.fromEntries(Object.entries(prev.tables).map(([table, all]) => [table, all.filter((e) => e.episode === key)] as const).filter(([, all]) => all.length));
      grace[key] = { ...ep, expiresAt: now + GRACE_MS, registered };
    }
    this.published = { generation: prev.generation + 1, ...snap, grace };
    const kv = (this.ctx.storage as any).kv;
    kv.put("published", this.published);
    this.ctx.storage.sql.exec("INSERT INTO journal (at, type, fiber, detail) VALUES (?, 'publish', NULL, ?)", now, JSON.stringify(this.published.generation));
    // What changes went by until now they go by to their end, and by those before it to theirs. By none of them once one of the components is
    // another version, nor if that is taken back later, or two runs of one change would each go by another.
    this.tidied(now);
    if (!prev.generation) return;
    const was = wasIn(prev, this.published), other = wasIn(this.published, prev), none = { generation: 0, routes: {}, tables: {}, splits: {}, grace: {}, follows: prev.follows };
    if (ask({ op: "still", old: { ...none, episodes: was.episodes!.back as Published["episodes"] }, now: { ...none, episodes: other.episodes!.back as Published["episodes"] } })) kv.put(`before:${prev.generation}`, { was, until: now + FINISHING_MS } satisfies Before);
    else for (const [key] of kv.list({ prefix: "before:" })) kv.delete(key);
  }
}
