// What somebody pressed goes out in one request, and each of it is done once and in its order, whatever dies and however often it is
// sent: node --test framework/host/together.test.mjs (SEEDS: how many histories)
//
// The host is as it is (docs/adrs/0141, src/together.ts), in processes that end at any moment (test-library.mjs). What is played is an app
// that sends what has no answer again, to whichever process is there.
import assert from "node:assert/strict";
import { test } from "node:test";
import { forgets, library, nap, wanted } from "./test-library.mjs";
import { dice, unlessCancelled } from "./test-object.mjs";

/** An app at that desk sends what was pressed: one alone, or several in one request. Null: it heard nothing, or that it is to ask again. */
async function sends({ desk, app, asks }, roll, list) {
  const alone = list.length === 1 && roll() < 0.7, body = ({ how, n, key }) => JSON.stringify({ desk, n, how, key });
  const send = (path, headers, body) => new Request(`http://here/${app}/${path}`, { method: "POST", headers: { host: "here", "content-type": "application/json", "x-then": "desk", ...headers }, body });
  const said = await asks(alone ? send("main/loans", { "idempotency-key": list[0].key }, body(list[0])) : send("_together", {}, JSON.stringify({ scope: "main", asks: list.map((it) => ({ key: it.key, method: "POST", path: "/loans", body: body(it) })) })), list.length);
  if (!said) return null;
  const all = await said.json();
  if (said.headers.has("retry-after")) { assert.equal(said.status, 503); await nap(300 + 700 * roll()); return null; }
  if (!alone) assert.equal(said.status, 200, JSON.stringify(all));
  return alone ? { answers: [{ status: said.status, answer: all.answer }], then: all.then } : all;
}

test("one after the other, each with its own answer, and the screen once", async () => {
  // (No time goes by. A list ends early after half a second, and a slow machine takes many turns for what a quick one does in few.)
  const roll = () => 0.9, it = library(roll, 0), list = [["a", 1], ["b", 2, "refused"], ["c", 3], ["d", 4, "late"], ["e", 5]].map(([key, n, how = "lent"]) => ({ key, n, how }));
  const { answers, then } = await it.until(sends(it, roll, list));
  assert.deepEqual(answers.map(({ status, answer }) => [status, answer.error?.message ?? answer]), [[201, { total: 1, lines: 1 }], [422, "nobody has it"], [201, { total: 4, lines: 2 }], [409, "somebody was quicker"], [201, { total: 13, lines: 3 }]]);
  assert.deepEqual([then, it.has()], [{ screen: true }, { total: 13, all: [{ key: "a", total: 1 }, { key: "c", total: 4 }, { key: "e", total: 13 }] }]);
});

test("whatever ends in the middle and however often they are sent, each is done once, in its order, and has the answer it would have had", async (t) => {
  const seeds = Number(process.env.SEEDS ?? 60), first = Number(process.env.SEED ?? 1), had = { lost: 0, short: 0, several: 0, left: 0, unfinished: 0 };
  for (let seed = first; seed < first + seeds; seed++) {
    await unlessCancelled(t);
    forgets();
    const roll = dice(seed), it = library(roll, 2 + Math.floor(roll() * 24)), pressed = Array.from({ length: 1 + Math.floor(roll() * 9) }, (_, i) => ({ key: `${seed}-${i}`, n: 1 + Math.floor(roll() * 9), how: roll() < 0.15 ? "refused" : roll() < 0.1 ? "late" : "lent" }));
    const { answers, states } = wanted(pressed), leaves = roll() < 0.25 ? Math.floor(roll() * 5) : Infinity, heard = [];
    try {
      await it.until((async () => {
        for (let asked = 0; heard.length < pressed.length; ) {
          // What waits by now goes together, and is sent again as it was until somebody answers.
          const list = pressed.slice(heard.length, heard.length + 1 + Math.floor(roll() * (pressed.length - heard.length)));
          let said = null;
          while (!said) { if (asked++ >= leaves) return; said = await sends(it, roll, list); had.lost += !said; }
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
