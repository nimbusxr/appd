// The module that a browser and an edge server run (framework/edge/src/inside), whole, and an origin that is made up:
// node --test framework/host/node.test.mjs
//
// It has one thread, and a call that waits for an answer is put aside while others go on. What the node's own program
// (framework/edge/src/node.rs has its tests) may hold while it waits, this may not: it would be held for all of them, so it ends there.
import assert from "node:assert/strict";
import { createHash, generateKeyPairSync, sign } from "node:crypto";
import { afterEach, test } from "node:test";
import { start } from "../edge/src/inside/module.ts";
import { load, nodeInside, stored } from "./test-object.mjs";

const { default: server, EdgeNode } = await load("server.ts"), module = new WebAssembly.Module(await nodeInside()), encode = (it) => new TextEncoder().encode(JSON.stringify(it)), none = new Uint8Array(0);
const real = performance.now.bind(performance);
afterEach(() => { performance.now = real; });
/** So much later, for the module as well. */
const later = (ms) => { const from = performance.now.bind(performance); performance.now = () => from() + ms; };
const idle = async () => { for (let i = 0; i < 5; i++) await new Promise((on) => setImmediate(on)); };

/** A component that does nothing, and what an application says of one that is embedded. */
const empty = Uint8Array.of(0, 97, 115, 109, 1, 0, 0, 0), sha = (it) => createHash("sha256").update(it).digest("hex");
const embedded = (name) => {
  const manifest = JSON.stringify({ name, version: "1.0.0" }), artifact = { name, version: "1.0.0", digest: sha(Buffer.concat([Buffer.from(`${manifest}\n`), empty])) }, entry = `main/${name}`;
  return { artifact: { ...artifact, manifest, wasm: Buffer.from(empty).toString("base64") },
    episode: { key: entry, entry, scope: "main", name, family: entry, arm: entry, seq: 1, state: "active", artifact, config: null, view: {}, provides: {}, entities: {}, embed: true } };
};
/** An origin with one application, in which these are installed: what a node asks it, and how long it waits for each. */
/** `route`: one of a component that only the origin has. */
function origin(names = [], scopes = ["main"], route = null, asks = []) {
  const installed = names.map(embedded), episodes = Object.fromEntries(installed.map(({ episode }) => [episode.key, episode]));
  if (route) episodes[route.episode] = { ...embedded(route.episode.split("/")[1]).episode, embed: false };
  const { publicKey, privateKey } = generateKeyPairSync("ed25519"), key = publicKey.export({ format: "der", type: "spki" }).subarray(-32).toString("base64");
  const payload = JSON.stringify({ app: "library", scopes, generation: 1, snapshot: { episodes, routes: route ? { main: [route] } : {}, tables: {}, splits: {} }, held: {}, artifacts: installed.map(({ artifact }) => artifact), nodes: [], listed: "", asks });
  const signature = sign(null, Buffer.from(`appd-bundle\n${sha(payload)}`), privateKey).toString("base64");
  // `takes`: so many milliseconds for each answer, and those that somebody waits for as long come when the test says so (`due`).
  // `knows`: the key of a node that the operator enrolled.
  // `has`: what it has for a machine that asks systems outside; `waits`: whether somebody still waits for that; `heard`: what the machine said.
  const it = { asked: [], held: null, lets: null, takes: 0, due: [], knows: null, has: [], heard: [], waits: () => true };
  const says = { told: ({ told }) => ({ became: told.map(() => ({ status: 201, answer: "{}", is: "applied", counted: null, again: false })) }), bundle: (asked) => asked.have === 1 ? { current: true } : { payload, key, signature }, replica: () => ({ generation: 1, entities: [] }),
    asked: () => ({ questions: it.has.splice(0) }), takes: ({ name }) => it.waits(name) ? {} : undefined, answered: (said) => { it.heard.push(said); return {}; },
    enrolment: () => {
      const word = it.knows && JSON.stringify({ app: "library", name: "desk", key: it.knows, scopes, issued: Date.now(), expires: Date.now() + 60_000 });
      return word && { payload: word, signature: sign(null, Buffer.from(`appd-enrolled\n${word}`), privateKey).toString("base64") };
    } };
  it.fetch = async ({ url }, body, whole, silent) => {
    const what = new URL(url).pathname.split("/").at(-1);
    it.asked.push({ what, whole, silent });
    if (it.held === what) { it.held = null; return new Promise((on) => { it.lets = on; }); }
    // (What somebody presses is answered at once: how many turns the rest takes meanwhile is not what is asked here.)
    if (what !== "holds") await idle();
    if (it.takes >= silent) { later(silent); return { lost: `nothing came for ${silent / 1000} s`, sent: true }; }
    if (it.takes) { await new Promise((on) => it.due.push(on)); later(it.takes); }
    if (what === "_health") return { status: 200, headers: [["x-appd", "1"]], body: encode({ ok: true }) };
    if (what === "loans") return { status: 201, headers: [["x-appd", "1"], ["x-appd-replay", "applied"]], body: encode({}) };
    const answer = says[what]?.(JSON.parse(new TextDecoder().decode(body) || "{}"));
    return { status: answer ? 200 : 404, headers: [["x-appd", "1"], ["content-type", "application/json"]], body: encode(answer ?? {}) };
  };
  return it;
}
/** The folder with what the operator set of the systems outside, which counts from the first look on: `set` is what is there now, `looks` how often somebody looked. */
const outside = (systems, print = "first") => {
  const it = { set: { now: { print, systems }, next: [], problem: null }, looks: 0, fetch: async (url) => {
    assert.equal(new URL(url).pathname, "/asks.json");
    it.looks++;
    return it.set ? new Response(JSON.stringify(it.set)) : new Response("Not Found", { status: 404 });
  } };
  return it;
};
async function opened(at, server = true, scopes = server ? ["main"] : null, more = {}, around = {}) {
  const said = [], cannot = () => { throw new Error("nothing runs here"); };
  const node = await start(module, { name: "desk", server, app: "library", origin: "https://library.example", ...(scopes && { scopes }), ...more }, none,
    { apart: server, compile: cannot, forget: cannot, run: cannot, fetch: at.fetch, log: (line) => said.push(line), ...around }, (why) => said.push(`ended: ${why}`));
  const status = async () => JSON.parse(new TextDecoder().decode((await node.control("GET", null, none)).body));
  return { node, said, status };
}

test("a node asks for what it runs and for its copies, one after the other, and nothing it holds is held while it waits", async () => {
  const at = origin(), { node, said, status } = await opened(at);
  await node.tick();
  assert.deepEqual(at.asked.map(({ what }) => what), ["bundle", "enrolment", "replica"]);
  // It had nothing to run, and nothing else to do than to wait for that. From then on what says nothing is given up sooner.
  assert.deepEqual(at.asked.map(({ whole, silent }) => [whole, silent]), [[60_000, 60_000], [10_000, 10_000], [60_000, 15_000]]);
  assert.deepEqual([said, (await status()).generation, (await status()).problem], [[], 1, null]);
  await node.control("POST", "sync", none);
  assert.deepEqual(at.asked.filter(({ what }) => what === "bundle").map(({ silent }) => silent), [60_000, 15_000]);
});

test("whoever asks while components are made ready is answered before the rest of them are, in a browser and on a server", async () => {
  for (const server of [false, true]) {
    const at = origin(["books", "loans", "rooms", "desks", "shelves"], server ? ["main"] : null), order = [];
    let hears;
    const pressed = new Promise((on) => { hears = on; });
    const node = await start(module, { name: "desk", server, app: "library", origin: "https://library.example", ...(server && { scopes: ["main"] }) }, none, {
      apart: server, run: () => assert.fail("the origin answers"), forget: () => {}, log: () => {}, fetch: at.fetch,
      compile: () => {
        // Somebody presses something just now, which is heard here once this thread has a moment.
        if (order.length === 0) setImmediate(() => hears(node.handle({ method: "POST", path: "/library/main/holds", query: "", headers: [] }, encode({ book: "emma" })).then(({ status }) => order.push(status))));
        order.push("made ready");
        return {};
      },
    }, (why) => assert.fail(why));
    await node.tick();
    await pressed;
    assert.deepEqual([order.filter((it) => it === "made ready").length, order.at(-1)], [5, "made ready"], `${server ? "on a server" : "in a browser"}: ${order.join(", ")}`);
  }
});

test("an answer that is late is named, and one that never comes keeps the node from nothing afterwards", async () => {
  for (const [what, words] of [["bundle", "which components run here"], ["replica", "the copies kept here"]]) {
    const at = origin(), { node, said, status } = await opened(at);
    await node.tick();
    at.held = what; const round = node.control("POST", "sync", none);
    while (!at.lets) await idle();
    assert.equal((await status()).problem, null);
    later(7_000);
    assert.deepEqual([(await status()).link, (await status()).problem], ["up", `the origin has not answered for 7 s: ${words}`]);
    at.lets({ lost: "nothing came for 15 s", sent: true }); await round;
    assert.equal((await status()).problem, "the origin could not be reached: nothing came for 15 s");
    assert.deepEqual(said, [`[desk] waited 7 s for an answer of the origin: ${words}`]);
    await node.control("POST", "sync", none);
    assert.deepEqual([(await status()).link, (await status()).problem], ["up", null]);
  }
});

test("what was kept here is told to the origin in one request, and by itself where there is only one", async () => {
  const route = { method: "POST", path: "/loans", episode: "main/loans", entrypoint: "Lend", phase: "service", open: true, offline: "queue" };
  const at = origin([], null, route), { node, said, status } = await opened(at, false), links = (up) => node.control("POST", "link", encode({ up }));
  const lend = async (n) => (await node.handle({ method: "POST", path: "/library/main/loans", query: "", headers: [["idempotency-key", `loan-${n}`], ["content-type", "application/json"]] }, encode({ n })));
  await node.tick();
  for (const [many, asked] of [[3, ["told"]], [1, ["loans"]]]) {
    await links(false);
    for (let n = 0; n < many; n++) { const it = await lend(`${many}-${n}`); assert.equal(it.status, 202, new TextDecoder().decode(it.body)); }
    at.asked.length = 0;
    await links(true);
    await node.control("POST", "sync", none);
    const { outbox, problem } = await status();
    assert.deepEqual([at.asked.map(({ what }) => what).filter((what) => ["told", "loans"].includes(what)), outbox.pending, problem, said], [asked, 0, null, []]);
  }
});

test("whoever is answered by an edge server is not offline, whatever it reaches, and whoever has the node on their own device is", async () => {
  const route = { method: "POST", path: "/loans", episode: "main/loans", entrypoint: "Lend", phase: "service", open: true, offline: "queue" };
  const lend = { method: "POST", path: "/library/main/loans", query: "" }, text = ({ body }) => new TextDecoder().decode(body), offline = ({ headers }) => headers.some(([name]) => name === "x-appd-offline");
  // (What people have for themselves is enrolled nowhere.)
  for (const [server, scopes] of [[true, ["main"]], [true, null], [false, null]]) {
    const at = origin([], scopes, route), { node, status } = await opened(at, server, scopes), alone = !scopes;
    at.knows = (await status()).key;
    await node.tick();
    const { link, problem } = await status();
    await node.control("POST", "link", encode({ up: false }));
    const kept = await node.handle({ ...lend, headers: [["idempotency-key", "one"], ["content-type", "application/json"]] }, encode({ book: "emma" }));
    const listed = await node.handle({ ...lend, path: "/library/_together", headers: [] }, encode({ scope: "main", asks: [{ key: "two", method: "POST", path: "/loans", body: "{}" }] }));
    const refused = await node.handle({ ...lend, method: "GET", headers: [] }, none), then = await status();
    assert.deepEqual([kept.status, JSON.parse(text(listed)).answers.map(({ status }) => status), refused.status, then.outbox.pending], [202, [202], 404, 2]);
    assert.deepEqual([link, problem, then.link, then.problem], ["up", null, alone ? "down" : "up", alone ? null : "the origin cannot be reached"]);
    assert.deepEqual([offline(kept), offline(listed), text(listed).includes("x-appd-offline")], [alone, alone, alone]);
  }
});

test("an origin that is slower than anybody waits is caught up with beside everything else, and whoever asks is answered here meanwhile", async () => {
  const at = origin(), { node, said, status } = await opened(at), link = async () => { const { link, problem } = await status(); return [link, problem]; };
  await node.tick();
  at.takes = Infinity;
  const began = Date.now();
  await node.control("POST", "sync", none);
  assert.deepEqual(await link(), ["up", "the origin could not be reached: nothing came for 15 s"]);
  // (It is left alone for as long as it took to fail.)
  await new Promise((on) => setTimeout(on, Date.now() - began + 5));
  // It is there again, and each of its answers takes three seconds.
  at.takes = 3_000; at.asked.length = 0;
  let over = false;
  const beside = node.tells().finally(() => { over = true; }), rounds = [];
  while (!over) {
    await idle();
    await node.tick();
    rounds.push((await node.handle({ method: "GET", path: "/library/main/loans", query: "", headers: [] }, none)).status, (await link())[1] === null);
    at.due.shift()?.();
  }
  await beside;
  // (It had waited in vain for as long as it does otherwise, and waits longer now.)
  const asked = at.asked.filter(({ whole }) => whole !== 2_000).map(({ what, silent }) => [what, silent]);
  assert.deepEqual(asked, [["_health", 4_000], ["bundle", 30_000], ["enrolment", 30_000], ["replica", 30_000]]);
  // (Nothing that is installed here could answer: it says so, and does not wait for the origin. Whoever looks after it hears all along that
  // the origin is away.)
  assert.deepEqual([[...new Set(rounds)], await link(), said.filter((line) => line.startsWith("ended"))], [[503, false], ["up", "the origin cannot be reached"], []]);
  // And as soon as it is quick again it is asked again.
  at.takes = 0;
  await new Promise((on) => setTimeout(on, 1_050));
  await node.tick();
  assert.deepEqual(await link(), ["up", null]);
});

test("whoever asks a server whose node says nothing is told to ask again, and where there is no store the node is waited for", async () => {
  const never = () => new Promise(() => {}), after = (ms, it) => new Promise((on) => setTimeout(on, ms, it));
  const asks = async (node, READY) => {
    const said = await server.fetch(new Request("http://127.0.0.1:8790/library/main/loans", { headers: { host: "127.0.0.1:8790" } }), { READY, NODES: { idFromName: (name) => name, get: () => node } });
    return [said.status, said.headers.get("retry-after"), await said.json()];
  };
  assert.deepEqual(await asks({ there: never, fetch: never }, "http://127.0.0.1:7000/ready"),
    [503, "1", { error: { code: "MOVING", message: "this node does not answer just now: ask again in a moment" } }]);
  assert.deepEqual(await asks({ there: never, fetch: () => after(2_000, Response.json(["Emma"])) }), [200, null, ["Emma"]]);
});

test("how long an answer may take counts from when workerd lets the question go, whatever is written until then", async (t) => {
  t.mock.timers.enable({ apis: ["setTimeout", "setInterval"] });
  const at = origin(), left = [];
  /** Whatever can go on without time going by has done so. */
  const calm = async () => { for (let i = 0; i < 5; i++) await idle(); };
  // The one gate that a durable object has: what is to leave waits for all that was written before (that is workerd's: io/io-gate.c++), and only
  // then does it look whether the question was given up. `sync` waits for the same. `writes`: something is written; what it returns has it kept.
  let gate = Promise.resolve();
  const writes = () => { let kept; gate = Promise.all([gate, new Promise((on) => { kept = on; })]); return () => { kept(); return calm(); }; };
  const storage = { ...stored().storage, sync: () => gate.then(() => {}), transactionSync: (does) => does() };
  const OUTSIDE = { fetch: async (url, { signal, body = none } = {}) => {
    // (Until it hears whether its server stays, a node does nothing by itself: what this one asks is what is asked for here.)
    if (url === "ready") return new Promise(() => {});
    await gate; signal.throwIfAborted();
    left.push(new URL(url).pathname.split("/").at(-1));
    const { status, headers, body: said } = await Promise.race([at.fetch({ url }, body), new Promise((_, no) => signal.addEventListener("abort", () => no(signal.reason)))]);
    return new Response(said, { status, headers });
  } };
  const node = new EdgeNode({ storage, id: { name: "default" }, waitUntil: () => {} }, { ORIGIN: "https://library.example", APP: "library", SCOPES: "main", READY: "ready", OUTSIDE });
  const asks = async (method, what = "") => (await node.fetch(new Request(`http://127.0.0.1/_edge/nodes/default${what}`, { method }))).json();
  /** Until that is done, a little time goes by. */
  const done = async (work) => { let over = false; work.finally(() => { over = true; }); while (!over) { await calm(); t.mock.timers.tick(10); } };
  const status = async () => { const { link, problem, generation } = await asks("GET"); return { link, problem, generation }; };

  // The store stands still, and before it is back something else is written, which it takes a minute for.
  const first = writes(), round = asks("POST", "/sync"); await calm();
  const second = writes(); await first();
  t.mock.timers.tick(61_000); await second(); await done(round);
  assert.deepEqual([await status(), left], [{ link: "up", problem: null, generation: 1 }, ["bundle", "enrolment", "replica"]]);

  // It counts all the same: once the question has left, and no answer comes.
  at.held = "bundle";
  const third = writes(), again = asks("POST", "/sync"); await calm();
  t.mock.timers.tick(61_000); await third();
  t.mock.timers.tick(14_000); await calm();
  assert.equal((await status()).link, "up");
  t.mock.timers.tick(1_000); await done(again);
  assert.deepEqual(await status(), { link: "up", problem: "the origin could not be reached: nothing came for 15 s", generation: 1 });
});

test("the origin has an edge server print, which writes that down first, and prints once what it is asked twice", async () => {
  const at = origin([], ["main"], null, ["printer"]), order = [], fetch = at.fetch;
  at.fetch = async (asked, ...more) => {
    if (!asked.url.startsWith("http://10.0.0.7:9100/")) return fetch(asked, ...more);
    order.push(`${asked.method} ${asked.url} ${new Map(asked.headers).get("idempotency-key") === "ab".repeat(24)}`);
    return { status: 201, headers: [], body: encode({ slip: 7 }) };
  };
  const { node, said, status } = await opened(at, true, ["main"], {}, { keep: async () => { order.push("kept"); } });
  await node.hears(encode(outside({ printer: { url: "http://10.0.0.7:9100" } }).set));
  assert.match(said.pop(), /: printer$/);
  // (Before the origin said that it is enrolled, and for what, it asks nobody.)
  await node.errands();
  at.knows = (await status()).key;
  await node.tick();
  assert.deepEqual([(await status()).asks, at.asked.some(({ what }) => what === "asked")], [{ printer: true }, false]);
  const question = { name: "ab".repeat(24), scope: "main", by: "main/loans", system: "printer", way: "changes", path: "/slips", body: { book: "emma" }, idempotent: false };
  for (let i = 0; i < 2; i++) { at.has.push(question); await node.errands(); }
  assert.deepEqual(order, ["kept", "POST http://10.0.0.7:9100/slips true"]);
  assert.deepEqual(at.heard, Array(2).fill({ name: question.name, heard: { is: "answer", value: { status: 201, body: { slip: 7 } } } }));
  // What nobody waits for any more is not printed, now or later.
  at.waits = () => false; at.has.push({ ...question, name: "cd".repeat(24) }); await node.errands();
  assert.deepEqual([order.length, at.heard.length], [2, 2]);
  at.waits = () => true;
  // While it waits there for a question, whoever asks it something else is answered.
  at.held = "asked"; const waits = node.errands();
  while (!at.lets) await idle();
  assert.equal((await status()).link, "up");
  at.lets({ status: 200, headers: [["x-appd", "1"]], body: encode({ questions: [] }) }); await waits;
  assert.deepEqual(said, []);
});

test("a node that breaks in one call goes on with no other, so that nothing is asked outside that is not written down", async () => {
  const at = origin([], ["main"], null, ["printer"]), order = [], fetch = at.fetch;
  let lets = null, breaks = false;
  at.fetch = async (asked, ...more) => {
    if (breaks) throw new Error("this breaks it");
    if (!asked.url.startsWith("http://10.0.0.7:9100/")) return fetch(asked, ...more);
    order.push("printed");
    return { status: 201, headers: [], body: encode({ slip: 7 }) };
  };
  const { node, said, status } = await opened(at, true, ["main"], {}, { keep: () => new Promise((on) => { lets = on; }) });
  await node.hears(encode(outside({ printer: { url: "http://10.0.0.7:9100" } }).set));
  assert.match(said.pop(), /: printer$/);
  at.knows = (await status()).key;
  await node.tick();
  at.has.push({ name: "ab".repeat(24), scope: "main", by: "main/loans", system: "printer", way: "changes", path: "/slips", body: { book: "emma" }, idempotent: false });
  const prints = node.errands().then(() => "it went on", (e) => e.message);
  while (!lets) await idle();
  breaks = true;
  const breaking = node.control("POST", "sync", none).then(() => "it went well", (e) => e.message);
  // (At once: it does not wait for the disk first.)
  assert.deepEqual(await Promise.all([breaking, prints]), Array(2).fill("this breaks it"));
  breaks = false; lets(); await idle();
  assert.deepEqual([order, said], [[], ["ended: Error: this breaks it"]]);
  await assert.rejects(node.tick(), /this breaks it/);
});

test("a server that is told to leave has nothing of its node's under way a moment later, however late the origin is, and who waits is told to ask again", async (t) => {
  const at = origin(), within = (ms, it) => Promise.race([it, new Promise((_, no) => setTimeout(no, ms, new Error(`not within ${ms} ms`)))]);
  let stays = true, looked = 0, open = 0;
  t.after(() => { stays = false; });
  const OUTSIDE = { fetch: async (url, { signal, body = none } = {}) => {
    if (url === "ready") { looked++; return new Response(null, { status: stays ? 200 : 503 }); }
    open++;
    try {
      const { status, headers, body: said } = await Promise.race([at.fetch({ url }, body), new Promise((_, no) => signal.addEventListener("abort", () => no(signal.reason)))]);
      return new Response(said, { status, headers });
    } finally { open--; }
  } };
  const node = new EdgeNode({ storage: { ...stored().storage, sync: async () => {}, transactionSync: (does) => does() }, id: { name: "default" }, waitUntil: () => {} },
    { ORIGIN: "https://library.example", APP: "library", SCOPES: "main", READY: "ready", OUTSIDE });
  const asks = (method, path, body) => node.fetch(new Request(`http://127.0.0.1:8790${path}`, { method, body })), status = async () => (await asks("GET", "/_edge/nodes/default")).json();
  await asks("POST", "/_edge/nodes/default/sync");
  assert.equal((await status()).link, "up");

  // Somebody presses something, and the origin says nothing to it. Nor to what the node asks by itself.
  at.held = "holds"; const pressed = asks("POST", "/library/main/holds", JSON.stringify({ book: "emma" }));
  while (!at.lets) await idle();
  stays = false;
  const said = await within(1_000, pressed);
  assert.deepEqual([said.status, said.headers.get("retry-after"), (await said.json()).error.code, open], [503, "1", "MOVING", 0]);
  await new Promise((on) => setTimeout(on, 300)); const last = looked;
  await new Promise((on) => setTimeout(on, 300));
  assert.equal(looked, last, "it goes on looking, and that is under way for as long as it does");

  // It stays after all: with whoever asks next the node goes on as before.
  stays = true; at.asked.length = 0;
  assert.equal((await status()).link, "up");
  await new Promise((on) => setTimeout(on, 1_000));
  assert.deepEqual([(await asks("POST", "/_edge/nodes/default/sync")).status, at.asked.some(({ what }) => what === "bundle")], [200, true]);
});

test("a server that is told to leave hears a printer that it asked, and asks it nothing more", async (t) => {
  const at = origin([], ["main"], null, ["printer"]), printed = [];
  let stays = true, prints;
  t.after(() => { stays = false; });
  const OUTSIDE = { fetch: async (url, { signal, headers, body = none } = {}) => {
    if (url === "ready") return new Response(null, { status: stays ? 200 : 503 });
    const slip = url.startsWith("http://10.0.0.7:9100/") && new Promise((on) => { printed.push(headers); prints = () => on({ status: 201, headers: [], body: encode({ slip: 7 }) }); });
    const { status, headers: more, body: said } = await Promise.race([slip || at.fetch({ url }, body), new Promise((_, no) => signal.addEventListener("abort", () => no(signal.reason)))]);
    return new Response(said, { status, headers: more });
  } };
  const node = new EdgeNode({ storage: { ...stored().storage, sync: async () => {}, transactionSync: (does) => does() }, id: { name: "default" }, waitUntil: () => {} },
    { ORIGIN: "https://library.example", APP: "library", SCOPES: "main", READY: "ready", OUTSIDE, ASKS: outside({ printer: { url: "http://10.0.0.7:9100" } }) });
  const asks = (method, path) => node.fetch(new Request(`http://127.0.0.1:8790${path}`, { method })), sync = () => asks("POST", "/_edge/nodes/default/sync");
  at.knows = (await (await asks("GET", "/_edge/nodes/default")).json()).key;
  await sync();
  const question = (name) => ({ name: name.repeat(24), scope: "main", by: "main/loans", system: "printer", way: "changes", path: "/slips", body: { book: "emma" }, idempotent: false });
  at.has.push(question("ab"));
  while (!prints) await idle();
  stays = false;
  await new Promise((on) => setTimeout(on, 300));
  prints();
  await new Promise((on) => setTimeout(on, 300));
  assert.equal(printed.length, 1);
  // Whoever has the node next has been told what it said: the origin asks again, and nothing is printed.
  stays = true; at.has.push(question("ab"));
  await sync();
  while (!at.heard.length) await idle();
  assert.deepEqual([printed.length, at.heard], [1, [{ name: question("ab").name, heard: { is: "answer", value: { status: 201, body: { slip: 7 } } } }]]);
});

test("a server that no longer reaches the origin waits there for no question, and does again soon after it is back", async (t) => {
  const at = origin([], ["main"], null, ["printer"]);
  let stays = true, open = 0;
  t.after(() => { stays = false; });
  const OUTSIDE = { fetch: async (url, { signal, body = none } = {}) => {
    if (url === "ready") return new Response(null, { status: stays ? 200 : 503 });
    const polls = url.endsWith("/_edge/asked");
    if (polls) open++;
    try {
      const { status, headers, body: said } = await Promise.race([polls ? new Promise(() => {}) : at.fetch({ url }, body), new Promise((_, no) => signal.addEventListener("abort", () => no(signal.reason)))]);
      return new Response(said, { status, headers });
    } finally { if (polls) open--; }
  } };
  const node = new EdgeNode({ storage: { ...stored().storage, sync: async () => {}, transactionSync: (does) => does() }, id: { name: "default" }, waitUntil: () => {} },
    { ORIGIN: "https://library.example", APP: "library", SCOPES: "main", READY: "ready", OUTSIDE, ASKS: outside({ printer: { url: "http://10.0.0.7:9100" } }) });
  const asks = (method, path, body) => node.fetch(new Request(`http://127.0.0.1:8790/_edge/nodes/default${path}`, { method, ...(body && { body: JSON.stringify(body) }) }));
  at.knows = (await (await asks("GET", "")).json()).key;
  await asks("POST", "/sync");
  while (!open) await idle();
  await asks("POST", "/link", { up: false }); await idle();
  assert.equal(open, 0);
  await new Promise((on) => setTimeout(on, 1_500));
  assert.equal(open, 0);
  await asks("POST", "/link", { up: true });
  const since = Date.now();
  while (!open) await idle();
  assert.ok(Date.now() - since < 2_000);
});

test("the systems outside that the operator set on a server are told its own node and no other, are written nowhere, and are set by no request", async (t) => {
  let stays = true;
  t.after(() => { stays = false; });
  const at = origin();
  const OUTSIDE = { fetch: async (url, { body } = {}) => { if (url === "ready") return new Response(null, { status: stays ? 200 : 503 }); const { status, headers, body: said } = await at.fetch({ url }, body); return new Response(said, { status, headers }); } };
  const folders = [];
  const node = (name) => {
    const disk = stored(), ASKS = outside({ printer: { url: "http://10.0.0.7:9100" }, payments: { url: "https://api.payments.example", key: "made-up-1" } });
    folders.push(ASKS);
    const it = new EdgeNode({ storage: { ...disk.storage, sync: async () => {}, transactionSync: (does) => does() }, id: { name }, waitUntil: () => {} }, { ORIGIN: "https://library.example", APP: "library", SCOPES: "main", READY: "ready", OUTSIDE, ASKS });
    const asks = async (method, what = "", said) => { const answer = await it.fetch(new Request(`http://127.0.0.1/_edge/nodes/${name}${what}`, { method, ...(said && { body: JSON.stringify(said) }) })); return { status: answer.status, text: await answer.text() }; };
    /** All that it keeps, whatever it is. */
    const keeps = () => JSON.stringify([...disk.keys]) + disk.db.prepare("SELECT name FROM sqlite_master WHERE type = 'table'").all().flatMap(({ name }) => disk.db.prepare(`SELECT * FROM "${name}"`).all()).flatMap((row) => Object.values(row)).map((it) => it instanceof Uint8Array ? Buffer.from(it).toString("latin1") : String(it)).join("\n");
    return { asks, keeps };
  };
  const said = { origin: "https://library.example", app: "library" }, log = [], write = console.log;
  console.log = (line) => log.push(line);
  try {
    const own = node("default"), other = node("desk");
    // Nobody sets them with a request: neither for the server's own, nor for another, which does not begin with it.
    for (const { asks } of [own, other]) for (const outside of [{ payments: { url: "https://elsewhere.example", key: "made-up-2" } }, null]) {
      const { status, text } = await asks("PUT", "", { ...said, outside });
      assert.deepEqual([status, JSON.parse(text).error.code, text.includes("made-up")], [400, "BAD_NODE", false]);
    }
    assert.deepEqual([folders.map(({ looks }) => looks), other.keeps().includes("library")], [[0, 0], false]);
    const shown = [];
    for (const { asks } of [own, other]) {
      assert.equal((await asks("PUT", "", said)).status, 200);
      for (const what of ["/sync", ""]) shown.push((await asks(what ? "POST" : "GET", what)).text);
    }
    // Whoever is told them has looked for them, and nobody else has.
    assert.deepEqual(folders.map(({ looks }) => looks > 0), [true, false]);
    for (const text of [...shown, own.keeps(), other.keeps(), ...log]) assert.ok(!text.includes("made-up") && !text.includes("payments.example"), text);
  } finally { console.log = write; }
});

test("another address in the file on a server counts a moment later, and a slip that is being printed comes out where it began", async (t) => {
  const at = origin([], ["main"], null, ["printer"]), printed = [];
  let stays = true, prints = null;
  t.after(() => { stays = false; });
  const OUTSIDE = { fetch: async (url, { signal, headers, body = none } = {}) => {
    if (url === "ready") return new Response(null, { status: stays ? 200 : 503 });
    const slip = /^http:\/\/10\.0\.0\.\d+:9100\//.test(url) && new Promise((on) => { printed.push([new URL(url).hostname, new Headers(headers).get("authorization")]); prints = () => on({ status: 201, headers: [], body: encode({ slip: printed.length }) }); });
    const { status, headers: more, body: said } = await Promise.race([slip || at.fetch({ url }, body), new Promise((_, no) => signal.addEventListener("abort", () => no(signal.reason)))]);
    return new Response(said, { status, headers: more });
  } };
  const ASKS = outside({ printer: { url: "http://10.0.0.7:9100" } });
  const node = new EdgeNode({ storage: { ...stored().storage, sync: async () => {}, transactionSync: (does) => does() }, id: { name: "default" }, waitUntil: () => {} },
    { ORIGIN: "https://library.example", APP: "library", SCOPES: "main", READY: "ready", OUTSIDE, ASKS });
  const asks = (method, path) => node.fetch(new Request(`http://127.0.0.1:8790${path}`, { method })), status = async () => (await asks("GET", "/_edge/nodes/default")).json();
  at.knows = (await status()).key;
  await asks("POST", "/_edge/nodes/default/sync");
  const question = (name) => ({ name: name.repeat(24), scope: "main", by: "main/loans", system: "printer", way: "changes", path: "/slips", body: { book: "emma" }, idempotent: false });
  const looked = async () => { const from = ASKS.looks; while (ASKS.looks < from + 2) await new Promise((on) => setTimeout(on, 50)); };
  at.has.push(question("ab"));
  while (!prints) await idle();
  const first = prints;
  // While that printer is at it, the operator puts another in its place. The others here do not have the file yet, and whoever looks at this one sees that.
  const [before, now] = [ASKS.set.now, { print: "second", systems: { printer: { url: "http://10.0.0.8:9100" } } }];
  ASKS.set = { now: before, next: [now], problem: "a new outside.json is on 10.0.0.1:7000, and not on 10.0.0.2:7000 yet" };
  await looked();
  assert.match((await status()).problem, /not on 10\.0\.0\.2:7000 yet/);
  prints = null; at.has.push(question("cd"));
  while (!prints) await idle();
  prints();
  while (at.heard.length < 1) await idle();
  // Now they have.
  ASKS.set = { now, next: [], problem: null };
  await looked();
  assert.equal((await status()).problem, null);
  prints = null; at.has.push(question("ef"));
  while (!prints) await idle();
  prints(); first();
  while (at.heard.length < 3) await idle();
  assert.deepEqual(printed.map(([host]) => host), ["10.0.0.7", "10.0.0.7", "10.0.0.8"]);
  assert.deepEqual(at.heard.map(({ name, heard }) => [name.slice(0, 2), heard.is, heard.value?.status]), [["cd", "answer", 201], ["ef", "answer", 201], ["ab", "answer", 201]]);
});
