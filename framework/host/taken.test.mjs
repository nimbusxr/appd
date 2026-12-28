// How much of what comes in is taken in, and how much let go by before nobody listens any more:
// node --test framework/host/taken.test.mjs
import assert from "node:assert/strict";
import { test } from "node:test";
import { carried, carrying, taken } from "./src/taken.ts";

/** So many bytes, a few at a time, and how many of them somebody read; and whether they said that they had enough. */
function body(size, piece = 7) {
  const it = { read: 0, stopped: false };
  it.stream = new ReadableStream({
    pull(to) { const n = Math.min(piece, size - it.read); if (!n) return to.close(); it.read += n; to.enqueue(new Uint8Array(n).fill(it.read)); },
    cancel() { it.stopped = true; },
  }, { highWaterMark: 0 });
  return it;
}
const may = { most: 100, passes: 50 };
const asked = (it, headers = {}, method = "POST") => new Request("http://here/x", { method, headers, ...(method === "GET" ? {} : { body: it.stream, duplex: "half" }) });

test("what fits is taken in whole, in as many pieces as it comes", async () => {
  for (const size of [0, 1, 7, 8, 99, 100]) for (const piece of [1, 7, 1000]) {
    const it = body(size, piece), all = await taken(it.stream, 100, 50);
    assert.equal(all.byteLength, size);
    if (size) assert.equal(all.at(-1), size % 256);
  }
  assert.equal((await taken(null, 100)).byteLength, 0);
});

test("what does not is let go by to its end, so that whoever sends it hears why; or stopped, where that is far", async () => {
  for (const [size, stopped] of [[101, false], [150, false], [151, true], [100_000, true]]) {
    const it = body(size);
    assert.equal(await taken(it.stream, 100, 50), null, String(size));
    assert.equal(it.stopped, stopped, String(size));
    assert.ok(it.read <= 150 + 7, `${size}: ${it.read}`);
  }
});

test("one that says how much it is, is held to that, and nobody waits for what is too much anyway", async () => {
  // It says it, and that fits: it is read by whoever needs it.
  const fits = asked(body(100), { "content-length": "100" });
  assert.equal(await carrying(fits, may), fits);
  // A little too much is let go by to its end, of whatever part it is too much.
  for (const size of [101, 149, 150]) {
    const it = body(size);
    assert.equal(await carried(asked(it, { "content-length": String(size) }), may), null);
    assert.deepEqual([it.read, it.stopped], [size, false]);
  }
  const far = body(9);
  assert.equal(await carried(asked(far, { "content-length": "9999999999999999" }), may), null);
  assert.equal(far.read, 0);
});

test("one that does not say is read, to know, and is the same request afterwards", async () => {
  const same = await carrying(asked(body(100), { "x-one": "1" }), may);
  assert.deepEqual([same.method, same.headers.get("x-one"), (await same.arrayBuffer()).byteLength], ["POST", "1", 100]);
  assert.equal(await carrying(asked(body(101)), may), null);
});
