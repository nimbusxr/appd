// A node that passes on a change is given copies of what the change wrote, and of what the screen behind it read, in the same body as the
// answer: these and no others, each at least as new as the answer, and never in the way of the answer itself:
// node --test framework/host/copies.test.mjs (SEEDS: how many histories)
//
// The host is as it is (docs/adrs/0155, src/edge.ts, `forNode`), in processes that end at any moment (test-library.mjs). What a node does with
// them has tests of its own (framework/edge/src/node.rs), and so has the rule for two that cross on the way (framework/core/src/nodes.rs).
import assert from "node:assert/strict";
import { createHash, generateKeyPairSync, sign } from "node:crypto";
import { test } from "node:test";
import { forgets, library, nap } from "./test-library.mjs";
import { dice, unlessCancelled } from "./test-object.mjs";

const sha = (it) => createHash("sha256").update(it).digest("hex");
const key = () => { const { publicKey, privateKey } = generateKeyPairSync("ed25519"); return { public: publicKey.export({ format: "der", type: "spki" }).subarray(-32).toString("base64"), signs: (text) => sign(null, Buffer.from(text), privateKey).toString("base64") }; };
const building = key(), stranger = key(), origin = key();
const registry = {
  fleet: async () => ({ fleet: { turn: 1, nodes: [{ name: "building", key: building.public, scopes: ["main"] }], gone: [] }, holds: 1e9 }),
  originKey: async () => origin.public, signed: async (message) => ({ key: origin.public, signature: origin.signs(message) }),
};
let count = 0;
/** What somebody does through a node, as the node passes it on (framework/edge/src/node.rs, `through`): signed, all but who they are. */
function passes(app, path, body, more = {}, by = building) {
  const at = `/${app}${path}`, time = Date.now(), text = JSON.stringify(body);
  const signed = { "x-appd-node": by.public, "x-appd-time": `${time}`, "x-appd-asks": by.signs(`appd-node\n${time}\nPOST\n${at}\n${sha(text)}`) };
  return new Request(`http://here${at}`, { method: "POST", body: text, headers: { host: "here", "content-type": "application/json", "idempotency-key": `change-${++count}`, ...signed, "x-appd-copies": "enrolled", ...more } });
}
/** What a node tells or asks for itself. */
function hears(app, path, body) {
  const at = `/${app}${path}`, time = Date.now(), text = JSON.stringify(body);
  return new Request(`http://here${at}`, { method: "POST", body: text, headers: { host: "here", "content-type": "application/json", "x-appd-node": building.public, "x-appd-time": `${time}`, "x-appd-signature": building.signs(`appd-node\n${time}\nPOST\n${at}\n${sha(text)}`) } });
}
/** The answer, and what came behind it: each record's last name, with what is stored in it. */
async function parts(answer) {
  const long = answer.headers.get("x-appd-copies"), body = Buffer.from(await answer.arrayBuffer());
  const said = JSON.parse(body.subarray(0, long === null ? undefined : Number(long)).toString()), behind = long === null ? null : JSON.parse(body.subarray(Number(long)).toString());
  return { status: answer.status, said: said.answer ? { ...said.answer, then: said.then } : said, behind, has: behind && Object.fromEntries(behind.entities.map(({ name, state }) => [name.split("/").at(-1), state[0]?.value ?? null])) };
}
const calm = (more = {}) => library(() => 0.9, 0, { registry, copy: true, ...more });

test("behind the answer to a change is what it wrote, for the node that asked for it", async () => {
  const it = calm(), { desk } = it, asks = async (request) => parts(await it.until(it.asks(request)));
  const first = await asks(passes(it.app, "/main/loans", { desk, n: 2, how: "lent", key: "a" }));
  assert.deepEqual([first.status, first.said], [201, { total: 2, lines: 1 }]);
  assert.deepEqual([first.behind.generation, first.behind.refused], [1, []]);
  assert.deepEqual(first.has, { [`${desk}.count`]: 2, [`${desk}.lines`]: [{ key: "a", total: 2 }] });
  assert.ok(first.behind.entities.every(({ at: [life, writes] }) => typeof life === "string" && writes > 0), "it says how much of each it has seen");

  // Whoever does not ask for them has the answer, and so has whoever is no node, or did not sign that.
  const plain = (n, headers) => new Request(`http://here/${it.app}/main/loans`, { method: "POST", body: JSON.stringify({ desk, n, how: "lent", key: "b" }), headers: { host: "here", "content-type": "application/json", "idempotency-key": `change-${++count}`, ...headers } });
  const signed = passes(it.app, "/main/loans", { desk, n: 1, how: "lent", key: "b" }), other = new Request(signed.url, { method: "POST", headers: signed.headers, body: JSON.stringify({ desk, n: 5, how: "lent", key: "b" }) });
  const without = passes(it.app, "/main/loans", { desk, n: 1, how: "lent", key: "b" }); without.headers.delete("x-appd-copies");
  for (const [request, total] of [[plain(1), 3], [plain(1, { "x-appd-copies": "own" }), 4], [other, 9], [without, 10]]) {
    const { said, behind } = await asks(request);
    assert.deepEqual([said.total, behind], [total, null]);
  }
  // One that says the operator enrolled it, and is not: it hears so where it catches up.
  assert.equal((await asks(passes(it.app, "/main/loans", { desk, n: 1, how: "lent", key: "c" }, {}, stranger))).behind, null);
  // Refused, there is nothing to go with it.
  const refused = await asks(passes(it.app, "/main/loans", { desk, n: 1, how: "refused", key: "d" }));
  assert.deepEqual([refused.status, refused.said.error.message, refused.behind], [422, "nobody has it", null]);
});

test("a change that puts what is there already brings the record too, for the node may have an older copy", async () => {
  const it = calm(), { desk } = it, asks = async (request) => parts(await it.until(it.asks(request)));
  await asks(passes(it.app, "/main/loans", { desk, n: 5, how: "lent", key: "a" }));
  const { said, has } = await asks(passes(it.app, "/main/loans", { desk, n: 0, how: "lent", key: "b" }));
  assert.deepEqual([said.total, has[`${desk}.count`], has[`${desk}.lines`].length], [5, 5, 2]);
});

test("a kind of record that no node may have stays here", async () => {
  const it = calm({ copy: undefined }), { desk } = it, { status, behind } = await parts(await it.until(it.asks(passes(it.app, "/main/loans", { desk, n: 2, how: "lent", key: "a" }))));
  assert.deepEqual([status, behind.entities, behind.refused.map((name) => name.split("/").at(-1)).sort()], [201, [], [`${desk}.count`, `${desk}.lines`]]);
});

test("what the screen behind a change was made of comes too, and of a list of changes what all of them wrote", async () => {
  const it = calm(), { desk } = it, asks = async (request) => parts(await it.until(it.asks(request))), other = `${desk}-2`;
  await asks(passes(it.app, "/main/loans", { desk: other, n: 7, how: "lent", key: "a" }));
  const { said, has } = await asks(passes(it.app, "/main/loans", { desk, n: 2, how: "lent", key: "b" }, { "x-then": `/desk?of=${other},${desk}` }));
  assert.deepEqual([said.then, has[`${other}.count`], has[`${desk}.count`], Object.keys(has).length], [[7, 2], 7, 2, 3]);

  const list = [[desk, 3], [other, 1], [desk, 4]].map(([desk, n], i) => ({ key: `tap-${i}`, method: "POST", path: "/loans", body: JSON.stringify({ desk, n, how: "lent", key: `${i}` }) }));
  const { said: { answers }, has: all } = await asks(passes(it.app, "/_together", { scope: "main", asks: list }));
  assert.deepEqual([answers.map(({ status }) => status), all[`${desk}.count`], all[`${other}.count`], all[`${desk}.lines`].length], [[201, 201, 201], 9, 8, 3]);
});

test("a record that only another record asked comes too, whichever process has them", async () => {
  let next = 0.9;
  const it = library(() => { const now = next; next = 0.9; return now; }, 0, { registry, copy: true });
  // (The first of the three has the records itself.)
  for (const [n, process] of [0.1, 0.5, 0.9].entries()) {
    const desk = `${it.desk}-${n}`, to = `${desk}0`, asks = async (request) => { next = process; const said = it.asks(request); return parts(await it.until(said)); };
    const change = await asks(passes(it.app, "/main/loans", { desk, to, n: 3, how: "lent", key: "a" }));
    assert.deepEqual(change.has, { [`${desk}.count`]: 3, [`${desk}.lines`]: [{ key: "a", total: 3 }], [`${to}.count`]: 3 }, `process ${n}`);
    const { said, has } = await asks(passes(it.app, "/main/loans", { desk, n: 1, how: "lent", key: "b" }, { "x-then": `/desk?by=${desk}&to=${to}` }));
    assert.deepEqual([said.then, has[`${to}.count`]], [3, 3], `process ${n}`);
  }
});

test("where there are too many records, those of the change go before those of the screen, and an answer goes without rather than late", async () => {
  const it = calm(), { desk } = it, asks = async (request) => parts(await it.until(it.asks(request))), more = (n, from = 0) => Array.from({ length: n }, (_, i) => `${desk}-${from + i}`);
  const some = await asks(passes(it.app, "/main/loans", { desk, n: 1, how: "lent", key: "a", also: more(40) }, { "x-then": `/desk?of=${more(40, 100)}` }));
  assert.deepEqual([some.said.then.length, some.behind.entities.length], [40, 42]);
  const all = await asks(passes(it.app, "/main/loans", { desk, n: 1, how: "lent", key: "b", also: more(70) }));
  assert.deepEqual([all.status, all.behind], [201, null]);
  const much = await asks(passes(it.app, "/main/loans", { desk, n: 1, how: "lent", key: "x".repeat(300 * 1024) }));
  assert.deepEqual([much.status, much.behind], [201, null]);
});

test("on a server that has much to do they come all the same, and nobody waits longer than a second for them", async () => {
  // (Which nodes there are is asked when the change comes, and for the copies once more, where the answer holds for no time: that is what takes long here.)
  for (const [takes, comes] of [[300, true], [900, true], [5_000, false]]) {
    let asked = 0;
    const slow = { ...registry, fleet: async () => { if (asked++) await nap(takes); return { ...await registry.fleet(), holds: 0 }; } }, it = calm({ registry: slow }), from = Date.now();
    const { said, behind } = await parts(await it.until(it.asks(passes(it.app, "/main/loans", { desk: it.desk, n: 2, how: "lent", key: "a" })), 2)), took = Date.now() - from;
    assert.deepEqual([said.total, !!behind], [2, comes], `${takes} ms`);
    assert.ok(comes ? took >= takes : took >= 1_000 && took < 1_100, `${takes} ms: it took ${took}`);
  }
});

test("whatever ends in the middle, a copy is no older than the answer it came with, and says which of two is the newer", async (t) => {
  const seeds = Number(process.env.SEEDS ?? 60), first = Number(process.env.SEED ?? 1), had = { lost: 0, came: 0, without: 0, pairs: 0 };
  for (let seed = first; seed < first + seeds; seed++) {
    await unlessCancelled(t);
    forgets();
    const roll = dice(seed), pick = (n) => Math.floor(roll() * n), it = library(roll, 2 + pick(24), { registry, copy: true }), desks = Array.from({ length: 1 + pick(2) }, (_, n) => `${it.desk}-${n}`);
    const came = [], wanted = Object.fromEntries(desks.map((desk) => [desk, 0]));
    async function lends(i) {
      const desk = desks[pick(desks.length)], n = 1 + pick(9), body = { desk, n, how: "lent", key: `${i}` };
      wanted[desk] += n;
      for (let tries = 0; ; tries++) {
        assert.ok(tries < 200, "it is done at last");
        // (Where the process ended over what somebody else asked, nothing is answered: they wait so long, and ask again.)
        const asked = it.asks(passes(it.app, "/main/loans", body, { "idempotency-key": `loan-${i}`, ...(roll() < 0.5 ? { "x-then": `/desk?of=${desks}` } : {}) }));
        const answer = await Promise.race([asked, nap(20_000).then(() => null)]);
        if (!answer) { had.lost++; await nap(pick(400)); continue; }
        if (answer.status >= 500) { await nap(200 + pick(800)); continue; }
        const { status, said, behind } = await parts(answer);
        assert.equal(status, 201);
        had[behind ? "came" : "without"]++;
        for (const { name, state, at } of behind?.entities ?? []) {
          const total = name.endsWith(".count") ? state[0]?.value ?? 0 : null;
          if (total === null) continue;
          if (name.endsWith(`/${desk}.count`)) assert.ok(total >= said.total, `seed ${seed}: ${name} has ${total}, and the answer said ${said.total}`);
          // (Nobody has written it yet: then there is nothing to say of how often.)
          if (at) came.push({ name, total, life: at[0], writes: at[1] }); else assert.equal(total, 0);
        }
        return;
      }
    }
    await it.until(Promise.all(Array.from({ length: 2 + pick(10) }, async (_, i) => { await nap(pick(300)); await lends(i); })));
    for (const desk of desks) assert.equal(it.has(desk).total, wanted[desk], `seed ${seed}`);
    for (const a of came) for (const b of came) if (a.name === b.name && a.life === b.life && a.writes < b.writes) { had.pairs++; assert.ok(a.total <= b.total, `seed ${seed}: ${JSON.stringify([a, b])}`); }
  }
  assert.ok(had.came > seeds && had.pairs > seeds && had.lost > seeds / 4, JSON.stringify(had));
  t.diagnostic(JSON.stringify(had));
});

test("what a node counted in a scope before that was taken from it is taken, once, and it is given nothing for it", async () => {
  // It has done something in `main`, which it is not enrolled for any more. Until when that counts is said where it is enrolled (framework/core/src/nodes.rs).
  const left = (until) => ({ ...registry, fleet: async () => ({ fleet: { turn: 1, nodes: [{ name: "building", key: building.public, scopes: ["annex"], ...(until && { left: { main: until } }) }], gone: [] }, holds: 1e9 }) });
  for (const until of [null, Date.now() + 86_400_000]) {
    const it = calm({ registry: left(until), merge: { total: "counter" } }), { desk } = it, name = `${it.app}/main/book/${desk}.count`;
    const looks = async () => (await parts(await it.until(it.asks(new Request(`http://here/${it.app}/main/desk?of=${desk}`, { headers: { host: "here" } }))))).said[0];
    const docs = [{ name, schema: 1, doc: { keys: { total: { as: "counter", up: { [building.public]: 3 }, down: {} } } } }];
    const hands = async () => parts(await it.until(it.asks(hears(it.app, "/_edge/replica", { enrolled: true, sessions: {}, entities: [name], docs, reads: [] }))));
    const first = await hands(), again = await hands();
    assert.deepEqual([first.status, first.said.entities, first.said.refused, again.said.refused, await looks()], [200, [], [name], [name], until ? 3 : 0], JSON.stringify(first.said));
  }
});
