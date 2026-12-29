// How long a node inside a JavaScript program waits for an answer. How long that is, and why: framework/edge/src/waits.rs.

/** How long an answer may take: all of it, and until more of it comes (`hears`: its body, read through this). It counts from
 *  now, or from when `from` is over, for a request that cannot leave at once. It is gone when what it is for is done. (One of
 *  `AbortSignal.timeout` runs on: for as long as it does, something seems to be under way here, and a server that leaves waits
 *  for that.) `end`: nobody waits for it any longer. */
export function limit(whole: number, silent = whole, from?: Promise<unknown>): { signal: AbortSignal; hears(body: ReadableStream<Uint8Array> | null): ReadableStream<Uint8Array> | null; clear(): void; end(why: string): void } {
  const ends = new AbortController(), { signal } = ends, after = (ms: number, why: string) => setTimeout(() => ends.abort(new Error(`${why} ${ms / 1000} s`)), ms);
  let all = 0, next = 0, over = false;
  const heard = () => { clearTimeout(next); next = after(silent, "nothing came for"); };
  const begin = () => { if (!over) { all = after(whole, "not all of an answer came in"); heard(); } };
  if (from) from.then(begin, begin); else begin();
  return {
    signal, end: (why) => ends.abort(new Error(why)), clear: () => { over = true; clearTimeout(all); clearTimeout(next); },
    hears: (body) => { heard(); return body && body.pipeThrough(new TransformStream<Uint8Array, Uint8Array>({ transform: (part, on) => { heard(); on.enqueue(part); } }), { signal }); },
  };
}
