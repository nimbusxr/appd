// Requests that would wait for each other for good end, and nobody else gives way: node --test framework/host/crossing.test.mjs
//
// These are the host of a record (src/entity.ts), the class its component runs in (src/shim.js.txt), the way from one record
// to the next (src/context.ts) and the core as they are (docs/adrs/0119). What is played is a component whose records are desks: a
// letter goes from desk to desk in the order that is written on it, and each waits until all after it have it. The seconds
// that somebody waits before they look go by a hundred times as fast.
import assert from "node:assert/strict";
import { after, afterEach, beforeEach, test } from "node:test";
import { clock, dice, load, machine, side, unlessCancelled } from "./test-object.mjs";

const { setTimeout } = globalThis, FASTER = 100;
globalThis.setTimeout = (does, ms, ...more) => setTimeout(does, ms / FASTER, ...more);
const { EntityHost, ComponentContext, looks, running, stopped } = await load(["entity.ts", "context.ts", "runtime.ts"]);
const nap = (ms) => new Promise((on) => setTimeout(on, ms)), turns = async (n) => { while (n-- > 0) await new Promise((on) => setImmediate(on)); };

/** The office a component's code runs in just now, by the letter it is handed. */
const offices = new Map();
const { Entity, Component } = await side(class {
  memory = { buffer: { byteLength: 0 } };
  limits = { taken: () => 0 };
  system = () => 0;
  async invoke(request, host) {
    const asked = JSON.parse(request), [letter] = asked.args;
    const ask = async (asks) => { const { ok, error } = JSON.parse(await host(asks, JSON.stringify(asks)).catch((e) => JSON.stringify({ error: { message: e.message } }))); if (error) throw new Error(error.message); return ok; };
    try { return { ok: await offices.get(letter.id)[asked.kind](ask, asked, letter) }; } catch (e) { return { error: { message: e.message } }; }
  }
});

const warn = console.warn;
let warned, time;
// (No component is loaded here, which would be taken for one that does not come.)
beforeEach(() => { time = clock(); warned = []; console.warn = (line) => warned.push(JSON.parse(line)); });
afterEach(() => { time.stop(); console.warn = warn; assert.deepEqual([looks.size, running.size, stopped.size], [0, 0, 0], "nothing is left of any of them"); });
// What was said is remembered for minutes. When all are done an hour goes by, or whoever sweeps that out goes on for good, and this with it.
// (Of a test that was cancelled some are not done yet.)
let under = [];
after(async () => { await Promise.allSettled(under); clock(time.now + 3_600_000); });

let count = 0;
function office(roll = dice(1)) {
  const app = `office${++count}`, key = "main/desks#1", desks = new Map(), isAt = new Map(), wants = new Map(), it = { app, given: 0, began: 0 };
  const episode = { key, entry: "main/desks", scope: "main", name: "desks", family: "main/desks", arm: "main/desks", seq: 1, state: "active", artifact: { name: "desks", version: "1.0.0", digest: "d1" }, config: null,
    view: { porter: { episode: key, entrypoint: "Porter" } }, provides: { porter: { entrypoint: "Porter" } }, entities: { desk: { schema: 1, reads: [] } }, limits: { steps: 1, memory: 1 } };
  const published = { episodes: { [key]: episode }, routes: {}, tables: {}, splits: {}, generation: 1, grace: {} };
  const only = (get) => ({ idFromName: (name) => name, get });
  const env = {
    LOADER: { get: () => ({ getEntrypoint: (_, { props }) => (props.episode ? new Component({ props }, {}) : { there: async () => {} }), getDurableObjectClass: (_, { props }) => ({ of: Entity, props }) }) },
    SUPERVISOR: only(() => ({ snapshot: async () => ({ published, holds: 60_000, unlike: [] }) })), WATCH: only(() => ({ changed: async () => {} })),
    ENTITY: only((name) => new Proxy({}, { get: (_, method) => async (...args) => {
      if (it.away?.has(name)) throw new Error("Network connection lost.");
      if (it.busy?.has(name)) throw Object.assign(new Error("Durable Object is overloaded."), { overloaded: true });
      if (!desks.has(name)) desks.set(name, machine((ctx) => new EntityHost({ ...ctx, exports: { ComponentContext: context } }, env), roll));
      const { value, error } = await desks.get(name).answers((host) => host[method](...structuredClone(args)));
      if (error) throw new Error(error.message);
      return structuredClone(value);
    } })),
  };
  const context = ({ props }) => new ComponentContext({ props, waitUntil: (work) => { work.catch(() => {}); } }, env);
  /** Whoever wants a desk is waited for by whoever wants one of theirs, and so on: does that come back? */
  const goesRound = (letter) => {
    const way = [letter];
    for (let on = isAt.get(wants.get(letter)); on !== undefined && way.length <= isAt.size; on = isAt.get(wants.get(on))) { if (on === letter) return true; way.push(on); }
    return false;
  };
  const next = async (ask, { id, by, ...more }) => {
    if (!by.length) return "arrived";
    wants.set(id, by[0]);
    try { return await ask({ op: "entity", kind: "desk", id: by[0], method: "take", args: [{ ...more, id, by: by.slice(1) }] }); } catch (e) {
      // (Whoever asked last hears it first, and nothing has moved since.)
      if (e.message.startsWith("crossed: ") && wants.get(id) === by[0] && !it.quiet) { it.given++; assert.ok(goesRound(id), `${id} gave way, and nobody waited for it`); }
      throw e;
    } finally { wants.delete(id); }
  };
  Object.assign(it, {
    /** A desk's component. */
    async entity(ask, { id: desk, method }, letter) {
      if (method === "has") return (await ask({ op: "state.list" })).map(({ key, value }) => [key, value]);
      assert.equal(isAt.get(desk), undefined, "one letter at a time");
      isAt.set(desk, letter.id);
      it.began++;
      wants.delete(letter.id);
      try {
        if (!letter.looks) await ask({ op: "state.put", key: letter.id, value: ((await ask({ op: "state.get", key: letter.id })) ?? 0) + 1 });
        await turns(Math.floor(roll() * 4));
        if (letter.rests === desk) await nap(letter.ms);
        // By itself, or by the porter, who says that all is well whatever became of it.
        if (letter.porter === desk && letter.by.length) return await ask({ op: "call", capability: "porter", method: "bring", args: [letter] });
        return await next(ask, letter).catch((e) => { if (letter.careless === desk) return "did not mind"; throw e; });
      } finally { isAt.delete(desk); }
    },
    call: (ask, { args: [letter] }) => next(ask, letter).catch(() => "brought"),
    /** One run of the request that sends a letter: what comes of it. The front (src/index.ts) is played here, in the process
     *  that has the desks or in another one. */
    async run(letter) {
      offices.set(letter.id, it);
      const run = `${letter.id}#0.${crypto.randomUUID().slice(0, 8)}`, { by: [first, ...by], ...more } = letter;
      wants.set(letter.id, first);
      if (letter.looks) looks.set(run, null); else if (roll() < 0.5) running.set(run, { counts: new Map() });
      try {
        const said = await context({ props: { app, episode: key } }).dispatch({ op: "entity", kind: "desk", id: first, method: "take", args: [{ ...more, by }] }, { subject: null, chosen: {}, generation: -1, [letter.looks ? "look" : "replay"]: run });
        const cut = letter.looks ? looks.get(run) : stopped.get(run);
        return cut ? { refused: `${cut}: it could not reach something` } : { said };
      } catch (e) { return { refused: e.message }; } finally { looks.delete(run); running.delete(run); stopped.delete(run); }
    },
    /** The same until it comes to something, as whoever is told to ask again does. */
    async send(letter) {
      for (let runs = 1; ; runs++) {
        const { said, refused } = await it.run(letter);
        if (refused === undefined || !/^(crossed|moving|away|busy): /.test(refused)) return { said, refused, runs };
        await nap(5 * roll());
      }
    },
    /** What each of these desks has, and how often it was put there. */
    async has(...names) {
      it.quiet = true;
      const all = {};
      for (const id of names) { offices.set("clerk", it); all[id] = Object.fromEntries(await context({ props: { app, episode: key } }).dispatch({ op: "entity", kind: "desk", id, method: "has", args: [{ id: "clerk" }] }, { subject: null, chosen: {}, generation: -1, look: "clerk.0" })); }
      return all;
    },
  });
  return it;
}

test("a request that comes back to a record it is in is refused at once, and nothing of it is kept", async () => {
  const it = office();
  assert.deepEqual(await it.send({ id: "a", by: ["anna", "ben", "anna"] }), { said: undefined, refused: "[508] round: desk/anna asks desk/ben, which asks desk/anna", runs: 1 });
  assert.deepEqual(await it.send({ id: "b", by: ["cleo", "anna", "anna"], looks: true }), { said: undefined, refused: "[508] round: desk/anna asks itself", runs: 1 });
  // Whatever a component makes of it, or another one on the way.
  for (const lets of [{ careless: "anna" }, { careless: "ben" }, { porter: "ben" }, { porter: "anna", careless: "ben" }])
    assert.deepEqual(await it.send({ id: "c", by: ["anna", "ben", "cleo", "anna"], ...lets }), { said: undefined, refused: "[508] round: desk/anna asks desk/ben, which asks desk/cleo, which asks desk/anna", runs: 1 });
  assert.deepEqual(await it.has("anna", "ben", "cleo"), { anna: {}, ben: {}, cleo: {} });
  assert.deepEqual(await it.send({ id: "d", by: ["anna", "ben"] }), { said: "arrived", refused: undefined, runs: 1 });
});

test("of two that cross one gives way after some seconds, and both are done in the end", async () => {
  for (let seed = 0; seed < 20; seed++) {
    const it = office(dice(seed)), rests = 100 * 3, from = performance.now();
    const both = await Promise.all([it.send({ id: "a", by: ["anna", "ben"], rests: "anna", ms: rests / FASTER }), it.send({ id: "b", by: ["ben", "anna"], rests: "ben", ms: rests / FASTER })]);
    assert.deepEqual(both.map(({ said }) => said), ["arrived", "arrived"]);
    assert.deepEqual([both.map(({ runs }) => runs).sort(), it.given], [[1, 2], 1]);
    assert.ok(performance.now() - from >= 2000 / FASTER - 2);
    assert.deepEqual(await it.has("anna", "ben"), { anna: { a: 1, b: 1 }, ben: { a: 1, b: 1 } });
  }
  assert.equal(warned.length, 20);
  assert.match(warned[0].message, /^requests wait for each other, and one of them is told to ask again: one has desk\/(anna|ben) and waits for desk\/(ben|anna), one has desk\/(anna|ben) and waits for desk\/(ben|anna)$/);
});

test("whoever only looks gives way before one that changes something", async () => {
  for (let seed = 0; seed < 20; seed++) {
    const it = office(dice(seed));
    const [change, look] = await Promise.all([it.send({ id: "a", by: ["anna", "ben"], rests: "anna", ms: 3 }), it.send({ id: "b", by: ["ben", "anna"], rests: "ben", ms: 3, looks: true })]);
    assert.deepEqual([change.runs, look.runs, change.said, look.said], [1, 2, "arrived", "arrived"]);
    // The change got to both desks at once. The look was at its first, never began at the second, and then got to both.
    assert.equal(it.began, 2 + 1 + 2);
  }
});

test("whoever waits for somebody who only takes long goes on waiting, however long that is", async () => {
  const it = office(), slow = it.send({ id: "a", by: ["ben"], rests: "ben", ms: 12_000 / FASTER });
  await nap(2);
  const all = await Promise.all([slow, it.send({ id: "b", by: ["anna", "ben"] }), it.send({ id: "c", by: ["cleo", "anna"] }), it.send({ id: "d", by: ["ben", "dora"] })]);
  assert.deepEqual(all, all.map(() => ({ said: "arrived", refused: undefined, runs: 1 })));
  assert.equal(warned.length, 0);
});

test("a run that could not reach something does nothing more, whoever on the way makes do without it", async () => {
  for (const [what, word] of [["away", "moving"], ["busy", "busy"]]) for (const lets of [{}, { careless: "anna" }, { porter: "anna" }]) {
    const it = office();
    it[what] = { has: (name) => name.endsWith("/ben") };
    assert.match((await it.run({ id: "a", by: ["anna", "ben"], ...lets })).refused, new RegExp(`^${word}: `), `${what} ${JSON.stringify(lets)}`);
    // Nothing was done of it, and nothing is remembered: the next run does it.
    it[what] = null;
    assert.deepEqual(await it.has("anna"), { anna: {} });
    assert.equal((await it.send({ id: "a", by: ["anna", "ben"], ...lets })).said, "arrived");
    assert.deepEqual(await it.has("anna", "ben"), { anna: { a: 1 }, ben: { a: 1 } });
  }
});

/** Many letters are on their way at once, each its own way, some of them round in a circle. */
async function history(seed) {
  const roll = dice(seed), some = (n) => Math.floor(roll() * n), names = ["anna", "ben", "cleo", "dora", "emil", "fritz"].slice(0, 2 + some(5)), it = office(roll);
  const letters = Array.from({ length: 3 + some(8) }, (_, n) => {
    const by = Array.from({ length: 2 + some(3) }, () => names[some(names.length)]), one = { id: `${it.app}-${n}`, by };
    // Most go round nowhere.
    if (roll() < 0.85) one.by = [...new Set(by)];
    if (roll() < 0.3) one.looks = true;
    if (roll() < 0.2) one.careless = names[some(names.length)];
    if (roll() < 0.2) one.porter = names[some(names.length)];
    if (roll() < 0.8) Object.assign(one, { rests: one.by[0], ms: 1 + 3 * roll() });
    return one;
  });
  const ends = await Promise.all(letters.map(async (letter) => { await turns(some(6)); return it.send(letter); }));
  const should = Object.fromEntries(names.map((name) => [name, {}]));
  letters.forEach(({ id, by, looks }, n) => {
    const { said, refused } = ends[n], back = by.findIndex((name, at) => by.indexOf(name) !== at), round = back < 0 ? [] : by.slice(by.indexOf(by[back]), back);
    if (back < 0) assert.deepEqual([said, refused], ["arrived", undefined], `${id} by ${by}`);
    else assert.equal(refused, `[508] round: desk/${round[0]} asks ${round.length === 1 ? "itself" : [...round.slice(1), round[0]].map((name) => `desk/${name}`).join(", which asks ")}`);
    if (back < 0 && !looks) for (const name of by) should[name][id] = 1;
  });
  assert.deepEqual(await it.has(...names), should);
  return it.given;
}
const SEEDS = Number(process.env.SEEDS ?? 1000), FIRST = Number(process.env.FIRST ?? 0), AT_ONCE = 40;
test(`${SEEDS} heaps of letters: all of them arrive, each once, and nobody gives way without need`, async (t) => {
  let given = 0, seed = FIRST;
  await Promise.all(under = Array.from({ length: AT_ONCE }, async () => {
    for (let mine; (mine = seed++) < FIRST + SEEDS; ) {
      await unlessCancelled(t);
      let late;
      try { given += await Promise.race([history(mine), new Promise((_, no) => { late = setTimeout(() => no(new Error("somebody still waits")), 20_000); })]); } catch (e) { throw new Error(`seed ${mine}: ${e.message}`); } finally { clearTimeout(late); }
    }
  }));
  assert.ok(given > SEEDS / 30, `only ${given} gave way`);
});
