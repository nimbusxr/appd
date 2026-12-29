// What a component has done outside, and what it promised to undo (framework/core/src/outside.rs).
//
// The request this is for was written down before any of it ran (changes.ts), so nothing more
// is kept before a system outside is asked: a run that dies here is followed by another, which
// asks the same question under the same name.
//
// This runs in front of the objects (`ComponentContext`), where workerd holds back nothing: what a record wrote before it asks
// is kept by the time its question is here. So how long an answer may take counts from when it is asked.
import { waitUntil } from "cloudflare:workers";
import { ask, episodeOf } from "./core.ts";
import type { Step, Who } from "./core.gen.ts";
import { nap } from "./again.ts";
import { call } from "./context.ts";
import { changesOf, note, published, registry, running, SILENT_MS, withSecrets } from "./runtime.ts";
import type { Env, Handing } from "./runtime.ts";
import { taken } from "./taken.ts";

/** How long a system outside has to answer, and how often it is asked before the run stops and
 *  leaves it to another. */
const ANSWER_MS = 8_000, WAITS_MS = [200, 800, 0];
/** The same for a question that changes nothing there: whoever asks has something to go on with. (What it answers is told at once, also that it has no time: nobody asks that again.) */
const LOOK_MS = 3_000, LOOKS_MS = [200, 0];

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

/** `within`: the run in which it is asked, if there is one. */
export async function outside(env: Env, app: string, step: Extract<Step, { do: "outside" }>, within?: string): Promise<unknown> {
  // (What changes nothing has no run: nothing of it is asked again under the same name.)
  const { run, way } = step;
  let n = 0;
  if (run) { const { counts } = runOf(run), what = `outside|${step.by}`; n = counts.get(what) ?? 0; counts.set(what, n + 1); }
  const { name, method, url, headers, body, content_type, signed, looks, same } = ask({ op: "outsideQuestion", run, by: step.by, n, way, system: step.system, to: await withSecrets(env, step.to) as any, path: step.path, body: step.body ?? null });
  if (!same && within) varies(within);
  note({ outside: step.system, name });
  for (const wait of looks ? LOOKS_MS : WAITS_MS) {
    // Nobody is to ask the same beside it, as long as it may be answered.
    if (run && !looks) waitUntil(changesOf(env, app, run).asks(run).catch(() => {}));
    try {
      // (Before its time counts: who signs may have something to keep first, and until then nobody is asked anything.)
      const signs = signed ? await signature(env, step, name, url, body ?? "") : {};
      const r = await env.OUTSIDE.fetch(url, {
        method, redirect: "manual", signal: AbortSignal.timeout(looks ? LOOK_MS : ANSWER_MS), body,
        headers: { ...headers, ...(content_type && { "content-type": content_type }), ...(name && { "idempotency-key": name }), ...signs },
      });
      const said = await taken(r.body, ask({ op: "carries", path: "/" }).most), heard = ask({ op: "outsideHeard", way, status: r.status, body: said && new TextDecoder().decode(said) });
      if (heard.is === "answer") return heard.value;
      if (heard.is === "refusal") throw Object.assign(new Error(heard.message), { refused: true });
    } catch (e) { if ((e as any).refused) throw e; /* nobody heard an answer */ }
    if (wait) await nap(wait);
  }
  throw new Error(looks ? `[504] "${step.system}" does not answer` : `moving: "${step.system}" does not answer`);
}

/** Who asks, for a system that is to know it: this host's word, for this question, there and now. */
async function signature(env: Env, step: Extract<Step, { do: "outside" }>, name: string, url: string, body: string): Promise<Record<string, string>> {
  const at = new URL(url), time = Date.now(), person = encodeURIComponent(step.person ?? "");
  const message = ask({ op: "questionMessage", asked: { key: "", time, name, component: step.component, person, host: at.host, path: at.pathname + at.search, body, signature: "" } });
  const { key, signature } = await registry(env).signed(message);
  return { "x-appd-key": key, "x-appd-time": String(time), "x-appd-component": step.component, "x-appd-person": person, "x-appd-signature": signature };
}

/** Something a component said how to undo, should the request come to nothing. */
export interface Undo { id: string; app: string; by: string; entrypoint: string; method: string; args: unknown; who: Who; undoes: string; base: Handing["base"] }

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
  return promises.map((u, k) => ({ ...u, id: names[k], app, undoes: run.slice(0, run.lastIndexOf("#")), base: { at: mine!.handing.base.at, seed: `${mine!.handing.base.seed}~${names[k].split("~").at(-1)}` } })).reverse();
}
export async function undo(env: Env, ctx: Pick<ExecutionContext, "waitUntil">, u: Undo): Promise<void> {
  const run = `${u.id}#0.${crypto.randomUUID().slice(0, 8)}`;
  running.set(run, { handing: { base: u.base, given: { now: {}, uuid: {} } }, counts: new Map() });
  try {
    const now = await published(env, u.app);
    // Whichever version of the component is there by now.
    const there = Object.values(now.episodes).filter((e) => e!.entry === u.by).sort((a, b) => b!.seq - a!.seq)[0];
    if (!there) throw new Error(`${u.by} is no longer installed`);
    await call(env, ctx, u.app, episodeOf(u.app, there.key), u.entrypoint, u.method, u.args, { ...ask({ op: "assigned", app: u.app, who: u.who }), replay: run, undoes: u.undoes });
    await changesOf(env, u.app, u.id).undone(u.id);
  } finally { running.delete(run); }
}
