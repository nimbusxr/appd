// What every part of the host shares: bindings, how a component's isolate is built, and the
// cached view of the published composition.
import { tracing, waitUntil } from "cloudflare:workers";
import SHIM from "./shim.js.txt";
// @ts-expect-error: as text, for the isolates of components
import LIMITS from "../../edge/src/inside/limits.js" with { type: "text" };
import { tooMuch } from "./answers.ts";
import { codeOf, shared } from "./builds.ts";
import { ask, before, forget, show, showBefore } from "./core.ts";
import type { AskedOutside, Counted, EpisodeView, Event, Published, Who } from "./core.gen.ts";
import { away, nap, unknown } from "./again.ts";
import type { Why } from "./again.ts";
import type { Ahead } from "./ahead.ts";
import { Answers } from "./promised.ts";
import type { Registry } from "./registry.ts";
import { several } from "./several.ts";
import { Remembered } from "./remembered.ts";
import type { Seen } from "./watch.ts";

export type { Published, Who };

const COMPATIBILITY_DATE = "2026-12-01";

export interface Env {
  LOADER: any;
  SUPERVISOR: any;
  REGISTRY: any;
  /** What was released (builds.ts). */
  BUILDS: R2Bucket;
  ASSISTANTS: any;
  ENTITY: any;
  WATCH: any;
  LEDGER: any;
  CHANGES: any;
  CLOCK: any;
  TIMES: any;
  QUESTIONS: any;
  /** The way out of this host, for what a composition has its components ask outside. */
  OUTSIDE: any;
  /** The helper beside this host, which makes the encrypted connections that take a certificate, or an authority of the operator's own (tls.ts). */
  TLS: any;
  /** The public internet only: where what an assistant says it is is read (ADR 62). */
  CLIENTS: any;
  /** "1" on a host started for development: an assistant on this machine may be let in. */
  DEV_CLIENTS?: string | null;
  /** "1" on a host started for development (`appd dev`): a version that is published again is its newest build. */
  DEV_BUILDS?: string | null;
  /** Where there are two regions, the one this is at home in; and who can reach the buckets of both (regions.ts). */
  REGION?: string | null;
  FOLLOWERS?: string | null;
  FOLLOWERS_KEY?: string | null;
  /** Which process this is ("east-a-1"), for traces, and the region its answers' times are kept by. */
  PLACE?: string | null;
  /** The public keys of whoever may manage this host, "<name>=<key>" with commas between them. */
  OPERATORS?: string | null;
  /** How many megabytes each thread may keep of what components said (`remembered`, below). None: nothing is kept. */
  REMEMBER_MB?: string | null;
}

export const registry = (env: Env) => env.REGISTRY.get(env.REGISTRY.idFromName("registry"));
/** This host's own key, as others know it: it never changes. */
export const originKey = async (env: Env): Promise<string> => (origin ??= await registry(env).originKey() as string);
let origin: string | undefined;
export const supervisor = (env: Env, app: string) => env.SUPERVISOR.get(env.SUPERVISOR.idFromName(app));
export const ledgerOf = (env: Env, app: string) => env.LEDGER.get(env.LEDGER.idFromName(app));
export const clockOf = (env: Env, app: string) => env.CLOCK.get(env.CLOCK.idFromName(app));
export const timesOf = (env: Env, app: string) => env.TIMES.get(env.TIMES.idFromName(app));
/** Where a machine that was enrolled to ask systems outside is given what there is to ask (questions.ts), by its key. */
export const questionsOf = (env: Env, app: string, node: string) => env.QUESTIONS.get(env.QUESTIONS.idFromName(`${app}|${node}`));

// What everybody writes to for each change, or reads with each screen, is in so many parts: one object does one
// thing at a time (ADR 99). Which part something is in follows from its name, on every machine and for good:
// with another number of them, what is there would have to be moved.
const CHANGES = 16, WATCHES = 8;
const partOf = (name: string, parts: number): number => {
  let h = 2166136261;
  for (let i = 0; i < name.length; i++) h = Math.imul(h ^ name.charCodeAt(i), 16777619) >>> 0;
  return h % parts;
};
/** Where a change is kept, by its id or a run of it ("<id>#<attempt>.<run>"). What is undone of one
 *  ("<id>~<attempt>~<n>") is kept beside it, and each time of what is run every so often ("every:<what>:<when>"), or
 *  after a record was changed ("after:<record>:<n>"), beside the one before. */
export const changesOf = (env: Env, app: string, of: string) =>
  env.CHANGES.get(env.CHANGES.idFromName(`${app}#${partOf(of.split("#")[0].replace(/(~\d+~[0-9a-f.]+)+$/, "").replace(/^((?:every|after):.*):\d+$/, "$1"), CHANGES)}`));
export const allChanges = (env: Env, app: string) => Array.from({ length: CHANGES }, (_, i) => env.CHANGES.get(env.CHANGES.idFromName(`${app}#${i}`)));
/** A watch says in its id which part has its connection: "<part>.<a name of its own>". */
const watchPart = (env: Env, app: string, part: number) => env.WATCH.get(env.WATCH.idFromName(`${app}#${part}`));
/** What the id of one begins with that only collects what some reads touch (edge.ts). */
export const COLLECTING = "edge-";
export const newWatch = (name: string = crypto.randomUUID(), part: number = Math.floor(Math.random() * WATCHES)): string => `${part}.${name}`;
/** The watch of an answer that goes on: all of one person's are in one part, which counts them (watch.ts). */
export const newFollow = (whose: string | null): string => (whose ? newWatch(undefined, partOf(whose, WATCHES)) : newWatch());
export const watchOf = (env: Env, app: string, watch: string) => watchPart(env, app, Number(/^\d/.exec(watch)?.[0] ?? 0) % WATCHES);
export const allWatches = (env: Env, app: string) => Array.from({ length: WATCHES }, (_, i) => watchPart(env, app, i));

/** Say something about what is going on in the trace of it. workerd records every call by
 *  itself where it is told to send its traces (OTEL_EXPORTER_OTLP_ENDPOINT), but knows only its
 *  own words for them: these are the composition's. */
export const note = (about: Record<string, string | number | undefined | null>) => {
  const span = tracing.getActiveSpan();
  if (span?.isTraced) for (const [name, value] of Object.entries(about)) if (value !== undefined && value !== null) span.setAttribute(`appd.${name}`, value);
};
/** Does this as a step of its own in the trace, where there is one: what is said of it (`note`) is said of this step. */
export const traced = <T>(name: string, work: () => Promise<T>): Promise<T> => (tracing.getActiveSpan()?.isTraced ? tracing.enterSpan(name, work) : work());

/** The address within a scope that a request is for, as it was sent: the core reads it, once, and nobody
 *  else (framework/core/src/data.rs, `parts`). */
export const within = (url: URL): string => "/" + url.pathname.split("/").filter(Boolean).slice(2).join("/");
/** The runs of requests that are to happen once (framework/core/src/once.rs) which could not reach
 *  something. Such a run does nothing more: another goes on from there. If the component could
 *  carry on it would undo what it had begun, and the next run would count on it. */
export const stopped = new Map<string, Why>();
/** The requests going on here that only look, and whether something one asked for could not be
 *  reached. A component may make do without it (a page without one of its parts), and then what
 *  it answers looks whole and is not. */
export const looks = new Map<string, Why | null>();
/** By which node one of these came, if it came by one. Nobody looks whether that is so: it only says which of several is asked first. */
export const cameBy = new Map<string, string>();

/** What was kept of a request when it was begun, for every run of it to be handed the same: the
 *  time it was made, and a seed for its ids. `given`: what it was given where it ran before. `carried`: that was a node
 *  enrolled for these scopes (framework/core/src/data.rs, `Who`). `within`: what was published when its attempt began (`goesBy`).
 *  `outside`: what it was told there of systems outside, by the machine `from`. `undid`: which of that was undone since, with an attempt that came to nothing.
 *  `passed`: which questions of its attempt went to an enrolled machine, by their names, and to which (outside.ts). `unheard`: a run of its attempt had begun before
 *  anybody here knew of the other one, and had passed on these. */
export interface Handing { base: { at: number; seed: string }; given: Record<"now" | "uuid", Record<string, unknown[]>>; carried?: string[]; within?: number | null; outside?: AskedOutside[]; from?: string | null; undid?: number[]; unheard?: Record<string, string[]>; passed?: Record<string, string> }
/** The nth of them, for `by`. Nothing has to be asked or kept for it. */
export const nth = ({ base, given }: Handing, kind: "now" | "uuid", by: string, n: number): unknown =>
  given[kind][by]?.[n] ?? (kind === "now" ? base.at : ask({ op: "promisedId", seed: base.seed, at: base.at, by, n }));
/** For how long a run that is not known to be over is waited for, since it began or last gave a sign, as it does whenever it asks a
 *  system outside. Until the next sign it may wait for an answer (8 s) and before it asks again (0.8 s, both in
 *  outside.ts), sleep (5 s, shim.js.txt), and take all the steps one may be given (4 s, framework/engine/src/types.rs). */
export const SILENT_MS = 8_000 + 800 + 5_000 + 4_000;
/** The runs that go on in this process, and how much each has been handed. `said`: what its
 *  components counted in it, `events`: what they said happened, `served`: which of them serves it, `address`: where, and `arms`: which versions it was
 *  given, where it ran at a node before (framework/core/src/counts.rs). `again`: in how many seconds it wants to be followed by
 *  another run (framework/core/src/after.rs). `heard`: when it was last known where the change is kept that this run goes on.
 *  `within`: the composition it runs in. `moved`: not that of its attempt, or not all of it. `varies`: it was told something outside that another run may be told
 *  otherwise. `line`: it was connected to a system of which appd cannot say that anything is done there once (ADR 115).
 *  `through`: the node that its request came by, `asked`: the machine that asked a system outside for it. `used`: which of what was asked where it ran before it was
 *  told. `twice`: what may have been done by one machine and was done by another. `otherwise`: it asked for something else than was asked there, so it is a claim, for this reason. */
export const running = new Map<string, { handing: Handing; through?: string; asked?: string; used?: number[]; twice?: AskedOutside[]; otherwise?: string; heard?: number; within?: number; moved?: true; varies?: true; line?: true; counts: Map<string, number>; again?: number; said?: { name: string; amount: number; counted: Counted }[]; events?: Event[]; served?: Counted; address?: string; arms?: Counted["arms"]; undo?: { by: string; entrypoint: string; method: string; args: unknown; who: Who }[]; ahead?: Ahead }>();

/** What components said to whoever only looked, and what they were told before they did (remembered.ts). Each thread
 *  keeps what it heard itself. */
export const remembered = (env: Env): Remembered => (kept ??= new Remembered((env.REMEMBER_MB ? Number(env.REMEMBER_MB) || 0 : REMEMBER_MB) * 1024 * 1024));
let kept: Remembered | undefined;
const REMEMBER_MB = 32;
/** What nobody uses any more goes, also where nobody asks for anything. */
let sweeping = 0;
const SWEEP_MS = 30_000;
export function sweeps(ctx: Pick<ExecutionContext, "waitUntil">): void {
  if (Date.now() - sweeping < 3 * SWEEP_MS) return;
  sweeping = Date.now();
  ctx.waitUntil((async () => {
    do { await new Promise((on) => setTimeout(on, SWEEP_MS)); sweeping = Date.now(); } while (kept!.sweep());
    sweeping = 0;
  })());
}

export const b64 = (bytes: Uint8Array): string => bytes.toBase64();
export const unb64 = (text: string): Uint8Array => Uint8Array.fromBase64(text);

/** Stands for what was said, and is the same for the same. */
export const fingerprint = async (canonical: string): Promise<string> => [...new Uint8Array(await crypto.subtle.digest("SHA-256", new TextEncoder().encode(canonical)))].slice(0, 8).map((b) => b.toString(16).padStart(2, "0")).join("");

/** What appd keeps for itself where secrets are has a name that begins so. */
export const OURS = "appd:";
/** A configuration with its secrets filled in: the core says which it names, the registry
 *  keeps their values, and they are given only to a component running here. `app`: it is kept with a component of this application, which is to
 *  hear when one of them is changed. Whoever names something of appd's own is given nothing, a system outside no more than a component. */
export async function withSecrets(env: Env, config: unknown, app?: string): Promise<unknown> {
  const names = ask({ op: "secrets", config: config as any });
  if (!names.length) return config;
  const values = await several<Registry>()(registry(env), names.map((name) => ["secret", name, app] as const));
  return ask({ op: "fill", config: config as any, values: Object.fromEntries(names.map((name, i) => [name, name.startsWith(OURS) ? null : values[i] as any])) });
}

/** What the secrets are that a configuration names, and what each was before it was last changed: for whoever was not let in with one (outside.ts). */
export async function nowAndBefore(env: Env, config: unknown): Promise<{ now: Record<string, any>; before: Record<string, any> }> {
  const names = ask({ op: "secrets", config: config as any }).filter((name) => !name.startsWith(OURS)), kept = registry(env);
  // (A registry that still runs in an older appd is not asked for what it does not know. There is none then.)
  const [now, before] = await Promise.all([several<Registry>()(kept, names.map((name) => ["secret", name] as const)), kept.secretsBefore(names).catch((e: unknown) => { if (!unknown(e)) throw e; return []; })]);
  const by = (values: readonly unknown[]) => Object.fromEntries(names.map((name, i) => [name, values[i] ?? null]));
  return { now: by(now), before: by(before) };
}

/** What an episode runs: the digest of a build of its component, and how many megabytes and million steps it may take. */
const runsOf = (ep: EpisodeView): string => `${ep.artifact.digest}|${ep.limits.memory}|${ep.limits.steps}`;
/** What a composition runs. */
export const allRuns = (value: Published): string[] => [...new Set(Object.values(value.episodes).map(runsOf))].sort();

/** The component isolates loaded here, one for each build of a component (`runsOf`), the one used longest ago first. Every application and episode that runs a build
 *  shares its isolate (ADR 60): an isolate costs one or two megabytes whatever it runs, and one
 *  each for every component of every application did not fit in a process.
 *
 *  workerd keeps a worker loaded under a name until the worker aborts its own isolate. When
 *  this host holds more than `LOADED`, it asks those used longest ago that are not in the middle
 *  of anything to unload (the shim's `unload`, ADR 59); a call or an entity's operation holds
 *  its isolate (`using`), and one used in the last `IDLE_MS` is left, so that one that is about
 *  to be called again is not loaded twice in a row.
 *
 *  A load is kept under a name of its own (`key`): workerd keeps what came of it under that
 *  name, also when nothing did (its code could not be reached just then), and under
 *  that name it would fail for as long as this process lives. Such a load, and an unloaded
 *  one, is loaded again under another. */
interface Load { key: string; since: number; there: boolean; used: number; busy: number }
const loads = new Map<string, Load>();
let loaded = 0;
const LOADED = 200;
const IDLE_MS = 1_000;
/** A load that takes longer than this is taken to be one whose asker left. */
const LOAD_MS = 3_000;

function loadOf(env: Env, build: string): Load {
  const had = loads.get(build), now = Date.now();
  loads.delete(build);
  const load = had && (had.there || now - had.since < LOAD_MS) ? had : { key: `${build}|${loaded++}`, since: now, there: false, used: now, busy: had?.busy ?? 0 };
  load.used = now;
  loads.set(build, load);
  if (loads.size > LOADED) unloadIdle(env, now);
  return load;
}

/** Unloads the isolates unused longest, while more than `LOADED` are here. */
function unloadIdle(env: Env, now: number): void {
  for (const [build, load] of loads) {
    if (loads.size <= LOADED) return;
    if (!load.there || load.busy || now - load.used < IDLE_MS) continue;
    loads.delete(build);
    // Found under its name, never loaded by this: if it is no longer there, nothing is.
    const there = env.LOADER.get(load.key, async () => { throw new Error("unloaded"); });
    there.getEntrypoint("Component", { props: {} }).unload().catch(() => { /* it ends itself in the middle of the call */ });
  }
}

/** The isolate of one build of a component, held to what it may take. Its name includes the artifact's digest, so its
 *  code can never change. It is given no bindings and has no network access: what it may reach
 *  comes with each call (`propsOf`). It begins to load when it is first asked for here. */
export const workerFor = (env: Env, ep: EpisodeView) => isolateOf(env, runsOf(ep));
function isolateOf(env: Env, build: string) {
  const load = loadOf(env, build), [digest, memory, steps] = build.split("|") as [string, string, string?]; // (What was noted by an older host says no steps.)
  return env.LOADER.get(load.key, async () => {
    try {
      const wasm = await shared(codeOf(env, digest, { memory: Number(memory), steps: Number(steps ?? 0) }));
      load.there = true;
      return { compatibilityDate: COMPATIBILITY_DATE, mainModule: "shim.js", modules: { "shim.js": SHIM, "limits.js": LIMITS, "component.wasm": { wasm } }, env: {}, globalOutbound: null };
    } catch (e) {
      Object.assign(load, { there: false, since: 0 });
      throw e;
    }
  });
}

/** Loads what of this is not here yet, as far as there is room for it: whoever comes next finds it. So many at once: a
 *  thread does nothing else while it puts one together, and where somebody is served by it they are not to notice. */
async function loadAhead(env: Env, builds: string[], atOnce = 2): Promise<void> {
  const lacks = builds.filter((build) => !loads.get(build)?.there).slice(0, Math.max(0, LOADED - loads.size));
  const some = async () => {
    for (let build; (build = lacks.shift()); ) await isolateOf(env, build).getEntrypoint("Component", { props: {} }).there().catch(() => { /* whoever needs it hears why */ });
  };
  await Promise.all(Array.from({ length: Math.min(atOnce, lacks.length) }, some));
}
/** A thread that is asked this has loaded what the applications here run before it answers, or has tried for so long: the keeper
 *  of a process asks each of its threads as soon as it has started one. Whether what this host starts with is published
 *  is for whoever started it to say (`appd serve` does). */
export async function ready(env: Env): Promise<boolean> {
  const { ready, runs } = await registry(env).ready() as Awaited<ReturnType<Registry["ready"]>>;
  await Promise.race([nap(READY_MS), Promise.all([loadAhead(env, [...new Set(runs.flatMap(({ builds }) => builds))], Infinity), ...runs.map(({ app }) => published(env, app, true).catch(() => { /* whoever asks for it hears why */ }))])]);
  return ready;
}
const READY_MS = 10_000;

/** Who each episode is and its config with its secrets in, as text, the episode
 *  called last at the end. Past `KNOWN` the oldest go, and are worked out again when needed. `renewed`: which change of its secrets
 *  that is after (the registry's `changed`). The composition says when there was another: then it is worked out again. */
const metas = new Map<string, { renewed: number; text: Promise<string> }>();
const KNOWN = 1_000;

/** What a call to an episode's component carries: whose instances it is given, what it may take, who it is and its
 *  config. (Its one way out is made for each call: context.ts.) */
export async function propsOf(env: Env, app: string, ep: EpisodeView) {
  const episode = `${app}|${ep.key}`, renewed = ep.renewed ?? 0;
  let meta = metas.get(episode);
  metas.delete(episode);
  // (Whoever still goes by the composition from before is given the newest as well: the one before may be good for nothing any more.)
  if (!meta || meta.renewed < renewed) {
    // What it said by the one before is not said again.
    if (meta) remembered(env).forgets(episode);
    const text = shared(withSecrets(env, ask({ op: "given", config: ep.config as any }), app).then((config) => JSON.stringify({ app, scope: ep.scope, name: ep.name, entry: ep.entry, artifact: `${ep.artifact.name}@${ep.artifact.version}`, config })));
    const made = meta = { renewed, text };
    text.catch(() => { if (metas.get(episode) === made) metas.delete(episode); });
  }
  metas.set(episode, meta);
  for (const [oldest] of metas) {
    if (metas.size <= KNOWN) break;
    metas.delete(oldest);
    // Worked out again it may be something else, and with it what the component says.
    remembered(env).forgets(oldest);
  }
  // (An instance has its config in its memory for as long as it lives: with another secret in it, it takes instances of its own.)
  return { episode: meta.renewed ? `${episode}/${meta.renewed}` : episode, STEPS: ep.limits.steps, META: await meta.text };
}
/** These are the components that run from now on. Of those that are given a secret that was changed, nothing is said again here from this moment on. */
function renews(env: Env, app: string, episodes: Published["episodes"]): void {
  for (const ep of Object.values(episodes)) {
    const episode = `${app}|${ep.key}`, had = ep.renewed && metas.get(episode);
    if (had && had.renewed < ep.renewed!) { metas.delete(episode); remembered(env).forgets(episode); }
  }
}

/** The name the episode's isolate is loaded under now: another once it has been unloaded. */
export const loadedAs = (env: Env, ep: EpisodeView): string => loadOf(env, runsOf(ep)).key;

/** `work` uses the episode's isolate: it is not unloaded before that is done. Where the isolate was ended
 *  for its memory, whoever comes next loads it anew, under another name: by that an entity knows that
 *  its own has gone as well (entity.ts). */
export async function using<T>(env: Env, ep: EpisodeView, work: () => Promise<T>): Promise<T> {
  const build = runsOf(ep), load = loadOf(env, build), here = () => loads.get(build) === load;
  load.busy++;
  try { return await work(); } catch (e) {
    const ended = tooMuch(e);
    if (!ended) throw e;
    if (here()) loads.delete(build);
    throw new Error(`component trapped: ${ended.message}`);
  } finally { load.busy--; if (here()) load.used = Date.now(); }
}

/** A component's entrypoint, for one call: its isolate is not unloaded while the call is going on. */
export function componentOf(env: Env, app: string, ep: EpisodeView) {
  const held = (method: string) => (...args: unknown[]): Promise<any> => using(env, ep, async () => {
    const entry = workerFor(env, ep).getEntrypoint("Component", { props: await propsOf(env, app, ep) });
    return entry[method](...args);
  });
  return { invoke: held("invoke"), look: held("look"), activate: held("activate"), hook: held("hook") };
}

const REST_MS = 200;
const compositions = new Answers<Published>((a, b) => a.generation > b.generation, away);

/** The current published composition. Each thread keeps a copy, shows it to the core, and goes by it for as
 *  long as the supervisor promised (promised.ts). `alone`: for a request that only looks. */
export const published = (env: Env, app: string, alone = false): Promise<Published> =>
  compositions.get(app, alone, async (known, long) => {
    const { published, holds, unlike } = await supervisor(env, app).snapshot(known?.generation ?? -1, long);
    for (const build of unlike) remembered(env).never(build);
    return { value: published, holds };
  }, (value) => {
    show(app, value);
    renews(env, app, value.episodes);
    remembered(env).only(app, (episode) => !!(value.episodes[episode] ?? value.grace[episode]));
    // What somebody waits for now is loaded first.
    waitUntil(nap(REST_MS).then(() => loadAhead(env, allRuns(value))));
  });

/** What was published before, by its name, as far as somebody here asked for it. `now`: what was published when they did. */
const earlier = new Map<string, { now: number; until: number; old: Promise<Published | null> }>();
/** What a change goes by that began when `within` was published, now that this is: that, for a minute after another took its place, so that
 *  each run of it does what the first did (ADR 149). Null: this. Each thread asks for it once after each release. */
export async function goesBy(env: Env, app: string, within: number | null | undefined, { generation }: Published): Promise<Published | null> {
  if (within == null || within < 1 || within >= generation) return null;
  const name = before(app, within), asked = Date.now();
  let had = earlier.get(name);
  if (!had || had.now < generation) {
    for (const [gone, { until }] of earlier) if (until <= asked) { earlier.delete(gone); forget(gone); }
    const mine = had = { now: generation, until: Infinity, old: Promise.resolve<Published | null>(null) };
    earlier.set(name, mine);
    mine.old = (async () => {
      try {
        const said = await supervisor(env, app).before(within);
        mine.until = asked + (said?.holds ?? FINISHING_MS);
        return said && showBefore(app, said.old);
      } catch (e) {
        // (One that runs in an older appd keeps nothing of it, and nobody goes by it until the next release.)
        if (!unknown(e)) { if (earlier.get(name) === mine) earlier.delete(name); throw e; }
        mine.until = asked + FINISHING_MS;
        return null;
      }
    })();
  }
  const old = await had.old;
  return Date.now() < had.until ? old : null;
}
/** This run goes by another composition than its attempt began in: what it is refused for may not have been so for the one before it. */
export function moved(run: string): void { const mine = running.get(run); if (mine) mine.moved = true; }
/** For how long after another composition took the place of one the changes go by it that had begun: as long as whoever sent one asks again what
 *  became of it (`patience` in the SDKs for apps). Who cannot be reached asks no longer, and until then the clock has finished what they left. */
export const FINISHING_MS = 60_000;

/** What was written here in the last moment, by application. */
const written = new Map<string, Map<string, Seen>>();
const TOGETHER_MS = 50;
/** An entity was written, for the nth time: whoever watches it hears so, with whatever else is written here
 *  within a moment. (Everybody waits for that by themselves, and the first to wake tells it all: one that is
 *  stopped meanwhile keeps nobody from hearing.) */
export async function wrote(env: Env, app: string, key: string, write: Seen): Promise<void> {
  const had = written.get(app);
  if (had) had.set(key, write); else written.set(app, new Map([[key, write]]));
  await new Promise((on) => setTimeout(on, TOGETHER_MS));
  const all = written.get(app);
  written.delete(app);
  if (all) await Promise.all(allWatches(env, app).map((part) => part.changed([...all]).catch(() => { /* it has gone, and its connections with it: whoever had one asks again for everything */ })));
}
/** The requests going on here that read for a watch (by `look`), and how much each has seen of what it touched. */
export const reading = new Map<string, Map<string, Seen>>();
/** What records a request touched whose node takes copies of them with the answer (edge.ts, `along`), by its `replay` or its `look`: of a change
 *  those it wrote, of the screen behind it those it read. `users`: how many here add to them. Where a record is asked that is in another
 *  process, what it asked in turn is gathered there, and comes back with what it answers (entity.ts, `watched`): nobody is asked for it. */
const gathering = new Map<string, { names: Set<string>; users: number }>();
export const gathered = (key: string): Set<string> | undefined => gathering.get(key)?.names;
export async function gathers<T>(key: string, names: Set<string>, work: (names: Set<string>) => Promise<T>): Promise<T> {
  const mine = gathering.get(key) ?? { names, users: 0 };
  gathering.set(key, mine);
  mine.users++;
  try { return await work(mine.names); } finally { if (!--mine.users) gathering.delete(key); }
}
/** What `Who.watch` says of such a request, which is no watch of anybody's. */
export const ALONG = "_along";
