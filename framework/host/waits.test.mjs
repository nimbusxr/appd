// How long an answer is waited for in workerd and in a browser: node --test framework/host/waits.test.mjs
// (What the device's own program does is in framework/edge/src/node.rs, and the figures are in waits.rs beside it.)
import assert from "node:assert/strict";
import { createServer } from "node:http";
import { after, test } from "node:test";
import { limit } from "../edge/src/inside/waits.ts";

/** An answer in parts, each so many milliseconds after the one before; `null`: from there on nothing more comes. */
const server = createServer((q, a) => {
  const parts = JSON.parse(decodeURIComponent(q.url.slice(1)));
  (async () => { for (const ms of parts) { if (ms === null) return; await new Promise((on) => setTimeout(on, ms)); if (!a.headersSent) a.writeHead(200); a.write("x"); } a.end(); })();
});
await new Promise((on) => server.listen(0, "127.0.0.1", on));
after(() => { server.closeAllConnections(); server.close(); });
const asks = async (parts, whole, silent) => {
  const over = limit(whole, silent), began = Date.now();
  try {
    const r = await fetch(`http://127.0.0.1:${server.address().port}/${encodeURIComponent(JSON.stringify(parts))}`, { signal: over.signal });
    return { said: await new Response(over.hears(r.body)).text(), ms: Date.now() - began };
  } catch (e) { return { lost: e.message, ms: Date.now() - began }; } finally { over.clear(); }
};

test("an answer that comes slowly comes, though all of it takes longer than silence may last", async () => {
  const { said, ms } = await asks([200, 200, 200, 200, 200], 5_000, 500);
  assert.equal(said, "xxxxx"); assert.ok(ms > 900);
});
test("one of which nothing comes is given up, before its first part and after any other", async () => {
  for (const parts of [[null], [10, 10, null]]) {
    const { lost, ms } = await asks(parts, 5_000, 300);
    assert.equal(lost, "nothing came for 0.3 s"); assert.ok(ms < 1_500);
  }
});
test("one that never ends is given up as well", async () => {
  assert.equal((await asks(Array(50).fill(50), 600, 400)).lost, "not all of an answer came in 0.6 s");
});
test("one that is asked for later is waited for as long, and not at all when it is over before", async () => {
  const later = (ms) => new Promise((on) => setTimeout(on, ms)), over = limit(300, 300, later(500)), none = limit(100, 100, later(100));
  none.clear();
  await later(600); assert.equal(over.signal.aborted, false);
  await later(300); assert.equal(over.signal.reason.message, "not all of an answer came in 0.3 s");
  assert.equal(none.signal.aborted, false);
});
