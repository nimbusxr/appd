// For tests: the front of the host (src/index.ts), the list of changes, the hosts of the records, the class that a component runs in and
// the core as they are, in three processes that end at any moment. What is played is workerd, and a component with two records: a library's
// desk, which counts what is lent and writes each loan into a book. Time goes by here only while something waits.
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { after } from "node:test";
import { load, machine, side } from "./test-object.mjs";

const real = { now: Date.now, setTimeout: globalThis.setTimeout, clearTimeout: globalThis.clearTimeout, warn: console.warn, error: console.error };
let now = Date.UTC(2027, 0, 5, 9), timers = [];
Date.now = () => now;
globalThis.setTimeout = (does, ms = 0, ...more) => { const timer = { at: now + Math.max(1, ms), does: () => does(...more) }; timers.push(timer); return timer; };
globalThis.clearTimeout = (timer) => { timers = timers.filter((one) => one !== timer); };
console.warn = console.error = () => {};
/** What a process makes up, and how long it takes over what workerd does beside it, comes from the same dice as all the rest: the same seed is the same history, on every machine. */
let rolls = () => 0.5;
const bytes = (into) => { for (let i = 0; i < into.length; i++) into[i] = Math.floor(rolls() * 256); return into; };
Math.random = () => rolls();
Object.defineProperties(crypto, {
  getRandomValues: { value: bytes },
  randomUUID: { value: () => { const [, a, b, c, d, e] = /^(.{8})(.{4})(.{4})(.{4})(.{12})$/.exec(Buffer.from(bytes(new Uint8Array(16))).toString("hex")); return `${a}-${b}-4${c.slice(1)}-a${d.slice(1)}-${e}`; } },
  subtle: { value: { digest: async (_, of) => { const said = createHash("sha256").update(of).digest(); await turns(Math.floor(rolls() * 4)); return new Uint8Array(said).buffer; } } },
});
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
    const { does = lends } = asked.kind === "entity" ? {} : desks.get(deskIn(asked)) ?? {};
    try { return { ok: await (asked.kind === "entity" ? record(ask, asked) : does(ask, asked)) }; } catch (e) { return { error: { message: e.message } }; }
  }
});
/** Whose desk a component is asked for: a request says so in what it carries, and what is undone in its argument. */
const deskIn = ({ args: [it] }) => (it?.body?.desk ?? it?.desk ?? it?.query?.desk ?? "").split("-")[0];
async function record(ask, { id, method, args: [given] }) {
  const { roll } = desks.get(id.split(/[.-]/)[0]);
  await turns(Math.floor(roll() * 3));
  if (method === "looks") return (await ask({ op: "state.get", key: "total" })) ?? 0;
  // (One record asks another, which nobody else asked.)
  if (method === "hands") return ask({ op: "entity", kind: "book", id: `${given.to}.count`, method: given.n ? "adds" : "looks", args: [given.n] });
  if (method === "adds") { const total = ((await ask({ op: "state.get", key: "total" })) ?? 0) + given; await ask({ op: "state.put", key: "total", value: total }); return total; }
  const all = [...((await ask({ op: "state.get", key: "all" })) ?? []), given];
  await ask({ op: "state.put", key: "all", value: all });
  return all.length;
}
async function lends(ask, { args: [{ method, body, query }] }) {
  if (method === "GET" && query?.by) return { status: 200, body: await ask({ op: "entity", kind: "book", id: `${query.by}.hand`, method: "hands", args: [{ to: query.to }] }) };
  if (method === "GET" && query?.of) return { status: 200, body: await Promise.all(query.of.split(",").map((desk) => ask({ op: "entity", kind: "book", id: `${desk}.count`, method: "looks", args: [] }))) };
  if (method === "GET") return { status: 200, body: { screen: true } };
  const { desk, n, how } = body, { roll } = desks.get(desk.split("-")[0]), on = (id, method, given) => ask({ op: "entity", kind: "book", id: `${desk}.${id}`, method, args: [given] });
  if (how === "refused") throw new Error("[422] nobody has it");
  const total = await on("count", "adds", n);
  if (body.to) await on("hand", "hands", { to: body.to, n });
  for (const more of body.also ?? []) await ask({ op: "entity", kind: "book", id: `${more}.count`, method: "adds", args: [n] });
  await turns(Math.floor(roll() * 3));
  if (how === "late") throw new Error("[409] somebody was quicker");
  return { status: 201, body: { total, lines: await on("lines", "writes", { key: body.key, total }) } };
}
export const turns = async (n) => { while (n-- > 0) await new Promise((on) => setImmediate(on)); };

let count = 0;
/** Whoever begins anew: what somebody still waited for is of no interest to anybody. */
export const forgets = (named) => { timers = []; count = named ?? count; };
/** A library's desk, in three processes that share what is stored. `slow`: how much time goes by at each turn, at most. `registry`: what
 *  the registry says, where somebody goes by that. A desk may have
 *  others beside it, `${desk}-2`. `copy`: whether a node may have its records, and `merge` how they are settled where one does. `older`: what a process answers by itself that has run since the beginning, which one
 *  that is started later does not. `does`: what the component of the desk does in the place of `lends`, `config` what the composition says of it, and `outside` what
 *  answers there where this host asks a system. */
export function library(roll, slow, { registry, copy, merge, older = () => undefined, does, config = null, outside = async () => { throw new Error("nobody answers"); } } = {}) {
  const app = `library${++count}`, desk = `desk${count}`, key = "main/loans#1", never = new Promise(() => {});
  const episode = { key, entry: "main/loans", scope: "main", name: "loans", family: "main/loans", arm: "main/loans", seq: 1, state: "active", artifact: { name: "loans", version: "1.0.0", digest: "d1" }, config,
    view: {}, provides: {}, entities: { book: { schema: 1, reads: [], copy, merge } }, limits: { steps: 1, memory: 1 } };
  const served = (method, path) => ({ method, path, episode: key, entrypoint: "Loans", phase: "service", open: true });
  const published = { episodes: { [key]: episode }, routes: { main: [served("POST", "/loans"), served("GET", "/desk")] }, tables: {}, splits: {}, generation: 1, grace: {} };
  const objects = new Map(), quiet = new Proxy({}, { get: (_, asked) => (asked === "then" ? undefined : async () => ({ collected: [], lately: { subjects: {}, nodes: {} } })[asked]) });
  desks.set(desk, { roll, does }); rolls = roll;
  let started = false;
  /** A process with a front. `over`: it has ended, and nothing that it asked is ever answered. */
  const begun = (n) => {
    const { default: front, ComponentContext, Finisher } = hosts[n], it = { over: false, first: !started };
    it.gone = new Promise((on) => { it.ends = () => { it.over = true; on(null); }; });
    const lives = async (work) => { const said = await work.then((value) => ({ value }), (error) => ({ error })); if (it.over) return never; if (said.error) throw said.error; return said.value; };
    const only = (get) => ({ idFromName: (name) => name, get });
    const calls = (name, make) => new Proxy({}, { get: (_, asked) => (asked === "then" ? undefined : (...args) => (it.over ? never : lives(objectOf(name, make).asked(async (one) => one[asked](...structuredClone(args)))))) });
    const env = {
      LOADER: { get: () => ({ getEntrypoint: (_, { props }) => (props.episode ? new Component({ props }, {}) : { there: async () => {} }), getDurableObjectClass: (_, { props }) => ({ of: Entity, props }) }) },
      SUPERVISOR: only(() => ({ snapshot: async () => ({ published, holds: 60_000, unlike: [] }) })), WATCH: only(() => quiet), TIMES: only(() => quiet), LEDGER: only(() => quiet), REGISTRY: only(() => registry ?? quiet),
      OUTSIDE: { fetch: (...asked) => lives(outside(...asked)) }, QUESTIONS: only((name) => calls(`questions ${name}`, (ctx) => new hosts[0].Questions(ctx, objectsEnv))),
      CLOCK: only(() => ({ goesRound: async () => { throw new Error("nobody answers"); } })),
      ENTITY: only((name) => calls(`record ${name}`, (ctx) => new hosts[0].EntityHost(ctx, objectsEnv))), CHANGES: only((name) => calls(`changes ${name}`, (ctx) => new hosts[0].Changes(ctx, objectsEnv))),
    };
    const ctx = { waitUntil: (work) => { work.catch(() => {}); }, exports: { ComponentContext: ({ props }) => new ComponentContext({ props, waitUntil: ctx.waitUntil, exports: ctx.exports }, env), Finisher: () => new Finisher(ctx, env) } };
    return Object.assign(it, { env, ctx, fetch: (request) => lives((async () => (it.first ? older(request) : undefined) ?? front.fetch(request, env, ctx))()) });
  };
  /** An object that is stored. Whoever asks one whose process ends meanwhile hears that the connection is gone. */
  const objectOf = (name, make) => {
    if (!objects.has(name)) {
      const lost = new Set(), of = machine((ctx) => make({ ...ctx, exports: here.ctx.exports }), roll);
      objects.set(name, {
        of, ends() { of.ends(); of.ringing = null; for (const no of lost) no(new Error("Network connection lost.")); lost.clear(); },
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
  started = true;
  return {
    desk, app,
    /** Somebody asks one of the processes for so much. Null: nobody heard what became of it, for the process ended, or they waited no longer. */
    async asks(request, much = 1) {
      const n = Math.floor(roll() * 3), one = there[n], asked = one.fetch(request);
      const what = roll(), over = what < 0.5 ? turns(Math.floor(roll() * 16 * much)).then(() => null) : never, said = await Promise.race([asked, over, one.gone]);
      if (said) return said;
      if (what < 0.4) {
        one.ends();
        // (Somebody else may have ended it in the same moment.)
        if (there[n] === one) there[n] = begun(n);
        for (const [, object] of objects) if (roll() < 0.4) object.ends();
      } else asked.catch(() => {});
      return null;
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
        for (const { of } of objects.values()) if (of.alarm !== null && of.alarm <= now && !of.ringing) { const mine = of.ringing = {}; void of.rings().finally(() => { if (of.ringing === mine) of.ringing = null; }); }
      }
      return said;
    },
    /** What each of the lists of changes says to this, in the end. */
    async lists(does) {
      const asked = async (of) => { for (;;) try { return await of.asked(async (one) => does(one)); } catch (e) { if (!/^Network connection lost/.test(e.message)) throw e; } };
      return Promise.all([...objects].filter(([name]) => name.startsWith("changes ")).map(([, of]) => asked(of)));
    },
    /** Somebody who looks after the application has a claim carried out again. */
    async again(id) {
      const [{ claim, brought }] = (await this.lists((one) => one.claim(id))).filter(Boolean);
      return here.ctx.exports.Finisher().again(app, claim, brought);
    },
    /** What the two records of a desk have by now. */
    has(at = desk) {
      const of = (id, what) => [...objects].filter(([name]) => name.endsWith(`/${at}.${id}`)).flatMap(([, { of }]) => Object.values(of.left()).map(({ keys, tables }) => ({ keys, tables }))).map(({ keys }) => keys[what] ?? Object.entries(keys).find(([key]) => key.endsWith(what))?.[1]).find((it) => it !== undefined);
      return { total: of("count", "total") ?? 0, all: of("lines", "all") ?? [] };
    },
  };
}
export const nap = (ms) => new Promise((on) => setTimeout(on, ms));

/** What each of these comes to where nothing dies, and what the records have after each. */
export function wanted(list) {
  let total = 0;
  const all = [], states = [{ total, all: [] }], answers = list.map(({ key, n, how }) => {
    if (how !== "refused") total += n;
    if (how === "lent") all.push({ key, total });
    states.push({ total, all: [...all] });
    return how === "refused" ? [422, "nobody has it"] : how === "late" ? [409, "somebody was quicker"] : [201, { total, lines: all.length }];
  });
  return { answers, states };
}
