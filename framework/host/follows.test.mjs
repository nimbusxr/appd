// An answer that goes on says everything once, in order, and ends when there is nobody: node --test framework/host/follows.test.mjs
import assert from "node:assert/strict";
import { test } from "node:test";
import { load } from "./test-object.mjs";

const { goesOn, FOLLOWS } = await load("follows.ts");
const clocks = new WeakSet(), turns = async (n = 20) => { while (n--) await new Promise((on) => setImmediate(on)); };

/** Somebody who follows what happens, `said` as it happens. `kind`: what the answers are. `still`: whether they may, where that is known. */
async function follows(t, { kind = "application/json", still, before = () => {} } = {}) {
  if (!clocks.has(t)) t.mock.timers.enable({ apis: ["setTimeout", "Date"], now: Date.UTC(2027, 0, 5, 9) });
  clocks.add(t);
  const said = ["one"], heard = [], it = { said, heard, asked: 0, closed: false, over: false, before }, request = new Request("http://appd/library/main/loans", { headers: { authorization: "Bearer maya" } });
  const answers = (from) => new Response(said.slice(from).join(""), { headers: { "content-type": kind, "content-encoding": "gzip", "x-served-by": "loans@1.0.0", [FOLLOWS]: String(said.length) } });
  const answer = goesOn({ waitUntil: () => {} }, request, answers(0), {
    hears(tell, over) { Object.assign(it, { tells: () => tell(`{"changed":["on"]}`), stops: over }); tell(`{"watch":"3.abc"}`); return () => { it.closed = true; }; },
    async rest(again) {
      assert.deepEqual([again.url, again.headers.get("authorization"), again.headers.get("x-watch")], [request.url, "Bearer maya", `3.abc/on;n=${++it.asked}`]);
      return (await it.before()) ?? answers(Number(again.headers.get(FOLLOWS)));
    },
    ...(still && { still }),
  });
  // (workerd keeps what it packs until there is more of it, or it is over.)
  assert.deepEqual([FOLLOWS, "content-encoding", "x-served-by"].map((name) => answer.headers.get(name)), [null, null, "loans@1.0.0"]);
  const reader = answer.body.getReader();
  it.leaves = () => reader.cancel();
  void (async () => { for (let one; !(one = await reader.read()).done; ) heard.push(new TextDecoder().decode(one.value)); it.over = true; })();
  await turns();
  return it;
}
const passes = async (t, ms) => { t.mock.timers.tick(ms); await turns(); };

test("what happens is said as it happens, once, and nobody is asked while nothing does", async (t) => {
  const it = await follows(t, { still: async () => true });
  // (Once more when it hears: nobody listened when the first answer was made.)
  assert.deepEqual([it.heard, it.asked], [["one"], 1]);
  it.said.push("two", "three"); it.tells(); await turns();
  assert.deepEqual([it.heard, it.asked], [["one", "twothree"], 2]);
  // Another version of the component runs, which may have something else to say.
  it.tells(); await turns();
  await passes(t, 60_000);
  assert.deepEqual([it.heard.join(""), it.asked], ["onetwothree\n", 3]);
});

test("what changes while it is asked is asked for after that", async (t) => {
  const it = await follows(t);
  it.before = () => { it.before = () => {}; it.said.push("three"); it.tells(); };
  it.said.push("two"); it.tells(); await turns();
  assert.deepEqual([it.heard.join(" "), it.asked], ["one twothree", 3]);
});

test("what is out of reach for a while is waited for, and an answer that says no more is the last", async (t) => {
  const it = await follows(t);
  let away = 3;
  it.before = () => (away-- > 0 ? new Response(null, { status: 503 }) : undefined);
  it.said.push("two"); it.tells(); await turns();
  for (let i = 0; i < 3; i++) { assert.deepEqual(it.heard, ["one"]); await passes(t, 1_000); }
  assert.deepEqual(it.heard, ["one", "two"]);
  it.before = () => new Response("that was all");
  it.tells(); await turns();
  assert.deepEqual([it.heard, it.over, it.closed], [["one", "two", "that was all"], true, true]);
});

test("an empty line shows that somebody is still there, but where text is read as it is", async (t) => {
  const it = await follows(t, { still: async () => true });
  await passes(t, 15_000);
  assert.deepEqual([it.heard, it.asked], [["one", "\n"], 1]);
  await it.leaves(); await turns();
  assert.equal(it.closed, true);
});
test("nor does it look as if nobody were there where something changes all the time that is no news", async (t) => {
  const it = await follows(t, { still: async () => true });
  for (let i = 0; i < 8; i++) { await passes(t, 5_000); it.tells(); await turns(); }
  assert.deepEqual([it.heard, it.asked], [["one", "\n", "\n"], 9]);
  it.said.push("two"); it.tells(); await turns();
  // Nothing else is to be sent for fifteen seconds after that.
  await passes(t, 14_000); assert.equal(it.heard.length, 4);
  await passes(t, 1_000); assert.deepEqual(it.heard.slice(3), ["two", "\n"]);
});
test("nothing is put into a text", async (t) => {
  const it = await follows(t, { kind: "text/plain; charset=utf-8", still: async () => true });
  await passes(t, 15_000);
  assert.deepEqual(it.heard, ["one"]);
});

test("whoever may not listen any more is told nothing more, and it ends though nothing happens", async (t) => {
  let may = true;
  const it = await follows(t, { still: async () => may }), other = await follows(t, { still: async () => may });
  may = false;
  it.said.push("two"); it.tells(); await turns();
  assert.deepEqual([it.heard, it.over, it.closed], [["one"], true, true]);
  assert.equal(other.over, false);
  await passes(t, 15_000);
  assert.deepEqual([other.heard, other.over, other.asked], [["one"], true, 1]);
});
test("where nobody can say whether they may, the same is asked again now and then", async (t) => {
  const it = await follows(t);
  // (Nothing was heard of this one.)
  it.said.push("two");
  await passes(t, 15_000);
  assert.deepEqual([it.heard, it.asked], [["one", "two"], 2]);
  await passes(t, 15_000);
  assert.deepEqual([it.heard, it.asked], [["one", "two", "\n"], 3]);
  it.before = () => new Response(null, { status: 401 });
  await passes(t, 15_000);
  assert.deepEqual([it.over, it.closed], [true, true]);
});

test("it ends when nobody says any more what has changed, and after half an hour", async (t) => {
  const it = await follows(t, { still: async () => true }), long = await follows(t, { still: async () => true });
  it.stops(); await turns();
  assert.deepEqual([it.over, it.closed, long.over], [true, true, false]);
  for (let i = 0; i < 120; i++) await passes(t, 15_000);
  assert.deepEqual([long.over, long.heard.length], [true, 121]);
});
