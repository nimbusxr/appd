// What is promised to stay as it is stays so: node --test framework/host/promised.test.mjs
//
// The threads of many instances go by what one object decides, and ask it only now and then. These run them with a
// clock of their own, for hours in a second: questions and answers take as long as they like, what is decided changes at any
// moment, and whoever decides it dies and is somewhere else afterwards.
import assert from "node:assert/strict";
import { afterEach, beforeEach, test } from "node:test";
import { ALONE_MS, Answers, Promises, SHORTEST_MS } from "./src/promised.ts";

let now, over, waiting, order;
const real = { now: Date.now, setTimeout: globalThis.setTimeout, clearTimeout: globalThis.clearTimeout };
beforeEach(({ signal }) => {
  now = 1_800_000_000_000; over = signal; waiting = new Map(); order = 0;
  Date.now = () => now;
  globalThis.setTimeout = (what, ms = 0) => { waiting.set(++order, { at: now + Math.max(0, ms), what }); return order; };
  globalThis.clearTimeout = (one) => { waiting.delete(one); };
});
afterEach(() => { Object.assign(Date, { now: real.now }); Object.assign(globalThis, { setTimeout: real.setTimeout, clearTimeout: real.clearTimeout }); });
const idle = () => new Promise((on) => setImmediate(on));
/** Lets time go by, from one thing that waits to the next. (For a test that is cancelled none goes by.) */
async function passes(ms) {
  const until = now + ms, mine = over;
  for (await idle(); ; await idle()) {
    mine.throwIfAborted();
    const next = [...waiting].reduce((a, b) => (a && (a[1].at < b[1].at || (a[1].at === b[1].at && a[0] < b[0])) ? a : b), null);
    if (!next || next[1].at > until) break;
    now = Math.max(now, next[1].at);
    waiting.delete(next[0]);
    next[1].what();
  }
  now = until;
}
const wait = (ms) => new Promise((on) => { globalThis.setTimeout(on, ms); });
/** The same numbers each time, for a seed. */
const dice = (seed) => () => { seed = (seed + 0x6d2b79f5) | 0; let t = Math.imul(seed ^ (seed >>> 15), 1 | seed); t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t; return ((t ^ (t >>> 14)) >>> 0) / 4294967296; };

const LOST = "Network connection lost";
/** An object that decides something, and the threads that ask it. `slow`: how long a question is on its way, and an
 *  answer. `hangs`: whether a question that finds nobody waits until somebody is there again. `most`: the longest promise. */
function world(name, slow = () => 1, hangs = () => false, most = undefined) {
  const it = { turn: 1, until: [], lives: 0, asked: 0, died: -Infinity, born: -Infinity, promises: null, back: null };
  const decide = (born) => { it.promises = new Promises(`${name}/${++it.lives}`, born, most); };
  decide(null);
  /** It dies, and is there again so much later, somewhere else. */
  it.dies = async (ms) => { let there; it.back = new Promise((on) => { there = on; }); it.promises = null; it.died = now; await wait(ms); it.born = now; decide(now); there(); };
  it.changes = async () => { const mine = it.promises; await mine?.changes(() => { if (mine === it.promises) it.until[it.turn++] = now; }); };
  it.thread = () => {
    const answers = new Answers((a, b) => a > b, (e) => e.message === LOST);
    return (alone) => answers.get("it", alone, async (known, long) => {
      it.asked++;
      await wait(slow());
      if (!it.promises && hangs()) await it.back;
      const mine = it.promises;
      if (!mine) { await wait(slow()); throw new Error(LOST); }
      const holds = await mine.give(long), value = it.turn;
      await wait(slow());
      if (mine !== it.promises) throw new Error(LOST);
      return { value: value === known ? null : value, holds };
    });
  };
  return it;
}
/** So many threads, asked `often`, while it changes and dies. `may`: whether somebody who asked may be told something
 *  older than what was told before they asked. */
async function goesOn(name, random, slow, often, may) {
  const it = world(name, slow, () => random() < 0.5), until = now + 90_000, threads = Array.from({ length: 6 }, () => it.thread()), going = [], out = { told: 0, older: 0, deaths: 0, it };
  let newest = 0;
  for (const ask of threads) going.push((async () => {
    while (now < until) {
      await wait(often());
      const looks = random() < 0.8, before = newest;
      going.push(ask(looks).then((turn) => {
        out.told++;
        // (Once somebody decides it again, whoever went on alone hears so when they next ask: before anything changes.)
        if (turn < before) { out.older++; assert.ok(may(looks, turn, it) && (!it.promises || now - it.born < 2_000), `${name}: ${turn} after ${before}, ${looks ? "looking" : "changing something"}, ${now - it.died} ms after it died and ${now - it.until[turn]} ms after it was changed`); }
        newest = Math.max(newest, turn);
      }, (e) => assert.equal(e.message, LOST)));
    }
  })());
  going.push((async () => { while (now < until) { await wait(random() * 4_000); await it.changes(); } })());
  // As long as it takes another process to take over what a dead one had: a moment, if somebody saw it end and said so
  // (framework/relay/src/gone.rs), and otherwise until its lease is over.
  going.push((async () => { while (now < until) { await wait(5_000 + random() * 20_000); out.deaths++; await it.dies(random() < 0.5 ? 300 + random() * 3_000 : 14_000 + random() * 6_000); } })());
  await passes(150_000);
  await Promise.all(going);
  assert.ok(newest > 5, `${name}: it changed`);
  return out;
}
const all = (runs, what) => runs.reduce((sum, run) => sum + run[what], 0);

test("whoever asks after somebody was told the new is not told the old: but who only looks, where it died right after the change", async () => {
  const runs = [];
  for (let seed = 1; seed <= 6; seed++) {
    const random = dice(seed);
    runs.push(await goesOn(`busy-${seed}`, random, () => random() * 12, () => random() * 60, (looks, turn, it) => looks && it.died >= it.until[turn] && it.died - it.until[turn] < 200));
  }
  assert.ok(all(runs, "told") > 60_000 && all(runs, "deaths") > 12, `${all(runs, "told")} were told, over ${all(runs, "deaths")} deaths`);
});

test("where nobody asked a thread for a while, that may be longer after the change: never what was so 20 seconds ago", async () => {
  const runs = [];
  for (let seed = 1; seed <= 15; seed++) {
    const random = dice(1_000 + seed);
    runs.push(await goesOn(`any-${seed}`, random, () => (random() < 0.02 ? random() * 700 : random() * 12), () => (random() < 0.05 ? random() * 4_000 : random() * 60),
      (looks, turn, it) => looks && now - it.died < ALONE_MS + 2_000 && now - it.until[turn] < ALONE_MS + 1_000));
  }
  assert.ok(all(runs, "older") > 0, "it happens");
});

test("while an application is being written, a change waits for a moment and not for a second", async () => {
  const took = async (most) => {
    const it = world(`written-${most}`, () => 1, () => false, most), ask = it.thread();
    const asked = (async () => { for (let n = 0; n < 200; n++) { await wait(20); await ask(true); } })();
    await passes(3_000);
    const from = now, change = it.changes().then(() => now - from);
    await passes(3_000);
    await asked;
    return change;
  };
  const others = await took(), here = await took(SHORTEST_MS);
  assert.ok(others > 500 && here < 100, `${others} ms, and ${here} ms`);
});

test("a thread asks a few times a second, however many ask it", async () => {
  const it = world("seldom"), ask = it.thread();
  let answers = 0;
  for (let ms = 0; ms < 20_000; ms += 5) { ask(true).then(() => { answers++; }); await passes(5); }
  await passes(10);
  assert.equal(answers, 4_000);
  assert.ok(it.asked < 60, `it asked ${it.asked} times in 20 seconds`);
});

test("a change waits no longer than what was promised: a moment where few ask, a second where many do", async () => {
  const quiet = world("quiet"), ask = quiet.thread();
  await Promise.all([ask(true), passes(5)]);
  let at = now, done = 0;
  quiet.changes().then(() => { done = now - at; });
  await passes(2_000);
  assert.ok(done > 0 && done <= 65, `it took ${done} ms`);
  // Nobody asked for a while: nothing is promised.
  at = now; done = -1;
  quiet.changes().then(() => { done = now - at; });
  await passes(1);
  assert.equal(done, 0);

  const busy = world("busy"), asks = busy.thread();
  for (let ms = 0; ms < 5_000; ms += 10) { asks(true); await passes(10); }
  at = now; done = 0;
  busy.changes().then(() => { done = now - at; });
  for (let ms = 0; ms < 2_000; ms += 10) { asks(true); await passes(10); }
  assert.ok(done > 300 && done <= 1_110, `it took ${done} ms`);
});

test("while nobody answers, whoever only looks goes on for a while, and whoever changes something waits", async () => {
  // (Nor is it said that nobody is there: nothing comes back.)
  const it = world("silent"), answers = new Answers((a, b) => a > b, (e) => e.message === LOST);
  let there = true;
  const ask = (alone) => answers.get("it", alone, async (known, long) => { await wait(1); if (!there) await new Promise(() => {}); return { value: it.turn, holds: await it.promises.give(long) }; });
  await Promise.all([ask(true), passes(5)]);
  there = false;
  await passes(100);
  let saved = false, shown = [];
  ask(false).then(() => { saved = true; });
  const from = now;
  for (let ms = 0; ms < ALONE_MS - 1_200; ms += 100) { const asked = now; ask(true).then(() => shown.push(now - asked)); await passes(100); }
  assert.equal(saved, false);
  // At first all wait for a second. After that one of them asks again each second, and the others go on.
  const waited = shown.filter((ms) => ms > 0).length;
  assert.ok(shown.length > 170 && waited < 35, `${shown.length} were shown it, ${waited} after a wait`);
  assert.ok(Math.max(...shown) <= 1_000);
  await passes(from + ALONE_MS + 2_000 - now);
  let late = false;
  ask(true).then(() => { late = true; });
  await passes(5_000);
  assert.equal(late, false, "what nobody confirmed for so long is not shown");
});

test("a clock that is set back has nobody go by what was promised for later", async () => {
  const it = world("clock"), ask = it.thread(), told = [];
  for (let ms = 0; ms < 5_000; ms += 10) { ask(true); await passes(10); }
  now -= 3_600_000;
  const asked = it.asked;
  ask(true).then((turn) => told.push(turn));
  await passes(20);
  assert.deepEqual([told, it.asked], [[1], asked + 1]);
  // And no change waits for an hour.
  let done = false;
  it.changes().then(() => { done = true; });
  await passes(2_100);
  assert.equal(done, true);
});
