// A record goes when its time is over, whole, and never before: node --test framework/host/entity.test.mjs
//
// These are the host of a record (src/entity.ts) and the class its component runs in (src/shim.js.txt) as they are, with
// something in the place of the component's code, a clock that goes as fast as it is told to, and a process that may end at any
// moment, also while a record is being put away (docs/adrs/0105).
import assert from "node:assert/strict";
import { afterEach, beforeEach, test } from "node:test";
import { clock, dice, load, machine, side } from "./test-object.mjs";

const SECOND = 1_000, MINUTE = 60 * SECOND, HOUR = 60 * MINUTE, DAY = 24 * HOUR;

/** What this record's component does: it has its notes under their names, each with how often it was written. */
const DOES = {
  look: (ask) => ask({ op: "state.list" }),
  version: async (ask) => (await ask({ op: "info" })).artifact,
  door: async (ask) => (await ask({ op: "info" })).config.door,
  async add(ask, name) { const had = await ask({ op: "state.get", key: name }); await ask({ op: "state.put", key: name, value: (had ?? 0) + 1 }); return `added ${name}`; },
  /** It has begun, and goes on once `rested` is. */
  async rests(ask, name) { await ask({ op: "state.get", key: name }); begun(); await rested; return DOES.add(ask, name); },
  async drop(ask, name) { return `dropped ${await ask({ op: "state.delete", key: name })}`; },
  async clear(ask) { const all = await ask({ op: "state.list" }); for (const { key } of all) await ask({ op: "state.delete", key }); return `cleared ${all.length}`; },
  async fail(ask, name) { await DOES.add(ask, name); throw new Error(`added ${name}, and then failed`); },
};
const { Entity } = await side(class {
  memory = { buffer: { byteLength: 0 } };
  limits = { taken: () => 0 };
  async invoke(request, host) {
    const { method, args } = JSON.parse(request);
    const asks = async (what) => { const { ok, error } = JSON.parse(await host(what, JSON.stringify(what))); if (error) throw new Error(error.message); return ok; };
    // (Who it is an SDK asks once, and has it in its memory for as long as this instance lives.)
    const ask = async (what) => (what.op === "info" ? (this.info ??= await asks(what)) : asks(what));
    try { return { ok: await DOES[method](ask, ...args) }; } catch (e) { return { error: { message: e.message } }; }
  }
});
const { EntityHost, Remains, away } = await load(["entity.ts", "again.ts"]);

const says = console.warn;
let time, applications = 0, begun, rested;
beforeEach(() => { time = clock(); console.warn = () => {}; });
afterEach(() => { time.stop(); console.warn = says; });

/** A record of a component that says of its kind what `says` does (`keep`, in seconds, or `merge`). */
function record(says = {}, roll = dice(1)) {
  const app = `library${++applications}`, at = { seq: 0, unreachable: false };
  const compose = (loan, config = null) => {
    const key = `main/loans#${++at.seq}`, episode = { key, entry: "main/loans", scope: "main", name: "loans", family: "main/loans", arm: "main/loans", seq: at.seq, state: "active",
      artifact: { name: "loans", version: `1.${at.seq}.0`, digest: `d${at.seq}` }, config, view: {}, provides: {}, entities: loan ? { loan: { schema: 1, reads: [], ...loan } } : {}, limits: { steps: 1, memory: 1 } };
    at.published = { episodes: { [key]: episode }, routes: {}, tables: {}, splits: {}, generation: at.seq, grace: {} };
    if (loan) at.by = { app, episode, kind: "loan", live: true, merge: loan.merge ?? null };
  };
  compose(says);
  const only = (get) => ({ idFromName: (name) => name, get });
  const env = {
    LOADER: { get: () => ({ getEntrypoint: () => ({ there: async () => {} }), getDurableObjectClass: (_, { props }) => ({ of: Entity, props }) }) },
    SUPERVISOR: only(() => ({ snapshot: async () => { if (at.unreachable) throw new Error("moving: nobody decides just now"); return { published: at.published, holds: 0, unlike: [] }; } })),
    WATCH: only(() => ({ changed: async () => {} })),
    REGISTRY: only(() => ({ several: async (all) => all.map(() => `door ${at.secret}`) })),
  };
  const it = machine((ctx) => new EntityHost({ ...ctx, exports: { ComponentContext: () => ({}), Remains: { of: Remains, props: {} } } }, env), roll);
  let runs = 0;
  const asks = (host, method, args, change) => host.invoke(at.by, "42", method, args, change === null ? null : { subject: null, replay: `once:${change}#1.${++runs}` });
  return Object.assign(it, {
    compose, at,
    /** One request asks one thing of it. `change`: the id of one that is run until it is done. */
    asks: (method, args = [], change = null, after = null) => it.answers((host) => asks(host, method, args, change), after),
    /** The secret that it is given is this from now on, and whoever asks knows so if they were `told`. */
    secret(n, told = n) { at.secret = n; at.by = { ...at.by, episode: { ...at.by.episode, renewed: told } }; },
    /** Several ask at once, in this order. */
    all: (them, after) => it.answers((host) => Promise.all(them.map((one) => asks(host, ...one).catch((e) => e.message))), after),
    /** Time goes by. `ends`: after how many turns the process ends while it is being woken, each time it is. */
    async passes(ms, ends = () => null) {
      for (const until = time.now + ms; ; ) {
        const due = it.alarm ?? Infinity;
        if (due > until) { time.now = until; return; }
        time.now = Math.max(time.now, due);
        const said = await it.rings(ends());
        if (said?.error) throw said.error;
      }
    },
  });
}
const value = async (asked) => { const said = await asked; if (said.error) throw said.error; return said.value; };
const notes = async (it) => Object.fromEntries((await value(it.asks("look"))).map(({ key, value }) => [key, value]));

test("nothing is stored for somebody who only looks at a record", async () => {
  const it = record({ keep: 60 });
  assert.deepEqual(await notes(it), {});
  it.compose({ keep: 60 });
  assert.deepEqual(await notes(it), {});
  assert.equal(await value(it.answers((host) => host.copy(it.at.by, "42", null))), null);
  assert.deepEqual(it.left(), {});
});

test("the version that runs answers for a record, though its object slept since another did", async () => {
  for (const stored of [false, true]) {
    const it = record(), version = () => value(it.asks("version"));
    if (stored) await value(it.asks("add", ["a"]));
    assert.equal(await version(), "loans@1.1.0");
    it.sleeps();
    it.compose({});
    assert.equal(await version(), "loans@1.2.0", stored ? "something is stored in it" : "it was only looked at");
  }
});

for (const [when, happens] of [
  // It is not there after three seconds (nothing is ever loaded here), and for whoever comes next it is loaded under another name.
  ["while the component is loaded once more", () => { time.now += 4 * SECOND; }],
  ["when the component may take more from now on", (it) => { it.at.by = { ...it.at.by, episode: { ...it.at.by.episode, limits: { steps: 5_000, memory: 1 } } }; }],
]) test(`whoever is in the middle of something ${when} asks again, and it is done once`, async () => {
  const it = record(), begins = new Promise((on) => { begun = on; });
  let goesOn;
  rested = new Promise((on) => { goesOn = on; });
  const slow = it.asks("rests", ["a"], "one");
  await begins;
  happens(it);
  assert.equal(await value(it.asks("add", ["b"], "two")), "added b");
  const { error } = await slow;
  assert.ok(away(error), `they are told: ${error?.message}`);
  goesOn();
  assert.equal(await value(it.asks("rests", ["a"], "one")), "added a");
  assert.deepEqual(await notes(it), { a: 1, b: 1 });
});

test("a secret that it is given is another from its next request on, and whoever is in the middle of something ends it as they began", async () => {
  const it = record(), begins = new Promise((on) => { begun = on; }), door = () => value(it.asks("door"));
  it.compose({}, { door: { $secret: "door" } });
  it.secret(1);
  assert.equal(await door(), "door 1");
  let goesOn;
  rested = new Promise((on) => { goesOn = on; });
  const slow = value(it.asks("rests", ["a"], "one"));
  await begins;
  it.secret(2);
  let there = false;
  const next = door().then((is) => { there = true; return is; });
  for (let n = 0; n < 50; n++) await new Promise((on) => setImmediate(on));
  assert.equal(there, false, "it waits for whoever is in the middle of something");
  goesOn();
  assert.deepEqual([await slow, await next, await notes(it)], ["added a", "door 2", { a: 1 }]);
});

test("whoever knows of a changed secret is answered by a component that has it, however many do not know yet", async () => {
  let old = 0;
  for (let seed = 1; seed <= 200; seed++) {
    const roll = dice(seed), it = record({}, roll), added = {};
    it.compose({}, { door: { $secret: "door" } });
    for (let n = 1, step = 0; step < 40; step++) {
      const way = roll();
      if (way < 0.2) n++;
      else if (way < 0.25) it.sleeps();
      else if (way < 0.3) it.ends();
      // Whoever asks was told of the last change, or of an earlier one.
      const told = roll() < 0.6 ? n : 1 + Math.floor(roll() * n), one = `n${step % 5}`;
      it.secret(n, told);
      const [door, said] = await value(it.all([["door", [], null], ["add", [one], `${seed}.${step}`]]));
      const is = Number(door.split(" ")[1]);
      assert.ok(is >= told && is <= n, `seed ${seed}: ${door} for whoever was told of ${told} of ${n}`);
      if (is < n) old++;
      assert.equal(said, `added ${one}`);
      added[one] = (added[one] ?? 0) + 1;
    }
    assert.deepEqual(await notes(it), added, `seed ${seed}`);
  }
  assert.ok(old > 0);
});

test("a record is in the form it was stored in until a version stores something, however many look at it", async () => {
  const it = record(), form = async () => (await value(it.answers(async (host) => host.owner()))).schema;
  await value(it.asks("add", ["a"]));
  // The next version stores another, and can read this one.
  it.compose({ schema: 2, reads: [1] });
  assert.deepEqual([await notes(it), await form()], [{ a: 1 }, 1]);
  it.compose({ schema: 1 });
  assert.deepEqual(await notes(it), { a: 1 });
  it.compose({ schema: 2, reads: [1] });
  await value(it.asks("add", ["b"]));
  assert.equal(await form(), 2);
  it.compose({ schema: 1 });
  await assert.rejects(notes(it), /stored at schema 2, which loans@1.5.0 \(schema 1\) does not declare it can read/);
  // One in which nothing is stored is in none.
  const none = record({ schema: 2 });
  assert.deepEqual(await notes(none), {});
  none.compose({ schema: 1 });
  assert.deepEqual(await notes(none), {});
});

test("what a node brings stays with it while nobody can read the form it is in, and the record is in that form once it was merged", async () => {
  const merge = { "*": "last" }, form = async (one) => (await value(one.answers(async (host) => host.owner()))).schema;
  const copied = (one, theirs) => value(one.answers((host) => host.copy(one.at.by, "42", theirs)));
  const away = record({ merge, schema: 2, reads: [1] });
  await value(away.asks("add", ["b"], "one"));
  const { schema, doc: wrote } = await copied(away, null), doc = JSON.parse(JSON.stringify(wrote).replaceAll('"origin"', '"a node"'));
  assert.equal(schema, 2);
  // Here the version from before runs again, by force.
  const it = record({ merge });
  await value(it.asks("add", ["a"], "two"));
  await assert.rejects(copied(it, { schema, doc }), /a node has loan\/42 at schema 2, which loans@1.1.0 cannot read/);
  assert.deepEqual([await notes(it), await form(it)], [{ a: 1 }, 1]);
  // One that stores the same as that, and can read both.
  it.compose({ merge, reads: [2] });
  assert.equal((await copied(it, { schema, doc })).schema, 2);
  assert.deepEqual([await notes(it), await form(it)], [{ a: 1, b: 1 }, 2]);
});

test("a record goes when everything in it was deleted, with all that was kept beside it", async () => {
  const it = record();
  await value(it.asks("add", ["a"]));
  await it.passes(40 * DAY);
  assert.deepEqual(await notes(it), { a: 1 });
  assert.equal(it.alarm, null, "one that stays for good is not looked after");
  assert.equal(await value(it.asks("clear")), "cleared 1");
  await it.passes(0);
  assert.deepEqual(it.left(), { "": { keys: {}, tables: [], alarm: time.now + 5 * MINUTE } });
  await it.passes(5 * MINUTE);
  assert.deepEqual(it.left(), {});
});

test("what a change was told stays for as long as it can be gone on with", async () => {
  const it = record();
  assert.equal(await value(it.asks("add", ["a"], "one")), "added a");
  assert.equal(await value(it.asks("clear", [], "two")), "cleared 1");
  await it.passes(24 * HOUR);
  // Were nothing known of it any more, it would be done a second time, to a record that begins with it.
  assert.equal(await value(it.asks("add", ["a"], "one")), "added a");
  assert.deepEqual(await notes(it), {});
  await it.passes(3 * HOUR);
  assert.deepEqual(it.left(), {});
});

test("whoever runs a change again is told what the run before was told, whatever is in the change's name", async () => {
  // What is undone of a change is a change as well, and its name ends in ".<n>"; so may a scope's name have a dot in it.
  for (const change of ["one", "one~0~9bc4c0829d0817f8.0", "one~0~9bc4c0829d0817f8.1"]) {
    const it = record();
    assert.equal(await value(it.asks("add", ["a"], "another")), "added a");
    for (let run = 0; run < 3; run++) assert.equal(await value(it.asks("clear", [], change)), "cleared 1", `run ${run} of ${change}`);
  }
  // Two that are the same but for that are two.
  const it = record();
  for (const n of [0, 1, 0, 1]) await value(it.asks("add", ["a"], `one~0~9bc4c0829d0817f8.${n}`));
  assert.deepEqual(await notes(it), { a: 2 });
});

test("nor is anything left, after a day, of a change that only looked at a record that is not there", async () => {
  const it = record();
  assert.deepEqual(await value(it.asks("look", [], "one")), []);
  assert.deepEqual(it.left()[""].keys.named, { app: it.at.by.app, scope: "main", kind: "loan", id: "42" });
  await it.passes(27 * HOUR);
  assert.deepEqual(it.left(), {});
});

test("a record whose kind has an end goes that long after it last changed, and no look puts that off", async () => {
  const it = record({ keep: 30 * DAY / SECOND });
  await value(it.asks("add", ["a"], "one"));
  await it.passes(20 * DAY);
  await value(it.asks("add", ["b"], "two"));
  await it.passes(29 * DAY);
  assert.deepEqual(await notes(it), { a: 1, b: 1 });
  await it.passes(DAY + HOUR);
  assert.deepEqual(await notes(it), {});
  await it.passes(5 * MINUTE);
  assert.deepEqual(it.left(), {});
  // It may be used again, and ends again: also where that was before the last of it was gone.
  await value(it.asks("add", ["c"]));
  await it.passes(31 * DAY);
  await value(it.asks("add", ["d"]));
  assert.deepEqual(await notes(it), { d: 1 });
  await it.passes(29 * DAY);
  assert.deepEqual(await notes(it), { d: 1 });
  await it.passes(2 * DAY);
  assert.deepEqual(it.left(), {});
});

test("how long a record stays is what is said when its time comes", async () => {
  const it = record({ keep: 10 * DAY / SECOND });
  await value(it.asks("add", ["a"]));
  it.compose({ keep: 60 * DAY / SECOND });
  await it.passes(59 * DAY);
  assert.deepEqual(await notes(it), { a: 1 });
  // Nobody implements its kind for a while: nobody can say.
  it.compose(null);
  await it.passes(20 * DAY);
  it.compose({});
  assert.deepEqual(await notes(it), { a: 1 });
  await it.passes(400 * DAY);
  assert.deepEqual([await notes(it), it.alarm], [{ a: 1 }, null], "it has no end any more");
  // One that was written before its kind had an end, and changes: its time begins then.
  it.compose({ keep: 10 * DAY / SECOND });
  await value(it.asks("add", ["b"]));
  await it.passes(9 * DAY);
  assert.deepEqual(await notes(it), { a: 1, b: 1 });
  await it.passes(2 * DAY);
  assert.deepEqual(it.left(), {});
});

test("one that is settled by merge stays: a copy that comes back is told what was deleted", async () => {
  const it = record({ merge: { a: "last" }, copy: true });
  await value(it.asks("add", ["a"], "one"));
  await value(it.answers((host) => host.copy(it.at.by, "42", null)));
  await value(it.asks("clear", [], "two"));
  await it.passes(40 * DAY);
  const { state, doc } = await value(it.answers((host) => host.copy(it.at.by, "42", null)));
  assert.deepEqual(state, []);
  assert.match(JSON.stringify(doc), /"a"/);
});

test("whoever decides it cannot be reached: it is seen to later", async () => {
  const it = record({ keep: 60 });
  await value(it.asks("add", ["a"]));
  it.at.unreachable = true;
  await it.passes(HOUR);
  assert.deepEqual(await notes(it), { a: 1 });
  it.at.unreachable = false;
  await it.passes(HOUR);
  assert.deepEqual(it.left(), {});
});

/** What people do to a record for months, with its process ending now and then, in whatever it is doing. After each step what is
 *  there is compared with what should be. */
async function history(seed) {
  const roll = dice(seed), any = (of) => of[Math.floor(roll() * of.length)], KEEPS = [undefined, 5, 90, 3 * HOUR / SECOND, 30 * DAY / SECOND];
  let keep = any(KEEPS), n = 0;
  const it = record({ keep }, roll), steps = [], done = [];
  /** What is in it, since when, and the longest it is to stay by all that was said since. None: for a while it had no end.
   *  `until`: when the last change may be taken to have been. `begun`: until when something may be kept for one that was
   *  begun, and came to nothing with the process. */
  let has = new Map(), changed = null, kept = null, said = null, until = 0, begun = 0;
  const ends = () => (roll() < 0.15 ? Math.floor(roll() * 25) : null), noted = (k) => Math.min(HOUR, k * SECOND / 10);
  const says = (what) => { steps.push(`${new Date(time.now).toISOString()} ${what}`); };
  /** Nothing is left: but for whose it was, where something was begun that nobody runs again, and the process ended just before
   *  that was stored. There was nothing in it then, and that does not even say which it is. */
  const nothing = (why) => {
    const left = it.left();
    if (begun && left[""] && !left.state && left[""].alarm === null && Object.keys(left[""].keys).join() === "owner") return;
    assert.deepEqual(left, {}, why);
  };
  /** What an operation comes to, one after the other. */
  const does = (method, [name]) => {
    if (method === "add" || method === "fail") has.set(name, (has.get(name) ?? 0) + 1);
    if (method === "drop") has.delete(name);
    if (method === "clear") has.clear();
  };
  const changes = () => { changed = time.now; kept = keep; until = Math.max(until, changed + (keep ? noted(keep) : 0)); };
  const one = () => { const method = any(["add", "add", "add", "drop", "clear", "fail", "look"]); return [method, method === "look" || method === "clear" ? [] : [`n${any([1, 2, 3])}`]]; };
  const same = async (why) => {
    const there = await notes(it), should = Object.fromEntries([...has].sort());
    assert.deepEqual(there, should, why);
    assert.equal(await value(it.asks("version")), `loans@1.${it.at.seq}.0`, why);
  };
  try {
    for (let step = 0; step < 40; step++) {
      const what = roll();
      if (what < 0.12) {
        const them = Array.from({ length: any([2, 3, 5]) }, () => [...one(), `c${++n}`]);
        let answer = await it.all(them, ends());
        if (!answer) begun = Math.max(begun, time.now + (keep ? keep * SECOND + noted(keep) : 0));
        for (says(them.map((one) => one.join(" ")).join(", ")); !answer; answer = await it.all(them, ends())) says("  the process ended: again");
        for (const [method, args] of them) does(method, args);
        changes();
        said = time.now;
      } else if (what < 0.5) {
        const [method, args] = one(), change = roll() < 0.7 ? `c${++n}` : null, before = new Map(has);
        does(method, args);
        let answer = await it.asks(method, args, change, ends());
        says(`${change ?? "somebody"} ${method} ${args} -> ${JSON.stringify(answer?.value ?? answer?.error?.message ?? "the process ended")}`);
        if (!answer) begun = Math.max(begun, time.now + (keep ? keep * SECOND + noted(keep) : 0));
        // A change is run again until somebody hears what came of it. Nobody comes back for anything else: it was done, or not.
        while (!answer && change) { answer = await it.asks(method, args, change, ends()); says(`  again -> ${JSON.stringify(answer?.value ?? answer?.error?.message ?? "the process ended")}`); }
        if (!answer) {
          const there = JSON.stringify(await notes(it)), was = [before, has].find((one) => JSON.stringify(Object.fromEntries([...one].sort())) === there);
          assert.ok(was, `done, or not: ${there}`);
          if (was === before) { has = before; continue; }
        }
        if (JSON.stringify([...before].sort()) !== JSON.stringify([...has].sort())) changes();
        if (change) { said = time.now; done.push({ method, args, change, at: time.now, answer }); }
      } else if (what < 0.6 && done.length) {
        const one = any(done);
        if (time.now - one.at > 24 * HOUR) continue;
        const { value, error } = (await it.asks(one.method, one.args, one.change, ends())) ?? {};
        says(`${one.change} once more`);
        if (value !== undefined || error) assert.deepEqual([value, error?.message], [one.answer.value, one.answer.error?.message]);
      } else if (what < 0.68) {
        keep = any(KEEPS);
        if (roll() < 0.5) { it.sleeps(); says("its object slept"); }
        it.compose({ keep });
        kept = kept && keep && Math.max(kept, keep);
        says(`its kind stays for ${keep}`);
      } else if (what < 0.73) {
        it.ends();
        says("the process ended");
      } else {
        const ms = any([SECOND, 4 * SECOND, 30 * SECOND, 2 * MINUTE, 20 * MINUTE, 5 * HOUR, 25 * HOUR, 5 * DAY, 32 * DAY]);
        await it.passes(ms, ends);
        says(`${ms / SECOND} seconds went by`);
        if (has.size && keep && time.now >= changed + keep * SECOND) {
          // From then on it may go, and a while later it must have.
          if ((kept && time.now >= until + kept * SECOND) || !Object.keys(await notes(it)).length) has = new Map();
        }
      }
      await same(`after step ${step}`);
      // Of an empty one nothing is left a day after the last that was said there, and what comes after that.
      if (!has.size && what >= 0.73 && time.now > Math.max(until + (kept ?? 0) * SECOND, said ?? 0, begun) + 26 * HOUR + 10 * MINUTE) nothing("all of it is gone");
    }
    await it.passes(70 * DAY, ends);
    // (One that did not change since its kind has an end stays, but where a change looked at it.)
    if (has.size && keep && (kept || !Object.keys(await notes(it)).length)) has = new Map();
    await same("at the end");
    if (!has.size) nothing("at the end all of it is gone");
  } catch (e) { throw new Error(`seed ${seed}: ${steps.join("\n")}\n${e.message}`); }
}
const SEEDS = Number(process.env.SEEDS ?? 300), FIRST = Number(process.env.FIRST ?? 0);
test(`${SEEDS} histories of a record: gone in time and whole, never before, and each change made once`, async () => {
  for (let seed = FIRST; seed < FIRST + SEEDS; seed++) await history(seed);
});
