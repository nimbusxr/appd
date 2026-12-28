// Records are opened before a request gets to them.
//
// A record nobody has written yet has to become some process's, and that is written down in the
// bucket, under a condition, before anything else is done with it. A request that makes three,
// one after another, would wait for the bucket three times. But what
// they will be called is known well before: an id follows from what the request was begun with
// (runtime.ts, `nth`), and the next number of a sequence is asked for before it is used. So for each
// route this remembers which of the ids and answers of a run became names of records, and opens
// those of the next run as soon as their names are known, beside whatever the run is doing.
//
// It is a guess and changes nothing but the time. Opening a record does no operation on it, only
// what comes before the first one: some process has it, and the component that implements its kind
// owns it. Who gets it is decided where it always was. A wrong guess leaves a record such as
// somebody leaves who asks for one that does not exist, and is not made again.
import { nth, published, running } from "./runtime.ts";
import type { Env, Who } from "./runtime.ts";
import type { By } from "./entity.ts";

type Later = (promise: Promise<unknown>) => void;
/** Records whose names are what a run was given, between this and that. */
interface Named { app: string; episode: string; kind: string; merge: By["merge"]; scope: string; before: string; after: string }
/** For a route, in one generation of the composition and for one choice of variants (so that a
 *  record is opened by the component that will operate on it, and no other version of it): what
 *  gave a name ("uuid|<by>|<n>", "answer|<which call>|<n>"), and which records had it in theirs. */
const habits = new Map<string, Map<string, Map<string, Named>>>();
const ROUTES = 1000, SOURCES = 16, NAMES = 4;
/** A shorter one may be in a record's name by chance. */
const SHORTEST = 6, LONGEST = 200;

/** What is known of one run. `gave`: what it has been given so far that may be a name, and by
 *  what. `opened`: what was opened for it and it has not got to. */
export interface Ahead { route: string; generation: number; gave: Map<string, string>; opened: Map<string, { source: string; shape: string }> }

function open(env: Env, later: Later, ahead: Ahead, source: string, value: string): void {
  for (const [shape, named] of habits.get(ahead.route)?.get(source) ?? []) {
    const id = named.before + value + named.after, name = `${named.app}/${named.scope}/${named.kind}/${id}`;
    if (ahead.opened.has(name)) continue;
    ahead.opened.set(name, { source, shape });
    later(published(env, named.app).then(async (now) => {
      const episode = now.episodes[named.episode];
      if (episode && now.generation === ahead.generation) await env.ENTITY.get(env.ENTITY.idFromName(name)).ready({ app: named.app, episode, kind: named.kind, live: true, merge: named.merge }, id);
    }).catch(() => {}));
  }
}

/** A run of a request begins, by this component: open what its ids will name. */
export function begins(env: Env, later: Later, run: string, at: string, who: Who): void {
  const mine = running.get(run), { generation } = who, route = `${at}|${generation}|${JSON.stringify(who.chosen)}`;
  if (!mine) return;
  mine.ahead = { route, generation, gave: new Map(), opened: new Map() };
  for (const source of habits.get(route)?.keys() ?? []) {
    const id = /^uuid\|(.*)\|(\d+)$/.exec(source);
    if (id) open(env, later, mine.ahead, source, String(nth(mine.handing, "uuid", id[1], Number(id[2]))));
  }
}
/** The run was given this: the `n`th id for a component, or the answer to its `n`th call of one. */
export function gave(env: Env, later: Later, run: string, kind: "uuid" | "answer", by: string, n: number, value: unknown): void {
  const ahead = running.get(run)?.ahead;
  if (!ahead || typeof value !== "string" || value.length < SHORTEST || value.length > LONGEST) return;
  const source = `${kind}|${by}|${n}`;
  if (!ahead.gave.has(value)) ahead.gave.set(value, source);
  open(env, later, ahead, source, value);
}
/** The run got to this record. */
export function reached(run: string, app: string, step: { name: string; episode: string; kind: string; id: string; merge?: By["merge"] }): void {
  const ahead = running.get(run)?.ahead;
  if (!ahead || ahead.opened.delete(step.name)) return;
  for (const [value, source] of ahead.gave) {
    const at = step.id.indexOf(value);
    if (at < 0) continue;
    if (!habits.has(ahead.route)) {
      if (habits.size >= ROUTES) habits.clear();
      habits.set(ahead.route, new Map());
    }
    const known = habits.get(ahead.route)!, names = known.get(source) ?? new Map<string, Named>();
    const before = step.id.slice(0, at), after = step.id.slice(at + value.length), scope = step.name.slice(app.length + 1, -(step.kind.length + step.id.length + 2));
    const shape = JSON.stringify([step.episode, step.kind, before, after]);
    if (names.size < NAMES && (known.has(source) || known.size < SOURCES)) known.set(source, names.set(shape, { app, episode: step.episode, kind: step.kind, merge: step.merge ?? null, scope, before, after }));
    return;
  }
}
/** It got to its end, and what it did not get to was not needed. */
export function ends(run: string): void {
  const ahead = running.get(run)?.ahead, known = habits.get(ahead?.route ?? "");
  for (const { source, shape } of ahead?.opened.values() ?? []) {
    known?.get(source)?.delete(shape);
    if (!known?.get(source)?.size) known?.delete(source);
  }
}
