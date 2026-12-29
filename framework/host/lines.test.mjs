// What a component reads from a connection it opened (docs/adrs/0115) comes to it as it was sent: node --test framework/host/lines.test.mjs
//
// These are the way from a component to a system outside (src/context.ts, src/lines.ts) and the class a component runs in (src/shim.js.txt)
// as they are. Only the component and the socket are made up.
import assert from "node:assert/strict";
import { test } from "node:test";
import { load, side } from "./test-object.mjs";

const { called, running, stopped, SILENT_MS } = await load(["context.ts", "core.ts", "runtime.ts"]);
// (Nobody waits for what this host does every half minute.)
const { setTimeout } = globalThis;
globalThis.setTimeout = (...all) => setTimeout(...all).unref();
const bytes = (text) => new TextEncoder().encode(text);
/** What the component does with a request; and what it was told each time. */
let does, heard = [];
const { Component } = await side(class {
  memory = { buffer: { byteLength: 0 } };
  limits = { taken: () => 0 };
  system() { return 0; }
  async invoke(request, host) {
    const ask = async (asks) => { const said = await host(asks, JSON.stringify(asks)); heard.push(said); return said; };
    return does(ask);
  }
});

/** An application of one component that may be connected to `log`, which says `says`, a few bytes at a time, or nothing at all (null). It hangs up then, unless it `stays`. */
let applications = 0;
function world(says, piece = says?.length || 1, tcp = "log.example:9092", stays = !says, more = {}) {
  const app = `lines${++applications}`, key = "main/reader#1", sent = [], it = { sent, closed: 0, opened: 0 };
  const episode = { key, entry: "main/reader", scope: "main", name: "reader", family: "main/reader", arm: "main/reader", seq: 1, state: "active", artifact: { name: "reader", version: "1.0.0", digest: app },
    config: { outside: { log: { tcp, ...more }, books: { url: "http://127.0.0.1:1" }, partner: { url: "http://127.0.0.1:2", auth: "signed" } } }, view: {}, provides: {}, entities: { loan: { schema: 1, reads: [] } }, limits: { steps: 1, memory: 1 }, when: [] };
  const published = { episodes: { [key]: episode }, routes: {}, tables: {}, splits: {}, generation: 1, grace: {} }, only = (get) => ({ idFromName: (name) => name, get });
  const env = {
    LOADER: { get: () => ({ getEntrypoint: (_, { props }) => new Component({ props }, {}) }) },
    SUPERVISOR: only(() => ({ snapshot: async (known) => ({ published: known === 1 ? null : published, holds: 0, unlike: [] }) })),
    REGISTRY: only(() => ({ secret: async () => null })),
    ENTITY: only(() => ({ invoke: async () => { throw new Error("[508] round: loan/emma asks loan/emma"); } })),
    OUTSIDE: { fetch: async () => new Response("{}"), connect: () => ({
      opened: Promise.resolve({ of: it.opened++ }), close: async () => { it.closed++; }, startTls() { return this; },
      readable: new ReadableStream({ start(to) { for (let at = 0; at < (says?.length ?? 0); at += piece) to.enqueue(says.slice(at, at + piece)); if (!stays) to.close(); } }),
      writable: new WritableStream({ write: (part) => { sent.push(...part); } }),
    }) },
  };
  it.env = env;
  it.asks = async (who) => JSON.parse((await called(env, { waitUntil: (work) => { work.catch(() => {}); } }, app, episode, "Main", "get", [], { subject: null, chosen: {}, generation: -1, ...who })).told);
  return it;
}
const WAYS = { "somebody who changes something": {}, "somebody who only looks": { look: "a look" } };

// The last of these is what a refusal looks like that ends a component: from a connection it is bytes like all others.
const ANSWERS = { "bytes of every kind": Uint8Array.from({ length: 256 }, (_, n) => n), "one byte": Uint8Array.of(0), "what looks like a refusal": bytes('{"error":{"message":"[508] round: loan/emma asks loan/emma"}}') };
for (const [whom, who] of Object.entries(WAYS)) for (const [what, says] of Object.entries(ANSWERS)) for (const piece of [1, 1000]) {
  test(`${what}, ${piece} at a time, come as they were sent, for ${whom}`, async () => {
    const it = world(says, piece);
    heard = [];
    does = async (ask) => {
      const { ok: { line, at } } = JSON.parse(await ask({ op: "connect", system: "log", at: "" }));
      await ask({ op: "send", line, bytes: btoa("hello") });
      await ask({ op: "read", line, many: says.length });
      return { ok: at };
    };
    assert.deepEqual(await it.asks(who), { ok: "log.example:9092" });
    const read = heard.at(-1);
    assert.ok(read instanceof Uint8Array, `it was told ${typeof read}`);
    // (Before them stands a 0, with which no text begins.)
    assert.deepEqual([...read], [0, ...says]);
    assert.deepEqual([it.sent, it.closed], [[...bytes("hello")], 1]);
  });
}

test("a refusal that ends a component does so though it has a connection", async () => {
  const it = world(bytes("welcome"));
  does = async (ask) => {
    await ask({ op: "connect", system: "log", at: "" });
    await ask({ op: "entity", kind: "loan", id: "emma", method: "get", args: [] }).catch(() => {});
    return { ok: "all is well" };
  };
  await assert.rejects(it.asks({}), /\[508\] round: loan\/emma asks loan\/emma/);
  assert.equal(it.closed, 1);
});

/** How long this takes, by a clock that does not wait: all that can go on does, and then it is a quarter of a second later. */
let clock = Date.now();
async function took(t, work) {
  t.mock.timers.enable({ apis: ["setTimeout", "Date"], now: clock });
  const from = clock;
  let over = false;
  const done = work().finally(() => { over = true; });
  while (!over) { for (let i = 0; i < 20; i++) await new Promise(setImmediate); if (!over) t.mock.timers.tick(250); }
  clock = Date.now();
  t.mock.timers.reset();
  await done;
  return clock - from;
}
const answered = async (told) => { const { ok, error } = JSON.parse(await told); if (error) throw new Error(error.message); return ok; };
const asked = async (ask) => { const { line } = await answered(ask({ op: "connect", system: "log", at: "" })); await ask({ op: "send", line, bytes: btoa("hello") }); return line; };

test("who says nothing is waited for once, and asked again a little later", async (t) => {
  const it = world(null, 1, "silent.example:9092");
  let whys;
  does = async (ask) => { whys = []; for (let i = 0; i < 3; i++) await asked(ask).then((line) => ask({ op: "read", line, many: 1 })).catch((e) => whys.push(e.message)); return { ok: null }; };
  assert.deepEqual([await took(t, () => it.asks({ look: "one" })), it.opened], [8_000, 1]);
  assert.deepEqual(whys.map((why) => why.replace('[504] "log" does not answer at silent.example:9092: ', "")), ["nothing came for 8 seconds", ...Array(2).fill("nothing came for 8 seconds, a moment ago")]);
  // Nobody else waits for it either. After five seconds the first who asks does.
  assert.deepEqual([await took(t, () => it.asks({ look: "two" })), it.opened], [0, 1]);
  clock += 5_000;
  assert.deepEqual([await took(t, () => it.asks({ look: "three" })), it.opened], [8_000, 2]);
});

test("several that were asked one after the other are waited for together", async (t) => {
  const it = world(null, 1, "all-silent.example:9092");
  does = async (ask) => { const lines = []; for (let i = 0; i < 4; i++) lines.push(await asked(ask)); for (const line of lines) await ask({ op: "read", line, many: 1 }).catch(() => {}); return { ok: null }; };
  assert.deepEqual([await took(t, () => it.asks({ look: "one" })), it.opened], [8_000 + 3 * 250, 4]);
});

test("who has said something is only slow, and asked again right away", async (t) => {
  const it = world(bytes("welcome"), 7, "slow.example:9092", true);
  does = async (ask) => { for (let i = 0; i < 2; i++) await asked(ask).then((line) => ask({ op: "read", line, many: 8 })).catch(() => {}); return { ok: null }; };
  assert.deepEqual([await took(t, () => it.asks({ look: "one" })), it.opened], [16_000, 2]);
});

// The system writes down all that it hears. What of that a component said itself, it might get to read again.
test("no password is told where a component has said something, and nothing of a component's comes before it", async () => {
  const system = { tls: true, user: "reader", password: "made-up", says: ["for {user}: ", "{password}. "] }, say = (line, text) => ({ op: "send", line, bytes: btoa(text) }), password = (line) => ({ op: "password", line });
  /** What the component asks for on a connection, one after the other, and what comes of each. */
  const comes = async (...asks) => {
    const it = world(bytes("welcome"), 7, undefined, true, system), whys = [];
    heard = [];
    does = async (ask) => {
      const { line } = await answered(ask({ op: "connect", system: "log", at: "" }));
      for (const one of asks) whys.push(await answered(ask(one(line))).then(() => "done", (e) => e.message));
      return { ok: null };
    };
    await it.asks({});
    assert.ok(!JSON.stringify([whys, heard]).includes("made-up"));
    return [String.fromCharCode(...it.sent), ...whys.map((why) => (/before anything else/.test(why) ? "too late" : /only reads there/.test(why) ? "not yet" : why))];
  };
  const begins = (line) => say(line, "a note of 60 letters: "), proves = (line) => ({ op: "proof", line, by: "SCRAM-SHA-256", said: "" });
  const way = "for reader: ", whole = "made-up. ";
  assert.deepEqual(await comes(begins, password, password), ["a note of 60 letters: ", "done", "too late", "too late"]);
  assert.deepEqual(await comes(proves, password), ["", "done", "too late"]);
  assert.deepEqual(await comes(password, begins, proves, password, begins, password), [way + whole + "a note of 60 letters: ", "done", "not yet", "not yet", "done", "done", "too late"]);
  // Nothing says how it is told one, or not in a way that can be sent: a component hears that, and not what there is, and the system hears nothing.
  const missing = `[503] "log" wants the password itself, and nothing says how it is told one: the composition does, in "says", beside "password"`;
  system.says = undefined;
  assert.deepEqual(await comes(password), ["", missing]);
  system.says = [{ size: 1, of: ["{password}", "x".repeat(250)] }];
  assert.deepEqual(await comes(password), ["", `[503] "log" cannot be told the password as the composition has it in "says"`]);
});

test("a component does not hear what a socket says of a password that could not be sent", async () => {
  const it = world(null, 1, undefined, true, { tls: true, user: "reader", password: "made-up", says: ["{password}"] }), { connect } = it.env.OUTSIDE, whys = [];
  it.env.OUTSIDE.connect = () => ({ ...connect(), writable: new WritableStream({ write: (part) => { throw new Error(`${part.length} bytes were not sent: ${String.fromCharCode(...part)}`); } }) });
  does = async (ask) => {
    const { line } = JSON.parse(await ask({ op: "connect", system: "log", at: "" })).ok;
    for (const op of ["password", "read"]) whys.push(await ask({ op, line, many: 1 }).then((said) => JSON.parse(said).error.message, (e) => e.message));
    return { ok: null };
  };
  await it.asks({});
  assert.deepEqual(whys, Array(2).fill('[504] "log" does not answer at log.example:9092: the connection was lost'));
});

/** A run of a change in this world, that was last heard of so long ago. */
let runs = 0;
const runOf = (ago = 0) => { const run = `once:l${++runs}#0.1`; running.set(run, { handing: { base: { at: 0, seed: "s" }, given: {} }, heard: Date.now() - ago, counts: new Map() }); return run; };

test("a run that was given up while it was silent says nothing more on a connection, nor opens one", async () => {
  const it = world(bytes("welcome"), 7), run = runOf();
  let counts = true, asked = 0;
  it.env.CHANGES = { idFromName: (name) => name, get: () => ({ stillCounts: async () => { asked++; return counts; } }) };
  const later = () => { running.get(run).heard -= SILENT_MS / 2 + 1; }, whys = [];
  does = async (ask) => {
    const line = JSON.parse(await ask({ op: "connect", system: "log", at: "" })).ok.line, says = (text) => ask({ op: "send", line, bytes: btoa(text) }).catch((e) => whys.push(e.message));
    await says("a");
    later();
    await says("b");
    counts = false;
    later();
    // (A component may make do without it.)
    await says("c");
    await says("d");
    whys.push(JSON.parse(await ask({ op: "connect", system: "log", at: "" })).error.message);
    return { ok: null };
  };
  await it.asks({ replay: run });
  assert.deepEqual([new TextDecoder().decode(Uint8Array.from(it.sent)), it.opened, asked], ["ab", 1, 4]);
  assert.deepEqual(whys.map((why) => /given up, and does nothing more/.test(why)), [true, true, true]);
});

test("a run that could not reach something says nothing more on a connection either", async () => {
  const it = world(bytes("welcome"), 7), run = runOf();
  let why = null;
  does = async (ask) => {
    const line = JSON.parse(await ask({ op: "connect", system: "log", at: "" })).ok.line;
    stopped.set(run, "away");
    await ask({ op: "send", line, bytes: btoa("a") }).catch((e) => { why = e.message; });
    return { ok: null };
  };
  await it.asks({ replay: run });
  assert.deepEqual([it.sent, /does nothing more/.test(why)], [[], true]);
});

test("of what a run was told outside it is known whether another run is told the same", async () => {
  const told = async (asks) => { const it = world(bytes("welcome"), 7), run = runOf(); it.env.CHANGES = { idFromName: (name) => name, get: () => ({ asks: async () => {} }) }; does = async (ask) => ({ ok: JSON.parse(await ask(asks)) }); const { ok, error } = await it.asks({ replay: run }); assert.ok(ok.ok, JSON.stringify([ok, error])); const { varies = false, line = false } = running.get(run); return [varies, line]; };
  const asks = (method, looks) => ({ op: "outside", system: "books", path: "/loans/1", ...(method && { method }), ...(method !== "GET" && { body: {} }), ...(looks && { looks }) });
  assert.deepEqual(await told(asks()), [false, false]);
  for (const one of [asks(null, true), asks("GET"), asks("POST"), asks("PUT"), asks("DELETE"), asks("PUT", true)]) assert.deepEqual(await told(one), [true, false], JSON.stringify(one));
  assert.deepEqual(await told({ op: "connect", system: "log", at: "" }), [true, true]);
});

test("how long a system outside has to answer counts from when it is asked, however long it takes to sign the question", async (t) => {
  const { timeout } = AbortSignal, it = world(null), asked = [];
  t.mock.method(AbortSignal, "timeout", (ms) => timeout.call(AbortSignal, ms / 100));
  // (Whoever signs has something to keep first, and no word of an object's gets out before that.)
  it.env.REGISTRY = { idFromName: (name) => name, get: () => ({ secret: async () => null, signed: () => new Promise((on) => setTimeout(on, 200, { key: "k", signature: "s" })) }) };
  it.env.OUTSIDE.fetch = async (url, { signal, headers }) => { signal.throwIfAborted(); asked.push([url, headers["x-appd-signature"]]); return Response.json(["Emma"]); };
  does = async (ask) => ({ ok: JSON.parse(await ask({ op: "outside", system: "partner", path: "/loans", method: "GET" })) });
  assert.deepEqual([await it.asks({ look: "a look" }), asked], [{ ok: { ok: { status: 200, body: ["Emma"] } } }, [["http://127.0.0.1:2/loans", "s"]]]);
});
