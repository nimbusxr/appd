// What is to be run after a record was changed is run after every change, one at a time, whatever dies meanwhile:
// node --test framework/host/after.test.mjs
//
// These are the host of a record (src/entity.ts), the class its component runs in (src/shim.js.txt) and the rules of the core
// (framework/core/src/after.rs) as they are (docs/adrs/0116). What is played is the component, which goes through the loans of a
// reader after each change, and where changes are kept (src/changes.ts), which knows of each run by its name how it ended.
import assert from "node:assert/strict";
import { afterEach, beforeEach, test } from "node:test";
import { clock, dice, load, machine, side } from "./test-object.mjs";

const SECOND = 1_000, MINUTE = 60 * SECOND, HOUR = 60 * MINUTE, DAY = 24 * HOUR;
const DOES = {
  look: async (ask) => Object.fromEntries((await ask({ op: "state.list" })).map(({ key, value }) => [key, value])),
  async lend(ask, book) { await ask({ op: "state.put", key: book, value: ((await ask({ op: "state.get", key: book })) ?? 0) + 1 }); return `lent ${book}`; },
  async back(ask, book) { return `back: ${await ask({ op: "state.delete", key: book })}`; },
  async fail(ask, book) { await DOES.lend(ask, book); throw new Error("lent, and then failed"); },
  // What the run after a change notes in the record itself: how many loans it went through.
  async note(ask, n) { await ask({ op: "state.put", key: "noted", value: n }); },
};
const { Entity } = await side(class {
  memory = { buffer: { byteLength: 0 } };
  limits = { taken: () => 0 };
  async invoke(request, host) {
    const { method, args } = JSON.parse(request);
    const ask = async (asks) => { const { ok, error } = JSON.parse(await host(asks, JSON.stringify(asks))); if (error) throw new Error(error.message); return ok; };
    try { return { ok: await DOES[method](ask, ...args) }; } catch (e) { return { error: { message: e.message } }; }
  }
});
const { EntityHost, Remains } = await load("entity.ts"), turns = async (n) => { while (n-- > 0) await new Promise((on) => setImmediate(on)); };

const { warn, error } = console;
let time, applications = 0;
beforeEach(() => { time = clock(); console.warn = console.error = () => {}; });
afterEach(() => { time.stop(); Object.assign(console, { warn, error }); });

/** What a reader has on loan, and what is run after each change of that. */
const REMIND = { run: "Remind" };
function reader({ keep, after = REMIND } = {}, roll = dice(1)) {
  const app = `library${++applications}`, kept = new Map(), it = { runs: [], brought: new Map(), says: async () => ({}) };
  const compose = (loans) => {
    const seq = (it.seq = (it.seq ?? 0) + 1), key = `main/loans#${seq}`, episode = { key, entry: "main/loans", scope: "main", name: "loans", family: "main/loans", arm: "main/loans", seq, state: "active",
      artifact: { name: "loans", version: `1.${seq}.0`, digest: `d${seq}` }, config: null, view: {}, provides: {}, entities: loans ? { reader: { schema: 1, reads: [], ...loans } } : {}, limits: { steps: 1, memory: 1 } };
    it.published = { episodes: { [key]: episode }, routes: {}, tables: {}, splits: {}, generation: seq, grace: {} };
    if (loans) it.by = { app, episode, kind: "reader", live: true, merge: null };
  };
  compose({ keep, after });
  const only = (get) => ({ idFromName: (name) => name, get });
  const env = {
    LOADER: { get: () => ({ getEntrypoint: () => ({ there: async () => {} }), getDurableObjectClass: (_, { props }) => ({ of: Entity, props }) }) },
    SUPERVISOR: only(() => ({ snapshot: async () => ({ published: it.published, holds: 0, unlike: [] }) })), WATCH: only(() => ({ changed: async () => {} })),
  };
  /** One time that a run is asked for, by the host of the record, in the process that has it. */
  const run = async (host, n) => {
    const declared = Object.values(it.published.episodes)[0].entities.reader;
    if (!declared) return { is: "nobody" };
    if (!declared.after) return { is: "dropped" };
    const name = `after:main/reader/ada:${n}`, was = kept.get(name);
    if (was?.ended) return was.ended;
    if (was && time.now - was.began < SECOND) return { is: "unknown" };
    if (it.unreachable?.()) throw new Error("Network connection lost.");
    for (const [other, { ended }] of kept) assert.ok(ended || other === name, `${name} began, and ${other} had not ended`);
    kept.set(name, { began: time.now });
    const who = { subject: null, replay: `${name}#0.${kept.size}${Math.floor(roll() * 1e6)}` }, asks = (method, ...args) => host.invoke(it.by, "ada", method, args, who);
    const { noted, ...saw } = await asks("look"), more = await it.says(asks, saw);
    if (kept.get(name).ended) return kept.get(name).ended;
    const ended = more.unknown ? { is: "unknown" } : more.fails ? { is: "failed" } : { is: "done", again: more.again ?? null };
    if (ended.is !== "unknown") { kept.get(name).ended = ended; it.runs.push({ n, saw, at: time.now, is: ended.is }); }
    return ended;
  };
  const its = machine((ctx) => { const host = new EntityHost({ ...ctx, exports: { ComponentContext: () => ({}), Remains: { of: Remains, props: {} }, Finisher: () => ({ after: (_, __, ___, ____, n) => run(host, n) }) } }, env); return host; }, roll);
  let asked = 0;
  const does = (host, method, args, change, followed = []) => host.invoke(it.by, "ada", method, args, change === null ? null : { subject: null, replay: `once:${change}#0.${++asked}`, followed });
  /** What is answered, or nothing where the process ended meanwhile, whoever ended it. */
  const hears = async (asked) => {
    const host = its.it;
    let over = false;
    const died = async () => { while (!over && its.it === host) await turns(1); return null; };
    try { const said = await Promise.race([asked(), died()]); return said?.error && its.it !== host ? null : said; } finally { over = true; }
  };
  Object.defineProperties(it, { alarm: { get: () => its.alarm } });
  return Object.assign(it, {
    compose, left: its.left, ends: its.ends,
    asks: (method, args = [], change = null, after = null) => hears(() => its.answers((host) => does(host, method, args, change), after)),
    all: (them, after) => hears(() => its.answers((host) => Promise.all(them.map((one) => does(host, ...one).catch((e) => e.message))), after)),
    /** A node sends what was done at it while it was cut off: that a book was lent, and the run it made after that. Each until it hears what
     *  came of it. `between`: what goes on after the first. */
    async sends(book, change, ends = () => null, between = async () => {}) {
      while (!(await hears(() => its.answers((host) => does(host, "lend", [book], change, [`${app}/main/reader/ada`]), ends())))) { /* again */ }
      await between();
      for (;;) {
        const said = await hears(() => its.answers(async (host) => {
          const n = await host.brings(change);
          if (typeof n !== "number") return n;
          it.brought.set(change, (it.brought.get(change) ?? new Set()).add(n));
          const how = await run(host, n);
          if (how.is === "unknown") return "later";
          await host.ran(n, how);
          return how.is;
        }, ends()));
        if (said?.error && !/connection lost/.test(said.error.message)) throw said.error;
        if (said?.value && said.value !== "later") return said.value;
        await it.passes(SECOND, ends);
      }
    },
    /** Time goes by. `ends`: after how many turns the process ends while it is woken, each time it is; `meanwhile`: what else goes on then. */
    async passes(ms, ends = () => null, meanwhile = async () => {}) {
      for (const until = time.now + ms; ; ) {
        const due = its.alarm ?? Infinity;
        if (due > until) { time.now = until; return; }
        time.now = Math.max(time.now, due);
        const [said] = await Promise.all([hears(() => its.rings(ends())), meanwhile()]);
        if (said?.error) throw said.error;
      }
    },
  });
}
const value = async (asked) => { const said = await asked; if (said.error) throw said.error; return said.value; };
const loans = async (it) => { const { noted, ...has } = await value(it.asks("look")); return has; };
const ran = (it) => it.runs.map(({ saw }) => saw);

test("a change is followed by a run that sees it, and what the run changes itself by none", async () => {
  const it = reader();
  it.says = async (asks, saw) => { await asks("note", Object.keys(saw).length); return {}; };
  await value(it.asks("lend", ["emma"], "one"));
  await it.passes(0);
  assert.deepEqual(ran(it), [{ emma: 1 }]);
  await it.passes(40 * DAY);
  assert.deepEqual([ran(it).length, it.alarm], [1, null]);
  // Looking is no change, nor is storing what is there; a change that fails half way is, and so is deleting all of it.
  await value(it.asks("look", [], "two"));
  await value(it.asks("back", ["ulysses"], "three"));
  await it.passes(0);
  assert.equal(ran(it).length, 1);
  assert.equal((await it.asks("fail", ["emma"], "four")).error.message, "lent, and then failed");
  await it.passes(0);
  assert.deepEqual(ran(it).at(-1), { emma: 2 });
  await value(it.asks("back", ["emma"]));
  await it.passes(0);
  assert.deepEqual(ran(it), [{ emma: 1 }, { emma: 2 }, {}]);
});

test("changes that come before it begins share one, and one that comes while it goes on is followed by another", async () => {
  const it = reader();
  await it.all([["lend", ["emma"], "one"], ["lend", ["ulysses"], "two"], ["lend", ["emma"], null]]);
  let meanwhile = () => value(it.asks("lend", ["walden"], "three"));
  it.says = async () => { await meanwhile(); meanwhile = async () => {}; return {}; };
  await it.passes(0);
  assert.deepEqual(ran(it), [{ emma: 2, ulysses: 1 }, { emma: 2, ulysses: 1, walden: 1 }]);
});

test("one that fails is run again after a growing while, and at once when something changes", async () => {
  const it = reader();
  it.says = async () => ({ fails: true });
  const from = time.now;
  await value(it.asks("lend", ["emma"]));
  await it.passes(MINUTE);
  assert.deepEqual(it.runs.map(({ at }) => (at - from) / SECOND), [0, 2, 6, 14, 30]);
  await value(it.asks("lend", ["ulysses"]));
  it.says = async () => ({});
  await it.passes(0);
  assert.deepEqual([it.runs.length, it.runs.at(-1).saw], [6, { emma: 1, ulysses: 1 }]);
  await it.passes(DAY);
  assert.equal(it.runs.length, 6);
});

test("one that asks to be run again after a while is, and sooner if something changes before", async () => {
  const it = reader(), from = time.now;
  it.says = async () => (it.runs.length < 3 ? { again: 3600 } : {});
  await value(it.asks("lend", ["emma"]));
  await it.passes(90 * MINUTE);
  await value(it.asks("lend", ["ulysses"]));
  await it.passes(5 * HOUR);
  assert.deepEqual(it.runs.map(({ at }) => (at - from) / MINUTE), [0, 60, 90, 150]);
});

test("what is owed stays owed while nobody is there to run it, and is dropped by a version that asks for none", async () => {
  const it = reader();
  await value(it.asks("lend", ["emma"]));
  it.compose(null);
  await it.passes(HOUR);
  assert.equal(it.runs.length, 0);
  it.compose({ after: REMIND });
  await it.passes(20 * MINUTE);
  assert.deepEqual(ran(it), [{ emma: 1 }]);
  await value(it.asks("lend", ["emma"]));
  it.compose({});
  await it.passes(DAY);
  await value(it.asks("lend", ["emma"]));
  await it.passes(DAY);
  assert.deepEqual([it.runs.length, it.alarm], [1, null]);
});

test("a record whose time is over is followed by a run too, and goes for good after that", async () => {
  const it = reader({ keep: 10 * DAY / SECOND });
  await value(it.asks("lend", ["emma"], "one"));
  await it.passes(12 * DAY);
  assert.deepEqual(ran(it), [{ emma: 1 }, {}]);
  await it.passes(2 * DAY);
  assert.deepEqual(it.left(), {});
});

test("a run that a node made already is made when it comes, once, and without it if it does not", async () => {
  const it = reader(), from = time.now;
  // Whoever changes it in between is seen by the same run.
  assert.equal(await it.sends("emma", "one", undefined, async () => { await value(it.asks("lend", ["ulysses"], "two")); await it.passes(SECOND); assert.equal(it.runs.length, 0); }), "done");
  await it.passes(DAY);
  assert.deepEqual(ran(it), [{ emma: 1, ulysses: 1 }]);
  // The line was lost again before it came, and came back a day later.
  assert.equal(await it.sends("walden", "three", undefined, () => it.passes(DAY)), "no");
  assert.deepEqual(it.runs.slice(1).map(({ saw, at }) => [saw, (at - from) / SECOND]), [[{ emma: 1, ulysses: 1, walden: 1 }, 1 + DAY / SECOND + 30]]);
  // It breaks down over it here, though it did not there: it is made here until it does not.
  it.says = async () => ({ fails: it.runs.length < 3 });
  assert.equal(await it.sends("emma", "four"), "failed");
  await it.passes(DAY);
  assert.deepEqual(it.runs.slice(2).map(({ is }) => is), ["failed", "done"]);
});

/** Weeks of a reader, with the process ending now and then, in whatever it is doing. */
async function history(seed) {
  const roll = dice(seed), any = (of) => of[Math.floor(roll() * of.length)], keep = any([undefined, undefined, 30 * DAY / SECOND]);
  const it = reader({ keep }, roll), steps = [], ends = () => (roll() < 0.2 ? Math.floor(roll() * 40) : null);
  let n = 0, trouble = true, asked = 0;
  const says = (what) => steps.push(`${new Date(time.now).toISOString()} ${what}`);
  it.unreachable = () => trouble && roll() < 0.1;
  it.says = async (asks, saw) => {
    const what = trouble ? roll() : 1;
    says(`a run sees ${JSON.stringify(saw)}`);
    await turns(Math.floor(roll() * 20));
    if (roll() < 0.5) await asks("note", Object.keys(saw).length);
    await turns(Math.floor(roll() * 20));
    return what < 0.15 ? { fails: true } : what < 0.25 ? { unknown: true } : what < 0.35 ? (asked++, { again: any([1, 30, 3600]) }) : {};
  };
  const one = () => [any(["lend", "lend", "lend", "back", "fail"]), [any(["emma", "ulysses", "walden"])]];
  const changes = async () => {
    if (roll() < 0.3) {
      const them = Array.from({ length: any([2, 3]) }, () => [...one(), `c${++n}`]);
      says(them.map((one) => one.join(" ")).join(", "));
      while (!(await it.all(them, ends()))) says("  the process ended: again");
      return;
    }
    // Somebody sends a change again until they hear what came of it. To anything else nobody comes back.
    const [method, args] = one(), change = roll() < 0.7 ? `c${++n}` : null;
    says(`${change ?? "somebody"} ${method} ${args}`);
    while (!(await it.asks(method, args, change, ends())) && change) says("  the process ended: again");
  };
  try {
    for (let step = 0; step < 25; step++) {
      const what = roll();
      if (what < 0.4) await changes();
      else if (what < 0.5) {
        const change = `n${++n}`, book = one()[1][0], away = any([0, 0, SECOND, MINUTE]);
        says(`a node sends that ${book} was lent, and ${away / SECOND} seconds later what it ran after that`);
        says(`  ${await it.sends(book, change, ends, async () => { if (roll() < 0.3) await changes(); await it.passes(away, ends); })}`);
      }
      else if (what < 0.55) { it.ends(); says("the process ended"); }
      else if (what < 0.6) { it.compose(null); says("nobody is there"); await it.passes(any([SECOND, MINUTE]), ends); it.compose({ keep, after: REMIND }); }
      else {
        const ms = any([0, 0, SECOND, 5 * SECOND, MINUTE, HOUR, 5 * DAY]);
        await it.passes(ms, ends, async () => { if (roll() < 0.3) { await turns(Math.floor(roll() * 30)); await changes(); } });
        says(`${ms / SECOND} seconds went by`);
      }
    }
    trouble = false;
    // The longest that one waits after it failed, and those that asked to be run again.
    await it.passes(3 * HOUR);
    const there = await loans(it), last = it.runs.at(-1);
    // (Whoever began with something that came to nothing may have left no trace.)
    if (Object.keys(there).length || last) assert.deepEqual(last?.saw, there, "the last run saw what is there now");
    assert.equal(new Set(it.runs.map(({ n }) => n)).size, it.runs.length, "each has a name of its own");
    for (const [change, made] of it.brought) assert.equal(made.size, 1, `what a node ran after ${change} is made once`);
    const had = it.runs.length;
    await it.passes(5 * DAY);
    assert.equal(it.runs.length, had, "nothing changed, and nothing is run");
    if (!keep && Object.keys(there).length) assert.equal(it.alarm, null, "nor does it wake");
  } catch (e) { throw new Error(`seed ${seed}: ${steps.join("\n")}\n${e.message}`); }
}
const SEEDS = Number(process.env.SEEDS ?? 500), FIRST = Number(process.env.FIRST ?? 0);
test(`${SEEDS} histories: the last run saw the last change, one was run at a time, and none for nothing`, async () => {
  for (let seed = FIRST; seed < FIRST + SEEDS; seed++) await history(seed);
});
