// What is said again is what would be said now: node --test framework/host/remembered.test.mjs
//
// These are applications that are made up: what their components do is drawn by lot, and so is who looks at what, when a
// record changes and when a version is released. What goes on between them is this host's as it is: the way from one component to
// the next (src/context.ts), the class a component runs in (src/shim.js.txt), the core, and what remembers (src/remembered.ts,
// docs/adrs/0106). For each answer a component gave, or was not asked for because it had given it before, the same component is run
// once more on its own, on what was looked up for it just then. It has to ask for exactly that, and say exactly this.
import assert from "node:assert/strict";
import { AsyncLocalStorage } from "node:async_hooks";
import { readFileSync } from "node:fs";
import { afterEach, beforeEach, test } from "node:test";
import { clock, dice, load, side, unlessCancelled } from "./test-object.mjs";

const SECOND = 1_000, MINUTE = 60 * SECOND, MEGABYTE = 1024 * 1024;
const { called, ComponentContext, remembered, published, reading, looks, ask: core, KEPT_MS } = await load(["context.ts", "runtime.ts", "core.ts", "remembered.ts"]);

/** The look something is done for. */
const within = new AsyncLocalStorage();
let time, says, applications = 0, ticks = 0;
// (Nobody waits for what this host does every half minute.)
const { setTimeout } = globalThis;
globalThis.setTimeout = (...all) => setTimeout(...all).unref();
beforeEach(() => { time = clock(); says = console.info; console.info = (line) => { const { app, component, message } = JSON.parse(line); within.getStore()?.lines.push(`${app}/${component}: ${message}`); }; });
afterEach(() => { time.stop(); console.info = says; });
const turns = async (n) => { while (n-- > 0) await new Promise((on) => setImmediate(on)); };

const print = (text) => { let h = 0x811c9dc5; for (let at = 0; at < text.length; at++) h = Math.imul(h ^ text.charCodeAt(at), 0x01000193) >>> 0; h ^= h >>> 15; h = Math.imul(h, 0x2c1b3c6d) >>> 0; return (h ^ (h >>> 12)) >>> 0; };
const worded = (text) => { const [, status, message] = /^\[(\d{3})\] (.*)$/s.exec(text) ?? [null, null, text]; return { status: Number(status), message }; };
/** What a component does with a request, drawn by lot, and always the same way: what it asks next and what it says in the end go
 *  by who it is, by the request, and by all that it was told until then. */
async function does(about, request, ask) {
  const { entrypoint, method, args } = JSON.parse(request), told = [about.artifact, about.config, entrypoint, method, args], n = Number(about.name[1]);
  const roll = (of) => print(JSON.stringify([...told, of])) % of;
  let refs = [], mine = null;
  for (let step = 0; step < 6; step++) {
    const way = roll(101);
    if (way === 100) throw new Error("unreachable");
    if (way < 14) break;
    const asks = way < 40 ? { op: "entity", kind: "loan", id: mine && roll(3) ? mine : `${roll(5)}`, method: roll(5) ? "get" : "asks", args: [] }
      : way < 62 && n ? { op: "call", capability: `p${roll(n)}`, method: roll(3) ? "look" : "list", args: [roll(3)] }
      : way < 70 ? { op: "subject" }
      : way < 77 ? { op: "now", to: MINUTE }
      : way < 79 ? { op: "now" }
      : way < 80 ? { op: "uuid" }
      : way < 85 ? { op: "log", message: `${method} ${step}` }
      : way < 86 ? { op: "presented" }
      : way < 91 && entrypoint !== "Own" ? { op: "own", entrypoint: "Own", method: roll(2) ? "look" : "list", args: [roll(3)] }
      : n < 4 ? { op: "call", capability: "p9", method: "look", args: [] }
      : refs.length ? { op: "invokeEntry", capability: "board", ref: refs[roll(refs.length)], method: "show", args: [roll(2)] }
      : { op: "entries", capability: "board", operation: roll(2) ? "note" : null };
    const heard = await ask(asks);
    if (asks.op === "entries") refs = (heard.ok ?? []).map(({ ref }) => ref);
    if (asks.op === "subject") mine = heard.ok;
    told.push(asks, heard);
    // Handed on as it is, with all that it says, as an SDK does.
    if (heard.error && !roll(3)) return { error: { ...heard.error, ...worded(heard.error.message) } };
  }
  if (!roll(12)) return { error: { status: 404, message: `there is no ${roll(4)}`, ...(roll(3) && { why: `why${roll(5)}`, fields: { id: `not ${roll(6)}` } }) } };
  return { ok: { by: about.artifact, at: about.config, as: entrypoint, to: mine, sum: print(JSON.stringify(told)) } };
}
/** What else one may do that has something wrong with it (`config.does`). `one`: the instance it runs in. */
const WRONG = {
  // It counts, and says how often it was asked.
  counts: (one) => ({ ok: { asked: one.asked } }),
  // It counts, and nobody would notice for a long time.
  late: (one, about) => ({ ok: { more: one.asked > about.config.after } }),
  // It asks who it is for once, and says so to everybody.
  greets: async (one, about, ask) => ({ ok: { hello: (one.to ??= (await ask({ op: "subject" })).ok) } }),
  // It asks for a record every other time.
  forgets: async (one, about, ask) => { if (one.asked % 2) await ask({ op: "entity", kind: "loan", id: "1", method: "get", args: [] }); return { ok: "there" }; },
  // It has dice, and makes something of them that is for one only, for some.
  tokens: (one, about, ask, [some]) => ({ ok: { token: some ? one.throws() : "none" } }),
  // It asks for something that is by chance each time, and says so.
  chance: (one) => { one.dice = false; return { ok: { token: one.throws() } }; },
  // It has dice, which decide nothing, as the libraries of its language do.
  shuffles: async (one, about, ask) => { one.throws(); return { ok: (await ask({ op: "entity", kind: "loan", id: "1", method: "get", args: [] })).ok }; },
  // Nothing.
  plain: async (one, about, ask) => ({ ok: (await ask({ op: "entity", kind: "loan", id: "1", method: "get", args: [] })).ok }),
  exact: async (one, about, ask) => ({ ok: (await ask({ op: "now" })).ok }),
  minute: async (one, about, ask) => ({ ok: (await ask({ op: "now", to: MINUTE })).ok }),
  // It asks for two records, and which comes first is another each minute.
  turns: async (one, about, ask) => { const all = []; for (const by of [0, 1]) all.push((await ask({ op: "entity", kind: "loan", id: `${((await ask({ op: "now", to: MINUTE })).ok / MINUTE + by) % 2}`, method: "get", args: [] })).ok); return { ok: all }; },
  // It asks for one thing, whatever becomes of it, and says the same each time.
  asks: async (one, about, ask) => { await ask(about.config.asks); return { ok: "there" }; },
  refuses: () => ({ error: { status: 404, message: "there is no such loan" } }),
  large: (one, about) => ({ ok: "a".repeat(about.config.size) }),
  config: (one, about) => ({ ok: about.config }),
  // It says which version of it that is, and under which name it was asked; and this one hands that on, after it asked for a record.
  named: (one, about, ask, args, entrypoint) => ({ ok: `${about.artifact} ${entrypoint}` }),
  passes: async (one, about, ask) => { await ask({ op: "entity", kind: "loan", id: "1", method: "get", args: [] }); return { ok: (await ask({ op: "call", capability: "p0", method: "look", args: [] })).ok }; },
};
let thrown = 0, secret = 1;
const { Component, told: hears, refused: goesOn } = await side(class {
  memory = { buffer: { byteLength: 0 } };
  limits = { taken: () => 0 };
  asked = 0;
  used = 0;
  /** What its libraries take for its first dice is the host's, and they go on from there by themselves. */
  throws() { this.used |= this.dice ? 0 : 2 | 4; this.dice = true; return ++thrown; }
  system() { return this.used; }
  async invoke(request, host) {
    this.used &= 4;
    this.asked++;
    const ask = async (asks) => JSON.parse(hears(await host(asks, JSON.stringify(asks))));
    // Asked for once, as every SDK does.
    const { ok: about } = this.about ??= await ask({ op: "info" }), { args, entrypoint } = JSON.parse(request);
    return about.config.does ? WRONG[about.config.does](this, about, ask, args, entrypoint) : does(about, request, ask);
  }
});

const refused = (message) => JSON.stringify({ error: { message } });
/** What goes from one isolate to another is copied, and of an error only what it says. */
const sent = (value) => (typeof value === "function" ? value : structuredClone(value));

/** An application: components of which each may use those before it, the last with a board where the others put something; one of them
 *  has two sides, and one is for members only. Its records are kept by whoever asks for them. */
function world(roll = dice(1), given = null) {
  const app = `library${++applications}`, records = new Map(), all = new Map(), ctx = { waitUntil: (p) => { it.later.push(p); } };
  const it = { app, all, records, later: [], found: [], unlike: new Set(), published: null, away: 0, looked: 0, ran: 0, whys: {} };
  let seq = 0, generation = 0, percent = 50, grace = {};
  const parts = (given ?? Array.from({ length: 5 }, (_, n) => ({ name: `c${n}` })).toSpliced(2, 0, { name: "c1", arm: "c1~next" })).map((part) => ({ arm: part.name, version: 1, config: { is: 0 }, seq: ++seq, ...part }));
  const compose = () => {
    const episodes = {}, note = [], keyOf = (part) => `main/${part.arm}#${part.seq}`;
    for (const part of parts) {
      const key = keyOf(part), entry = `main/${part.arm}`, main = (part) => `Main${part.version % 2 ? "" : "Two"}`, provides = { [part.name.replace("c", "p")]: { entrypoint: main(part), version: "1.0.0" }, ...(part.name === "c4" ? { board: { entrypoint: "Board", version: "1.0.0" } } : {}) };
      const view = Object.fromEntries(parts.filter((other) => other.name < part.name && other.arm === other.name).map((other) => [other.name.replace("c", "p"), { episode: keyOf(other), entrypoint: main(other), version: "1.0.0" }]));
      episodes[key] = { key, entry, scope: "main", name: part.name, family: `main/${part.name}`, arm: entry, seq: part.seq, state: "active", artifact: { name: part.name, version: `1.${part.version}.0`, digest: `${app} ${part.name}@${part.version}` },
        config: part.config, view, provides, entities: { loan: { schema: 1, reads: [] } }, limits: { steps: 1, memory: 1 }, when: part.name === "c3" ? ["main/cap:member"] : [] };
      all.set(key, episodes[key]);
      if (part.name !== "c4") note.push({ owner: entry, op: "note", id: part.arm, data: { of: part.version }, handler: `Note${part.version % 2 ? "" : "Two"}`, episode: key, phase: "offer", refers: [] });
    }
    const splits = parts.some((part) => part.arm !== part.name) ? { "main/c1": [{ entry: "main/c1~next", audience: { percent, subjects: [] }, leaving: false }, { entry: "main/c1", audience: null, leaving: false }] } : {};
    it.published = { episodes, routes: {}, tables: { "main/cap:board": note }, splits, generation: ++generation, grace };
    ticks++;
  };
  compose();
  /** A new version of one, or one from before again, or another configuration, or another share of people for one of its sides. */
  it.release = (which = Math.floor(roll() * parts.length), is = {}, stays = null) => {
    const part = parts[which], what = roll(), left = `main/${part.arm}#${part.seq}`, now = Date.now();
    if (what < 0.15 && !given) { percent = Math.floor(roll() * 100); return compose(); }
    grace = Object.fromEntries(Object.entries(grace).filter(([, one]) => one.expiresAt > now));
    if (stays ?? what < 0.8) grace[left] = { ...all.get(left), expiresAt: now + 10 * SECOND, registered: { "main/cap:board": it.published.tables["main/cap:board"].filter((one) => one.episode === left) } };
    Object.assign(part, { seq: ++seq, version: what < 0.4 && part.version > 1 ? part.version - 1 : what < 0.75 ? part.version + 1 : part.version, config: what < 0.75 ? part.config : { ...part.config, is: part.config.is + 1 } }, is);
    compose();
  };
  /** A record, and what it held when. */
  it.record = (name) => { if (!records.has(name)) records.set(name, [[0, 0]]); return records.get(name); };
  it.write = (name, to) => { it.record(name).push([++ticks, to]); };
  const operates = async (name, by, id, method, who) => {
    await turns(Math.floor(roll() * 3));
    await it.waits;
    if (roll() < it.away) throw new Error("Network connection lost.");
    within.getStore().records.add(name);
    if (id === "4") throw new Error("[404] there is no such loan");
    const is = it.record(name).at(-1)[1];
    if (method !== "asks" || by.episode.name === "c0") return { id, is };
    return { id, is, heard: await new ComponentContext({ ...ctx, props: { app, episode: by.episode.key } }, env).dispatch({ op: "call", capability: "p0", method: "look", args: [is] }, structuredClone(who)).catch((e) => e.message) };
  };
  const only = (get) => ({ idFromName: (name) => name, get });
  const env = {
    LOADER: { get: () => ({ getEntrypoint: (_, { props }) => new Proxy(new Component({ props }, {}), { get: (one, method) => async (...args) => { await turns(Math.floor(roll() * 2)); try { return structuredClone(await one[method](...args.map(sent))); } catch (e) { throw new Error(e.message); } } }) }) },
    SUPERVISOR: only(() => ({
      snapshot: async (known) => { const now = it.published; await turns(Math.floor(roll() * 2)); return { published: known === now.generation ? null : structuredClone(now), holds: it.holds ?? 0, unlike: [...it.unlike] }; },
      unlike: async (found) => { it.found.push(found); it.unlike.add(found.build); },
    })),
    REGISTRY: only(() => ({ secrets: async (names) => Object.fromEntries(names.map((name) => [name, `${name} ${secret}`])) })),
    ENTITY: only((name) => ({
      invoke: (by, id, method, args, who) => operates(name, by, id, method, who),
      watched: async (by, id, method, args, who) => { try { return { seen: [1, 1], value: await operates(name, by, id, method, who) }; } catch (e) { if (!e.message.startsWith("[")) throw e; return { seen: [1, 1], failed: e.message }; } },
    })),
  };
  const kept = remembered(env);
  Object.assign(it, { env, kept });
  /** What is found wrong in the middle of a component is told in the end, whatever that makes of it. */
  const checks = async (what) => { try { return await what(); } catch (e) { it.wrong ??= e; throw e; } };
  /** Each question to a component goes by here, also what one asks another. */
  kept.call = async (c) => {
    const { who } = within.getStore(), log = [], from = { ticks, now: Date.now(), generation: it.published.generation };
    if (!c.episode.startsWith(`${app}|`)) throw new Error("another application's");
    let ran = null, said, runs = false;
    it.looked++;
    try {
      said = (await Object.getPrototypeOf(kept).call.call(kept, {
        ...c,
        answers: async (question) => {
          const asks = JSON.parse(question.text), asked = { ticks, generation: it.published.generation, now: Date.now() }, told = await c.answers(question);
          log.push({ text: question.text, told, here: question.here, walked: !runs });
          await checks(() => it.right(c.episode.split("|")[1], asks, told, who, asked, from));
          return told;
        },
        runs: async (handed, answers, why) => { runs = true; it.begins?.(); it.ran++; it.whys[why] = (it.whys[why] ?? 0) + 1; return ran = await c.runs(handed, answers, why); },
      })).told;
    } catch (e) {
      if (!runs) it.wrong ??= e;
      said = refused(e.message);
      if (!it.wrong) await checks(() => it.holds(c, log, null, said, who, from));
      throw e;
    }
    const wrong = all.get(c.episode.split("|")[1]).config.does;
    if (!wrong && !it.wrong) await checks(() => it.holds(c, log, runs ? ran : false, said, who, from));
    return Object.assign(Object.create(null), { told: said });
  };
  /** What a component was told is so: whatever is known of the question, the core says the same of it now, and the record held it then. */
  it.right = (episode, asks, told, who, asked, from) => {
    const { ok, error } = JSON.parse(told);
    if (error && /\b(moving|busy): /.test(error.message)) return;
    if (asks.op === "subject") return assert.equal(ok, who.subject);
    if (asks.op === "now") return assert.ok(ok % MINUTE === 0 && ok <= Date.now() && ok > asked.now - MINUTE);
    if (asks.op === "entity" && ok) {
      const was = it.record(`${app}/main/loan/${asks.id}`), at = was.filter(([since], n) => since <= ticks && (was[n + 1]?.[0] ?? Infinity) > asked.ticks).map(([, is]) => is);
      return assert.ok(at.includes(ok.is), `${ok.is} is not what was there: ${at}`);
    }
    // It asks itself, and nobody but the version that is asking answers.
    if (asks.op === "own" && ok) return assert.deepEqual([ok.by, ok.at, ok.as], [versionOf(episode), all.get(episode).config, "Own"]);
    // (Every other version answers under another name.)
    if (ok?.by) assert.equal(ok.as.endsWith("Two"), Number(ok.by.split(".")[1]) % 2 === 0, "each is asked for what it has");
    // (Where the composition changed since the request began, or something may have left it just now, it may have been told by either.)
    if (from.generation !== it.published.generation || who.generation !== from.generation || Date.now() !== asked.now) return;
    let step;
    try { step = core({ op: "context", app, episode, request: asks, who, now: Date.now() }); } catch (e) { return assert.equal(told, refused(e.message)); }
    if (step.do === "value") assert.equal(told, JSON.stringify({ ok: step.value ?? null }));
    else if (step.do === "invoke" && ok?.by) assert.deepEqual([ok.by, ok.at], [versionOf(step.episode), all.get(step.episode).config]);
  };
  const versionOf = (key) => `${all.get(key).artifact.name}@${all.get(key).artifact.version}`;
  /** Whether it says what the component says to this. `ran`: how it was run; false: it was not; null: it broke off. */
  it.holds = async (c, log, ran, said, who, from) => {
    const ep = all.get(c.episode.split("|")[1]), about = { name: ep.name, artifact: versionOf(ep.key), config: ep.config };
    const walked = log.filter((one) => one.walked && !one.here), there = [...(ran ? walked.slice(0, ran.used) : walked), ...log.filter((one) => !one.walked)];
    const here = ran ? ran.here.map(([, text, told]) => ({ text, told })) : log.filter((one) => one.here);
    if (ran && ran.used < walked.length) assert.ok(Date.now() !== from.now, "it asks for what it asked before, as long as the minute is the same");
    const gives = (from, asks) => { const next = from.shift(); assert.equal(next?.text, JSON.stringify(asks), "it was asked for what the component asks"); return JSON.parse(hears(next.told)); };
    const stays = Symbol(), lines = [];
    let is;
    try {
      is = await does(about, c.request, async (asks) => {
        if (asks.op === "log") { lines.push(`${c.episode.split("|")[0]}/${ep.entry}: ${asks.message}`); return { ok: null }; }
        if (asks.op === "uuid" || (asks.op === "now" && !asks.to)) { assert.ok(ran !== false, "nobody is told a time or an id that was another's"); throw stays; }
        if (ran === null && ["subject", "now"].includes(asks.op)) return asks.op === "now" ? Promise.reject(stays) : { ok: who.subject };
        const { ok, error } = gives(asks.op === "subject" || asks.op === "now" ? here : there, asks);
        if (asks.op === "subject") assert.equal(ok, who.subject);
        if (asks.op === "now") assert.ok(ok % MINUTE === 0 && ok <= Date.now() && ok > from.now - MINUTE, "it is told the minute it is");
        // (A request that came back to a record it is in: that ends it, whatever it would make of that.)
        if (error?.message.startsWith("[508] round: ")) throw Object.assign(new Error(error.message), { ended: true });
        return error ? { error } : { ok };
      });
    } catch (e) {
      if (e === stays) { within.getStore().any = true; return; }
      if (e.message !== "unreachable" && !e.ended) throw e;
      is = { error: { message: e.ended ? e.message : "component trapped: unreachable" } };
    }
    assert.deepEqual([ran === null ? 0 : here.length, there.length], [0, 0], "nothing more was asked than the component asks");
    assert.equal(said, is.error ? refused(goesOn(is.error)) : JSON.stringify(is));
    within.getStore().expected.push(...lines);
  };
  /** Somebody looks at something. */
  it.look = (component, { subject = null, member = false, method = "look", args = [0], watch = null, entrypoint = "Main" } = {}) => {
    const look = `${app} ${++applications}`, store = { lines: [], expected: [], records: new Set(), any: false, who: null };
    return within.run(store, async () => {
      let who, now;
      do {
        now = await published(env, app, true);
        who = store.who = core({ op: "assigned", app, who: { subject, chosen: {}, generation: -1, look, holds: member ? ["main/cap:member"] : [], ...(watch ? { watch } : {}) } });
      } while (who.generation !== now.generation);
      looks.set(look, null);
      if (watch) reading.set(look, new Map());
      let raised = false;
      try {
        const { told } = await called(env, ctx, app, Object.values(now.episodes).find((ep) => ep.entry === `main/${component}`), entrypoint, method, args, who).catch((e) => { raised = true; return { told: refused(e.message) }; });
        if (it.wrong) throw it.wrong;
        assert.ok(raised || !/\b(moving|busy): /.test(JSON.parse(told).error?.message), "that something could not be reached is not taken for an answer");
        if (watch) assert.deepEqual(new Set(reading.get(look).keys()), store.records, "whoever watches hears of every record that was read");
        if (!store.any && !given) assert.deepEqual(store.lines.toSorted(), store.expected.toSorted(), "what a component writes down is written each time");
        return { ...JSON.parse(told), lost: looks.get(look) !== null };
      } finally { looks.delete(look); reading.delete(look); }
    });
  };
  it.stops = () => { kept.only(app, () => false); delete kept.call; };
  return it;
}

/** All that is kept hangs together, and is as large as it is said to be. */
function whole({ books, ends, bytes, most }) {
  const found = new Set();
  let sum = 0;
  for (const [episode, book] of books) for (const [request, first] of book.asked) {
    assert.deepEqual([first.book, first.request, book.episode, book.gone], [book, request, episode, false]);
    for (const all = [first]; all.length; ) {
      const one = all.pop();
      sum += one.bytes;
      if (one.told !== undefined) { found.add(one); continue; }
      const next = one.next ? [...one.next] : [["", one.first]];
      assert.ok(next.length && next[0][1], "nothing is kept that leads to no answer");
      for (const [by, then] of next) { assert.deepEqual([then.up === one, then.by], [true, by]); all.push(then); }
    }
  }
  assert.deepEqual([sum, found.size, [...found].every((one) => ends.has(one))], [bytes, ends.size, true]);
  assert.ok(bytes <= most, `${bytes} of ${most}`);
}

const SEEDS = Number(process.env.SEEDS ?? 40), FIRST = Number(process.env.FIRST ?? 1);
test("what is said again is what the component would say now, whoever looks and whatever changes meanwhile", async (t) => {
  const sums = { looked: 0, ran: 0, whys: {} };
  for (let seed = FIRST; seed < FIRST + SEEDS; seed++) {
    await unlessCancelled(t);
    const roll = dice(seed), it = world(roll), pick = (from) => from[Math.floor(roll() * from.length)];
    it.away = pick([0, 0, 0, 0.05]);
    it.kept.most = pick([32 * MEGABYTE, 32 * MEGABYTE, 150_000]);
    const going = new Set(), often = pick([0.02, 0.05, 0.2]), moves = pick([true, false]);
    const looking = () => it.look(pick(["c4", "c4", "c3", "c2", "c1"]), { subject: pick([null, "ada", "bob"]), member: roll() < 0.5, method: pick(["look", "look", "list"]), args: [pick([0, 0, 1, 2])], watch: roll() < 0.2 ? "0abc/1" : null, entrypoint: pick(["Main", "Main", "Note"]) });
    try {
      for (let turn = 0; turn < 400; turn++) {
        const what = roll();
        if (what > often) { const one = looking().finally(() => going.delete(one)); one.catch(() => {}); going.add(one); if (roll() < 0.5) await one; }
        else if (roll() < 0.6) it.write(`${it.app}/main/loan/${pick(["0", "1", "2", "3", "ada", "bob"])}`, Math.floor(roll() * 3));
        else if (roll() < 0.6) it.release();
        if (going.size > 6 || roll() < 0.1) await Promise.all(going);
        if (roll() < (moves ? 0.3 : 0.1)) { if (!moves) await Promise.all(going); time.now += Math.floor(roll() * roll() * 4 * MINUTE); if (roll() < 0.3) it.kept.sweep(); }
      }
      await Promise.all(going);
      it.release();
      await looking();
      whole(it.kept);
      for (const [, { episode }] of it.kept.books) assert.ok(it.published.episodes[episode.split("|")[1]] ?? it.published.grace[episode.split("|")[1]], "nothing is kept of what has left");
      assert.deepEqual(it.found, [], "nobody is found out who did nothing wrong");
      sums.looked += it.looked; sums.ran += it.ran;
      for (const [why, n] of Object.entries(it.whys)) sums.whys[why] = (sums.whys[why] ?? 0) + n;
      it.stops();
      whole(it.kept);
      assert.equal(it.kept.bytes, 0, "and nothing is left of an application that has gone");
    } catch (e) { e.message = `history ${seed}: ${e.message}`; it.stops(); throw e; }
  }
  if (process.env.SAYS) says(sums);
  assert.ok(sums.ran < sums.looked * 0.8 && sums.whys["to compare"] < sums.looked * 0.15 && sums.whys["it is told something else"] > 100 && sums.whys["to compare"] > 100, JSON.stringify(sums));
});

/** An application of one component, which does this. */
const one = (does, config = {}) => world(dice(1), [{ name: "c0", config: { does, ...config } }]);
/** What it says to so many who look, one after the other. */
const says_ = async (it, times, as) => { const all = []; for (let n = 0; n < times; n++) all.push((await it.look("c0", typeof as === "function" ? as(n) : as)).ok); return all; };

test("a component that goes by something it kept from before is found out, and is always run from then on", async () => {
  for (const [does, config, how, at] of [["counts", {}, "said something else", 2], ["greets", {}, "asked for something else", 2], ["forgets", {}, "asked for something else", 2], ["late", { after: 5 }, "said something else", 32]]) {
    const it = one(does, config);
    await says_(it, at - 1, { subject: "ada" });
    assert.deepEqual(it.found, [], does);
    await says_(it, 1, { subject: "ada" });
    assert.deepEqual(it.found, [{ build: `${it.app} c0@1`, artifact: "c0@1.1.0", component: "main/c0", asked: "Main.look", how }], does);
    const ran = it.ran;
    assert.equal(it.kept.bytes, 0, "nothing that it said is kept");
    if (does === "counts") assert.deepEqual((await says_(it, 3)).map(({ asked }) => asked), [3, 4, 5]); else await says_(it, 3);
    assert.deepEqual([it.ran - ran, it.found.length, it.kept.bytes], [3, 1, 0]);
    // What another build of it does is another matter.
    it.release(0, { version: 2, config: { does: "plain" } });
    await says_(it, 10);
    assert.ok(it.ran - ran < 10 && it.kept.bytes > 0);
    it.stops();
  }
});

test("what one thread found out holds for all of them", async () => {
  const it = one("plain");
  await says_(it, 5);
  const { ran } = it;
  await says_(it, 1);
  assert.equal(it.ran, ran);
  it.unlike.add(`${it.app} c0@1`);
  await says_(it, 3);
  assert.deepEqual([it.ran, it.kept.bytes, it.whys["it is never remembered"]], [ran + 3, 0, 3]);
  it.stops();
});

test("what a component throws dice for is said to one only, and dice that decide nothing do no harm", async () => {
  const it = one("tokens");
  await says_(it, 5);
  const tokens = (await says_(it, 30, (n) => ({ subject: n % 2 ? "ada" : "bob", args: [1] }))).map(({ token }) => token);
  assert.equal(new Set(tokens).size, 30);
  assert.equal(it.found.length, 1);
  it.stops();
  const chance = one("chance");
  assert.equal(new Set((await says_(chance, 10)).map(({ token }) => token)).size, 10);
  assert.deepEqual([chance.ran, chance.found], [10, []], "to ask for chance is nothing wrong");
  chance.stops();
  const other = one("shuffles");
  await says_(other, 40);
  assert.deepEqual(other.found, []);
  assert.ok(other.ran < 12, `${other.ran} of 40`);
  other.stops();
});

test("who asks for the time is always run, and who asks for the minute once in a minute", async () => {
  const exact = one("exact"), all = await says_(exact, 5);
  assert.deepEqual([exact.ran, exact.kept.bytes, new Set(all).size], [5, 0, 1]);
  time.now += 1;
  assert.equal((await says_(exact, 1))[0], all[0] + 1);
  exact.stops();
  const it = one("minute"), from = time.now;
  assert.equal(from % MINUTE, 1);
  await says_(it, 4);
  const { ran } = it;
  time.now += MINUTE - 2;
  assert.deepEqual([await says_(it, 1), it.ran], [[from - 1], ran]);
  time.now += 1;
  assert.deepEqual([await says_(it, 1), it.ran], [[from - 1 + MINUTE], ran + 1]);
  it.stops();
});

// (The same cases are asked of a node: `asked_again` in framework/edge/src/runtime.rs.)
test("what a component asks decides whether it may be said again, here as at a node", async () => {
  for (const { again, asks } of JSON.parse(readFileSync(new URL("../core/tests/looks.json", import.meta.url)))) {
    const it = world(dice(1), [{ name: "c0", config: { does: "plain" } }, { name: "c1", config: { does: "asks", asks } }]);
    for (let n = 0; n < 6; n++) assert.equal((await it.look("c1")).ok, "there");
    assert.equal(it.kept.bytes > 0, again, JSON.stringify(asks));
    it.stops();
  }
});

test("what it asked the last time is not handed to it where it asks for something else now", async () => {
  const it = one("turns"), look = async () => (await it.look("c0")).ok, record = `${it.app}/main/loan/`;
  time.now += MINUTE - (time.now % (2 * MINUTE)) % MINUTE;
  const [first, second] = (await look()).map(({ id }) => id);
  await look(); await look();
  // Another has changed since, so it runs, and by then the minute is over.
  it.write(record + second, 7);
  it.begins = () => { time.now += MINUTE; };
  assert.deepEqual(await look(), [{ id: second, is: 7 }, { id: first, is: 0 }]);
  it.begins = null;
  for (let n = 0; n < 5; n++) assert.deepEqual(await look(), [{ id: second, is: 7 }, { id: first, is: 0 }]);
  assert.deepEqual(it.found, []);
  it.stops();
});

test("what a component refuses is refused again without it", async () => {
  const it = one("refuses");
  for (let n = 0; n < 6; n++) assert.deepEqual((await it.look("c0")).error, { message: "[404] there is no such loan" });
  assert.equal(it.ran, 3, "the first time, and to compare the first and the third time after that");
  it.stops();
});

test("what is kept beside an answer takes its room too, and goes with it", async () => {
  const it = one("large", { size: 1_000 }), { kept } = it;
  kept.most = 100_000;
  for (let n = 0; n < 20; n++) { await says_(it, 1, { args: [n] }); time.now += SECOND; }
  const last = [...kept.ends].at(-1), { bytes } = kept, { size } = kept.ends;
  kept.beside(last, 5_000); whole(kept);
  assert.deepEqual([kept.bytes, kept.ends.size], [bytes + 5_000, size]);
  // Another in its place, and not both.
  kept.beside(last, 1_000); whole(kept);
  assert.equal(kept.bytes, bytes + 1_000);
  // What was used longest ago makes room.
  kept.beside(last, 80_000); whole(kept);
  assert.ok(kept.ends.size < size && kept.ends.has(last));
  // One that has gone takes no room any more, whoever still has it.
  time.now += KEPT_MS;
  assert.equal(kept.sweep(), false);
  kept.beside(last, 5_000);
  assert.equal(kept.bytes, 0);
  it.stops();
});

test("there is only so much room, and what is not used goes first, and all of it after a while", async () => {
  const it = one("large", { size: 1_000 }), looks = (n) => says_(it, 1, { args: [n] });
  it.kept.most = 100_000;
  for (let n = 0; n < 200; n++) { await looks(n); await looks(0); time.now += SECOND; whole(it.kept); }
  assert.ok(it.kept.ends.size > 25 && it.kept.ends.size < 50, `${it.kept.ends.size}`);
  const { ran } = it;
  await looks(0); await looks(199); await looks(190);
  assert.equal(it.ran, ran);
  await looks(1);
  assert.equal(it.ran, ran + 1);
  // Five minutes after the last time somebody used it.
  time.now += KEPT_MS - 1;
  await looks(0);
  time.now += 1;
  assert.equal(it.kept.sweep(), true);
  assert.equal(it.kept.ends.size, 1);
  time.now += KEPT_MS;
  assert.deepEqual([it.kept.sweep(), it.kept.bytes, it.kept.ends.size], [false, 0, 0]);
  it.stops();
  const large = one("large", { size: 4_000 });
  await says_(large, 3);
  assert.deepEqual([large.ran, large.kept.bytes], [3, 0], "one answer does not take the room of all the others");
  large.kept.most = 0;
  await says_(large, 3);
  assert.equal(large.whys["it is never remembered"], 3, "and where there is no room, nothing is remembered");
  large.kept.most = 32 * MEGABYTE;
  large.stops();
});

test("a secret that was changed reaches a component when who it is is worked out anew, and what it said before goes", async () => {
  const it = one("config", { key: { $secret: "door" } }), all = [];
  assert.deepEqual((await says_(it, 3)).map(({ key }) => key), ["door 1", "door 1", "door 1"]);
  secret = 2;
  assert.deepEqual((await says_(it, 1))[0].key, "door 1");
  // So many others are asked for something that it is no longer known.
  const { call } = it.kept;
  for (let n = 0; n < 1_000; n++) { const other = one("plain"); await says_(other, 1); all.push(other); }
  it.kept.call = call;
  assert.deepEqual((await says_(it, 2)).map(({ key }) => key), ["door 2", "door 2"]);
  for (const other of [...all, it]) other.stops();
  assert.equal(it.kept.bytes, 0);
});

test("a version that leaves while somebody looks is not kept, and nobody asks the next for what the last one had", async () => {
  const it = world(dice(1), [{ name: "c0", config: { does: "named" } }, { name: "c1", config: { does: "passes" } }]), look = async () => (await it.look("c1")).ok;
  /** Somebody looks, and meanwhile another version of one of the two is released, which others have seen. */
  const meanwhile = async (which, version, grace) => {
    let goesOn;
    it.waits = new Promise((on) => { goesOn = on; });
    const waits = look();
    await turns(30);
    it.waits = null;
    it.release(which, { version }, grace);
    const seen = await look();
    goesOn();
    return [await waits, seen];
  };
  for (let n = 0; n < 5; n++) assert.equal(await look(), "c0@1.1.0 Main");
  // The one it asks was replaced: who had begun is told by the new one, asked for as that is asked for.
  assert.deepEqual(await meanwhile(0, 2, true), ["c0@1.2.0 MainTwo", "c0@1.2.0 MainTwo"]);
  for (let n = 0; n < 5; n++) assert.equal(await look(), "c0@1.2.0 MainTwo");
  // It was itself replaced before it was done, and asks nobody anything any more.
  assert.deepEqual(await meanwhile(1, 2, false), [null, "c0@1.2.0 MainTwo"]);
  whole(it.kept);
  // (The first may still finish what it began.)
  assert.deepEqual([...it.kept.books.keys()].map((key) => it.all.get(key.split("|")[1]).artifact).map(({ name, version }) => `${name}@${version}`).toSorted(), ["c0@1.1.0", "c0@1.2.0", "c1@1.2.0"]);
  it.stops();
});

test("what changes something is run each time", async () => {
  const it = one("counts"), [ep] = Object.values((await published(it.env, it.app)).episodes);
  const change = () => called(it.env, { waitUntil: () => {} }, it.app, ep, "Main", "look", [0], { subject: null, chosen: {}, generation: 1, replay: `once:${++applications}#1.a` });
  assert.deepEqual([(await change()).told, (await change()).told, (await change()).told], ['{"ok":{"asked":1}}', '{"ok":{"asked":2}}', '{"ok":{"asked":3}}']);
  assert.deepEqual([it.looked, it.kept.bytes], [0, 0]);
  it.stops();
});
