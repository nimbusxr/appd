// The device host (framework/edge/src/inside/module.ts) in a browser: what a browser has for it, and where it is kept.
import { PIECE, start, type Around, type Host } from "../../../framework/edge/src/inside/module.ts";
import { limit } from "../../../framework/edge/src/inside/waits.ts";
import { held } from "../../../framework/edge/src/inside/limits.js";

const base64 = (b: Uint8Array): string => btoa(String.fromCharCode(...b));

// ---- what the browser keeps ---------------------------------------------------------------------
const settled = <T>(r: IDBRequest<T>): Promise<T> => new Promise((ok, no) => { r.onsuccess = () => ok(r.result); r.onerror = () => no(r.error); });
function database(name: string): Promise<IDBDatabase> {
  const r = indexedDB.open(name, 1);
  r.onupgradeneeded = () => { r.result.createObjectStore("pieces"); r.result.createObjectStore("facts"); };
  return settled(r);
}
/** The key this browser signs with. Its secret half stays with the browser: no script reads it. */
async function keyOf(db: IDBDatabase): Promise<CryptoKeyPair> {
  const had = await settled<CryptoKeyPair | undefined>(db.transaction("facts").objectStore("facts").get("key"));
  if (had) return had;
  const made = await crypto.subtle.generateKey({ name: "Ed25519" }, false, ["sign", "verify"]) as CryptoKeyPair;
  await settled(db.transaction("facts", "readwrite", { durability: "strict" }).objectStore("facts").put(made, "key"));
  return made;
}
async function imageOf(db: IDBDatabase): Promise<Uint8Array> {
  const pieces = await settled<Uint8Array[]>(db.transaction("pieces").objectStore("pieces").getAll()), all = new Uint8Array(pieces.reduce((n, p) => n + p.length, 0));
  pieces.reduce((at, p) => { all.set(p, at); return at + p.length; }, 0);
  return all;
}

export interface Node extends Pick<Host, "means" | "handle" | "control" | "tick" | "tells"> {
  /** Write down what changed. Once this is over, it is there however the worker ends. */
  keep(): Promise<void>;
  /** How it is, and whether it said meanwhile that what a page shows may be stale. */
  status(): { status: any; said: string[] };
}

/** One request to a component: an instance of its own, and the five functions it may call, in so many
 *  million steps. */
const run: Around["run"] = (module: WebAssembly.Module, input, asked, steps) => {
  let result = new Uint8Array(0), output: Uint8Array | null = null;
  const its = (): Uint8Array => new Uint8Array((component.exports.memory as WebAssembly.Memory).buffer);
  const read = (from: number, size: number): Uint8Array => { limits.copied(0); const all = its(), at = from >>> 0; if (at + (size >>> 0) > all.length) throw new Error("that is outside the component's memory"); return all.slice(at, at + (size >>> 0)); };
  const component = new WebAssembly.Instance(module, { appd: {
    input_len: () => input.length,
    input_read: (to: number) => { limits.copied(input.length); its().set(input, to >>> 0); },
    output: (from: number, size: number) => { output = read(from, size); limits.told(size >>> 0); },
    call: (from: number, size: number) => { const asks = read(from, size); limits.asked(asks.length); result = asked(asks) as Uint8Array<ArrayBuffer>; limits.told(result.length); return result.length; },
    result_read: (to: number) => { limits.copied(result.length); its().set(result, to >>> 0); },
    // It cannot be put aside here, where it runs at once: it goes on (limits.js).
    $appd_turn: () => limits.more(),
  } }), limits = held(component);
  limits.begin(steps);
  try { (component.exports.appd_handle as () => void)(); } catch (e) { throw limits.why(e); }
  if (!output) throw new Error("the component returned no response");
  return output;
};

/** Start it, with what this browser kept. `failed`: see `start`. */
export async function startNode(name: string, wasm: Response, about: { origin: string; app: string; says: string }, failed: (why: unknown) => void): Promise<Node> {
  const [db, module] = await Promise.all([database(name), WebAssembly.compileStreaming(wasm)]), [key, image] = await Promise.all([keyOf(db), imageOf(db)]);
  let stopped = false;
  const stop = (why: unknown): never => { if (!stopped) { stopped = true; failed(why); } throw why; };
  const host = await start(module, { ...about, pages: false, plainHttp: true, key: base64(new Uint8Array(await crypto.subtle.exportKey("raw", key.publicKey))) }, image, {
    apart: false, run,
    compile: (_, code) => new WebAssembly.Module(code as BufferSource), forget: () => {},
    sign: async (message) => new Uint8Array(await crypto.subtle.sign("Ed25519", key.privateKey, message as BufferSource)),
    log: (line) => console.info(`[appd] ${line}`),
    fetch: async ({ method, url, headers }, body, whole, silent) => {
      const over = limit(whole, silent);
      try {
        const r = await fetch(url, { method, headers, cache: "no-store", redirect: "manual", signal: over.signal, ...(body.length && { body: body as BufferSource }) });
        return { status: r.status, headers: [...r.headers], body: new Uint8Array(await new Response(over.hears(r.body)).arrayBuffer()) };
      } catch (e) { return { lost: (e as Error).message, sent: navigator.onLine }; } finally { over.clear(); }
    },
  }, (why) => { try { stop(why); } catch { /* it was told */ } });

  let writing: Promise<void> = Promise.resolve();
  const write = (pieces: [number, Uint8Array][], count: number): Promise<void> => new Promise((ok, no) => {
    const all = db.transaction("pieces", "readwrite", { durability: "strict" }), store = all.objectStore("pieces");
    for (const [i, piece] of pieces) store.put(piece.slice(), i);
    store.delete(IDBKeyRange.lowerBound(count));
    all.oncomplete = () => ok(); all.onabort = all.onerror = () => no(all.error ?? new Error("this browser keeps nothing more"));
  });
  return {
    means: host.means, handle: host.handle, control: host.control, tick: host.tick, tells: host.tells,
    keep: () => {
      const fresh = host.unkept() as { length: number; pieces: [number, Uint8Array][] } | null;
      if (!fresh?.pieces.length) return writing;
      // One after the other: what is written next is a change of what was written before.
      return (writing = writing.then(() => write(fresh.pieces, Math.ceil(fresh.length / PIECE))).catch(stop));
    },
    status: () => host.status() as { status: any; said: string[] },
  };
}
