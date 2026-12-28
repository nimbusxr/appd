// Whoever has a screen open hears of what changes on it, after a quiet hour too: node --test framework/host/watch.test.mjs
//
// The object that has the open connections (src/watch.ts) leaves memory when nothing happened for ten seconds, and is made anew when
// something does. What is kept with each connection is all it knows then. Here people open screens, look at them, change things and do
// nothing for a while, in random order and with a clock of their own, and reads take their time. SEEDS=2000 for more of it.
import assert from "node:assert/strict";
import { afterEach, beforeEach, test } from "node:test";
import { deserialize, serialize } from "node:v8";
import { dice, load } from "./test-object.mjs";

const { Watch } = await load("watch.ts");
const real = { now: Date.now, setTimeout: globalThis.setTimeout }, SLEEPS_MS = 10_000, ROOM = 16_384;
let now, over, timers, order, object, asked, waits, sockets, generation, published, things, slept, opened = 0;
beforeEach(({ signal }) => {
  now = 1_800_000_000_000; over = signal; timers = new Map(); order = 0; object = null; asked = 0; waits = 0; sockets = new Set(); generation = 1; published = 0; things = new Map(); slept = 0;
  Date.now = () => now;
  globalThis.setTimeout = (what, ms = 0) => { timers.set(++order, { at: now + Math.max(0, ms), what }); return order; };
});
afterEach(() => { Date.now = real.now; globalThis.setTimeout = real.setTimeout; });
const idle = () => new Promise((on) => setImmediate(on));

/** Whoever asks the object something wakes it. */
function it() {
  asked = now;
  return object ??= new Watch({
    getWebSockets: () => [...sockets], acceptWebSocket: (socket) => { sockets.add(socket); },
    waitUntil: (work) => { waits++; void work.finally(() => { waits--; asked = now; }); },
  }, {});
}
/** Lets time go by, from one thing that waits to the next; and the object sleeps when workerd would let it. (For a test that is cancelled none goes by.) */
async function passes(ms) {
  for (const until = now + ms, mine = over; ; ) {
    await idle();
    mine.throwIfAborted();
    const next = [...timers].reduce((a, b) => (a && (a[1].at < b[1].at || (a[1].at === b[1].at && a[0] < b[0])) ? a : b), null), sleeps = object && !waits ? asked + SLEEPS_MS : Infinity;
    if (Math.min(next?.[1].at ?? Infinity, sleeps) > until) { now = until; return; }
    if (sleeps < (next?.[1].at ?? Infinity)) { now = Math.max(now, sleeps); object = null; slept++; continue; }
    now = Math.max(now, next[1].at);
    timers.delete(next[0]);
    next[1].what();
  }
}
const after = (ms) => new Promise((on) => setTimeout(on, ms));

/** `changed`: how often in all. */
const thing = (key) => things.get(key) ?? things.set(key, { life: "a", writes: 0, changed: 0 }).get(key);
/** Something is written, and the object is told a moment later. */
function write(key, told = 50) {
  const one = thing(key), wrote = [one.life, ++one.writes];
  one.changed++;
  void after(told).then(() => it().changed([[key, wrote]]));
}
/** Somebody opens a page: it reads again whatever it hears is not as it was. */
async function opens(roll, slow = false) {
  const id = `0.page-${++opened}`, page = { id, reads: 0, last: 0, shows: new Map(), heard: 0 };
  const read = async (name, keys, takes = roll() * (slow && roll() < 0.2 ? 18_000 : 200)) => {
    // (Whoever answers may go by the composition before for twenty seconds: src/promised.ts.)
    const n = ++page.last, made = now - published < 20_000 && roll() < 0.3 ? generation - 1 : generation, seen = new Map(), shown = new Map();
    page.reads++;
    page.shows.set(name, { ...page.shows.get(name), keys, n });
    // Each thing is looked at at some moment meanwhile.
    await Promise.all(keys.map(async (key) => { await after(roll() * takes); const { life, writes, changed } = thing(key); seen.set(key, [life, writes]); shown.set(key, changed); }));
    if (page.shows.get(name).n === n) page.shows.set(name, { keys, n, shown, made });
    if (page.socket.open) it().noted(`${id}/${name};n=${n}`, [...seen], made);
  };
  page.look = read;
  const socket = page.socket = {
    open: true, kept: null, close: () => { socket.answered = true; },
    serializeAttachment: (what) => { const bytes = serialize(what); if (bytes.length > ROOM) throw new Error(`${bytes.length} bytes are too many`); socket.kept = bytes; },
    deserializeAttachment: () => deserialize(socket.kept),
    send: (text) => {
      const { changed, generation: to } = JSON.parse(text);
      page.heard += changed || to ? 1 : 0;
      for (const [name, { keys }] of page.shows) if (to || changed?.includes(name)) void read(name, keys);
    },
  };
  page.closes = () => { socket.open = false; sockets.delete(socket); it().webSocketClose(socket); assert.ok(socket.answered); };
  globalThis.WebSocketPair = class { 0 = {}; 1 = socket; };
  globalThis.Response = class { constructor(body, how) { Object.assign(this, how); } };
  await it().fetch({ headers: new Map([["upgrade", "websocket"], ["x-appd-new-watch", id]]) });
  return page;
}
/** Does everybody see what there is? */
function current(pages) {
  for (const { socket, shows } of pages) if (socket.open) for (const [name, { keys, shown, made }] of shows) {
    assert.equal(made, generation, `${name} is of an older composition`);
    for (const key of keys) assert.equal(shown.get(key), thing(key).changed, `${name} shows ${key} as it was`);
  }
}

test("an open page hears of a change after a quiet hour, and of nothing else", async () => {
  const [page, other] = [await opens(dice(1)), await opens(dice(2))];
  await Promise.all([page.look("home", ["lift"]), other.look("home", ["door"]), passes(1_000)]);
  await passes(3_600_000);
  assert.equal(object, null);
  write("lift");
  await passes(1_000);
  assert.deepEqual([page.reads, other.reads], [2, 1]);
  current([page, other]);
  // It has seen this one: told again after another hour, it reads nothing.
  await passes(3_600_000);
  it().changed([["lift", ["a", 1]]]);
  await passes(1_000);
  assert.equal(page.reads, 2);
});

test("a read that took long hears of what it has not seen, though nothing else happened meanwhile", async () => {
  const page = await opens(dice(4));
  await passes(60_000);
  write("lift");
  await passes(19_000);
  it().noted(`${page.id}/home;n=1`, [["lift", ["a", 0]]], 1);
  assert.equal(page.heard, 1);
  await passes(60_000);
  it().published(++generation);
  assert.equal(page.heard, 2);
  // Whoever answered this one went by the composition before for twenty seconds, and then took nineteen to read.
  await passes(39_000);
  it().noted(`${page.id}/home;n=2`, [["lift", ["a", 1]]], 1);
  await passes(2_000);
  assert.equal(page.heard, 3);
});

test("somebody who shows more than can be kept with their connection reads again whatever is written, and misses nothing", async () => {
  const page = await opens(dice(3)), many = Array.from({ length: 2_000 }, (_, i) => `library/main/Loan/${i}`);
  await Promise.all([page.look("all", many), passes(1_000)]);
  write("elsewhere");
  await passes(1_000);
  assert.equal(page.reads, 1);
  await passes(60_000);
  write(many[1_234]);
  await passes(1_000);
  assert.equal(page.reads, 2);
  current([page]);
});

test("whatever people do and for however long they do nothing, everybody sees in the end what there is", async () => {
  const seeds = Number(process.env.SEEDS ?? 150);
  let all = 0;
  for (let seed = 1; seed <= seeds; seed++) {
    const roll = dice(seed), pick = (n) => Math.floor(roll() * n), pages = [];
    [object, asked, waits, generation, published] = [null, 0, 0, 1, 0]; timers.clear(); sockets.clear(); things.clear();
    const some = () => Array.from({ length: 1 + pick(4) }, () => `thing ${pick(8)}`);
    for (let step = 0; step < 60; step++) {
      const page = pages[pick(pages.length)];
      if (!page || roll() < 0.1) pages.push(await opens(roll, true));
      else if (roll() < 0.35) void page.look(["home", "list", "one"][pick(3)], some());
      else if (roll() < 0.5) write(`thing ${pick(8)}`, roll() * 100);
      else if (roll() < 0.1) page.closes();
      // Another process has it from here on: what was written there before is not counted.
      else if (roll() < 0.1) Object.assign(thing(`thing ${pick(8)}`), { life: `${seed}.${step}`, writes: 0 });
      else if (roll() < 0.1) { published = now; it().published(++generation); }
      await passes([0, 30, 500, 9_000, 31_000, 70_000][pick(6)]);
    }
    all += slept; slept = 0;
    await passes(60_000);
    try { current(pages); } catch (e) { e.message = `seed ${seed}: ${e.message}`; throw e; }
    // And of whoever has gone nothing is left.
    for (const { socket, closes } of pages) if (socket.open) closes();
    assert.deepEqual([it().watchers.size, it().shown.size, it().unsure.size], [0, 0, 0]);
  }
  assert.ok(all > 10 * seeds, `it slept only ${all} times`);
});

/** All eight parts of one application, each an object of its own; and somebody (`whose`) who wants an answer that goes on. */
function application(room) {
  const parts = [], it = { asked: 0 }, env = { WATCH: { idFromName: (name) => Number(name.split("#")[1]), get: (n) => ({ following: async () => { it.asked++; return parts[n].following(); } }) } };
  const made = (n, all) => new Watch({ id: { name: `library#${n}` }, getWebSockets: () => [...all], acceptWebSocket: (socket) => { all.add(socket); }, waitUntil: () => {} }, env);
  const held = Array.from({ length: 8 }, () => new Set());
  held.forEach((all, n) => parts.push(made(n, all)));
  let n = 0;
  globalThis.Response = class { constructor(body, how) { Object.assign(this, how, { body }); } };
  return Object.assign(it, {
    sleeps: (part) => { parts[part] = made(part, held[part]); },
    async follows(part, whose) {
      const socket = { serializeAttachment: (what) => { socket.kept = serialize(what); }, deserializeAttachment: () => deserialize(socket.kept), send: () => {}, close: () => {} };
      globalThis.WebSocketPair = class { 0 = {}; 1 = socket; };
      const said = await parts[part].fetch({ headers: new Map([["upgrade", "websocket"], ["x-appd-new-watch", `${part}.${++n}`], ["x-appd-follower", JSON.stringify({ whose, room })]]) });
      return Object.assign(said, { leaves: () => { held[part].delete(socket); parts[part].webSocketClose(socket); } });
    },
  });
}

test("somebody may have so many answers open, also after a quiet hour, and one more when one is over", async () => {
  const { follows, sleeps } = application({ each: 2, all: 4_000 }), first = await follows(3, "maya");
  assert.deepEqual([first.status, (await follows(3, "maya")).status], [101, 101]);
  sleeps(3);
  const no = await follows(3, "maya");
  assert.deepEqual([no.status, no.headers["retry-after"], JSON.parse(no.body).error.code], [429, "15", "TOO_MANY"]);
  // Somebody else in the same part, and whoever nothing is known of, are not kept from it.
  for (const whose of ["noah", null, null, null]) assert.equal((await follows(3, whose)).status, 101);
  first.leaves();
  assert.deepEqual([(await follows(3, "maya")).status, (await follows(3, "maya")).status], [101, 429]);
});

test("there are so many in all, wherever they are, and a part asks the others only once it has its share", async () => {
  const it = application({ each: 100, all: 80 }), open = [];
  for (let part = 0; part < 8; part++) for (let n = 0; n < 9; n++) open.push(await it.follows(part, `${part}`));
  assert.equal(it.asked, 0);
  // One has most of what is left. It is told that there is no more, and goes by that for a moment.
  for (let n = 0; n < 8; n++) assert.equal((await it.follows(0, "0")).status, 101, `${n}`);
  assert.equal(it.asked, 7 * 7);
  for (let n = 0; n < 5; n++) assert.equal((await it.follows(0, "0")).status, 429);
  assert.equal(it.asked, 7 * 7);
  open.at(-1).leaves();
  now += 1_000;
  assert.equal((await it.follows(0, "0")).status, 101);
});

test("two who come at once do not both have the last place", async () => {
  const { follows } = application({ each: 100, all: 1 });
  assert.deepEqual((await Promise.all(["maya", "maya", "maya"].map((whose) => follows(5, whose)))).map(({ status }) => status).sort(), [101, 429, 429]);
});
