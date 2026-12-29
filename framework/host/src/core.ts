// The host core, as this host uses it.
//
// The core is Rust (framework/core/, with the composition engine inside it) compiled to one WebAssembly
// module with no imports. Everything this host decides is decided there: which route serves a
// request and for whom, what a component may ask of the world, whether a request made at a
// node may be applied, what a node may be given, whether an artifact may be published. This
// file is the plumbing for asking it; the files around it store, send and call.
//
// The core keeps the published composition of each application it has been shown, so a
// request is decided against it without sending it again. It keeps the newest few: asked
// about one it has dropped, it says so, and it is shown again from what is kept here.
import module from "./core.wasm";
import type { EpisodeView, Published, Request, Results, Share } from "./core.gen.ts";

interface Exports {
  memory: WebAssembly.Memory;
  core_alloc(length: number): number;
  core_call(pointer: number, length: number): number;
  core_open(pointer: number, length: number): number;
  core_ask(pointer: number, length: number): number;
  core_written(): number;
  core_limited(pointer: number, length: number, steps: number, megabytes: number): number;
  core_result(): number;
}

const instance = () => new WebAssembly.Instance(module, {}).exports as unknown as Exports;
const core = instance();
const encoder = new TextEncoder();
const decoder = new TextDecoder();

/** Hand bytes to an instance of it. */
function hand(to: Exports, bytes: Uint8Array): [pointer: number, length: number] {
  const pointer = to.core_alloc(bytes.length);
  new Uint8Array(to.memory.buffer).set(bytes, pointer);
  return [pointer, bytes.length];
}
/** What it answered, where it is: gone with the next call. */
function answered(by: Exports, length: number): Uint8Array {
  return new Uint8Array(by.memory.buffer, by.core_result(), length);
}
const exchange = (request: unknown): any => JSON.parse(decoder.decode(answered(core, core.core_call(...hand(core, encoder.encode(JSON.stringify(request)))))));

/** A component's code, made to count what it does and held to what it may take (framework/core/src/limits.rs). An instance of
 *  the core does it that is gone afterwards: it needs some times as much memory as there is code, and never gives it back. */
export function limited(code: Uint8Array, may: Share): Uint8Array {
  const own = instance(), length = own.core_limited(...hand(own, code), may.steps, may.memory), said = answered(own, Math.abs(length)).slice();
  if (length < 0) throw new Error(`the component cannot be held to its limits: ${decoder.decode(said)}`);
  return said;
}

/** A composition engine that holds the state of one application (see engine.ts). It is an instance of
 *  its own, and gone with whoever has it. */
export class Held {
  #core = instance();
  #written: Uint8Array | null = null;

  constructor(written: Uint8Array) {
    const refused = this.#core.core_open(...hand(this.#core, written));
    if (refused) throw new Error(`the engine cannot read a state: ${decoder.decode(answered(this.#core, refused))}`);
  }

  ask(request: unknown): any {
    const answer = JSON.parse(decoder.decode(answered(this.#core, this.#core.core_ask(...hand(this.#core, encoder.encode(JSON.stringify(request)))))));
    if (answer.ok?.changed) this.#written = null;
    return answer;
  }

  /** The state as it is now, written down. */
  get written(): Uint8Array { return this.#written ??= answered(this.#core, this.#core.core_written()).slice(); }
}

/** What this isolate last showed the core of each application. */
const shown = new Map<string, Published>();

/** Show the core an application's published composition. */
export function show(app: string, published: Published): void {
  shown.set(app, published);
  exchange({ op: "publish", app, published });
}

/** The name of what was published before (`within` in framework/core/src/api.rs). */
export const before = (app: string, generation: number): string => `${app}@${generation}`;
/** What a change goes by that began when `old` was published: that, if it still can. Then it is shown to the core as well. */
export function showBefore(app: string, old: Published): Published | null {
  const still = ask({ op: "still", old, now: shown.get(app)! });
  if (still) show(before(app, old.generation), still);
  return still;
}
/** Nobody goes by it any more. */
export const forget = (name: string): void => void shown.delete(name);

/** An episode the core named, in the composition it decided against. */
export function episodeOf(app: string, key: string, p = shown.get(app)): EpisodeView {
  const found = p?.episodes[key] ?? p?.grace[key];
  if (!found) throw new Error(`revoked: ${key} is no longer part of the composition`);
  return found;
}

/** What the core said of a composition, by all that it went by. It is gone when the composition is. */
const settled = new WeakMap<Published, Map<string, unknown>>();
const SETTLED = 5_000;
/** What the core says of a composition again and again, asked for once. `about`: all that it goes by.
 *  `stays`: whether it will be the same at any other time. */
export function once<T>(p: Published, about: string, asked: () => T, stays: (answer: T) => boolean): T {
  let mine = settled.get(p);
  if (!mine) settled.set(p, mine = new Map());
  const had = mine.get(about) as T | undefined;
  if (had !== undefined) return had;
  const answer = asked();
  if (stays(answer)) {
    if (mine.size >= SETTLED) mine.clear();
    mine.set(about, answer);
  }
  return answer;
}
/** Ask the core what goes by nothing but the composition, and by the time only while something that has left may
 *  still finish its work: once none may, it is asked for once. */
export function always<R extends Extract<Request, { op: "identity" | "asks" | "conditional" }>>(request: R): Results[R["op"]] {
  const p = shown.get(request.app);
  if (!p) return ask(request);
  return once(p, JSON.stringify({ ...request, now: 0 }), () => ask(request), () => Object.values(p.grace).every((left) => left.expiresAt <= request.now));
}

/** What a request with this method may do, and has with it: the core says so once of each method (framework/core/src/method.rs).
 *  (workerd lets no others in than it knows.) */
const meanings = new Map<string, Results["means"]>();
export function means({ method }: { method: string }): Results["means"] {
  let mine = meanings.get(method);
  if (!mine) meanings.set(method, mine = ask({ op: "means", method }));
  return mine;
}

/** Ask the core. A refusal is raised as an error with the core's message and code. */
export function ask<R extends Request>(request: R): Results[R["op"]] {
  let answer = exchange(request);
  if (answer.error?.code === "UNLOADED" && "app" in request) {
    const names = [request.app, ..."within" in request && request.within !== undefined ? [before(request.app, request.within)] : []].filter((name) => shown.has(name));
    for (const app of names) exchange({ op: "publish", app, published: shown.get(app) });
    if (names.length) answer = exchange(request);
  }
  if (answer.error) throw Object.assign(new Error(answer.error.message), { code: answer.error.code });
  return answer.ok;
}
