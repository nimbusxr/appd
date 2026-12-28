// While people change something the clock goes round their lists of changes, so that what was left is finished:
// node --test framework/host/clock.test.mjs (SEEDS: how many histories)
//
// An application's clock and its sixteen lists as the host has them (src/clock.ts, src/changes.ts), with time that goes as fast as it is told to.
// An object that nobody asks for ten seconds has forgotten all that it did not store, as in workerd.
import assert from "node:assert/strict";
import { afterEach, beforeEach, test } from "node:test";
import { clock, dice, load, stored, unlessCancelled } from "./test-object.mjs";

const { Changes, Clock, changesOf, TRIED_MS, UNNAMED } = await load(["changes.ts", "clock.ts", "runtime.ts"]);
const SECOND = 1_000, MINUTE = 60 * SECOND, HOUR = 60 * MINUTE, APP = "library";
let time, objects, env, finished, undone, dies, ran;
/** With this, `changesOf` says which list has a change. */
const NAMES = { CHANGES: { idFromName: (name) => name, get: (name) => name } };
/** Whoever has this object by now. */
async function woken(one) {
  if (!one.it || time.now - one.asked > 10 * SECOND) {
    let first;
    one.it = new one.of({ storage: one.kept.storage, waitUntil: (does) => { one.does = does; }, blockConcurrencyWhile: (does) => (first = does()), exports: { Finisher: () => FINISHER } }, env);
    await first;
  }
  one.asked = time.now;
  return one.it;
}
const objectsOf = (of) => ({
  idFromName: (name) => name,
  get: (name) => {
    if (!objects.has(name + of.name)) { const one = { of, name, kept: stored(), away: 0, first: null, rang: 0, who: () => { one.rang++; return woken(one); } }; objects.set(name + of.name, one); }
    const one = objects.get(name + of.name);
    return new Proxy(one, { get: (_, asked) => async (...with_) => { await one.first?.(); if (one.away > time.now) throw new Error("nobody answers"); return structuredClone(await (await woken(one))[asked](...structuredClone(with_))); } });
  },
});
const said = { status: 201, answer: '{"loan":1}', headers: { "content-type": "application/json" } };
const FINISHER = {
  finish: async (id, { run }) => { if (dies(id)) return; await changesOf(env, APP, id).ended(run, said); finished.set(id, time.now); },
  undo: async (u) => { undone.set(u.id, time.now); await changesOf(env, APP, u.undoes).undone(u.id); },
  wake: async (app, scope, path, slot) => { const id = `every:${scope}${path}:${slot}`; ran.push(id); await begins(id); },
};
const passes = (ms) => time.passesFor(ms, objects);
/** Somebody changes something. Do they wait until an alarm that came nearer is in the bucket? `left`: whoever does it dies on the way. */
async function begins(id, left = false) {
  const list = changesOf(env, APP, id), one = [...objects.values()].filter(({ of }) => of === Changes), before = new Map(one.map((each) => [each, each.kept.alarm]));
  const begun = await list.begin(id, "p", { app: APP, method: "POST", url: "http://here/library/main/loans", scope: "main", path: "/loans", headers: [], body: "{}" });
  const waits = [...objects.values()].some((each) => each.of === Changes && each.kept.alarm !== null && each.kept.alarm < (before.get(each) ?? Infinity));
  await Promise.all([...objects.values()].map(({ does }) => does));
  if (!left && begun.state === "run") await list.ended(begun.run, said);
  return waits;
}
const the = (of) => [...objects.values()].find((one) => one.of === of);
beforeEach(() => { time = clock(); objects = new Map(); finished = new Map(); undone = new Map(); ran = []; dies = () => false; env = {}; env.CHANGES = objectsOf(Changes); env.CLOCK = objectsOf(Clock); });
afterEach(() => time.stop());

test("whoever comes first waits for the bucket, and nobody after them, however long the pauses", async () => {
  assert.equal(await begins("once:first"), true);
  let n = 0;
  // (After the third of them the clock was at each list thirteen seconds ago, so that the list has forgotten what it did not store.)
  for (const pause of [SECOND, 5 * SECOND, 22 * SECOND, MINUTE, 3 * MINUTE, 29 * MINUTE, 20 * MINUTE, 29 * MINUTE]) {
    await passes(pause);
    for (let i = 0; i < 40; i++) assert.equal(await begins(`once:${++n}`), false, `after ${pause / SECOND} s`);
  }
});

test("what somebody left is finished within half a minute, whether or not others go on", async () => {
  for (const [name, others] of [["quiet", false], ["busy", true]]) {
    await passes(3 * HOUR);
    for (let i = 0; i < 30; i++) {
      const at = time.now;
      await begins(`once:${name}${i}`, true);
      for (let s = 0; s < 31; s++) { await passes(SECOND); if (others) await begins(`once:${name}${i}-${s}`); }
      assert.ok(finished.get(`once:${name}${i}`) - at <= 31 * SECOND, `${name}, ${i}: ${(finished.get(`once:${name}${i}`) - at) / SECOND} s`);
    }
  }
});

test("what its sender is still trying to get done is finished by nobody else, and once they gave up it is finished within half a minute", async () => {
  // Between two tries no run is under way. The clock comes round at once with the first change, and every 15 seconds after that.
  for (const quiet of [0, 3 * HOUR]) for (let i = 0; i < 40; i++) {
    await passes(i ? 977 : quiet);
    const id = `${UNNAMED}${quiet}-${i}`, list = changesOf(env, APP, id), came = time.now;
    let { state, run } = await list.begin(id, "", { app: APP, method: "POST", url: "http://here/library/main/loans", scope: "main", path: "/loans", headers: [], body: "{}" });
    for (let wait = 200; ; wait *= 2) {
      assert.equal(state, "run", `${id}, after ${time.now - came} ms`);
      await passes(i % 4 * 100);
      await list.ended(run, null);
      const left = TRIED_MS - (time.now - came);
      if (left <= 0) break;
      // (The last of them may take its time to begin.)
      await passes(wait < left ? wait : left + 5 * SECOND);
      ({ state, run } = await list.begin(id, "", null, { generation: 1 }));
    }
    assert.ok(!finished.has(id));
    if (i % 10 === 0) { await passes(came + 31 * SECOND - time.now); assert.ok(finished.has(id), id); }
  }
});

test("what came to nothing is undone within half a minute if whoever was to do that dies, and nobody who is refused waits for an alarm", async () => {
  await begins("once:first");
  await passes(SECOND);
  const undo = (id, what) => ({ id: `${id}~0~${what}.0`, app: APP, by: "main/fines", entrypoint: "Fines", method: "giveBack", args: [what], who: {}, undoes: id, base: {} }), refused = { ...said, status: 409 };
  for (let i = 0; i < 20; i++) {
    const id = `once:no${i}`, list = changesOf(env, APP, id), { run } = await list.begin(id, "p", { app: APP }), one = objects.get(changesOf(NAMES, APP, id) + Changes.name), before = one.kept.alarm, at = time.now;
    await list.ended(run, refused, [undo(id, "a")]);
    assert.equal(one.kept.alarm, before);
    await passes(31 * SECOND);
    assert.ok(undone.get(`${id}~0~a.0`) - at <= 31 * SECOND, `${i}: ${(undone.get(`${id}~0~a.0`) - at) / SECOND} s`);
    // What another run of it did, which is heard of only now, is undone at once.
    const late = time.now;
    await list.ended(run, refused, [undo(id, "b")]);
    await passes(0);
    assert.equal(undone.get(`${id}~0~b.0`), late);
  }
});

test("a list that does not answer keeps the clock from none of the others", async () => {
  const wait = globalThis.setTimeout;
  try {
    globalThis.setTimeout = (does) => wait(does, 0);
    await begins("once:1");
    await passes(MINUTE);
    const one = the(Changes);
    one.first = () => new Promise(() => {});
    const left = Array.from({ length: 30 }, (_, i) => `once:left${i}`).filter((id) => changesOf(NAMES, APP, id) !== one.name);
    for (const id of left) await begins(id, true);
    await passes(31 * SECOND);
    assert.ok(left.length > 20 && left.every((id) => finished.has(id)), `${finished.size} of ${left.length}`);
  } finally { globalThis.setTimeout = wait; }
});

test("somebody who begins just as the last round is gone is not forgotten: whoever comes next waits for nothing", async () => {
  await begins("once:1");
  let waited = null;
  the(Changes).first = async () => { if (waited === null && time.now >= the(Clock).kept.storage.kv.get("round").until) { waited = false; waited = await begins("once:2"); } };
  for (let i = 0; i < 2 * HOUR && waited === null; i += 5 * SECOND) await passes(5 * SECOND);
  assert.equal(waited, true);
  await passes(SECOND);
  for (let i = 0; i < 40; i++) assert.equal(await begins(`once:next${i}`), false);
});

test("where nobody changes anything the clock sleeps, whatever is run every so often, and it wakes with the next change", async () => {
  await env.CLOCK.get(APP).wind(APP, [{ scope: "main", path: "/_every/audit/Audit", seconds: 3600 }]);
  await begins("once:1");
  await passes(2 * HOUR);
  const it = the(Clock), before = it.rang;
  await passes(10 * HOUR);
  assert.deepEqual([it.rang - before, ran.length], [10, 12]);
  assert.equal(await begins("once:2"), true);
  await passes(MINUTE);
  assert.ok(it.rang - before - 10 >= 4);
});

/** Which times of it were run: [when, which], for something of which `ran` has every name. */
const turnsOf = (all, path) => all.filter(([id]) => id.startsWith(`every:main${path}:`)).map(([id, at]) => [at, Number(id.split(":").at(-1))]);

test("where a version is replaced that began everything with the full minute, no time is left out, none is run twice and none comes late", async () => {
  const due = [["/_every/a/Look", 60], ["/_every/b/Look", 60], ["/_every/c/Say", 5], ["/_every/d/Tell", 3600]].map(([path, seconds]) => ({ scope: "main", path, seconds })), all = [];
  const wake = FINISHER.wake;
  FINISHER.wake = async (app, scope, path, n) => { all.push([`every:${scope}${path}:${n}`, time.now]); };
  try {
    for (let i = 0; i < 40; i++) {
      time.now += 7 * HOUR + i * 977;
      objects.clear(); all.length = 0;
      const app = `library-${i}`, clock = env.CLOCK.get(app), before = new Map();
      await clock.wind(app, due);
      // What that version had written down: the times it had run, counted from the full interval, and its alarm for the next of them.
      const { kept } = the(Clock), full = (d) => Math.floor(time.now / (d.seconds * SECOND));
      kept.storage.kv.put("last", Object.fromEntries(due.map((d) => { before.set(d.path, full(d)); return [`main${d.path}:${d.seconds}`, full(d)]; })));
      kept.alarm = Math.min(...due.map((d) => (full(d) + 1) * d.seconds * SECOND));
      const from = time.now;
      await passes(3 * HOUR);
      for (const { path, seconds } of due) {
        const turns = turnsOf(all, path);
        assert.deepEqual(turns.map(([, n]) => n), turns.map((_, k) => before.get(path) + 1 + k), `${app}, ${path}`);
        assert.ok(turns[0][0] <= (before.get(path) + 1) * seconds * SECOND, `${app}, ${path}: the first came late`);
        for (let k = 1; k < turns.length; k++) assert.ok(turns[k][0] - turns[k - 1][0] <= seconds * SECOND + (k === 1 ? seconds * SECOND : 0), `${app}, ${path}: ${k}`);
        assert.ok(time.now - turns.at(-1)[0] < seconds * SECOND && turns.length >= Math.floor((time.now - from) / (seconds * SECOND)));
      }
    }
  } finally { FINISHER.wake = wake; }
});

test("what one application has run begins together: one alarm for all of it, and for each of two applications another time", async () => {
  const all = [], { wake } = FINISHER, due = ["a", "b", "c", "d", "e"].map((one) => ({ scope: "main", path: `/_every/${one}/Look`, seconds: 60 }));
  FINISHER.wake = async (app, scope, path, n) => { all.push([app, time.now, path]); };
  try {
    const rang = {};
    for (const app of ["library", "archive"]) { await env.CLOCK.get(app).wind(app, [...due, { scope: "main", path: "/_every/a/Tell", seconds: 3600 }]); rang[app] = objects.get(app + Clock.name); }
    await passes(2 * HOUR);
    for (const app of ["library", "archive"]) assert.deepEqual([rang[app].rang, all.filter(([one]) => one === app).length], [120, 602], app);
    const seconds = (app) => new Set(all.filter(([one]) => one === app).map(([, at]) => at % MINUTE));
    assert.deepEqual([seconds("library").size, seconds("archive").size, seconds("library").union(seconds("archive")).size], [1, 1, 2]);
  } finally { FINISHER.wake = wake; }
});

test("whatever dies, and whenever, what somebody left is finished, once", async (t) => {
  for (let seed = 1; seed <= Number(process.env.SEEDS ?? 20); seed++) {
    await unlessCancelled(t);
    const roll = dice(seed), left = new Map(), all = [], died = [], gone = [];
    // (Whoever finishes it may die as well.)
    dies = (id) => roll() < 0.2 && !!died.push(id);
    objects.clear(); finished.clear();
    for (let i = 0; i < 60; i++) {
      await passes(Math.round(roll() ** 4 * (roll() < 0.02 ? 3 * HOUR : 2 * MINUTE)));
      // The process that has some of them is gone, and it takes a while until another has them.
      if (roll() < 0.15 && gone.push(time.now)) for (const one of objects.values()) if (roll() < 0.5) {
        Object.assign(one, { it: null, away: time.now + Math.round(roll() * 20 * SECOND) });
        if (one.kept.alarm !== null) one.kept.alarm = Math.max(one.kept.alarm, one.away);
      }
      const id = `once:${seed}-${i}`, leaves = roll() < 0.4;
      if (!(await begins(id, leaves).then(() => true, () => false))) continue;
      all.push(id);
      if (leaves) left.set(id, time.now);
    }
    await passes(10 * MINUTE);
    for (const [id, at] of left) {
      const took = (finished.get(id) - at) / SECOND, most = 31 + 21 * died.filter((one) => one === id).length + 36 * gone.filter((one) => one >= at && one <= finished.get(id)).length;
      assert.ok(took <= most, `seed ${seed}, ${id}: ${finished.has(id) ? `after ${took} s, not ${most}` : "never"}`);
    }
    for (const id of all) assert.equal((await changesOf(env, APP, id).begin(id, "p")).state, "done", `seed ${seed}, ${id}`);
  }
});
