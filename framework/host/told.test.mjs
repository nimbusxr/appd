// What a node decided while the origin could not be asked is told to it, several changes in one request, and each of it is done once, after
// those that touched the same records, however the lists are cut, however often they come and whatever ends meanwhile:
// node --test framework/host/told.test.mjs (SEEDS: how many histories)
//
// The host is as it is (docs/adrs/0151, src/told.ts), in processes that end at any moment (test-library.mjs). What is played is a node, whose
// side of this has tests of its own (framework/edge/src/told.rs).
import assert from "node:assert/strict";
import { createHash, generateKeyPairSync, sign } from "node:crypto";
import { test } from "node:test";
import { forgets, library, nap, wanted } from "./test-library.mjs";
import { dice, unlessCancelled } from "./test-object.mjs";

const sha = (it) => createHash("sha256").update(it).digest("hex");
const key = () => { const { publicKey, privateKey } = generateKeyPairSync("ed25519"); return { public: publicKey.export({ format: "der", type: "spki" }).subarray(-32).toString("base64"), signs: (text) => sign(null, Buffer.from(text), privateKey).toString("base64") }; };
const building = key(), removed = key(), origin = key();
const registry = {
  fleet: async () => ({ fleet: { turn: 1, nodes: [{ name: "building", key: building.public, scopes: ["main"] }], gone: [removed.public] }, holds: 1e9 }),
  originKey: async () => origin.public, signed: async (message) => ({ key: origin.public, signature: origin.signs(message) }),
};
/** A change as the node that made it sends it (framework/core/src/sign.rs, `replay_message`), and a request that a node signed (`node_message`). */
function made(app, { id, body }, by = building, more = {}) {
  const path = `/${app}/main/loans`, at = Date.now();
  return { method: "POST", path, body, headers: { "content-type": "application/json", "x-appd-replay": id, "x-appd-made-at": `${at}`, "x-appd-node": by.public, "x-appd-signature": by.signs(`appd-replay\n${id}\n${at}\nPOST\n${path}\n${sha(body)}\n${sha("")}`), ...more } };
}
function tells(app, told, { by = building, within = 5_000 } = {}) {
  const path = `/${app}/_edge/told`, time = Date.now(), body = JSON.stringify({ within, told });
  return new Request(`http://here${path}`, { method: "POST", body, headers: { host: "here", "content-type": "application/json", "x-appd-node": by.public, "x-appd-time": `${time}`, "x-appd-signature": by.signs(`appd-node\n${time}\nPOST\n${path}\n${sha(body)}`) } });
}
const by_itself = ({ method, path, body, headers }) => new Request(`http://here${path}`, { method, body, headers: { host: "here", ...headers } });
const said = ({ is, status, answer }) => [is, status, JSON.parse(answer).error?.message ?? JSON.parse(answer)];
const uuid = (n) => `00000000-0000-4000-8000-${n.toString(16).padStart(12, "0")}`;
let count = 0;
const change = (desk, n, how = "lent") => { const id = uuid(++count); return { id, desk, n, how, key: id, body: JSON.stringify({ desk, n, how, key: id }) }; };

test("each is answered as if it had come by itself, and a refusal keeps nothing back", async () => {
  const it = library(() => 0.9, 0, { registry }), other = `${it.desk}-2`;
  const list = [change(it.desk, 1), change(it.desk, 2, "refused"), change(it.desk, 3), change(other, 4, "late"), change(other, 5)];
  const told = list.map((one, i) => ({ ...made(it.app, one), after: i && list[i - 1].desk === one.desk ? [i - 1] : [] }));
  const once = async () => { const answer = await it.asks(tells(it.app, told)); assert.equal(answer.status, 200); return (await answer.json()).became.map(said); };
  const became = await it.until(once());
  assert.deepEqual(became, [["applied", 201, { total: 1, lines: 1 }], ["refused", 422, "nobody has it"], ["applied", 201, { total: 4, lines: 2 }], ["refused", 409, "somebody was quicker"], ["applied", 201, { total: 9, lines: 1 }]]);
  // Sent again, and one of them by itself.
  assert.deepEqual(await it.until(once()), became);
  const alone = await it.until(it.asks(by_itself(told[2])));
  assert.deepEqual([alone.headers.get("x-appd-replay"), alone.status, await alone.json()], ["applied", 201, { total: 4, lines: 2 }]);
  assert.deepEqual([it.has().total, it.has(other).total], [4, 9]);
});

test("what one of them lacks is that one's: who made it, who signed it, and whether its node is there still", async () => {
  const it = library(() => 0.9, 0, { registry }), desk = (n) => `${it.desk}-${n}`, asks = async (...of) => { const answer = await it.until(it.asks(tells(it.app, ...of))); return [answer.status, await answer.json()]; };
  const changed = made(it.app, change(desk(1), 1)); changed.body = changed.body.replace("lent", "late");
  const [status, { became, gone }] = await asks([changed, made(it.app, change(desk(2), 2)), made(it.app, change(desk(3), 3), removed), made(it.app, change(desk(4), 4), building, { "x-subject": "robin", "x-appd-as": "ada" }), made(it.app, change(desk(5), 5), building, { "x-subject": "ada", "x-appd-as": "ada" })]);
  assert.deepEqual([status, gone, became.map(({ is, status }) => [is, status])], [200, undefined, [["refused", 400], ["applied", 201], ["refused", 403], ["held", became[3].status], ["applied", 201]]]);
  assert.deepEqual([1, 2, 3, 4, 5].map((n) => it.has(desk(n)).total), [0, 2, 0, 0, 5]);

  // The list is signed by whoever sends it, and says so of all that is in it.
  const list = [made(it.app, change(desk(6), 6))], forged = tells(it.app, list), other = new Request(forged.url, { method: "POST", headers: forged.headers, body: JSON.stringify({ told: list }) });
  const answer = await it.until(it.asks(other));
  assert.deepEqual([answer.status, (await answer.json()).error.code, it.has(desk(6)).total], [401, "UNSIGNED", 0]);
  // One that was removed hands in what was done there, for somebody to look at, and is told that it was.
  const [ok, last] = await asks([made(it.app, change(desk(7), 7), removed)], { by: removed });
  assert.deepEqual([ok, last.became[0].is, last.became[0].status, JSON.parse(last.gone.payload).node, last.gone.key, it.has(desk(7)).total], [200, "refused", 403, removed.public, origin.public, 0]);
});

test("whatever ends in the middle, each is done once and in its place, for one node on two machines and an origin that is replaced meanwhile", async (t) => {
  const seeds = Number(process.env.SEEDS ?? 60), first = Number(process.env.SEED ?? 1), had = { lost: 0, short: 0, again: 0, older: 0, alone: 0, twice: 0, moved: 0 };
  for (let seed = first; seed < first + seeds; seed++) {
    await unlessCancelled(t);
    forgets();
    const roll = dice(seed), pick = (n) => Math.floor(roll() * n), isOld = roll() < 0.5;
    const older = (request) => { if (isOld && request.url.endsWith("/_edge/told")) { had.older++; return Response.json({ error: { code: "NOT_FOUND", message: "no node operation POST /_edge/told" } }, { status: 404, headers: { "x-appd": "1" } }); } };
    const it = library(roll, 2 + pick(24), { registry, older }), desks = Array.from({ length: 1 + pick(3) }, (_, n) => `${it.desk}-${n}`);
    const all = Array.from({ length: 1 + pick(14) }, () => change(desks[pick(desks.length)], 1 + pick(9), roll() < 0.15 ? "refused" : roll() < 0.1 ? "late" : "lent"));
    const before = all.map((one, i) => all.findLastIndex((other, n) => n < i && other.desk === one.desk)), heard = all.map(() => null), was = all.map(() => null);
    const hears = (i, outcome) => {
      if (!outcome?.is) { had.again += !!outcome; return; }
      const now = said(outcome);
      // It has the answer it had, if there was one.
      if (was[i]) { had.twice++; assert.deepEqual(now, was[i]); }
      heard[i] = was[i] = now;
    };
    /** Whoever has the node sends what waits there, as much as it likes at once. */
    async function sends(knows = true) {
      const waits = all.keys().filter((i) => !heard[i]).toArray(), list = [];
      for (const i of waits) if (list.length < 1 + pick(8) && (before[i] < 0 || heard[before[i]] || list.includes(before[i]))) list.push(i);
      if (!knows || (list.length === 1 && roll() < 0.7)) {
        had.alone++;
        const answer = await it.asks(by_itself(made(it.app, all[list[0]])));
        if (!answer) had.lost++; else hears(list[0], { is: answer.headers.get("x-appd-replay"), status: answer.status, answer: await answer.text() });
        return true;
      }
      const told = list.map((i) => ({ ...made(it.app, all[i]), after: list.includes(before[i]) ? [list.indexOf(before[i])] : [] }));
      const answer = await it.asks(tells(it.app, told, { within: pick(3) ? 5_000 : pick(200) }), list.length);
      if (!answer) { had.lost++; return true; }
      if (answer.status === 404) return false;
      if (answer.status === 503) { had.again++; return true; }
      const { became } = await answer.json();
      assert.deepEqual([answer.status, became.length], [200, list.length], JSON.stringify(became));
      // (Of two that the same comes after, the later one is not told of without the other.)
      list.forEach((i, n) => { if (!became[n]) had.short++; else assert.ok(!list.includes(before[i]) || became[list.indexOf(before[i])]?.is, "it was begun before what it comes after was over"); hears(i, became[n]); });
      return true;
    }
    try {
      await it.until((async () => {
        for (let knows = true; heard.includes(null); ) {
          knows = await sends(knows) && (knows || roll() < 0.3);
          if (roll() < 0.3) await nap(pick(1_500));
          // Another machine goes on with the node, from what the last one had written down: it does not know of what it heard at the end.
          if (roll() < 0.1) { had.moved++; const known = heard.keys().filter((i) => heard[i]).toArray(); for (const i of known.slice(pick(known.length + 1))) heard[i] = null; }
        }
      })());
      for (const desk of desks) {
        const mine = all.filter((one) => one.desk === desk), { answers, states } = wanted(mine);
        assert.deepEqual(mine.map((one) => was[all.indexOf(one)].slice(1)), answers);
        assert.deepEqual(it.has(desk), states.at(-1));
      }
    } catch (e) { throw new Error(`SEED=${seed}: ${e.message}`, { cause: e }); }
  }
  if (seeds >= 60) for (const [what, n] of Object.entries(had)) assert.ok(n > 0, `there was no history in which something was ${what}`);
  t.diagnostic(JSON.stringify(had));
});
