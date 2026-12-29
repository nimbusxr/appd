// A change is made once, however often it is sent and however late: node --test framework/host/changes.test.mjs
//
// This is the list of changes as the host has it (src/changes.ts), with a clock that goes as fast as it is told to. For a day
// it has all of each change. After that it has a few bytes, for a month, and nobody who asks is to notice but that the answer has
// become short (docs/adrs/0104).
import assert from "node:assert/strict";
import { afterEach, beforeEach, test } from "node:test";
import { clock, dice, load, machine, stored } from "./test-object.mjs";

const { Changes } = await load("changes.ts");
const MINUTE = 60_000, HOUR = 60 * MINUTE, DAY = 24 * HOUR;
let time, kept, it, finished, undoes;
/** Another process has it from here on, with what was stored. The application's clock cannot be reached (clock.test.mjs has one that can). */
const env = { CLOCK: { idFromName: () => {}, get: () => ({ goesRound: async () => { throw new Error("nobody answers"); } }) } };
const again = async () => { let first; it = new Changes({ storage: kept.storage, waitUntil: () => {}, blockConcurrencyWhile: (does) => (first = does()), exports: { Finisher: () => ({ finish: async (...what) => { finished.push(what); }, undo: async (u) => undoes(u) }) } }, env); await first; };
const passes = (ms) => time.passes(ms, kept, () => it);
beforeEach(async () => { time = clock(); kept = stored(); finished = []; undoes = (u) => it.undone(u.id); await again(); });
afterEach(() => time.stop());

const said = (n = 1) => ({ status: 201, answer: JSON.stringify({ loan: n, book: "Middlemarch" }), headers: { "content-type": "application/json", "x-served-by": "loans@1.0.0" } });
const sent = { app: "library", method: "POST", url: "http://here/library/main/loans", scope: "main", path: "/loans", headers: [], body: "{}", generation: 1 };
/** Send a change, and make it if that is what it comes to. */
async function make(id, print = "p", answer = said()) {
  const begun = it.begin(id, print, sent);
  if (begun.state === "run") await it.ended(begun.run, answer);
  return begun;
}
const count = (table) => kept.db.prepare(`SELECT COUNT(*) AS n FROM ${table}`).get().n;

test("a change that is sent again after a minute, a day and a month was made once", async () => {
  assert.equal((await make("once:a")).state, "run");
  for (const ms of [MINUTE, 23 * HOUR]) {
    await passes(ms);
    // For a day whoever asks again is told what the first was told.
    assert.deepEqual(await make("once:a"), { state: "done", ...said() });
  }
  for (const days of [2, 20, 6]) {
    await passes(days * DAY);
    await again();
    assert.deepEqual(await make("once:a"), { state: "done", status: 201, answer: '{"done":true}\n', headers: { "content-type": "application/json" } });
    // The same key for something else is no more that change than it was before.
    assert.equal((await make("once:a", "q")).state, "other");
  }
  assert.deepEqual([count("changes"), count("past"), kept.keys.has("inputs:once:a")], [0, 1, false]);
});

test("what was refused stays refused, and what was half done is a person's to look at", async () => {
  await make("once:no", "p", { ...said(), status: 409 });
  it.begin("once:half", "p");
  await passes(3 * DAY);
  const no = await make("once:no");
  assert.deepEqual([no.state, no.status, JSON.parse(no.answer).error.code], ["done", 409, "REFUSED"]);
  assert.equal((await make("once:half")).state, "lost");
});

test("what came to nothing may be tried again, and no run of it is named as one that was", async () => {
  // Whatever it changed remembers its runs by their names: one that has been would be taken for done.
  const runs = new Set();
  for (let i = 0; i < 5; i++) {
    const { state, run } = it.begin("once:b", "p", sent);
    assert.equal(state, "run");
    const attempt = run.split(".")[0];
    assert.ok(!runs.has(attempt), attempt);
    runs.add(attempt);
    assert.equal(it.over(run), "this");
    await passes([HOUR, 2 * DAY, 9 * DAY, MINUTE, DAY][i]);
    if (i % 2) await again();
  }
});

test("whoever runs a change again knows how often what serves it broke down over it", async () => {
  // (The second time nobody was signed in: it is run from the start then as well, and nothing broke.)
  for (const [how, before] of [["again", 0], ["held", 1], ["again", 1], ["again", 2]]) {
    const { run, failed } = it.begin("offline:f", "p");
    assert.equal(failed, before);
    // One that was overtaken says nothing of it any more.
    assert.deepEqual([it.over(run, [], how), it.over(run, [], "again")], ["this", null]);
    await passes(HOUR);
    await again();
  }
});

test("of two runs at a time, whatever one promised to undo is undone if their attempt came to nothing, and only then", async () => {
  // What a run hands over when it ends (`owed` in src/outside.ts): what it did as the first thing has the same id in every run of an attempt.
  const promised = (run) => [{ id: `${run.slice(0, run.lastIndexOf(".")).replace("#", "~")}~0`, app: "library", by: "main/fines", entrypoint: "Fines", method: "giveBack", args: [], who: {}, undoes: "offline:g", base: {} }];
  const owes = () => kept.db.prepare("SELECT id FROM undos").all().map(({ id }) => id);
  const out = (run, undo) => it.over(run, undo), no = (run, undo) => it.ended(run, said409, undo), well = (run, undo) => it.ended(run, said(), undo), stopped = (run, undo) => it.ended(run, null, undo);
  const said409 = { ...said(), status: 409 };
  let n = 0;
  // How the first ended, whether it had got as far as to charge, how the other did, which had, and how many are to be given back.
  for (const [first, charged, other, back] of [
    [out, false, out, 1], [out, false, no, 1], [out, false, well, 1], [out, false, stopped, 1],
    [no, false, out, 1], [no, false, well, 1], [no, false, stopped, 1], [out, true, well, 1], [no, true, no, 1],
    [well, true, well, 0], [well, true, out, 0], [well, true, stopped, 0],
  ]) {
    const id = `offline:g${++n}`, one = it.begin(id, "p").run;
    time.now += 1_100;
    const two = it.begin(id, "p").run;
    assert.equal(two.split(".")[0], one.split(".")[0], "both are one attempt");
    await first(one, charged ? promised(one) : []);
    await other(two, promised(two));
    assert.equal(owes().filter((it) => it.startsWith(`${id}~`)).length, back, `${first.name}, then ${other.name}`);
  }
});

const back = (id, attempt, what) => ({ id: `${id}~${attempt}~${what}.0`, app: "library", by: "main/fines", entrypoint: "Fines", method: "giveBack", args: [what], who: {}, undoes: id, base: {} });
const UNDONE = (id) => kept.db.prepare("SELECT id FROM undos WHERE id > ?").all(`${id}~`).forEach((u) => it.undone(u.id));

test("what a run hands over while another waits to hear which numbers were used is undone with it", async () => {
  let heard;
  it.env = { LEDGER: { idFromName: (name) => name, get: () => ({ took: () => new Promise((on) => { heard = on; }) }) } };
  const promise = { app: "library", at: time.now, seed: "s", numbers: { "main/loans/number": [7] } }, one = it.begin("offline:t", "p", null, null, promise).run;
  time.now += 1_100;
  const two = it.begin("offline:t", "p").run, refused = it.ended(one, { ...said(), status: 409 });
  // The other one had got further.
  await it.ended(two, null, [{ id: "offline:t~0~a.0", app: "library", by: "main/fines", entrypoint: "Fines", method: "giveBack", args: [], who: {}, undoes: "offline:t", base: { at: 0, seed: "s" } }]);
  heard({});
  await refused;
  assert.equal(count("undos"), 1);
});

test("another attempt begins once nobody can be running the last one, and all of it is undone", async () => {
  // The run says itself that it is over, as nearly every one does: nobody waits for anything but the undoing.
  const one = it.begin("offline:h", "p").run;
  it.over(one, [back("offline:h", 0, "a")]);
  assert.equal(it.begin("offline:h", "p").state, "running");
  UNDONE("offline:h");
  assert.equal(it.begin("offline:h", "p").state, "run");
  // One that was last heard of long before is not waited for.
  it.begin("offline:m", "p");
  time.now += 18_000;
  const beside = it.begin("offline:m", "p").run;
  time.now += 18_000;
  it.over(beside, []);
  assert.equal(it.begin("offline:m", "p").state, "run");
  // Of two, one was not heard of since it last asked something outside, 16 s after its attempt was over. That another object has the
  // change meanwhile, which has not heard of it, does not make it dead.
  const first = it.begin("offline:i", "p").run;
  time.now += 1_100;
  it.over(it.begin("offline:i", "p").run, []);
  assert.equal(it.begin("offline:i", "p").state, "running");
  time.now += 16_000;
  it.asks(first);
  time.now += 1_000;
  await again();
  time.now += 17_700;
  assert.equal(it.begin("offline:i", "p").state, "running");
  time.now += 101;
  assert.equal(it.begin("offline:i", "p").state, "run");
});

test("what a run did that is heard of too late is a person's, but for what was undone already", async () => {
  const first = it.begin("offline:j", "p").run;
  time.now += 1_100;
  it.over(it.begin("offline:j", "p").run, [back("offline:j", 0, "a")]);
  UNDONE("offline:j");
  time.now += 18_000;
  await it.ended(it.begin("offline:j", "p").run, said());
  await it.ended(first, said(), [back("offline:j", 0, "a"), back("offline:j", 0, "b")]);
  const [claim, ...others] = it.claims();
  assert.deepEqual([claim.method, claim.path, claim.body, others.length], ["UNDO", "main/fines Fines.giveBack", '["b"]', 0]);
  assert.match(claim.reason, /^attempt 1 of offline:j came to nothing.*attempt 2 went well and stands/);
  assert.equal(count("undos"), 0);
});

const served = { by: "main/loans", version: "1.0.0", arms: {} };
/** One run of it begins, and is not heard of. A second after that there may be another. */
const dies = (id, sent, ran = null) => { const { run } = it.begin(id, "p", sent, ran); time.now += 1_100; return run; };

test("where an earlier run was never heard of, one that breaks down is followed by another, eight times at most, and then a person hears of it", async () => {
  // Somebody's page sent it: the last answer stands, and there is a claim beside it.
  dies("once:d", sent);
  for (let i = 1; i <= 8; i++) {
    const { state, run } = it.begin("once:d", "p");
    assert.deepEqual([state, run.split(".")[0], count("undos"), it.claims().length], ["run", "once:d#0", 0, 0]);
    assert.equal((await it.ended(run, { ...said(), status: 502 }, [back("once:d", 0, "a")], { at: time.now, within: 1, served })).stands, i < 8 ? "next" : "this");
    time.now += 1_100;
  }
  assert.deepEqual([it.begin("once:d", "p").status, count("undos"), it.claims().map(({ id, state, status }) => [id, state, status])], [502, 1, [["once:d", "failed", 502]]]);
  assert.match(it.claims()[0].reason, /^it was answered with 502\. An earlier run of it did not get to its end/);
  // A node sent it, and sends it again.
  dies("offline:d", null, { generation: 1 });
  for (let i = 1; i < 8; i++) { assert.equal(it.over(it.begin("offline:d", "p").run, [back("offline:d", 0, "a")], "again"), "next"); time.now += 1_100; }
  const last = it.begin("offline:d", "p"), { stands, half } = await it.ended(last.run, { ...said(), status: 502 }, [], { at: time.now, within: 1, served });
  assert.deepEqual([last.failed, stands, half, count("undos")], [7, "this", true, 2]);
  // Nor is there another where it said something on a line: there it would be done once more.
  dies("once:line", sent);
  assert.equal((await it.ended(it.begin("once:line", "p").run, { ...said(), status: 502 }, [], { at: time.now, line: true, served })).stands, "this");
  assert.equal(it.claims().at(-1).id, "once:line");
  // Where all runs said how they ended, one that breaks down ends its attempt.
  const { run } = it.begin("offline:e", "p");
  await it.ended(run, null, [], { at: time.now });
  assert.equal(it.over(it.begin("offline:e", "p").run, [], "again"), "this");
});

test("what is refused is a person's only where an earlier run may have got further", async () => {
  const dead = () => {}, unserved = (run) => it.ended(run, null, [], { at: time.now }), stopped = (run) => it.ended(run, null, [back("x", 0, "a")], { at: time.now, served }), alike = { within: 1, served };
  let n = 0;
  for (const [first, status, told, claims] of [
    // It was told all that the first was told, and so it did all that the first did.
    [dead, 409, alike, 0], [stopped, 409, alike, 0], [unserved, 409, alike, 0],
    // Another composition ran it, or it looked at a system outside.
    [dead, 409, { within: 2, served }, 1], [dead, 409, { served }, 1], [stopped, 409, { within: 2, served }, 1],
    // It was not let in any more.
    [dead, 403, alike, 1], [stopped, 403, alike, 1], [unserved, 403, alike, 0], [unserved, 409, { within: 2, served }, 0],
    // It went well.
    [dead, 201, { within: 2, served }, 0],
  ]) {
    const id = `once:r${++n}`, before = it.claims().length;
    await first(dies(id, sent));
    const { half } = await it.ended(it.begin(id, "p", { ...sent, generation: told.within ?? 1 }).run, { ...said(), status }, [], { at: time.now, ...told });
    assert.deepEqual([!!half, it.claims().length - before], [claims === 1, claims], `${first.name}, then ${status} in ${told.within}`);
  }
  // The next attempt begins with nothing of the last one: neither that a run of it was stopped, nor in which composition it was.
  for (const told of [1, 2]) {
    const id = `offline:next${told}`;
    await stopped(dies(id, null, { generation: 1 }));
    assert.equal(it.over(it.begin(id, "p").run), "this");
    kept.db.exec("DELETE FROM undos");
    dies(id, null, { generation: told });
    const { half } = await it.ended(it.begin(id, "p", null, { generation: told }).run, { ...said(), status: 409 }, [], { at: time.now, within: told, served });
    assert.equal(half, false);
  }
  // One run of the next one, and none before it.
  await stopped(dies("offline:one", null, { generation: 1 }));
  it.over(it.begin("offline:one", "p").run);
  kept.db.exec("DELETE FROM undos");
  assert.equal(it.over(it.begin("offline:one", "p", null, { generation: 2 }).run, [], "again"), "this");
  // Where they have to sign in first, it is over for a page, and a node sends it again when they have.
  await stopped(dies("once:s", sent));
  assert.deepEqual([it.over(it.begin("once:s", "p").run), it.claims().at(-1).id], ["this", "once:s"]);
  dies("offline:s", null, { generation: 1 });
  assert.equal(it.over(it.begin("offline:s", "p").run, [], "held"), "next");
  assert.match(it.begin("offline:s", "p").run, /^offline:s#0\./);
});

test("what is refused by another composition than it began in may be done already: nothing is undone until a person has looked, and whoever sent it hears so", async () => {
  const moved = { within: 2, moved: true, served }, unsure = async (id, status = 409, told = moved, last = it.begin(id, "p").run) => [last, await it.ended(last, { ...said(), status }, [back(id, 0, "b")], { at: time.now, ...told })];
  // Its first run was stopped, and said what it had promised. Of another nothing was heard.
  for (const [id, sends] of [["once:m", sent], ["unnamed:m", sent], ["offline:m", null]]) {
    const first = dies(id, sends, sends ? null : { generation: 1 }), silent = first;
    await it.ended(it.begin(id, "p").run, null, [back(id, 0, "a")], { at: time.now, within: 1, served });
    const [last, { stands, half }] = await unsure(id);
    assert.deepEqual([stands.status, JSON.parse(stands.answer).error.code, half, count("undos")], [409, "HALF_DONE", "stays", 0], id);
    // Whoever asks again hears the same.
    assert.deepEqual([it.begin(id, "p").status, JSON.parse(it.begin(id, "p").answer).error.code], [409, "HALF_DONE"]);
    // (What a node sent is a claim by index.ts.)
    if (!sends) it.record({ ...made(id, "refused"), reason: "no" });
    const claim = it.claims().at(-1);
    assert.equal(claim.id, id);
    if (sends) assert.match(claim.reason, /^it was answered with 409\. The application had been changed, and an earlier run of it did not get to its end.*nothing is undone before somebody has looked/);
    // The one that was silent is heard of now. That waits as well.
    await it.ended(silent, null, [back(id, 0, "a"), back(id, 0, "c")], { at: time.now, within: 1, served });
    await passes(2 * HOUR);
    await again();
    assert.equal(count("undos"), 0);
    undoes = () => {};
    // Settled without a word of which it is to be, nothing happens, and it is said what would be undone.
    const waiting = ["b", "a", "c"].map(() => ({ component: back(id, 0, "a").by, entrypoint: back(id, 0, "a").entrypoint }));
    assert.deepEqual([claim.undoes.length, it.settle(id, "maya").not.undoes, it.settle(id, "maya").not.code, it.claims().at(-1).settledAt, count("undos")], [2, waiting, "SAY_HOW", null, 0]);
    assert.equal(it.settle(id, "maya", "undo").settledBy, "maya");
    // (Said once more, it is settled already.)
    assert.deepEqual([it.settle(id, "grace", "undo").settledBy, it.claim(id).claim.undoes], ["maya", undefined]);
    assert.deepEqual(kept.db.prepare("SELECT id FROM undos ORDER BY id").all().map((u) => u.id), ["a", "b", "c"].map((what) => `${id}~0~${what}.0`));
    UNDONE(id);
    assert.ok(last);
  }
  // Nor is it settled by itself where only the last of many is kept.
  dies("after:m:1", sent);
  await unsure("after:m:1");
  it.slept("after:m:", "after:m:2");
  it.settle("after:m:1", "maya", "undo");
  assert.equal(count("undos"), 1);
  UNDONE("after:m:1");
  // Or they see that all of it was done: it stays, and so does what a run did that is heard of afterwards.
  const quiet = dies("once:s", sent);
  await unsure("once:s");
  assert.equal(it.settle("once:s", "maya", "stands").settledBy, "maya");
  await it.ended(quiet, null, [back("once:s", 0, "a")], { at: time.now, within: 1, served });
  await passes(2 * HOUR);
  assert.deepEqual([count("undos"), it.claims().some((one) => one.id === "once:s"), it.begin("once:s", "p").status], [0, false, 409]);
  // Of any other claim that is not to be said: nothing of it waits.
  it.record({ ...made("offline:z", "refused"), reason: "no" });
  assert.deepEqual([it.settle("offline:z", "maya", "stands").not.code, it.claim("offline:z").claim.settledAt], ["NOTHING_TO_UNDO", null]);
  assert.equal(it.settle("offline:z", "maya").settledBy, "maya");
  // Somebody has it carried out again: it is undone first.
  dies("offline:n", null, { generation: 1 });
  await unsure("offline:n");
  it.record(made("offline:n", "refused"), { url: "", headers: [], as: null });
  assert.deepEqual([it.begin("offline:n", "p", null, null, null, true).state, count("undos")], ["running", 1]);
  UNDONE("offline:n");
  // (And nobody can be running the one that was never heard of.)
  time.now += MINUTE;
  assert.match(it.begin("offline:n", "p", null, { generation: 3 }, null, true).run, /^offline:n#1\./);
  // As ever: nobody ran it before; it went well; it broke down for the last time; it was not let in; and by the composition it began in.
  for (const [id, first, status, told, left] of [["once:1", false, 409, moved, 1], ["once:2", true, 201, moved, 0], ["once:3", true, 403, moved, 1], ["once:4", true, 409, { within: 1, served }, 1]]) {
    if (first) dies(id, sent);
    const [, { stands }] = await unsure(id, status, told, it.begin(id, "p", sent).run);
    assert.deepEqual([stands, count("undos")], ["this", left], id);
    UNDONE(id);
  }
});

test("each run of an attempt is told what was published when that began", async () => {
  const begins = (id, sends, ran) => { const { run, within } = it.begin(id, "p", sends, ran); time.now += 1_100; return [run, within]; };
  assert.equal(begins("once:w", sent)[1], 1);
  // Whoever sends it again, or finishes it, says what is published now.
  assert.equal(begins("once:w", { ...sent, generation: 2 })[1], 1);
  const [run, within] = begins("once:w", null, { generation: 3 });
  assert.equal(within, 1);
  assert.equal(it.over(run), "this");
  UNDONE("once:w");
  time.now += MINUTE;
  assert.equal(begins("once:w", { ...sent, generation: 4 })[1], 4);
  // What a node made hours ago, and sends now, begins here now.
  assert.equal(begins("offline:w", null, { generation: 9 })[1], 9);
});

test("what waits until somebody signs in, and is settled instead, is undone", async () => {
  const first = dies("offline:u", null, { generation: 1 });
  assert.equal(it.over(it.begin("offline:u", "p").run, [], "held"), "next");
  it.record({ ...made("offline:u", "held"), status: 401 });
  await it.ended(first, null, [back("offline:u", 0, "a")], { at: time.now, served });
  assert.equal(count("undos"), 0);
  // How far the run got that died is not known: the person is told so, and it waits until they have looked.
  const { state, settledAt, reason } = it.settle("offline:u", "maya");
  assert.deepEqual([state, settledAt, count("undos"), it.claims().at(-1).id], ["failed", null, 1, "offline:u"]);
  assert.match(reason, /An earlier run of it did not get to its end/);
  assert.equal(it.settle("offline:u", "maya").settledBy, "maya");
});

test("a run that was silent for long asks whether it still counts, and then nobody takes it to be gone", async () => {
  const slow = dies("offline:v", null);
  time.now += 10_000;
  assert.equal(it.stillCounts(slow), true);
  it.over(it.begin("offline:v", "p").run);
  assert.equal(it.stillCounts(slow), false);
  // (It is heard of again when it says that it is over, and all of it is undone.)
  assert.equal(it.begin("offline:v", "p").state, "running");
  await it.ended(slow, null, [back("offline:v", 0, "a")], { at: time.now, served });
  assert.equal(count("undos"), 1);
});

test("what a late run did is undone at once, also where the list is busy undoing something else", async () => {
  const late = it.begin("offline:p", "p").run, when = new Map(), started = time.now;
  time.now += 1_100;
  it.over(it.begin("offline:p", "p").run, []);
  undoes = async (u) => {
    if (u.undoes === "offline:q") await it.ended(late, said(), [back("offline:p", 0, "a")]);
    when.set(u.undoes, time.now); it.undone(u.id);
  };
  it.over(it.begin("offline:q", "p").run, [back("offline:q", 0, "a")]);
  await passes(MINUTE);
  assert.ok(when.get("offline:q") > started);
  assert.equal(when.get("offline:p"), when.get("offline:q"));
});

test("a run of what is run after a change, heard of once the next one is over, is no claim where it went well, and is undone where it did not", async () => {
  for (const [record, status] of [["1", 201], ["2", 409]]) {
    const name = `after:main/loan/${record}:`, late = it.begin(`${name}1`, "", sent).run;
    time.now += 16_000;
    await it.ended(it.begin(`${name}1`, "", sent).run, { ...said(), status }, [], { at: time.now, within: 1, served });
    await make(`${name}2`, "");
    it.slept(name, `${name}2`);
    await it.ended(late, said(), [back(`${name}1`, 0, "a")]);
    assert.deepEqual([it.claims(), count("undos")], [[], status < 400 ? 0 : 1]);
  }
  // The next one takes away what is left of it, once nobody can be at it any more.
  await passes(3 * DAY);
  assert.deepEqual([count("changes"), count("undos")], [0, 0]);
});

test("a change of which something cannot be undone is a person's after a day, and goes on if they say so", async () => {
  undoes = () => { throw new Error("nobody there"); };
  it.over(it.begin("offline:k", "p").run, [back("offline:k", 0, "a")]);
  await passes(23 * HOUR);
  assert.equal(it.begin("offline:k", "p").state, "running");
  await passes(2 * HOUR);
  assert.equal(it.begin("offline:k", "p").state, "lost");
  assert.match(it.claims()[0].reason, /could not be undone for a day: nobody there/);
  const claimed = { id: "offline:k", state: "refused", subject: null, counted: null, scope: "main", method: "POST", path: "/loans", body: "{}", madeAt: time.now, node: null, receivedAt: time.now, status: 409, answer: "", reason: "" };
  it.record(claimed);
  assert.equal(it.begin("offline:k", "p", null, null, null, true).state, "run");
});

test("what a person has carried out again begins at once, where whoever ran it said that it was over", async () => {
  const run = it.begin("offline:l", "p").run;
  await it.ended(run, { ...said(), status: 409 }, [back("offline:l", 0, "a")]);
  it.record({ id: "offline:l", state: "refused", subject: null, counted: null, scope: "main", method: "POST", path: "/loans", body: "{}", madeAt: time.now, node: null, receivedAt: time.now, status: 409, answer: "", reason: "" });
  assert.equal(it.begin("offline:l", "p", null, null, null, true).state, "running");
  UNDONE("offline:l");
  assert.equal(it.begin("offline:l", "p", null, null, null, true).state, "run");
});

test("what is still to be finished is not put away before it is, or a person has it", async () => {
  it.begin("once:c", "p", sent);
  // The process that ran it is gone, and nobody was there for two days.
  time.now += 2 * DAY;
  await again();
  for (let i = 0; i < 100; i++) await make(`once:new${i}`);
  assert.equal(it.begin("once:c", "p").state, "lost");
  await passes(MINUTE);
  assert.deepEqual(it.claims().map(({ id, reason }) => [id, /could not be finished/.test(reason)]), [["once:c", true]]);
  await passes(40 * DAY);
  assert.equal(it.claims().length, 1);
});

test("what was left is finished within half a minute, however many others come meanwhile, and whether there is a clock or not", async () => {
  it.begin("once:left", "p", sent);
  // Between any two of them the list has slept, and does not know when it is to be woken.
  for (let i = 0; i < 3; i++) { await passes(10_000); await again(); await make(`once:other${i}`); }
  assert.deepEqual(finished.map(([id]) => id), ["once:left"]);
});

test("nothing is kept of one that nobody can ask for again", async () => {
  await make("unnamed:1");
  await passes(2 * DAY);
  assert.deepEqual([count("changes"), count("past")], [0, 0]);
});

const made = (id, state, more = {}) => ({ id, state, subject: "ada", scope: "main", method: "POST", path: "/loans", body: "{}", madeAt: time.now, node: "n1", receivedAt: time.now, status: state === "applied" ? 200 : 409, answer: "{}", reason: null, counted: null, ...more });
test("what a device made with no connection is known for as long as the device may be away", async () => {
  await make("offline:1");
  it.record(made("offline:1", "applied", { counted: "n1" }));
  for (const days of [2, 40, 700]) {
    await passes(days * DAY);
    await again();
    const { state, status, counted } = it.seen("offline:1");
    assert.deepEqual([state, status, counted], ["applied", 200, "n1"]);
    assert.equal((await make("offline:1")).state, "done");
  }
  assert.deepEqual([count("changes"), count("replays"), count("past"), kept.alarm], [0, 0, 1, null]);
});

test("what waits for a person waits, and is short a month after they have dealt with it", async () => {
  const claims = { "offline:no": ["refused", 409], "offline:who": ["held", 401], "offline:broke": ["failed", 502] };
  for (const [id, [state, status]] of Object.entries(claims)) it.record(made(id, state, { status }));
  await passes(90 * DAY);
  assert.deepEqual(it.claims().map(({ id, state }) => [id, state]), Object.entries(claims).map(([id, [state]]) => [id, state]));
  for (const id of Object.keys(claims)) it.settle(id, "maya");
  await passes(20 * DAY);
  assert.equal(it.seen("offline:no").settledBy, "maya");
  await passes(20 * DAY);
  assert.deepEqual([count("replays"), it.seen("offline:no").state, it.seen("offline:no").status], [0, "refused", 409]);
  // One that was held, or broken down over, is settled, not refused: nobody ever said no to it.
  for (const id of ["offline:who", "offline:broke"]) assert.deepEqual([it.seen(id).state, !!it.seen(id).settledAt], ["held", true]);
});

const brought = { url: "http://here/library/main/loans", headers: [["x-appd-node", "n1"]], as: "ada" };
/** One that was made at a node arrives, comes to this, and is a claim. */
async function refused(id, status = 502) {
  const { run } = it.begin(id, "p", null, { now: { "main/loans": [5] } });
  assert.equal(it.next(run, "now", "main/loans"), 5);
  await it.ended(run, { ...said(), status });
  it.record(made(id, status === 502 ? "failed" : "refused", { status }), brought);
  return run;
}
/** Somebody says "again" of it. */
const saysAgain = (id) => it.begin(id, "p", null, {}, null, true);

test("of what a node has from another, it is known which was asked for here as well, and which nobody told of yet", async () => {
  const told = (id) => it.record(made(id, "applied"));
  await make("here");
  await make("no", "p", { ...said(), status: 409 });
  it.begin("running", "p", sent);
  await make("both");
  told("both");
  told("there");
  const all = ["here", "no", "running", "both", "there", "never"];
  assert.deepEqual(it.askedHere(all), { here: ["here"], not: ["running", "never"] });
  // (As long as a device may be away.)
  await passes(3 * DAY);
  await again();
  assert.deepEqual(it.askedHere(["here", "no", "both", "there", "never"]), { here: ["here"], not: ["never"] });
});

test("a claim is carried out again whenever somebody says so, from the start, and given what it was given", async () => {
  for (const [i, days] of [0, 1, 3, 400].entries()) {
    const id = `offline:${i}`, first = await refused(id);
    await passes(days * DAY);
    await again();
    assert.deepEqual([it.claim(id).brought, it.begin(id, "p").state], [brought, "done"]);
    const { state, run } = saysAgain(id);
    // What it changes, and whatever outside it asked, remembers the runs that were by their names.
    assert.ok(state === "run" && run.split(".")[0] !== first.split(".")[0], run);
    assert.equal(it.next(run, "now", "main/loans"), 5);
    assert.equal((await it.ended(run, said())).stands, "this");
    it.record(made(id, "applied"));
    // It waits no longer, and nothing of what it came with is left.
    assert.deepEqual([it.claims(), it.claim(id).claim.state, it.claim(id).brought], [[], "applied", null]);
  }
  await passes(40 * DAY);
  assert.deepEqual([count("changes"), count("replays"), count("past"), it.seen("offline:3").state], [0, 0, 4, "applied"]);
});

test("of several who say it at once, and a node that sends it meanwhile, one has it carried out", async () => {
  await refused("offline:a");
  assert.equal(it.seen("offline:a").running, false);
  const { run } = saysAgain("offline:a");
  // The node hears nothing yet, and asks again.
  assert.deepEqual([it.seen("offline:a").running, saysAgain("offline:a").state, it.begin("offline:a", "p").state], [true, "running", "running"]);
  await it.ended(run, said());
  // Before it is written down that it is no claim any more, too.
  assert.deepEqual([saysAgain("offline:a").status, it.begin("offline:a", "p").status], [201, 201]);
  it.record(made("offline:a", "applied"));
  // Nor does it become one again by a node that sent it a moment before, when nobody was signed in there.
  it.record(made("offline:a", "held", { status: 401 }), brought);
  assert.deepEqual([saysAgain("offline:a").status, it.seen("offline:a").state, it.seen("offline:a").running, it.claims()], [201, "applied", false, []]);
});

test("a claim that comes to nothing again is one still, and can be tried once more", async () => {
  let was = await refused("offline:b", 409);
  for (let i = 0; i < 3; i++) {
    const { state, run } = saysAgain("offline:b");
    assert.ok(state === "run" && run.split(".")[0] !== was.split(".")[0], run);
    // The process that ran it is gone: it goes on where that one stopped.
    await passes(MINUTE);
    await again();
    was = saysAgain("offline:b").run;
    assert.equal(was.split(".")[0], run.split(".")[0]);
    await it.ended(was, { ...said(), status: 409 });
    it.record(made("offline:b", "refused"), brought);
    assert.deepEqual([it.claims().length, it.seen("offline:b").running], [1, false]);
    // Nobody said that the one whose process is gone is over, and another object has the change since: it may still do something.
    assert.equal(saysAgain("offline:b").state, "running");
    await passes(18_000);
  }
});

test("what was done, or is settled, is not done again, whoever says so", async () => {
  // The node had passed it on, and did not hear that it was done; when it sent it, nobody was signed in.
  await make("offline:done");
  it.record(made("offline:done", "held", { status: 401 }), brought);
  assert.deepEqual([saysAgain("offline:done").state, saysAgain("offline:done").status], ["done", 201]);
  await refused("offline:settled");
  it.settle("offline:settled", "maya");
  assert.deepEqual([it.claim("offline:settled").brought, saysAgain("offline:settled").state], [null, "done"]);
  // Another request that has the same id is not it.
  await refused("offline:other");
  assert.equal(it.begin("offline:other", "q", null, {}, null, true).state, "other");
});

test("where nobody comes any more, all of it goes by itself, and then nothing wakes up", async () => {
  for (let i = 0; i < 1_000; i++) { await make(`once:${i}`); time.now += 1_000; }
  await passes(2 * DAY);
  assert.deepEqual([count("changes"), count("past"), kept.keys.size], [0, 1_000, 1]);
  await passes(27 * DAY);
  assert.equal(count("past"), 1_000);
  await passes(5 * DAY);
  assert.deepEqual([count("past"), kept.alarm], [0, null]);
});

test("a busy month: each is made once, whoever asks and whoever has the list; and it stays small", async () => {
  const random = dice(7), answer = { ...said(), answer: JSON.stringify({ lines: "x".repeat(560) }) }, sentAgain = [], doneAt = new Map();
  let id = 0, runs = 0, most = 0;
  // Of 40 days, 500 changes a day; one in eight is sent again at some time, some of them more than once.
  for (let day = 0; day < 40; day++) for (let i = 0; i < 500; i++) {
    await passes(DAY / 500);
    if (random() < 0.002) await again();
    const name = `once:${++id}`;
    for (const one of [name, ...sentAgain.filter(({ at }) => at <= time.now).map(({ name }) => name)]) {
      const begun = await make(one, one, answer), before = doneAt.get(one);
      if (begun.state === "run") { assert.ok(before === undefined || time.now - before > 30 * DAY, `${one} was made again after ${(time.now - before) / DAY} days`); doneAt.set(one, time.now); runs++; }
      else { assert.equal(begun.state, "done"); assert.equal(begun.answer === answer.answer, time.now - before < 28 * HOUR || begun.answer === answer.answer); }
      if (random() < 0.12) sentAgain.push({ name: one, at: time.now + 35 * DAY * random() ** 4 });
    }
    for (let j = sentAgain.length; j--;) if (sentAgain[j].at <= time.now) sentAgain.splice(j, 1);
    most = Math.max(most, count("changes"));
  }
  assert.ok(runs >= 20_000 && most < 500 * 1.5, `${runs} made, ${most} of them kept whole at once`);
  assert.ok(count("past") > 500 * 28 && count("past") < 500 * 33, `${count("past")} are left of the others`);
  const size = kept.db.prepare("SELECT SUM(pgsize) AS n FROM dbstat WHERE name = 'past'").get().n / count("past");
  assert.ok(size < 45, `${size} bytes for each`);
});

test("what happened is there with the news that its change is over, once, and for as long as that is kept", async () => {
  const happens = (...kinds) => ({ at: Date.now(), events: { app: "library", all: kinds.map((kind) => ({ by: "main/loans", kind, key: "loan-1", data: '{"book":"Middlemarch"}' })) } });
  const events = () => kept.db.prepare("SELECT n, id, kind, at FROM events ORDER BY n").all(), kinds = () => events().map(({ kind }) => kind);
  // Of two runs of one change the first that ends says what happened.
  const one = it.begin("once:a", "p", sent);
  await passes(20_000);
  const two = it.begin("once:a", "p", sent);
  await it.ended(two.run, said(), [], happens("loan.begun", "loan.reminded"));
  await it.ended(one.run, said(), [], happens("loan.begun", "loan.reminded"));
  assert.deepEqual(kinds(), ["loan.begun", "loan.reminded"]);
  // What was refused, or came to nothing, happened to nobody; also not to who gave it no key.
  await it.ended(it.begin("once:no", "p", sent).run, { ...said(), status: 409 }, [], happens("loan.refused"));
  it.over(it.begin("once:nothing", "p", sent).run);
  await it.ended(it.begin("unnamed:x", "", sent).run, said(), [], happens("loan.returned"));
  assert.deepEqual(kinds(), ["loan.begun", "loan.reminded", "loan.returned"]);
  assert.equal(new Set(events().map(({ id }) => id)).size, 3);
  // One that was made at a node days ago is told for as long as all others: from when it arrived.
  await it.ended(it.begin("replay-late", "p").run, said(), [], { ...happens("loan.lengthened"), at: Date.now() - 3 * DAY });
  await passes(27 * HOUR);
  assert.equal(events().length, 4);
  // Then they go, and no number is given to another one after that: of the last one the number stays, and nothing else.
  await passes(4 * HOUR);
  assert.deepEqual(kept.db.prepare("SELECT * FROM events").all().map((row) => ({ ...row })), [{ n: 4, id: "", kept: null, at: null, app: "", by: "", kind: "", key: "", data: "" }]);
  again();
  await it.ended(it.begin("once:b", "p", sent).run, said(), [], happens("loan.begun"));
  assert.deepEqual(events().map(({ n, kind }) => [n, kind]), [[4, ""], [5, "loan.begun"]]);
  // As many as one request may tell of, each under a number of its own.
  await it.ended(it.begin("once:many", "p", sent).run, said(), [], happens(...Array.from({ length: 100 }, (_, i) => `loan.${i}`)));
  assert.deepEqual(events().slice(2).map(({ n, kind }) => [n, kind]), Array.from({ length: 100 }, (_, i) => [6 + i, `loan.${i}`]));
});

/** People borrow books, and any process may end at any moment: the one that runs a change before it did anything, after it did, or after it
 *  answered and before anybody kept that; and the one that has the list, with whatever it had not stored yet. The loan itself is a
 *  record elsewhere, which knows its changes by their names. Of some (`in`: somebody signs in) nothing is kept to finish them by, so they are answered
 *  only once it is kept that they are over. Answers how many died before that was kept, and which of `in` were done and never told. */
async function borrowing(seed, signal) {
  const roll = dice(seed), chance = (p) => roll() < p, steps = [], says = (what) => { steps.push(`${new Date(time.now).toISOString()} ${what}`); };
  /** What waits for an answer of a process that has ended hears no more. */
  let hears = () => {};
  const loans = new Set(), told = new Set(), ends = () => (chance(0.25) ? Math.floor(roll() * 12) : null);
  const it = machine((ctx) => new Changes({ ...ctx, exports: { Finisher: () => ({ finish: (id, known) => borrows(id, known.run), undo: async () => {} }) } }, env), roll);
  /** One run of it, by whoever asked for it, or by whoever finishes what was left. */
  async function borrows(id, run) {
    const dies = hears;
    if (chance(0.15)) return says(`${id}: whoever runs it dies before the loan`);
    const no = id.endsWith("no"), secret = id.endsWith("in");
    if (!no) loans.add(id);
    if (chance(0.3)) return says(`${id}: whoever runs it dies after the loan`);
    // The answer goes out, and nobody waits until it is kept.
    if (!secret && chance(0.5)) { told.add(id); says(`${id}: is answered`); }
    if (chance(0.2)) return says(`${id}: whoever ran it dies before anybody kept that`);
    const heard = await it.answers((list) => list.ended(run, { ...said(), status: no ? 409 : 201 }, [], { at: time.now, events: { app: "library", all: [{ by: "main/loans", kind: "loan.begun", key: id, data: "{}" }] } }), ends());
    says(`${id}: ${heard ? "is over" : "whoever has the list dies"}`);
    if (!heard) dies(null);
    else if (secret) { told.add(id); says(`${id}: is answered`); }
  }
  const rows = (sql) => it.root.it.db.prepare(sql).all().map(({ it }) => it).sort();
  /** Of every change that is over, and of no other, there is what happened, once. */
  const both = (why) => assert.deepEqual(rows("SELECT key AS it FROM events"), rows("SELECT id AS it FROM changes WHERE ended IS NOT NULL AND status < 400"), why);
  const passes = async (ms) => {
    for (const until = time.now + ms; ; ) {
      // (An alarm that stays due would keep this going for ever, in a process that nobody ends.)
      signal.throwIfAborted();
      if (it.alarm === null || it.alarm > until) { time.now = until; return; }
      time.now = Math.max(time.now, it.alarm);
      const died = new Promise((on) => { hears = on; }), rung = await Promise.race([it.rings(ends()), died]);
      if (rung?.error) throw rung.error;
      if (!rung) says("whoever has the list dies while it finishes what was left");
      both("after an alarm");
    }
  };
  try {
    for (let n = 1; n <= 12; n++) {
      const kind = roll(), id = `once:${n}${kind < 0.15 ? "no" : kind < 0.3 ? "in" : ""}`, begun = await it.answers(async (list) => list.begin(id, "p", id.endsWith("in") ? null : sent), ends());
      if (begun) await borrows(id, begun.value.run);
      else says(`${id}: whoever has the list dies as it begins`);
      if (chance(0.2)) { it.ends(); says("whoever has the list dies"); }
      both(`after ${id}`);
      await passes(Math.floor(roll() * 20_000));
    }
    await passes(HOUR);
    const events = rows("SELECT key AS it FROM events"), missing = [...loans].filter((id) => !events.includes(id));
    assert.deepEqual(events, [...loans].filter((id) => !missing.includes(id)).sort(), "each that is told of is there, once");
    assert.ok(missing.every((id) => id.endsWith("in")), `${missing}: done, and never told`);
    for (const id of told) if (!id.endsWith("no")) assert.ok(events.includes(id), `${id} was answered`);
    const numbers = rows("SELECT n AS it FROM events");
    assert.equal(new Set(numbers).size, numbers.length);
    return { died: steps.filter((one) => /dies (after|before anybody)/.test(one)).length, missing: missing.length };
  } catch (e) { throw new Error(`seed ${seed}: ${steps.join("\n")}\n${e.message}`); }
}
const SEEDS = Number(process.env.SEEDS ?? 300);
test(`${SEEDS} histories of people who borrow: what was done and what is told of it are both there, or neither`, { timeout: 10_000 + SEEDS * 100 }, async ({ signal }) => {
  let died = 0, missing = 0;
  for (let seed = 1; seed <= SEEDS; seed++) { const one = await borrowing(seed, signal); died += one.died; missing += one.missing; }
  assert.ok(died > SEEDS, `only ${died} died between the loan and the news of it`);
  // Of those that nobody can finish there are some, and none of them was answered (docs/adrs/0135).
  assert.ok(missing > 0, "none was done and never told: then the record says too much");
});
