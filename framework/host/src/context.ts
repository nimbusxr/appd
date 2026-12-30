// The context: the single mediator between a component and everything outside it.
//
// Whoever calls a component hands it its one way out: a function made for that call, which knows which
// episode asks, and for whom. (An entity stays, whoever calls it. It has a stub of the entrypoint
// below, whose hidden props name its episode, and says itself for whom it asks.) Every request the
// component makes arrives here. The core decides it (framework/core/src/context.rs): it is checked against the
// published composition, a capability is resolved through that episode's committed view, an episode that
// has left is refused. What comes back is the one thing to do, and this does it.
//
// What a component asks and is told is text all the way, from one guest's memory to the next. Between two
// isolates that is one copy; values would be taken apart and put together again at each step.
//
// For somebody who only looks a component is not run where it would be told what it was told before: then it is asked
// here what it would ask, and what it said is said again (remembered.ts).
import { WorkerEntrypoint } from "cloudflare:workers";
import { ask, episodeOf, once } from "./core.ts";
import type { EpisodeView, Step } from "./core.gen.ts";
import { away, why, WORD } from "./again.ts";
import { says } from "./logs.ts";
import { ALONG, changesOf, componentOf, gathered, goesBy, ledgerOf, looks, moved, note, nth, published, reading, remembered, running, stopped, supervisor, sweeps, traced, watchOf } from "./runtime.ts";
import { Lines } from "./lines.ts";
import { outside, promise, silent, stillCounts, varies } from "./outside.ts";
import { gave, reached } from "./ahead.ts";
import { letIn } from "./tools.ts";
import { Question, Says } from "./remembered.ts";
import type { Ran, Told } from "./remembered.ts";
import type { Env, Published, Who } from "./runtime.ts";

/** How many events one request tells of, at most: they are kept in one step with the news that it is over. */
const EVENTS = 100;
/** What of a request's context is used here: something may go on after its answer. */
type Later = Pick<ExecutionContext, "waitUntil">;

const ok = (value: unknown): Told => `{"ok":${JSON.stringify(value ?? null)}}`;
const refused = (message: string): Told => JSON.stringify({ error: { message } });

/** Calls an episode's component for somebody. What it says, as whoever called it is told: it may have refused. That it
 *  broke, or could not be reached, is raised. `known`: what is known already of the question this answers. */
export async function called(env: Env, ctx: Later, app: string, ep: EpisodeView, entrypoint: string, method: string, args: unknown, who: Who, known: Known | null = null): Promise<Says> {
  const request = known?.request ?? JSON.stringify({ kind: "call", entrypoint, method, args }), component = componentOf(env, app, ep), subject = who.subject ?? null;
  if (known) known.request = request;
  // What it says on a connection it opened is said there, and goes no other way.
  const { replay } = who, lines = new Lines(replay ? async () => { goesOn(replay); if (silent(replay)) await stillCounts(env, app, replay); } : null), way = (asks: (text: string) => Promise<Told>) => async (text: string) => lines.hears(text) ?? asks(text);
  if (!who.look || who.replay) {
    const tell = (asked: string) => told(env, ctx, app, ep.key, new Question(asked), who, lines), asks = way(tell);
    /** What happened comes with whatever the component asks next, or with its answer (shim.js.txt). What cannot be told so ends it. */
    const happen = async (all: string[]) => { for (const one of all) { const { error } = JSON.parse(await tell(one)); if (error) throw new Error(error.message); } };
    try {
      const is = await component.invoke(request, async (asked: string | null, happened?: string[]) => { if (happened) await happen(happened); return asked === null ? ok(null) : asks(asked); }, !!who.replay, subject);
      if (typeof is === "string") return new Says(`{"ok":${is}}`);
      await happen(is.happened);
      return new Says(`{"ok":${is.is}}`);
    } finally { lines.close(); }
  }
  sweeps(ctx);
  let runs: string | null = null;
  const said = await remembered(env).call({
    episode: `${app}|${ep.key}`, build: ep.artifact.digest, what: `${entrypoint}.${method}`, request,
    answers: async (question) => (question.here ? here(question, subject) : told(env, ctx, app, ep.key, question, who, lines)),
    runs: async (handed, answers, why) => {
      runs = why;
      const ran = ranOf(await component.look(request, handed.length ? handed.flat() : null, way(answers), subject).finally(() => lines.close()), handed.length);
      if (ran.never) runs = `it asks for something that is another each time: ${ran.never}`;
      return ran;
    },
    logs: (line) => says("info", line, { app, component: ep.entry, artifact: `${ep.artifact.name}@${ep.artifact.version}` }),
    differs: (how) => ctx.waitUntil(supervisor(env, app).unlike({ build: ep.artifact.digest, artifact: `${ep.artifact.name}@${ep.artifact.version}`, component: ep.entry, asked: `${entrypoint}.${method}`, how }).catch(() => { /* another thread will find out */ })),
  });
  note({ runs: runs ?? "no: it was told the same as before" });
  return said;
}
/** The same, for whoever goes by the answer here. */
export async function call(...all: Parameters<typeof called>): Promise<any> {
  const { ok, error } = JSON.parse((await called(...all)).told);
  if (error) throw new Error(error.message);
  return ok;
}
/** What a component's isolate says of a run for somebody who only looks (shim.js.txt, `look`). */
function ranOf(said: string | (Omit<Ran, "told"> & { is?: string; failed?: string }), handed: number): Ran {
  if (typeof said === "string") return { told: `{"ok":${said}}`, used: handed, here: [], logs: [], never: null, dice: false };
  // Something it needed could not be reached, and it says so: whoever called it is to know that it is that.
  if (said.failed !== undefined && away({ message: said.failed })) throw new Error(said.failed);
  return { ...said, told: said.failed === undefined ? `{"ok":${said.is}}` : refused(said.failed) };
}
/** What its isolate would answer by itself (`basics` there), as it would. */
function here(question: Question, subject: string | null): Told {
  const { op, to } = (question.known ??= JSON.parse(question.text)), now = Date.now();
  return ok(op === "now" ? now - (now % to) : subject);
}

/** What was worked out of a question that is kept with the answers to it: what the core made of it, for one composition
 *  and one side of it, and what whoever it leads to is asked. */
interface Known { asks: any; generation?: number; side?: string; step?: Step; request?: string }

/** A run that was stopped does nothing more, whatever its components make of that. */
function goesOn(run?: string): void { if (run && stopped.has(run)) throw new Error(`${WORD[stopped.get(run)!]}: this run could not reach something, and does nothing more`); }

/** What a component is told of what it asked. */
async function told(env: Env, ctx: Later, app: string, episode: string, question: Question, who: Who | null, lines: Lines | null = null): Promise<Told> {
  try { return await traced("asks", () => dispatched(env, ctx, app, episode, (question.known ??= { asks: JSON.parse(question.text) }), who, lines)); } catch (e) {
    return refused((e as Error)?.message ?? String(e));
  }
}

export class ComponentContext extends WorkerEntrypoint<Env> {
  async dispatch(request: any, from: Who | null): Promise<unknown> {
    const { app, episode } = (this.ctx as any).props as { app: string; episode: string };
    try {
      const { ok, error } = JSON.parse(await dispatched(this.env, this.ctx, app, episode, { asks: request }, from));
      if (error) throw new Error(error.message);
      return ok;
    } finally {
      // Where the request entered somewhere else, its entity is the only one here to hear that it goes no further.
      if (from?.replay && !running.has(from.replay)) stopped.delete(from.replay);
    }
  }
}

/** What the core said of the things components ask for again and again: whom they reach when they use a capability,
 *  ask themselves or call something registered back, and what is registered. It goes by the composition, by which
 *  component asks, and by which side of the split ones, and which conditions, whoever it asks for has. What a
 *  call hands on is no part of it. (framework/core/src/context.rs, `step`, says so, and tests it.) */
const SAME = new Set(["call", "own", "invokeEntry", "entries"]);
const sides = new WeakMap<Who, string>();
const sideOf = (who: Who): string => {
  let side = sides.get(who);
  if (side === undefined) sides.set(who, side = JSON.stringify([who.chosen, who.holds]));
  return side;
};
function stepOf(app: string, now: Published, episode: string, known: Known, who: Who | null, within?: number): Step {
  const request = known.asks, asked = (): Step => ask({ op: "context", app, episode, request, who, now: Date.now(), within });
  // One that has left goes by the time as well.
  if (!SAME.has(request.op) || who?.generation !== now.generation || !now.episodes[episode]) { known.request = undefined; return asked(); }
  const side = sideOf(who), stays = (step: Step) => step.do === "value" || (step.do === "invoke" && !!now.episodes[step.episode]);
  let step = known.generation === now.generation && known.side === side ? known.step : undefined;
  if (!step) {
    const { args, ...rest } = request;
    step = once(now, JSON.stringify([episode, side, rest]), asked, stays);
    Object.assign(known, { generation: now.generation, side, step: stays(step) ? step : undefined, request: undefined });
  }
  return step.do === "invoke" ? { ...step, args: request.args ?? [], who } : step;
}

async function dispatched(env: Env, ctx: Later, app: string, episode: string, asked: Known, from: Who | null, lines: Lines | null = null): Promise<Told> {
  const run = from?.replay;
  goesOn(run);
  try {
    const told = await done(env, ctx, app, episode, asked, from, lines);
    // Whoever was asked may have made do without it, and says that all is well.
    goesOn(run);
    return told;
  } catch (e) {
    if (!away(e)) throw e;
    const was = why(e);
    if (run) stopped.set(run, was);
    if (from?.look && looks.has(from.look)) looks.set(from.look, was);
    throw new Error(`${WORD[was]}: ${(e as Error).message}`);
  }
}
async function done(env: Env, ctx: Later, app: string, episode: string, asked: Known, from: Who | null, lines: Lines | null): Promise<Told> {
  const run = from?.replay, now = await published(env, app, !run), old = run ? await goesBy(env, app, from!.generation, now) : null;
  if (run && !old && from!.generation !== now.generation) moved(run);
  const later = (p: Promise<unknown>) => ctx.waitUntil(p);
  /** Which time this is in this run, of something it may ask for more than once. */
  const nthOf = (what: string): number => {
    const counts = running.get(run!)!.counts, n = counts.get(what) ?? 0;
    counts.set(what, n + 1);
    return n;
  };
  const step = stepOf(app, old ?? now, episode, asked, from, old?.generation);
  note({ component: episode, does: step.do, to: "episode" in step && step.do === "invoke" ? `${step.episode} ${step.entrypoint}.${step.method}` : step.do === "entity" ? `${step.name} ${step.method}` : undefined, run: from?.replay, place: env.PLACE });
  if (run && ["entity", "outside", "connect"].includes(step.do) && silent(run)) await stillCounts(env, app, run);
  switch (step.do) {
    case "value":
      // (What the core said of a composition is there once: so is this.)
      return ((step as { told?: Told }).told ??= ok(step.value));
    case "invoke": {
      const { told } = await called(env, ctx, app, episodeOf(app, step.episode, old ?? undefined), step.entrypoint, step.method, step.args, step.who, asked);
      if (run && told.startsWith('{"ok":"') && running.has(run)) {
        const call = `${step.episode} ${step.entrypoint}.${step.method}`;
        gave(env, later, run, "answer", call, nthOf(`answer|${call}`), JSON.parse(told).ok);
      }
      return told;
    }
    case "entity": {
      if (run) reached(run, app, step);
      const stub = env.ENTITY.get(env.ENTITY.idFromName(step.name)), { watch, look } = step.who;
      const by = { app, episode: episodeOf(app, step.episode, old ?? undefined), kind: step.kind, live: step.live, merge: step.merge ?? null, carried: step.carried };
      if (!watch) return ok(await stub.invoke(by, step.id, step.method, step.args, step.who));
      const { seen, wrote, asked = [], value, failed } = await stub.watched(by, step.id, step.method, step.args, step.who), mine = reading.get(look ?? "");
      // Whoever asked for it takes copies with the answer: of what a change wrote, and of what the screen behind it read. (An older
      // appd does not say whether it wrote.)
      const along = gathered(run ?? look ?? "");
      for (const name of along ? asked.concat(!run || wrote !== false ? step.name : []) : []) along!.add(name);
      // A request that reads for a watch leaves a note of every entity it touches, and how much of it it has seen: with
      // whoever began it, who tells of all of them at the end, or, where that is another process, there.
      if (watch === ALONG) { /* it is for no watch */ }
      else if (!mine) await watchOf(env, app, watch).noted(watch, [[step.name, seen]]);
      else if (!mine.has(step.name)) mine.set(step.name, seen);
      if (failed !== undefined) throw new Error(failed);
      return ok(value);
    }
    case "hold":
      return ok(await supervisor(env, app).hold(step.entry, step.id));
    case "release":
      return ok(await supervisor(env, app).release(step.entry, step.id));
    case "input": {
      if (!step.replay || (step.kind !== "now" && step.kind !== "uuid")) return ok(null);
      const mine = step.within ? undefined : running.get(step.replay);
      // Within an entity, which may be in another process: where the change is kept, it is counted for all of them.
      if (!mine) return ok(await changesOf(env, app, step.replay).next(step.replay, step.kind, step.by));
      const n = nthOf(`${step.kind}|${step.by}`), given = nth(mine.handing, step.kind, step.by, n);
      if (step.kind === "uuid") gave(env, later, step.replay, "uuid", step.by, n, given);
      return ok(given);
    }
    case "outside":
      return ok(await outside(env, app, step, run, from?.look));
    case "connect":
      if (run) varies(run, true);
      return ok(await lines!.open(env, step));
    case "assistants":
      return ok(await letIn(env, app, step.scope, step.subject, step.cut));
    case "undo":
      return ok(promise(step));
    case "count": {
      if (!step.run) return ok(null);
      const mine = running.get(step.run);
      if (!mine) throw new Error("moving: the run this is part of is over");
      (mine.said ??= []).push({ name: step.name, amount: step.amount, counted: { ...step.counted, arms: { ...step.counted.arms, ...mine.arms } } });
      return ok(null);
    }
    case "event": {
      if (!step.run) return ok(null);
      const mine = running.get(step.run);
      if (!mine) throw new Error("moving: the run this is part of is over");
      if ((mine.events ??= []).push(step.event) > EVENTS) throw new Error(`one request tells of ${EVENTS} events at most`);
      return ok(null);
    }
    case "again": {
      const mine = running.get(step.run);
      if (!mine) throw new Error("moving: the run this is part of is over");
      mine.again = Math.min(mine.again ?? Infinity, step.seconds);
      return ok(null);
    }
    case "sequence":
      return ok(await ledgerOf(env, app).number(step.replay ?? null, step.key));
  }
}
