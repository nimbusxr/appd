// The device host (framework/edge/, Rust) as a WebAssembly module inside a program that runs JavaScript: a
// browser's worker (sdk/web/worker/node.ts) or workerd on an edge server (framework/host/src/server.ts). What it is given is the
// program's to say (`Around`); how it is called is the same in both.
//
// It has no threads. When it waits, for the network say, that call is put aside and the next may begin
// (JSPI: `Suspending`, `promising`). So each call is given a stack of its own in the module's memory, and
// gets it back when it goes on (mod.rs says what else follows from that).

const none = new Uint8Array(0);
const encode = (s: string): Uint8Array => new TextEncoder().encode(s), decode = (b: Uint8Array): string => new TextDecoder().decode(b);
const { Suspending, promising } = WebAssembly as any;
/** How large the pieces are in which the database is kept (`Host.unkept`). */
export const PIECE = 16 * 1024;

/** A head in JSON and a body as it is, in one piece. */
function parcel(head: unknown, body: Uint8Array): Uint8Array {
  const said = encode(JSON.stringify(head)), all = new Uint8Array(4 + said.length + body.length);
  new DataView(all.buffer).setUint32(0, said.length, true); all.set(said, 4); all.set(body, 4 + said.length);
  return all;
}
function opened(all: Uint8Array): [any, Uint8Array] {
  const end = 4 + new DataView(all.buffer, all.byteOffset).getUint32(0, true);
  return [JSON.parse(decode(all.subarray(4, end))), all.subarray(end)];
}

interface Asked { method: string; path: string; query: string; headers: [string, string][] }
export interface Answer { status: number; headers: [string, string][]; body: Uint8Array }
type Maybe<T> = T | Promise<T>;

/** What the module is given of the program it is in. */
export interface Around {
  /** A component runs in an isolate of its own, and is waited for. Otherwise it runs at once, here. */
  apart: boolean;
  /** Have a component ready: its code, held to its limits, under a name for just that. What comes of it is
   *  handed back to `run`. */
  compile(digest: string, wasm: Uint8Array): unknown;
  forget(module: any): void;
  /** Run it once, in so many million steps (limits.js); what it asks of its host is handed to `asked`. */
  run(module: any, input: Uint8Array, asked: (request: Uint8Array) => Maybe<Uint8Array>, steps: number): Maybe<Uint8Array>;
  /** One request, and all of its answer; or why there is none, and whether it may have been heard. All of it is to be
   *  there in `whole` milliseconds, and something of it every `silent` (waits.ts beside this). `stays`: something is done
   *  there, and nobody could say afterwards whether it was, so a server that is told to leave lets this come to its end. */
  fetch(asked: { method: string; url: string; headers: [string, string][]; stays?: boolean }, body: Uint8Array, whole: number, silent: number): Promise<Answer | { lost: string; sent: boolean }>;
  /** Over when what changed up to now is kept (`Host.unkept`): asked for before a system outside is asked to do something. */
  keep?(): Promise<void>;
  /** Sign with a key that whoever runs this keeps. Without it the module has a key of its own. */
  sign?(message: Uint8Array): Promise<Uint8Array>;
  log(line: string): void;
}

export interface Host {
  /** How much a request to this address may carry, and what one is told that carries more (framework/core/src/carries.rs). */
  carries(path: string): { most: number; passes: number; refusal: { status: number; type: string; body: string } };
  /** What a request with this method may do, and has with it (framework/core/src/method.rs). */
  means(method: string): { looks: boolean; carries: boolean };
  /** Answer a request. What came of it is not kept yet: `unkept`. */
  handle(asked: Asked, body: Uint8Array): Promise<Answer>;
  /** What was asked so is to go on: by which number it is known until it `ends`, or what whoever asked is told where they have too many open. */
  begins(asked: Pick<Asked, "path" | "headers">): Promise<{ n: number } | Answer>;
  ends(n: number): void;
  /** What is asked of the node itself (framework/edge/src/front.rs). */
  control(method: string, what: string | null, body: Uint8Array): Promise<Answer>;
  /** What another node says to it, or asks who it is. */
  mesh(method: string, body: Uint8Array): Promise<Answer>;
  /** Catch up with the origin, if there is something to catch up on. */
  tick(): Promise<void>;
  /** What goes on beside that, and may take long: whether an origin that is slow can be told what was decided without it, and that. One at a time. */
  tells(): Promise<void>;
  /** What waits for systems outside that the node asks by itself, and for the origin to have it ask one. Several at a time. */
  errands(): Promise<void>;
  /** What this server goes by of the systems outside, as whoever looks after the file with them says (`Set` in framework/core/src/outside.rs). */
  hears(set: Uint8Array): Promise<void>;
  /** This process is to leave: that ends with what is under way, and another process goes on with the node. */
  stops(): void;
  status(): Maybe<{ status: any; said: string[] }>;
  said(): Maybe<{ reaches: boolean; said: string[] }>;
  /** What of its database was not handed out yet: how many bytes it is long, and the pieces that are new. */
  unkept(): Maybe<{ length: number; pieces: [number, Uint8Array][] } | null>;
}

/** What it says before there is any node. */
export interface Rules {
  /** What a page of another address is told that has a browser ask this, or nothing (framework/edge/src/front.rs). */
  stranger(asked: { method: string; path: string; headers: [string, string][] }): Answer | null;
  /** What goes with every answer that does not say itself what a browser may do with it (framework/core/src/browsers.rs).
   *  With this module's own it does already. */
  browsers: [string, string][];
  /** Is this a host as a request may say it (framework/core/src/data.rs)? */
  isHost(said: string): boolean;
}
export async function rules(module: WebAssembly.Module): Promise<Rules> {
  const nothing = new Proxy({}, { get: () => () => { throw new Error("no node runs here"); } }), host = (await WebAssembly.instantiate(module, { host: nothing })).exports as any;
  const given = (at: number): Uint8Array => { const [from, length] = new Uint32Array(host.memory.buffer, at >>> 0, 2), all = new Uint8Array(host.memory.buffer).slice(from!, from! + length!); host.done(at); return all; };
  const into = (text: string): [number, number] => { const said = encode(text), at = host.room(said.length) >>> 0; new Uint8Array(host.memory.buffer).set(said, at); return [at, said.length]; };
  return {
    browsers: JSON.parse(decode(given(host.browsers()))),
    isHost: (said) => host.is_host(...into(said)) === 1,
    stranger(asked) {
      const all = given(host.stranger(...into(JSON.stringify(asked))));
      if (!all.length) return null;
      const [head, body] = opened(all);
      return { ...head, body };
    },
  };
}

/** Why there is no such node. */
export class NoNode extends Error { readonly code: string; constructor(code: string, why: string) { super(why); this.code = code; } }

/** Start it: what it is (mod.rs, `open`) and its database as it was kept. `failed` is told
 *  when it cannot go on: what is in memory is no use then, and whoever needs it starts it again from
 *  what was kept. */
export async function start(module: WebAssembly.Module, about: Record<string, unknown>, image: Uint8Array, around: Around, failed: (why: unknown) => void): Promise<Host> {
  let host: any, broken: unknown = null;
  const memory = (): Uint8Array => new Uint8Array(host.memory.buffer);
  const copy = (at: number, length: number): Uint8Array => memory().slice(at >>> 0, (at >>> 0) + length);
  const into = (bytes: Uint8Array): [number, number] => { const at = host.room(bytes.length) >>> 0; memory().set(bytes, at); return [at, bytes.length]; };
  const given = (at: number): Uint8Array => { const [from, length] = new Uint32Array(host.memory.buffer, at >>> 0, 2), out = copy(from!, length!); host.done(at); return out; };
  /** Things handed to it by number; below zero, why there is no such thing. */
  const things = new Map<number, Uint8Array>(), modules = new Map<number, unknown>();
  let last = 0;
  const put = (bytes: Uint8Array): number => { things.set(++last, bytes); return last; };
  const refused = (e: unknown): number => -put(encode(e instanceof Error ? e.message : String(e)));
  /** It broke in one call. The others that were put aside end there as well, at once: what they would go on with is no use, and none of it is kept. */
  const under = new Set<(why: unknown) => void>();
  const breaks = (e: unknown): void => { if (broken) return; broken = e ?? new Error("it broke"); for (const ends of [...under]) ends(broken); };
  const aside = <A extends any[], T>(does: (...of: A) => Promise<T>) => new Suspending((...of: A) => new Promise<T>((on, off) => {
    if (broken) return off(broken);
    under.add(off);
    does(...of).then(on, off).finally(() => { under.delete(off); });
  }));

  /** What a component that runs for a call asks: on that call's stack, below what it has there. */
  const asks = (call: number, stack: number) => (request: Uint8Array): Maybe<Uint8Array> => {
    if (broken) throw broken;
    host.__stack_pointer.value = stack;
    if (!around.apart) try { return given(host.asked(call, ...into(request))); } catch (e) { breaks(e); throw e; }
    return asked(call, ...into(request)).then(given, (e: unknown) => { breaks(e); throw e; });
  };
  const wrong = (e: unknown): number => { if (broken) throw broken; return refused(`component trapped: ${(e as Error)?.message ?? e}`); };
  const run = around.apart
    ? new Suspending((n: number, call: number, at: number, length: number, steps: number) => { const input = copy(at, length), stack = host.__stack_pointer.value; return (async () => put(await around.run(modules.get(n), input, asks(call, stack), steps)))().catch(wrong); })
    : (n: number, call: number, at: number, length: number, steps: number): number => { try { return put(around.run(modules.get(n), copy(at, length), asks(call, host.__stack_pointer.value), steps) as Uint8Array); } catch (e) { return wrong(e); } };

  /** Those who wait for somebody to let go of something. */
  let waiting: (() => void)[] = [];
  /** One of several calls that do something together (os.rs, `together`). */
  let part: (work: number) => Promise<number>;
  host = (await WebAssembly.instantiate(module, { host: {
    now: () => Date.now(), since: () => performance.now(),
    fill: (at: number, length: number) => { for (let i = 0; i < length; i += 65536) crypto.getRandomValues(new Uint8Array(host.memory.buffer, (at >>> 0) + i, Math.min(65536, length - i))); },
    log: (at: number, length: number) => around.log(decode(copy(at, length))),
    stack: () => host.__stack_pointer.value, stack_back: (at: number) => { host.__stack_pointer.value = at; },
    size: (n: number) => things.get(n)!.length, take: (n: number, to: number) => { memory().set(things.get(n)!, to >>> 0); things.delete(n); },
    compile: (name: number, named: number, at: number, length: number) => { try { modules.set(++last, around.compile(decode(copy(name, named)), copy(at, length))); return last; } catch (e) { return refused(e); } },
    forget: (n: number) => { around.forget(modules.get(n)); modules.delete(n); },
    run_module: run,
    nap: aside((ms: number) => new Promise((on) => setTimeout(on, ms))),
    kept: aside(async () => { await around.keep?.(); }),
    freed: aside(() => new Promise<void>((on) => waiting.push(on))),
    free: () => { const all = waiting; waiting = []; for (const on of all) on(); },
    together_of: aside((times: number, work: number) => Promise.all(Array.from({ length: times }, () => part(work)))),
    sign: aside(async (at: number, length: number, to: number) => { const made = await around.sign!(copy(at, length)); memory().set(made, to >>> 0); }),
    fetch: aside(async (at: number, length: number, whole: number, silent: number) => {
      const [asked, body] = opened(copy(at, length)), said = await around.fetch(asked, body, whole, silent);
      return put("lost" in said ? parcel(said, none) : parcel({ status: said.status, headers: said.headers }, said.body));
    }),
  } })).exports;
  const asked = around.apart ? promising(host.asked) : host.asked;

  // ---- calling it
  const STACK = around.apart ? 512 * 1024 : 1024 * 1024, MARK = 0x61707064;
  const own: number = host.__stack_pointer.value, spare: number[] = [];
  let stopped = false;
  const stop = (why: unknown): never => { if (!stopped) { stopped = true; failed(why); } throw why; };
  /** A call that waits for nothing. */
  const now = <T>(call: () => T): T => { if (broken) throw broken; host.__stack_pointer.value = own; try { return call(); } catch (e) { breaks(e); return stop(e); } };
  /** One that may, on a stack of its own; a mark at its end says whether it was long enough. */
  async function going<T>(call: () => Promise<T>): Promise<T> {
    const end = spare.pop() ?? now(() => (host.room(STACK + 16) + 15) & ~15);
    if (broken) throw broken;
    new DataView(host.memory.buffer).setUint32(end, MARK, true);
    host.__stack_pointer.value = end + STACK;
    try {
      const out = await call();
      if (broken) throw broken;
      if (new DataView(host.memory.buffer).getUint32(end, true) !== MARK) throw new Error("a call needed more stack than it had");
      spare.push(end);
      return out;
    } catch (e) { breaks(e); return stop(e); }
  }
  const waits = (name: string) => { const it = promising(host[name]); return (...of: unknown[]): Promise<number> => going(() => it(...of)); };
  /** What only looks may have to wait for the database where a component that runs has it. */
  const looks = <T>(name: string, then: (at: number) => T): ((...of: unknown[]) => Maybe<T>) => {
    if (!around.apart) return (...of) => now(() => then(host[name](...of)));
    const it = waits(name);
    return async (...of) => then(await it(...of));
  };
  const answer = (at: number): Answer => { const [head, body] = opened(given(at)); return { ...head, body }; }, json = (at: number): any => JSON.parse(decode(given(at)));
  const { code, problem } = now(() => json(host.open(...into(parcel(about, image)))));
  if (problem) throw new NoNode(code, problem);

  part = waits("part");
  const handle = waits("handle"), begins = waits("goes_on"), control = waits("control"), mesh = waits("mesh"), tick = waits("tick"), tells = waits("tells"), errands = waits("errands"), hears = waits("hears");
  return {
    carries: (path) => now(() => json(host.carries(...into(encode(path))))),
    means: (method) => now(() => json(host.means(...into(encode(method))))),
    handle: async (it, body) => answer(await handle(...into(parcel(it, body)))),
    begins: async (it) => { const [head, body] = opened(given(await begins(...into(parcel(it, none))))); return "status" in head ? { ...head, body } : head; }, 
    // (Where it broke, what it had counted is gone with it.)
    ends: (n) => { if (!broken) now(() => host.ends(n)); },
    control: async (method, what, body) => answer(await control(...into(parcel({ method, what }, body)))),
    mesh: async (method, body) => answer(await mesh(...into(parcel({ method }, body)))),
    tick: async () => { await tick(); }, tells: async () => { await tells(); }, errands: async () => { await errands(); }, hears: async (set) => { await hears(...into(set)); }, stops: () => now(() => host.stops()),
    status: looks("status", json), said: looks("said", json),
    unkept: looks("unkept", (at) => {
      const all = given(at);
      if (!all.length) return null;
      const [length = 0, count = 0] = new Uint32Array(all.buffer, all.byteOffset, 2), which = new Uint32Array(all.buffer, all.byteOffset + 8, count);
      let from = 8 + 4 * count;
      return { length, pieces: [...which].map((i): [number, Uint8Array] => { const size = Math.min(PIECE, length - i * PIECE), piece = all.subarray(from, from + size); from += size; return [i, piece]; }) };
    }),
  };
}
