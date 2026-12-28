// So many at once, and nobody's turn is lost with them: node --test framework/host/turns.test.mjs
import assert from "node:assert/strict";
import { test } from "node:test";
import { load } from "./test-object.mjs";

const { inTurn } = await load("turns.ts");
const turns = async (n = 20) => { while (n--) await new Promise((on) => setImmediate(on)); };
const ctx = { waitUntil: () => {} };
/** So many that begin, each of them until it is let go. */
const begin = (name, many, begun) => Array.from({ length: many }, (_, i) => { const it = { i }; it.ended = inTurn(ctx, name, () => { begun.push(it); return new Promise((on, fail) => Object.assign(it, { ends: on, fails: fail })); }); it.ended.catch(() => {}); return it; });

test("eight go on at once, the others as soon as there is room, and what is for something else beside them", async () => {
  const begun = [], all = begin("loans", 20, begun), others = [];
  await turns();
  assert.equal(begun.length, 8);
  begin("holds", 1, others); await turns();
  assert.equal(others.length, 1);
  begun[0].ends("lent"); begun[1].fails(new Error("somebody has it")); await turns();
  assert.equal(begun.length, 10);
  assert.equal(await begun[0].ended, "lent");
  await assert.rejects(begun[1].ended, /somebody has it/);
  for (let i = 2; i < all.length; i++) { begun[i].ends(); await turns(4); }
  assert.deepEqual(begun.map(({ i }) => i), all.map(({ i }) => i));
});

test("whoever has gone while they waited takes nobody's turn with them", async (t) => {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const begun = [], going = begin("loans", 8, begun), { Promise } = globalThis;
  await turns();
  // Three who wait, and never hear that they may go on: workerd has dropped them.
  globalThis.Promise = class extends Promise { constructor(how) { super(() => how(() => {}, () => {})); } };
  for (let i = 0; i < 3; i++) void inTurn(ctx, "loans", async () => assert.fail("they have gone"));
  globalThis.Promise = Promise;
  const [last] = begin("loans", 1, begun);
  for (const it of going) it.ends();
  await turns();
  t.mock.timers.tick(1_000); await turns();
  assert.deepEqual([begun.length, begun[8] === last], [9, true]);
  last.ends(); await last.ended;
});
