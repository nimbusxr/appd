// What somebody pressed goes out in one request, and each of it is done once and in its order, whatever dies and however often it is
// sent: node --test framework/host/together.test.mjs (SEEDS: how many histories)
//
// These are the front of the host (src/index.ts, src/together.ts), the list of changes, the hosts of the records, the class that a component
// runs in and the core as they are (docs/adrs/0141), each in processes that end at any moment. What is played is workerd, a component with two
// records, and an app that sends what has no answer again, to whichever process is there. Time goes by here only while something waits.
import assert from "node:assert/strict";
import { after, test } from "node:test";
import { dice, load, machine, side, unlessCancelled } from "./test-object.mjs";

const real = { now: Date.now, setTimeout: globalThis.setTimeout, clearTimeout: globalThis.clearTimeout, warn: console.warn, error: console.error };
let now = Date.UTC(2027, 0, 5, 9), timers = [];
Date.now = () => now;
globalThis.setTimeout = (does, ms = 0, ...more) => { const timer = { at: now + Math.max(1, ms), does: () => does(...more) }; timers.push(timer); return timer; };
globalThis.clearTimeout = (timer) => { timers = timers.filter((one) => one !== timer); };
console.warn = console.error = () => {};
after(() => { Date.now = real.now; Object.assign(globalThis, { setTimeout: real.setTimeout, clearTimeout: real.clearTimeout }); Object.assign(console, { warn: real.warn, error: real.error }); });

/** The host three times over: what a module keeps is each process's own. */
const hosts = await Promise.all([1, 2, 3].map(() => load("index.ts")));
/** The desk's component: it counts what is lent, and writes each loan into a book. `at`: how it is with a desk, by its name. */
const desks = new Map();
const { Entity, Component } = await side(class {
  memory = { buffer: { byteLength: 0 } };
  limits = { taken: () => 0 };
  system = () => 0;
  async invoke(request, host) {
    const asked = JSON.parse(request);
    const ask = async (asks) => { const { ok, error } = JSON.parse(await host(asks, JSON.stringify(asks)).catch((e) => JSON.stringify({ error: { message: e.message } }))); if (error) throw new Error(error.message); return ok; };
    try { return { ok: await (asked.kind === "entity" ? record(ask, asked) : lends(ask, asked)) }; } catch (e) { return { error: { message: e.message } }; }
  }
});
async function record(ask, { id, method, args: [given] }) {
  const { roll } = desks.get(id.split(".")[0]);
  await turns(Math.floor(roll() * 3));
  if (method === "adds") { const total = ((await ask({ op: "state.get", key: "total" })) ?? 0) + given; await ask({ op: "state.put", key: "total", value: total }); return total; }
  const all = [...((await ask({ op: "state.get", key: "all" })) ?? []), given];
  await ask({ op: "state.put", key: "all", value: all });
  return all.length;
}
async function lends(ask, { args: [{ method, body }] }) {
  if (method === "GET") return { status: 200, body: { screen: true } };
  const { desk, n, how } = body, { roll } = desks.get(desk), on = (id, method, given) => ask({ op: "entity", kind: "book", id: `${desk}.${id}`, method, args: [given] });
  if (how === "refused") throw new Error("[422] nobody has it");
  const total = await on("count", "adds", n);
  await turns(Math.floor(roll() * 3));
  if (how === "late") throw new Error("[409] somebody was quicker");
  return { status: 201, body: { total, lines: await on("lines", "writes", { key: body.key, total }) } };
}
const turns = async (n) => { while (n-- > 0) await new Promise((on) => setImmediate(on)); };

let count = 0;
/** A library's desk, in three processes that share what is stored. `slow`: how much time goes by at each turn, at most. */
function library(roll, slow) {
  const app = `library${++count}`, desk = `desk${count}`, key = "main/loans#1", never = new Promise(() => {});
  const episode = { key, entry: "main/loans", scope: "main", name: "loans", family: "main/loans", arm: "main/loans", seq: 1, state: "active", artifact: { name: "loans", version: "1.0.0", digest: "d1" }, config: null,
    view: {}, provides: {}, entities: { book: { schema: 1, reads: [] } }, limits: { steps: 1, memory: 1 } };
  const served = (method, path) => ({ method, path, episode: key, entrypoint: "Loans", phase: "service", open: true });
  const published = { episodes: { [key]: episode }, routes: { main: [served("POST", "/loans"), served("GET", "/desk")] }, tables: {}, splits: {}, generation: 1, grace: {} };
  const objects = new Map(), quiet = new Proxy({}, { get: (_, asked) => (asked === "then" ? undefined : async () => undefined) });
  desks.set(desk, { roll });
  /** A process with a front. `over`: it has ended, and nothing that it asked is ever answered. */
  const begun = (n) => {
    const { default: front, ComponentContext, Finisher } = hosts[n], it = { over: false };
    const lives = async (work) => { const said = await work.then((value) => ({ value }), (error) => ({ error })); if (it.over) return never; if (said.error) throw said.error; return said.value; };
    const only = (get) => ({ idFromName: (name) => name, get });
    const calls = (name, make) => new Proxy({}, { get: (_, asked) => (asked === "then" ? undefined : (...args) => (it.over ? never : lives(objectOf(name, make).asked((one) => one[asked](...structuredClone(args)))))) });
    const env = {
      LOADER: { get: () => ({ getEntrypoint: (_, { props }) => (props.episode ? new Component({ props }, {}) : { there: async () => {} }), getDurableObjectClass: (_, { props }) => ({ of: Entity, props }) }) },
      SUPERVISOR: only(() => ({ snapshot: async () => ({ published, holds: 60_000, unlike: [] }) })), WATCH: only(() => quiet), TIMES: only(() => quiet), LEDGER: only(() => quiet), REGISTRY: only(() => quiet),
      CLOCK: only(() => ({ goesRound: async () => { throw new Error("nobody answers"); } })),
      ENTITY: only((name) => calls(`record ${name}`, (ctx) => new hosts[0].EntityHost(ctx, objectsEnv))), CHANGES: only((name) => calls(`changes ${name}`, (ctx) => new hosts[0].Changes(ctx, objectsEnv))),
    };
    const ctx = { waitUntil: (work) => { work.catch(() => {}); }, exports: { ComponentContext: ({ props }) => new ComponentContext({ props, waitUntil: ctx.waitUntil, exports: ctx.exports }, env), Finisher: () => new Finisher(ctx, env) } };
    return Object.assign(it, { env, ctx, fetch: (request) => lives(front.fetch(request, env, ctx)) });
  };
  /** An object that is stored. Whoever asks one whose process ends meanwhile hears that the connection is gone. */
  const objectOf = (name, make) => {
    if (!objects.has(name)) {
      const lost = new Set(), of = machine((ctx) => make({ ...ctx, exports: here.ctx.exports }), roll);
      objects.set(name, {
        of, ends() { of.ends(); for (const no of lost) no(new Error("Network connection lost.")); lost.clear(); },
        async asked(does) {
          let mine; const cut = new Promise((_, no) => { lost.add(mine = no); });
          try { const { value, error } = await Promise.race([of.answers(does), cut]); if (error) throw new Error(error.message); return structuredClone(value); } finally { lost.delete(mine); }
        },
      });
    }
    return objects.get(name);
  };
  // (What an object asks for itself it asks from a process of its own, which does not end: a machine ends by itself.)
  const here = begun(0), objectsEnv = here.env, there = [0, 1, 2].map(begun);
  return {
    desk, app,
    /** Somebody asks one of the processes. Null: nobody heard what became of it, for the process ended, or they waited no longer. */
    async asks(list) {
      const n = Math.floor(roll() * 3), one = there[n], alone = list.length === 1 && roll() < 0.7, body = ({ how, n, key }) => JSON.stringify({ desk, n, how, key });
      const send = (path, headers, body) => new Request(`http://here/${app}/${path}`, { method: "POST", headers: { host: "here", "content-type": "application/json", "x-then": "desk", ...headers }, body });
      const asked = one.fetch(alone ? send("main/loans", { "idempotency-key": list[0].key }, body(list[0])) : send("_together", {}, JSON.stringify({ scope: "main", asks: list.map((it) => ({ key: it.key, method: "POST", path: "/loans", body: body(it) })) })));
      const what = roll(), over = what < 0.5 ? turns(Math.floor(roll() * 16 * list.length)).then(() => null) : never, said = await Promise.race([asked, over]);
      if (!said) {
        if (what < 0.4) {
          one.over = true; there[n] = begun(n);
          for (const [, object] of objects) if (roll() < 0.4) object.ends();
        } else asked.catch(() => {});
        return null;
      }
      const all = await said.json();
      if (said.headers.has("retry-after")) { assert.equal(said.status, 503); await new Promise((on) => setTimeout(on, 300 + 700 * roll())); return null; }
      if (!alone) assert.equal(said.status, 200, JSON.stringify(all));
      return alone ? { answers: [{ status: said.status, answer: all.answer }], then: all.then } : all;
    },
    /** Time goes by while this is not done, and whoever is to be woken is. */
    async until(work, atMost = slow) {
      let over = false;
      const said = work.finally(() => { over = true; });
      said.catch(() => {});
      for (let n = 0; !over; n++) {
        assert.ok(n < 60_000, "nothing comes of it");
        await turns(1);
        now += Math.floor(roll() * atMost);
        for (const timer of timers.filter(({ at }) => at <= now)) { clearTimeout(timer); timer.does(); }
        for (const { of } of objects.values()) if (of.alarm !== null && of.alarm <= now && !of.ringing) { of.ringing = true; void of.rings().finally(() => { of.ringing = false; }); }
      }
      return said;
    },
    /** What the two records have by now. */
    has() {
      const of = (id, what) => [...objects].filter(([name]) => name.endsWith(`/${desk}.${id}`)).flatMap(([, { of }]) => Object.values(of.left()).map(({ keys, tables }) => ({ keys, tables }))).map(({ keys }) => keys[what] ?? Object.entries(keys).find(([key]) => key.endsWith(what))?.[1]).find((it) => it !== undefined);
      return { total: of("count", "total") ?? 0, all: of("lines", "all") ?? [] };
    },
  };
}
const nap = (ms) => new Promise((on) => setTimeout(on, ms));

test("one after the other, each with its own answer, and the screen once", async () => {
  // (No time goes by. A list ends early after half a second, and a slow machine takes many turns for what a quick one does in few.)
  const it = library(() => 0.9, 0), list = [["a", 1], ["b", 2, "refused"], ["c", 3], ["d", 4, "late"], ["e", 5]].map(([key, n, how = "lent"]) => ({ key, n, how }));
  const { answers, then } = await it.until(it.asks(list));
  assert.deepEqual(answers.map(({ status, answer }) => [status, answer.error?.message ?? answer]), [[201, { total: 1, lines: 1 }], [422, "nobody has it"], [201, { total: 4, lines: 2 }], [409, "somebody was quicker"], [201, { total: 13, lines: 3 }]]);
  assert.deepEqual([then, it.has()], [{ screen: true }, { total: 13, all: [{ key: "a", total: 1 }, { key: "c", total: 4 }, { key: "e", total: 13 }] }]);
});

/** What each of these comes to where nothing dies, and what the records have after each. */
function wanted(list) {
  let total = 0;
  const all = [], states = [{ total, all: [] }], answers = list.map(({ key, n, how }) => {
    if (how !== "refused") total += n;
    if (how === "lent") all.push({ key, total });
    states.push({ total, all: [...all] });
    return how === "refused" ? [422, "nobody has it"] : how === "late" ? [409, "somebody was quicker"] : [201, { total, lines: all.length }];
  });
  return { answers, states };
}

test("whatever ends in the middle and however often they are sent, each is done once, in its order, and has the answer it would have had", async (t) => {
  const seeds = Number(process.env.SEEDS ?? 60), first = Number(process.env.SEED ?? 1), had = { lost: 0, short: 0, several: 0, left: 0, unfinished: 0 };
  for (let seed = first; seed < first + seeds; seed++) {
    await unlessCancelled(t);
    timers = [];
    const roll = dice(seed), it = library(roll, 2 + Math.floor(roll() * 24)), pressed = Array.from({ length: 1 + Math.floor(roll() * 9) }, (_, i) => ({ key: `${seed}-${i}`, n: 1 + Math.floor(roll() * 9), how: roll() < 0.15 ? "refused" : roll() < 0.1 ? "late" : "lent" }));
    const { answers, states } = wanted(pressed), leaves = roll() < 0.25 ? Math.floor(roll() * 5) : Infinity, heard = [];
    try {
      await it.until((async () => {
        for (let asked = 0; heard.length < pressed.length; ) {
          // What waits by now goes together, and is sent again as it was until somebody answers.
          const list = pressed.slice(heard.length, heard.length + 1 + Math.floor(roll() * (pressed.length - heard.length)));
          let said = null;
          while (!said) { if (asked++ >= leaves) return; said = await it.asks(list); had.lost += !said; }
          assert.ok(said.answers.length >= 1 && said.answers.length <= list.length, `${said.answers.length} of ${list.length}`);
          had.several += list.length > 1; had.short += said.answers.length < list.length;
          heard.push(...said.answers.map(({ status, answer }) => [status, answer.error?.message ?? answer]));
        }
      })());
      assert.deepEqual(heard, answers.slice(0, heard.length));
      if (heard.length < pressed.length) {
        // The app was closed. What had begun is finished by whoever keeps the changes, and nothing else is ever done.
        had.left++;
        await it.until(nap(120_000), 100);
        const { total, all } = it.has(), at = states.findLastIndex((one) => JSON.stringify(one) === JSON.stringify({ total, all }));
        had.unfinished += at > heard.length;
        assert.ok(at >= heard.length, `${JSON.stringify({ total, all })} is what no number of them comes to: ${JSON.stringify(states)}`);
      } else assert.deepEqual(it.has(), states.at(-1));
    } catch (e) { throw new Error(`SEED=${seed}: ${e.message}`, { cause: e }); }
  }
  if (seeds >= 60) for (const [what, n] of Object.entries(had)) assert.ok(n > 0, `there was no history in which something was ${what}`);
  t.diagnostic(JSON.stringify(had));
});
