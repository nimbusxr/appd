// What a component has done outside, and what it promised to undo (framework/core/src/outside.rs).
//
// The request this is for was written down before any of it ran (changes.ts), so nothing more
// is kept before a system outside is asked: a run that dies here is followed by another, which
// asks the same question under the same name.
//
// Where the request ran at a node before, which asked by itself while it was cut off, a component is told here what it was told there, and nobody is asked
// again (`toldThere`). What was done there and comes to nothing here is for a person to look at (`leftOver`). And a system that this host has no address for is asked
// by a machine that the operator enrolled to (`passedOn`, questions.ts). After a change to either: node --test framework/host/outside.test.mjs
//
// This runs in front of the objects (`ComponentContext`), where workerd holds back nothing: what a record wrote before it asks
// is kept by the time its question is here. So how long an answer may take counts from when it is asked.
import { waitUntil } from "cloudflare:workers";
import { ask, episodeOf } from "./core.ts";
import type { AskedOutside, Heard, Step, Untaken, Who } from "./core.gen.ts";
import { nap } from "./again.ts";
import { tells } from "./authorities.ts";
import { fleetOf } from "./conditions.ts";
import { call } from "./context.ts";
import type { Changes } from "./changes.ts";
import type { Came } from "./questions.ts";
import { cameBy, changesOf, note, published, nowAndBefore, questionsOf, registry, running, SILENT_MS, withSecrets } from "./runtime.ts";
import type { Env, Handing } from "./runtime.ts";
import { sometimes } from "./logs.ts";
import { taken } from "./taken.ts";
import { asks, OursRefused, Refused } from "./tls.ts";

/** How long a system outside has to answer, and how often it is asked before the run stops and
 *  leaves it to another. */
const ANSWER_MS = 8_000, WAITS_MS = [200, 800, 0];
/** The same for a question that changes nothing there: whoever asks has something to go on with. (What it answers is told at once, also that it has no time: nobody asks that again.) */
const LOOK_MS = 3_000, LOOKS_MS = [200, 0];
/** For how long a machine is looked for that asks a system in the place of this host, how often, and how long one has to take a question. (Whoever only looks waits for
 *  LOOK_MS.) */
const THERE_MS = 8_000, ROUND_MS = 400, TAKES_MS = 2_000;

const runOf = (run: string) => {
  const mine = running.get(run);
  if (!mine) throw new Error("moving: the run this is part of is over");
  return mine;
};

/** Has it been so long that somebody may take this run to be gone? Half of the time they wait: what it does next is over before the
 *  other half is. */
export const silent = (run: string): boolean => { const heard = running.get(run)?.heard; return heard !== undefined && Date.now() - heard > SILENT_MS / 2; };
/** Then it asks whether it still counts, before it does anything more: its attempt may have come to nothing, and the next one is
 *  given the same ids. (What an entity does by itself in one long operation is not stopped.) */
export async function stillCounts(env: Env, app: string, run: string): Promise<void> {
  const now = Date.now();
  if (!(await changesOf(env, app, run).stillCounts(run))) throw new Error("moving: this run was given up, and does nothing more");
  runOf(run).heard = now;
}

/** This run is told what another run of the change may be told otherwise. `line`: and nothing it says there is done once. */
export function varies(run: string, line = false): void { const mine = running.get(run); if (mine) Object.assign(mine, { varies: true, ...(line && { line }) }); }

type Asks = Extract<Step, { do: "outside" }>;
/** More than any request asks. */
const BESIDE = 1_000_000;
const idempotent = (to: unknown): boolean => (to as { idempotent?: unknown } | null)?.idempotent === true;

/** `within`: the run in which it is asked, if there is one, and `look` what it is part of if there is none. */
export async function outside(env: Env, app: string, step: Asks, within?: string, look?: string): Promise<unknown> {
  // (What changes nothing has no run: nothing of it is asked again under the same name.)
  const { run, way } = step;
  let n = 0;
  if (run) { const { counts } = runOf(run), what = `outside|${step.by}`; n = counts.get(what) ?? 0; counts.set(what, n + 1); }
  const there = within ? toldThere(within, step, n) : null;
  if (there && "value" in there) return there.value;
  if (!step.at_origin) return passedOn(env, app, step, n, there?.name, within, look);
  const question = (to: unknown) => ask({ op: "outsideQuestion", run, by: step.by, n, way, system: step.system, to: to as any, path: step.path, body: step.body ?? null });
  let asked = question(await withSecrets(env, step.to));
  const { looks, same } = asked, name = there?.name ?? asked.name;
  if (!same && within) varies(within);
  note({ outside: step.system, name });
  let how = asked.tls && await tells(env, asked.tls, looks), first: Heard | null = null;
  // It did not take that one, and did nothing. Is there another? Then it is asked the same with that (framework/core/src/outside.rs, `next`).
  const untaken: Untaken = { keys: [], certificates: [] };
  const another = async (what: keyof Untaken, one: string | null | undefined): Promise<boolean> => {
    if (typeof one !== "string") return false;
    untaken[what].push(one);
    const next = ask({ op: "outsideNext", system: step.system, to: step.to, ...await nowAndBefore(env, step.to), untaken });
    if (!next) return false;
    sometimes(next.says, { app, component: step.component });
    asked = question(next.to);
    how = asked.tls && await tells(env, asked.tls, looks);
    return true;
  };
  const waits = looks ? LOOKS_MS : WAITS_MS;
  for (let i = 0; i < waits.length;) {
    const { method, url, headers, body, content_type, signed, untaken_at, key, tls } = asked;
    // Nobody is to ask the same beside it, as long as it may be answered.
    if (run && !looks) waitUntil(changesOf(env, app, run).asks(run).catch(() => {}));
    try {
      // (Before its time counts: who signs may have something to keep first, and until then nobody is asked anything.)
      const signs = signed ? await signature(env, step, name, url, body ?? "") : {};
      const r = await asks(env, how, url, {
        method, redirect: "manual", signal: AbortSignal.timeout(looks ? LOOK_MS : ANSWER_MS), body: body ?? undefined,
        headers: { ...headers, ...(content_type && { "content-type": content_type }), ...(name && { "idempotency-key": name }), ...signs },
      });
      const said = await taken(r.body, ask({ op: "carries", path: "/" }).most);
      let heard = ask({ op: "outsideHeard", way, status: r.status, body: said && new TextDecoder().decode(said) });
      if (r.status === untaken_at) {
        // (Where it takes none of them, the component hears what it said of the first.)
        heard = first ??= heard;
        if (await another("keys", key)) continue;
      }
      if (heard.is === "answer") return heard.value;
      if (heard.is === "refusal") throw Object.assign(new Error(heard.message), { refused: true });
    } catch (e) {
      if ((e as any).refused) throw e;
      // (Nothing was done there, and it would be the same the next time.)
      if (e instanceof OursRefused && await another("certificates", tls?.certificate)) continue;
      if (e instanceof Refused) throw new Error(`[502] no encrypted connection to "${step.system}" comes about: ${e.message}`);
      /* nobody heard an answer */
    }
    const wait = waits[i++];
    if (wait) await nap(wait);
  }
  throw new Error(looks ? `[504] "${step.system}" does not answer` : `moving: "${step.system}" does not answer`);
}

/** What a component is told that asks what was asked already where its request ran before (framework/core/src/outside.rs, `before`). `name`: nobody knows what became of
 *  it there, and it may be asked again, under this name, or it was not asked there, and this is a name that nothing else has. Null: it is asked as ever. */
function toldThere(run: string, step: Asks, n: number): { value: unknown } | { name: string } | null {
  const mine = runOf(run), { outside: all, undid = [], from, unheard } = mine.handing;
  if (!all?.length) return null;
  // It is a claim already: nothing more is done for it, whatever the component makes of that.
  if (mine.otherwise && !step.looks) throw new Error(mine.otherwise);
  const { by, system, way, path } = step, body = step.body ?? null, print = ask({ op: "outsidePrint", system, way, path, body }), once = idempotent(step.to);
  const used = (mine.used ??= [...undid]), before = ask({ op: "outsideBefore", all, used, by, system, print, way, idempotent: once });
  if (before.is === "otherwise") throw new Error(mine.otherwise = before.message);
  if (before.is !== "no") used.push(before.at);
  let name = step.run && asPassed(step, n).name;
  if (name) {
    // A run of this host that had not heard of the node yet may have asked it too, or had it asked by this machine. (The node itself says the same of it each time. But where
    // it had not asked it by itself, it may have done it for that run.)
    const had = unheard?.[name], taken = before.is === "no" && !had && all.some((asked) => asked.name === name), here = step.at_origin ? !!unheard : had?.some((one) => one !== from || before.is === "refusal");
    if (here && !step.looks && (before.is === "no" ? taken : before.is === "refusal" || !once)) (mine.twice ??= []).push({ by, system, print, changes: true, name, heard: { is: "nothing" } });
    // It is the nth that is asked here. What was the nth there was something else, and whoever was asked that knows it by this name.
    name = taken ? asPassed(step, n + BESIDE).name : null;
  }
  switch (before.is) {
    case "no": return name ? { name } : null;
    case "again": return { name: before.name };
    case "refusal": throw new Error(before.message);
    case "answer": return { value: before.value };
  }
}
/** Which of what was asked there is undone if this run comes to nothing: what a component was told that promised to undo what it did. (It says what is to be undone,
 *  and not which question that was.) */
const undone = (run: string, by?: string): number[] => {
  const { used = [], undo = [], handing } = running.get(run)!;
  return used.filter((at) => { const asked = handing.outside![at]!.by; return !handing.undid?.includes(at) && (by === undefined ? undo.some((u) => u.by === asked) : by === asked); });
};
/** At the end of a run, or, where `went` is false, of one that came to nothing: what was done outside where its request ran before, and for nothing that is known here.
 *  Somebody has to hear of it. Null: there is no such thing. */
export function leftOver(run: string, went: boolean): string | null {
  const { handing: { outside: all, undid = [] }, used = undid, twice = [] } = running.get(run)!;
  return all?.length ? ask({ op: "outsideLeft", all: [...all, ...twice], used: went ? used : [...undid, ...undone(run)] }) : null;
}

/** A node did a change by itself (`node`) which was done here as well, and which was answered with `status` here. `all`: what it was told outside meanwhile. Which of it was done
 *  for nothing, as `leftOver`. */
export async function doneBesides(env: Env, app: string, id: string, node: string | null, all: AskedOutside[], status: number): Promise<string | null> {
  const known = all.some(({ changes }) => changes) ? await changesOf(env, app, id).outsideOf(id) as ReturnType<Changes["outsideOf"]> : null;
  if (!known) return null;
  const left = (used: number[]) => ask({ op: "outsideLeft", all, used });
  // The runs here went by what this node was told. (What was left over was written down with the answer, unless another run gave that.)
  if (known.from !== null && known.from === node) return status < 400 ? null : known.over === undefined ? left(known.undid) : known.over;
  if (status >= 400) return left([]);
  // What was asked here under the same name was done once, if the system knows the name, or if it was this machine that this host had ask it.
  const { episodes } = await published(env, app), names = new Set<string>();
  for (const by of new Set(all.map((asked) => asked.by))) all.forEach((_, n) => names.add(ask({ op: "outsidePassed", run: `${id}#${known.attempt}.0`, by, n, scope: "", way: "changes", system: "", to: {}, path: "/", body: null, elseAs: "" }).name));
  const once = ({ by, system, name }: AskedOutside) => {
    const to = (Object.values(episodes).find((ep) => ep!.entry === by)?.config as any)?.outside?.[system], had = known.passed[name];
    return had?.includes(node ?? "") || (idempotent(to) && (!!had || known.names.includes(name) || ((to.url ?? to.tcp ?? null) !== null && names.has(name))));
  };
  return left(all.flatMap((asked, at) => (once(asked) ? [at] : [])));
}

const asPassed = (step: Asks, n: number) => ask({ op: "outsidePassed", run: step.run, by: step.by, n, scope: step.scope, way: step.way, system: step.system, to: step.to, path: step.path, body: step.body ?? null, elseAs: crypto.randomUUID() });
/** It is asked by a machine that the operator enrolled to ask that system. Which one is written down before it is given a question that changes something, and as long as that
 *  one may have done it nobody else is asked, unless that does no harm (framework/core/src/outside.rs, `whom`). `named`: under which name it was asked before. */
async function passedOn(env: Env, app: string, step: Asks, n: number, named: string | undefined, within: string | undefined, look: string | undefined): Promise<unknown> {
  const { system, scope, looks } = step, run = step.run!, mine = within ? running.get(within) : undefined, question = asPassed(step, n), { idempotent } = question, name = (question.name = named ?? question.name);
  const changes = looks ? null : changesOf(env, app, run), nodes = [...(await fleetOf(env, app, looks)).nodes.values()], through = mine?.through ?? cameBy.get(look ?? "") ?? null;
  const silence = `${looks ? "[504]" : "moving:"} "${system}" does not answer`, no = new Set<string>();
  note({ outside: system, name });
  if (changes) waitUntil(changes.asks(run).catch(() => {})); else if (within) varies(within);
  let had = mine?.handing.passed?.[name] ?? null, why = `[503] offline: no machine that asks "${system}" is connected`;
  // The one that may have done it was removed, or is to ask nothing any more: what it heard nobody will ever say. (So whoever looks after them can end the wait.)
  if (had && !idempotent && !nodes.some(({ key, asks }) => key === had && asks?.length)) {
    if (within) varies(within);
    throw new Error(ask({ op: "outsideUnknown", system }));
  }
  for (const until = Date.now() + (looks ? LOOK_MS : THERE_MS); ; await nap(ROUND_MS)) {
    const whom = ask({ op: "outsideWhom", nodes, scope, system, through, had, idempotent }).filter((key) => !no.has(key));
    for (const key of whom) {
      const machine = questionsOf(env, app, key);
      if (!(await machine.there().catch(() => false))) continue;
      if (changes) {
        const to = await changes.passes(run, name, key, idempotent) as ReturnType<Changes["passes"]>;
        if (to === null) throw new Error("moving: this run was given up, and does nothing more");
        if (typeof to === "object") { varies(run); throw new Error(to.why); }
        had = to;
        // (Another run of this change had somebody else asked.)
        if (had !== key) break;
        if (mine) mine.asked = key;
      }
      const came = await machine.asks(question, looks, TAKES_MS, looks ? LOOK_MS : ANSWER_MS).catch(() => ({ is: "late" })) as Came;
      if (came.is === "answer") return came.value;
      if (came.is === "late" || (came.is === "nothing" && looks)) throw new Error(silence);
      if (came.is === "nothing" && !idempotent) throw new Error(ask({ op: "outsideUnknown", system }));
      if (came.is === "refusal" && !came.message.startsWith("[503]")) throw new Error(came.message);
      // Where it does no harm another may be asked too, whatever became of it there. Otherwise only if it was certainly not asked.
      if (came.is !== "nobody") no.add(key);
      if (came.is === "refusal") why = came.message;
      if (changes && came.is !== "nothing" && !(await changes.frees(run, name, key, came.is === "refusal")) && !idempotent) break;
      had = null;
    }
    if (whom.every((key) => no.has(key)) || Date.now() >= until) break;
  }
  // It may have been asked all the same: of a machine that is not there now, before this run, or that does not know what became of it.
  if (changes && !(await changes.without(run, name, why))) throw new Error(silence);
  if (within) varies(within);
  throw new Error(why);
}

/** Who asks, for a system that is to know it: this host's word, for this question, there and now. */
async function signature(env: Env, step: Asks, name: string, url: string, body: string): Promise<Record<string, string>> {
  const at = new URL(url), time = Date.now(), person = encodeURIComponent(step.person ?? "");
  const message = ask({ op: "questionMessage", asked: { key: "", time, name, component: step.component, person, host: at.host, path: at.pathname + at.search, body, signature: "" } });
  const { key, signature } = await registry(env).signed(message);
  return { "x-appd-key": key, "x-appd-time": String(time), "x-appd-component": step.component, "x-appd-person": person, "x-appd-signature": signature };
}

/** Something a component said how to undo, should the request come to nothing. `brought`: what of that was asked where the request ran before (`Handing.outside`).
 *  `through`: the machine that is asked first to undo it, which did it, or is where the request was made. */
export interface Undo { id: string; app: string; by: string; entrypoint: string; method: string; args: unknown; who: Who; undoes: string; base: Handing["base"]; brought?: number[]; through?: string }

export function promise(step: Extract<Step, { do: "undo" }>): null {
  // A request that only looks did nothing.
  if (!step.run) return null;
  const mine = runOf(step.run);
  (mine.undo ??= []).push({ by: step.by, entrypoint: step.entrypoint, method: step.method, args: step.args, who: step.who });
  return null;
}
/** What a run that came to nothing leaves to be undone, the last of it first. Each is a change
 *  of its own: it has an id, happens once, and is tried until it is done. */
export function owed(app: string, run: string): Undo[] {
  const mine = running.get(run), promises = mine?.undo ?? [];
  if (!promises.length) return [];
  const names = ask({ op: "undoneAs", run, promises: promises.map(({ by, entrypoint, method, args }) => ({ by, entrypoint, method, args: args as any })) });
  const through = mine!.asked ?? mine!.through, brought = (by: string) => { const all = undone(run, by); return all.length ? { brought: all } : {}; };
  return promises.map((u, k) => ({ ...u, ...brought(u.by), ...(through && { through }), id: names[k], app, undoes: run.slice(0, run.lastIndexOf("#")), base: { at: mine!.handing.base.at, seed: `${mine!.handing.base.seed}~${names[k].split("~").at(-1)}` } })).reverse();
}
export async function undo(env: Env, ctx: Pick<ExecutionContext, "waitUntil">, u: Undo): Promise<void> {
  const run = `${u.id}#0.${crypto.randomUUID().slice(0, 8)}`;
  running.set(run, { handing: { base: u.base, given: { now: {}, uuid: {} } }, through: u.through, counts: new Map() });
  try {
    const now = await published(env, u.app);
    // Whichever version of the component is there by now.
    const there = Object.values(now.episodes).filter((e) => e!.entry === u.by).sort((a, b) => b!.seq - a!.seq)[0];
    if (!there) throw new Error(`${u.by} is no longer installed`);
    await call(env, ctx, u.app, episodeOf(u.app, there.key), u.entrypoint, u.method, u.args, { ...ask({ op: "assigned", app: u.app, who: u.who }), replay: run, undoes: u.undoes });
    await changesOf(env, u.app, u.id).undone(u.id);
  } finally { running.delete(run); }
}
