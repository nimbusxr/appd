// What a component asks outside is done once, whoever asks it: a node that decided alone, a machine that asks in the place of this host, or this host:
// node --test framework/host/outside.test.mjs (SEEDS: how many histories, SEED: from which on)
//
// The host is as it is (src/outside.ts, src/questions.ts, src/changes.ts), in processes that end at any moment (test-library.mjs). What is played are the systems outside,
// and the machines in the buildings, which keep to what is agreed: one writes a question down under its name before it asks it, and says what it heard when it is given
// that question again.
import assert from "node:assert/strict";
import { createHash, createPrivateKey, createPublicKey, sign } from "node:crypto";
import { test } from "node:test";
import { forgets, library, nap } from "./test-library.mjs";
import { dice, load, unlessCancelled } from "./test-object.mjs";

const { ask } = await load("core.ts");
const sha = (it) => createHash("sha256").update(it).digest("hex"), BY = "main/loans";
/** (The same in each run: which machine is asked first goes by its key.) */
const key = (of) => {
  const its = createPrivateKey({ format: "der", type: "pkcs8", key: Buffer.concat([Buffer.from("302e020100300506032b657004220420", "hex"), createHash("sha256").update(of).digest()]) });
  return { public: createPublicKey(its).export({ format: "der", type: "spki" }).subarray(-32).toString("base64"), signs: (text) => sign(null, Buffer.from(text), its).toString("base64") };
};
const origin = key("origin"), keys = ["first", "second", "third"].map(key), plain = key("plain"), removed = key("removed");
/** What the operator says of a machine: which systems it is to ask. */
const registryOf = (all) => ({
  fleet: async () => ({ fleet: { turn: all.turn ?? 1, nodes: [...all], gone: [removed.public] }, holds: all.turn ? 0 : 1e9 }),
  originKey: async () => origin.public, signed: async (message) => ({ key: origin.public, signature: origin.signs(message) }),
});
const enrolled = (n, asks = ["printer", "payments", "locks"]) => ({ name: `building-${n + 1}`, key: keys[n].public, scopes: ["main"], asks });
/** The provider for payments has an address here, and does a question once that has the same name. The printer has none here, and prints whatever it is told. The locks have
 *  none here either, and know the names. */
const config = { outside: { payments: { url: "https://payments.example", idempotent: true }, bank: { url: "https://bank.example" }, printer: {}, locks: { idempotent: true } } };

let count = 0;
const uuid = (n) => `00000000-0000-4000-8000-${n.toString(16).padStart(12, "0")}`;
/** What a loan has the desk ask outside: `asks`, each { system, says }. */
const loan = (desk, asks, more = {}) => { const id = uuid(++count); return { id, body: JSON.stringify({ desk, n: 1, key: id, asks, ...more }) }; };
/** The desk asks for each of them, and promises to undo what was done. What was certainly not asked it does without. `catches`: it goes on whatever it is told. */
async function does(ask, { method, args: [it] }) {
  if (method === "undoes") { await ask({ op: "outside", system: it.system, path: "/undo", body: it.says }); return null; }
  const { desk, n, key, asks, how, catches, silent } = it.body ?? {};
  if (!asks) return { status: 200, body: await ask({ op: "outside", system: it.query?.of ?? "printer", path: "/state", looks: true, body: null }) };
  const heard = [];
  for (const { system, says } of asks) {
    try {
      heard.push(await ask({ op: "outside", system, path: "/", body: says }));
      if (!silent) await ask({ op: "undo", entrypoint: "Loans", method: "undoes", args: [{ desk, system, says }] });
    } catch (e) {
      if (!e.message.startsWith("[503]") && !catches) throw e.message.startsWith("[504]") ? new Error(`[409] ${e.message}`) : e;
      heard.push(e.message);
    }
  }
  const total = await ask({ op: "entity", kind: "book", id: `${desk}.count`, method: "adds", args: [n] });
  if (how === "late") throw new Error("[409] somebody was quicker");
  return { status: 201, body: { heard, total, lines: await ask({ op: "entity", kind: "book", id: `${desk}.lines`, method: "writes", args: [{ key, total }] }) } };
}

/** What a node was told while it decided alone, as it brings it along. */
const told = (id, asks, heard) => asks.map(({ system, says }, n) => ({ by: BY, system, print: ask({ op: "outsidePrint", system, way: "changes", path: "/", body: says }), changes: true, name: nameOf(id, n), heard: heard[n] }));
const nameOf = (id, n, attempt = 0) => ask({ op: "outsidePassed", run: `${id}#${attempt}.0`, by: BY, n, scope: "main", way: "changes", system: "printer", to: {}, path: "/", body: null, elseAs: "" }).name;
const answer = (value) => ({ is: "answer", value }), NOTHING = { is: "nothing" };
/** A change as the node that made it sends it (framework/core/src/sign.rs, `replay_message`), a request that a node signed (`node_message`), and one that somebody
 *  makes themselves, or through a node. */
function made(app, { id, body }, outside, by = keys[0]) {
  const path = `/${app}/main/loans`, at = Date.now(), inputs = outside ? JSON.stringify({ outside }) : "";
  return new Request(`http://here${path}`, { method: "POST", body, headers: { host: "here", "content-type": "application/json", "x-appd-replay": id, "x-appd-made-at": `${at}`, "x-appd-node": by.public, "x-appd-inputs": Buffer.from(inputs).toString("base64"), "x-appd-signature": by.signs(`appd-replay\n${id}\n${at}\nPOST\n${path}\n${sha(body)}\n${sha(inputs)}`) } });
}
function says(app, what, body, by = keys[0]) {
  const path = `/${app}/_edge/${what}`, time = Date.now(), text = JSON.stringify(body);
  return new Request(`http://here${path}`, { method: "POST", body: text, headers: { host: "here", "content-type": "application/json", "x-appd-node": by.public, "x-appd-time": `${time}`, "x-appd-signature": by.signs(`appd-node\n${time}\nPOST\n${path}\n${sha(text)}`) } });
}
const direct = (app, { id, body }, by) => new Request(`http://here/${app}/main/loans`, { method: "POST", body, headers: { host: "here", "content-type": "application/json", "idempotency-key": id, ...(by && { "x-appd-node": by.public }) } });
/** What changes something the machine takes first, and does only if somebody still waits for it. */
const acts = ({ way }) => way === "changes";
const looking = (app, desk) => new Request(`http://here/${app}/main/desk?desk=${desk}`, { headers: { host: "here" } });
const sure = () => 0.9;
const became = async (response) => [response.headers.get("x-appd-replay"), response.status, await response.json().then((it) => it.error?.message ?? it)];

/** A library whose desk asks outside. `provider`: what the systems say that have an address here. `asked`: what they were asked. */
function starts(machines, provider = () => ({ paid: true })) {
  const asked = [], it = library(sure, 40, { registry: registryOf(machines), does, config, outside: async (url, { headers, body }) => { asked.push([url, JSON.parse(body ?? "null"), headers["idempotency-key"]]); return Response.json(provider(url, JSON.parse(body ?? "null"))); } });
  const claims = async () => (await it.lists((one) => one.claims())).flat();
  const takes = async (n, { name }) => (await it.asks(says(it.app, "takes", { name }, keys[n]))).status;
  /** A machine asks what there is until this is `over`, and does with each question what `hears` says. */
  const works = (n, hears, given = []) => {
    const on = { given, over: false };
    on.ends = (async () => {
      while (!on.over) {
        const { questions } = await (await it.asks(says(it.app, "asked", { wait: 2_000 }, keys[n]))).json();
        for (const question of questions) { if (acts(question)) assert.equal(await takes(n, question), 200); given.push(question); const heard = await hears(question); if (heard) assert.equal((await it.asks(says(it.app, "answered", { name: question.name, heard }, keys[n]))).status, 200); }
      }
    })();
    return on;
  };
  return { it, asked, claims, works, takes, does: async (request) => became(await it.until(it.asks(request))) };
}
const some = (system, n) => ({ system, says: { n } });

test("what a node was told while it decided alone is told again, and nobody is asked", async () => {
  const { it, asked, claims, does } = starts([enrolled(0)]), asks = [some("payments", 7), some("printer", 1)], one = loan(it.desk, asks);
  const request = () => made(it.app, one, told(one.id, asks, [answer({ paid: 7 }), answer("printed")]));
  const said = ["applied", 201, { heard: [{ paid: 7 }, "printed"], total: 1, lines: 1 }];
  assert.deepEqual(await does(request()), said);
  assert.deepEqual(await does(request()), said);
  assert.deepEqual([asked, await claims()], [[], []]);
  // One that was certainly not asked there, and one of which nobody knows, and which may be asked again: under the name it had.
  const more = [some("printer", 2), some("payments", 8)], other = loan(it.desk, more), list = told(other.id, more, [{ is: "refusal", message: "[503] offline" }, NOTHING]);
  assert.deepEqual(await does(made(it.app, other, list)), ["applied", 201, { heard: ["[503] offline", { status: 200, body: { paid: true } }], total: 2, lines: 2 }]);
  assert.deepEqual([asked, await claims()], [[["https://payments.example/", { n: 8 }, list[1].name]], []]);
});

test("what comes to something else than there is a claim, whatever the component makes of it", async () => {
  for (const catches of [false, true]) {
    const { it, asked, claims, does } = starts([enrolled(0)]), one = loan(it.desk, [some("payments", 8), some("bank", 1)], { catches });
    const [is, status] = await does(made(it.app, one, told(one.id, [some("payments", 7)], [answer({ paid: 7 })])));
    assert.deepEqual([is, status, asked, it.has().total], ["refused", 409, [], catches ? 1 : 0]);
    const [claim, ...others] = await claims();
    assert.deepEqual([claim.id, claim.state, others], [one.id, "refused", []]);
    assert.match(claim.reason, /asked something else where this was done first.*"payments" was asked, and answered \{"paid":7\}/);
  }
});

test("what was asked there and not here is a claim of its own, and the change stands", async () => {
  const { it, asked, claims, does } = starts([enrolled(0)]), one = loan(it.desk, [some("payments", 7)]), was = [some("payments", 7), some("printer", 1)], request = () => made(it.app, one, told(one.id, was, [answer("paid"), NOTHING]));
  assert.equal((await does(request()))[0], "applied");
  const [claim, ...others] = await claims();
  assert.deepEqual([asked, others, claim.state, claim.path, claim.body], [[], [], "refused", "/loans", one.body]);
  assert.ok(claim.id.startsWith(`${one.id}~0~`));
  assert.match(claim.reason, /there "printer" was asked, and nobody knows whether it did it$/);
  // Somebody has looked. It stays so, however often the node sends the change, and it is not carried out again.
  await it.lists((list) => list.settle(claim.id, "robin"));
  assert.equal((await does(request()))[0], "applied");
  assert.deepEqual(await claims(), []);
  const [kept] = (await it.lists((list) => list.claim(claim.id))).filter(Boolean);
  assert.deepEqual([kept.brought, kept.claim.settledBy], [null, "robin"]);
});

test("where a change is refused the person hears what had been done, and what was undone is asked anew if it is carried out after all", async () => {
  const { it, asked, claims, does } = starts([enrolled(0)]), asks = [some("payments", 7)], late = loan(it.desk, asks, { how: "late" }), silent = loan(it.desk, asks, { how: "late", silent: true });
  assert.deepEqual((await does(made(it.app, late, told(late.id, asks, [answer("paid")])))).slice(0, 2), ["refused", 409]);
  // It was undone here, so there is nothing more to say of it.
  assert.deepEqual(asked.map(([url, body]) => [url, body]), [["https://payments.example/undo", { n: 7 }]]);
  assert.deepEqual((await claims()).map(({ reason }) => reason), ["somebody was quicker"]);
  await it.until(it.again(late.id));
  assert.deepEqual(asked.slice(1).map(([url, , name]) => [url, name]), [["https://payments.example/", nameOf(late.id, 0, 1)], ["https://payments.example/undo", asked[2][2]]]);
  assert.notEqual(asked[2][2], asked[0][2]);

  assert.equal((await does(made(it.app, silent, told(silent.id, asks, [answer("paid")]))))[0], "refused");
  assert.match((await claims())[1].reason, /^somebody was quicker: .*"payments" was asked, and answered "paid"$/);
  // What nobody undid is not asked once more.
  await it.until(it.again(silent.id));
  assert.equal(asked.length, 3);
});

test("what was printed there for a change that is refused here stands in its claim, in the words of the core, however often it is sent", async () => {
  const { it, asked, claims, works, does } = starts([enrolled(0)]), asks = [some("printer", 12)], one = loan(it.desk, asks, { how: "late", silent: true }), list = told(one.id, asks, [answer("slip 12")]);
  const printer = works(0, () => answer("another slip"));
  // The component asks for the same here, is told that it was printed, and only then somebody turns out to have been quicker.
  assert.deepEqual(await does(made(it.app, one, list)), ["refused", 409, "somebody was quicker"]);
  const words = ask({ op: "outsideLeft", all: list, used: [] }), [claim] = await claims();
  assert.match(words, /"printer" was asked, and answered "slip 12"$/);
  assert.deepEqual([claim.id, claim.state, claim.reason], [one.id, "refused", `somebody was quicker: ${words}`]);
  assert.deepEqual(await does(made(it.app, one, list)), ["refused", 409, "somebody was quicker"]);
  printer.over = true; await it.until(printer.ends);
  assert.deepEqual([(await claims()).length, asked.length, printer.given.length], [1, 0, 0]);
});

test("what a machine was not enrolled to ask is not believed, and a change that nobody is signed in for says what was done", async () => {
  const { it, asked, claims, does } = starts([enrolled(0, ["printer"])]), asks = [some("payments", 7)], one = loan(it.desk, asks), gone = loan(it.desk, asks);
  assert.deepEqual((await does(made(it.app, one, told(one.id, asks, [answer("paid")])))).slice(0, 2), ["refused", 403]);
  assert.deepEqual((await does(made(it.app, gone, told(gone.id, asks, [answer("paid")]), removed))).slice(0, 2), ["refused", 403]);
  const [first, second] = await claims();
  assert.match(first.reason, /"payments" was asked to change something there/);
  assert.match(second.reason, /^made on a device the operator has removed since: "payments" was asked/);
  assert.deepEqual([asked, it.has().total], [[], 0]);
});

test("a change that was done here before the node said that it had done it too", async () => {
  // The node did not hear the answer, and asked by itself: of a provider that knows the names, and of a printer that does not.
  const { it, asked, claims, works, does } = starts([enrolled(0), enrolled(1)]), asks = [some("payments", 7), some("printer", 1)];
  for (const [who, left] of [[0, false], [1, true]]) {
    const one = loan(it.desk, asks), on = works(who, () => answer("printed"));
    assert.equal((await does(direct(it.app, one, keys[0])))[1], 201);
    on.over = true; await it.until(on.ends);
    const id = ask({ op: "once", scope: "main", token: "", key: one.id, method: "POST", path: "/loans", body: one.body }).id, there = { ...one, id }, list = told(id, asks, [answer("paid"), answer("printed")]);
    assert.equal((await does(made(it.app, there, list)))[0], "applied");
    assert.equal((await does(made(it.app, there, list)))[0], "applied");
    const all = (await claims()).filter((claim) => claim.id.startsWith(id));
    assert.equal(all.length, left ? 1 : 0);
    if (left) assert.match(all[0].reason, /and there "printer" was asked, and answered "printed"$/);
  }
  assert.deepEqual(asked.map(([url]) => url), ["https://payments.example/", "https://payments.example/"]);
});

test("of two nodes that did the same, what the second one asked of a system that does not know the names is a claim", async () => {
  const { it, claims, does } = starts([enrolled(0), enrolled(1)]), asks = [some("payments", 7), some("printer", 1)], one = loan(it.desk, asks), list = told(one.id, asks, [answer("paid"), answer("printed")]);
  for (const n of [0, 1, 1, 0]) assert.equal((await does(made(it.app, one, list, keys[n])))[0], "applied");
  const [claim, ...others] = await claims();
  assert.deepEqual([claim.node, others], [keys[1].public, []]);
  assert.match(claim.reason, /there "printer" was asked, and answered "printed"$/);
});

test("a system without an address here is asked by a machine that was enrolled to: that one alone, unless it says that it did not", async () => {
  const { it, asked, claims, works, does } = starts([enrolled(0), enrolled(1, ["locks"]), enrolled(2)]), printed = ({ body }) => answer(body ? `${body.n} printed` : "it is on"), both = [works(2, printed), works(1, () => answer("locked"))];
  assert.deepEqual(await does(direct(it.app, loan(it.desk, [some("printer", 1), some("locks", 2)]))), [null, 201, { heard: ["1 printed", "locked"], total: 1, lines: 1 }]);
  assert.deepEqual(both[0].given.map(({ name, ...question }) => question), [{ scope: "main", by: BY, system: "printer", way: "changes", path: "/", body: { n: 1 }, idempotent: false }]);
  // The one that the request came by is asked first, and the next only where that one was certainly not asked.
  const first = works(0, ({ body }) => !body ? NOTHING : body.n === 2 ? { is: "refusal", message: "[503] the printer is off" } : NOTHING);
  assert.deepEqual((await does(direct(it.app, loan(it.desk, [some("printer", 2)]), keys[0])))[2].heard, ["2 printed"]);
  assert.deepEqual([first.given.length, both[0].given.length], [1, 2]);
  const [, status, why] = await does(direct(it.app, loan(it.desk, [some("printer", 3)]), keys[0]));
  assert.deepEqual([status, why, first.given.length, both[0].given.length], [409, '[504] unknown: "printer" was asked and did not answer, so nobody knows whether it was done', 2, 2]);
  // Whoever only looks is told so if it does not answer.
  assert.deepEqual(await does(looking(it.app, it.desk)), [null, 504, '"printer" does not answer']);
  first.over = true; await it.until(first.ends); await it.until(nap(8_000));
  assert.deepEqual(await does(looking(it.app, it.desk)), [null, 200, "it is on"]);
  for (const on of both) on.over = true;
  await it.until(Promise.all(both.map((on) => on.ends)));
  // Nobody is there: it is certainly not asked, and it goes on without.
  const from = Date.now();
  assert.deepEqual((await does(direct(it.app, loan(it.desk, [some("printer", 4)]))))[2].heard, ['[503] offline: no machine that asks "printer" is connected']);
  assert.ok(Date.now() - from < 10_000, `${Date.now() - from}`);
  assert.deepEqual([asked, await claims()], [[], []]);
});

test("a machine that took a question and is gone may have done it: nobody else is asked, and nobody goes on without, until it is back", async () => {
  const { it, claims, works, does } = starts([enrolled(0), enrolled(1)]), one = loan(it.desk, [some("printer", 1)]);
  const first = works(0, () => { first.over = true; return null; });
  assert.equal((await does(direct(it.app, one, keys[0])))[1], 503);
  await it.until(first.ends);
  const other = works(1, () => answer("printed by another"));
  await it.until(nap(30_000));
  assert.equal((await does(direct(it.app, one, keys[0])))[1], 503);
  const back = works(0, () => answer("printed"));
  await it.until(nap(30_000));
  assert.deepEqual(await does(direct(it.app, one, keys[0])), [null, 201, { heard: ["printed"], total: 1, lines: 1 }]);
  for (const on of [other, back]) on.over = true;
  await it.until(Promise.all([other.ends, back.ends]));
  assert.deepEqual([first.given.length, other.given, back.given.map(({ name }) => name), await claims()], [1, [], [first.given[0].name], []]);
});

test("a machine that took a question and never says what it heard is waited for until it is removed, and then nobody knows", async () => {
  for (const gone of [(all) => all.shift(), (all) => { all[0] = enrolled(0, []); }]) {
    const all = Object.assign([enrolled(0), enrolled(1)], { turn: 1 }), { it, claims, works, does } = starts(all), one = loan(it.desk, [some("printer", 1)]);
    const both = [works(0, () => null), works(1, () => answer("printed"))];
    for (let n = 0; n < 2; n++) assert.equal((await does(direct(it.app, one, keys[0])))[1], 503);
    gone(all); all.turn++; both[0].over = true;
    // Nobody else is asked: it may be printed. And that is said to whoever asks again, and to whoever looks after the application.
    assert.deepEqual((await does(direct(it.app, one, keys[0]))).slice(1), [409, '[504] unknown: "printer" was asked and did not answer, so nobody knows whether it was done']);
    const [claim, ...more] = await claims();
    assert.match(claim.reason, /^it was answered with 409\. An earlier run of it did not get to its end/);
    assert.deepEqual([both[1].given, more], [[], []]);
    both[1].over = true; await it.until(both[1].ends);
  }
});

test("a machine is given something only if it was enrolled to ask, and says what it heard only of what it was given", async () => {
  const { it, does } = starts([enrolled(0), { ...enrolled(1), asks: undefined }]), asks = async (...of) => { const answer = await it.until(it.asks(says(it.app, ...of))); return [answer.status, await answer.json()]; };
  for (const by of [keys[1], plain]) for (const what of ["asked", "takes", "answered"]) assert.deepEqual((await asks(what, {}, by)).flatMap((it) => it.error?.code ?? it), [403, "NOT_ENROLLED"]);
  const from = Date.now();
  assert.deepEqual(await asks("asked", { wait: 1_500 }), [200, { questions: [] }]);
  assert.ok(Date.now() - from >= 1_500);
  for (const what of ["takes", "answered"]) assert.deepEqual((await asks(what, { name: "a", heard: answer(1) })).flatMap((it) => it.error?.code ?? it), [404, "NOT_ASKED"]);
  assert.equal((await asks("takes", {}))[1].error.code, "BAD_ANSWER");
  for (const heard of [undefined, null, {}, { is: "answer" }, { is: "refusal" }, { is: "late" }]) assert.deepEqual((await asks("answered", { name: "a", heard }))[1].error.code, "BAD_ANSWER");
  // One that nobody waits for any more is given to nobody.
  assert.equal((await does(looking(it.app, it.desk)))[1], 503);
  assert.deepEqual(await asks("asked", { wait: 100 }), [200, { questions: [] }]);
});

test("a question that was sent into a line that is gone was certainly not asked: who waits is told that nobody is there, and it is not done later", async () => {
  const { it, claims, works, takes, does } = starts([enrolled(0), enrolled(1, ["locks"])]), lost = [];
  // The origin takes the machine to be there, and what it sends goes nowhere.
  const poll = it.asks(says(it.app, "asked", { wait: 10_000 })).then(async (said) => lost.push(...(await said.json()).questions));
  await it.until(nap(100));
  const from = Date.now(), one = loan(it.desk, [some("printer", 1)]);
  assert.deepEqual((await does(direct(it.app, one)))[2].heard, ['[503] offline: no machine that asks "printer" is connected']);
  await it.until(poll);
  assert.ok(Date.now() - from < 10_000, `${Date.now() - from}`);
  // It comes out of the line after all, and the machine is told not to do it. Nor is it given to it again.
  assert.deepEqual([lost.map(({ body }) => body), await it.until(takes(0, lost[0]))], [[{ n: 1 }], 404]);
  const back = works(0, () => answer("printed"));
  await it.until(nap(30_000));
  assert.deepEqual([back.given, (await does(direct(it.app, one)))[2].heard], [[], ['[503] offline: no machine that asks "printer" is connected']]);
  // What is new it does.
  assert.deepEqual((await does(direct(it.app, loan(it.desk, [some("printer", 2)]))))[2].heard, ["printed"]);
  back.over = true; await it.until(back.ends);
  assert.deepEqual(await claims(), []);
});

/** A library that asks a service for texts, which takes only `takes`. What was asked, with which key and under which name, and what was said to whoever runs this. */
async function texts({ key, kept, before = {}, takes, says = () => null, older = false }) {
  const asked = [], lines = [], warn = console.warn;
  const registry = { ...registryOf([]), secret: async (name) => kept[name] ?? null, several: async (all) => all.map(([, name]) => kept[name] ?? null), ...(!older && { secretsBefore: async (names) => names.map((name) => before[name] ?? null) }) };
  if (older) registry.secretsBefore = async () => { throw new TypeError('The RPC receiver does not implement the method "secretsBefore".'); };
  const it = library(sure, 40, { registry, does, config: { outside: { texts: { url: "https://texts.example", key } } }, outside: async (_, { headers, body }) => {
    const with_ = headers.authorization.slice(7);
    asked.push([with_, headers["idempotency-key"], body]);
    return says(with_) ?? (takes.includes(with_) ? Response.json({ sent: true }) : Response.json({ error: { message: `"${with_.length}" is no key here` } }, { status: 401 }));
  } });
  console.warn = (line) => lines.push(line);
  try {
    const [, status, body] = await became(await it.until(it.asks(direct(it.app, loan(it.desk, [some("texts", 1)])))));
    assert.ok(!Object.values({ ...kept, ...before }).some((value) => value && lines.join().includes(value)), "no key is in what is said to whoever runs this");
    assert.ok(asked.every(([, name, what]) => name === asked[0][1] && what === asked[0][2]), "it is the same question, under the same name");
    return { status, body, keys: asked.map(([with_]) => with_), lines: lines.map((line) => JSON.parse(line).message) };
  } finally { console.warn = warn; }
}
const secret = (name) => ({ $secret: name });

test("a new key that is not taken is noticed by whoever runs this, and by nobody else: the one from before is tried, and then the next of the list", async () => {
  const kept = { "texts/key": "key-new", "texts/backup-key": "key-backup" }, before = { "texts/key": "key-old" };
  const one = secret("texts/key"), both = [one, secret("texts/backup-key")];
  // As ever, where the first is taken: nothing else is asked, nor looked up.
  assert.deepEqual(await texts({ key: one, kept, takes: ["key-new", "key-old"], older: true }).then(({ status, keys, lines }) => [status, keys, lines]), [201, ["key-new"], []]);
  const went = await texts({ key: one, kept, before, takes: ["key-old"] });
  assert.deepEqual([went.status, went.keys], [201, ["key-new", "key-old"]]);
  assert.deepEqual(went.lines, ['"texts" does not take the key it is asked with, "texts/key": it is asked again with what "texts/key" was before it was changed']);
  assert.deepEqual((await texts({ key: both, kept, before, takes: ["key-backup"] })).keys, ["key-new", "key-old", "key-backup"]);
  assert.deepEqual((await texts({ key: [both[1], one], kept, before, takes: ["key-old"] })).keys, ["key-backup", "key-new", "key-old"]);
  // It takes none: then the loan is refused as it always was, in the words that belong to the first.
  const none = await texts({ key: both, kept, before, takes: [] });
  assert.deepEqual([none.status, none.body, none.keys], [401, '"7" is no key here', ["key-new", "key-old", "key-backup"]]);
});

test("only that a key is not taken has another one tried, and while servers are given a new appd there may be none", async () => {
  const kept = { "texts/key": "key-new" }, before = { "texts/key": "key-old" }, key = secret("texts/key");
  for (const status of [400, 403, 404]) {
    const it = await texts({ key, kept, before, takes: ["key-old"], says: () => Response.json({ error: { message: "no" } }, { status }) });
    assert.deepEqual([it.status, it.keys, it.lines], [status, ["key-new"], []]);
  }
  // It is busy once, and is asked again with the same.
  let busy = 1;
  assert.deepEqual((await texts({ key, kept, before, takes: ["key-new"], says: () => (busy-- > 0 ? new Response("", { status: 503 }) : null) })).keys, ["key-new", "key-new"]);
  const older = await texts({ key, kept, before, takes: ["key-old"], older: true });
  assert.deepEqual([older.status, older.keys], [401, ["key-new"]]);
});

test("a key that is changed while somebody asks is the one they go on with", async () => {
  const kept = { "texts/key": "key-old" }, before = {};
  const it = await texts({ key: secret("texts/key"), kept, before, takes: ["key-new"], says: () => { if (kept["texts/key"] === "key-old") Object.assign(before, { "texts/key": "key-old" }), kept["texts/key"] = "key-new"; return null; } });
  assert.deepEqual([it.status, it.keys], [201, ["key-old", "key-new"]]);
});

test("whatever ends in the middle, nothing is done twice, what was done stays or is undone, and of what is neither somebody hears", async (t) => {
  const seeds = Number(process.env.SEEDS ?? 300), first = Number(process.env.SEED ?? 1), had = { alone: 0, both: 0, passed: 0, undone: 0, again: 0, unknown: 0, off: 0, claims: 0, besides: 0, other: 0, ended: 0, lost: 0, late: 0 };
  for (let seed = first; seed < first + seeds; seed++) {
    await unlessCancelled(t);
    forgets(count = seed * 1_000);
    const roll = dice(seed), pick = (n) => Math.floor(roll() * n), chance = (p) => roll() < p, names = (system) => system !== "printer";
    /** How often each thing was done in the world, less how often it was undone. (No two questions of a history say the same.) */
    const done = new Map(), about = ({ system, says }) => `${system} ${JSON.stringify(says)}`, times = (what) => done.get(what) ?? 0;
    const happens = (path, system, says) => done.set(about({ system, says }), times(about({ system, says })) + (path === "/undo" ? -1 : 1));
    /** What a system says that knows the names, whoever asks it. */
    const known = new Map(), knows = (name, path, system, says) => { if (!known.has(name)) { known.set(name, { ok: known.size }); happens(path, system, says); } return known.get(name); };
    const machines = Array.from({ length: 1 + pick(3) }, (_, n) => ({ n, away: 0, off: chance(0.2), written: new Map() }));
    const it = library(roll, 20 + pick(80), {
      registry: registryOf(machines.map(({ n }) => enrolled(n))), does, config,
      outside: async (url, { headers, body }) => {
        if (chance(0.1)) throw new Error("nobody answers");
        const said = knows(headers["idempotency-key"], new URL(url).pathname, "payments", JSON.parse(body));
        if (chance(0.1)) throw new Error("the answer was lost");
        return Response.json(said);
      },
    });
    /** A machine does what it is asked as it was agreed: it writes it down first, and says the same of it each time. */
    const hears = (machine, { name, system, path, body, idempotent }) => {
      const { written } = machine, was = written.get(name);
      if (was && !(idempotent && was.is === "nothing")) return was;
      if (machine.off) { had.off++; return { is: "refusal", message: `[503] "${system}" is off` }; }
      const heard = (it) => { written.set(name, it); return it; };
      heard(NOTHING);
      if (idempotent) return chance(0.1) ? NOTHING : heard(answer(knows(name, path, system, body)));
      // (What is to be undone it always hears of: otherwise it is tried for a day, and is a person's then.)
      if (path !== "/undo" && chance(0.08)) { had.unknown++; if (chance(0.5)) happens(path, system, body); return NOTHING; }
      happens(path, system, body);
      return heard(answer({ done: name.slice(0, 6) }));
    };
    let calm = false, over = false;
    const works = async (machine) => {
      const by = keys[machine.n];
      while (!over) {
        if (Date.now() < machine.away) { await nap(200); continue; }
        const said = await it.asks(says(it.app, "asked", { wait: 100 + pick(5_000) }, by), 4);
        if (!said) await nap(pick(400));
        if (!calm && chance(0.03)) { machine.away = Date.now() + pick(15_000); continue; }
        if (said?.status !== 200) continue;
        for (const question of (await said.json()).questions) {
          // (Now and then it goes into a line that is gone, or takes long to get here.)
          if (!calm && chance(0.05)) { had.lost++; continue; }
          if (chance(0.1)) await nap(pick(6_000));
          if (acts(question)) {
            const took = await it.asks(says(it.app, "takes", { name: question.name }, by), 3);
            if (took?.status !== 200) { had.late++; continue; }
          }
          had.passed++;
          const heard = hears(machine, question);
          if (chance(0.1)) await nap(pick(6_000));
          // (Now and then nobody hears what it did, until it is given that question again.)
          for (let n = 0; n < 3 && !chance(0.05); n++) if (await it.asks(says(it.app, "answered", { name: question.name, heard }, by), 3)) break;
        }
        machine.off = !calm && (chance(0.03) ? !machine.off : machine.off);
      }
    };
    // Each change is made here (`direct`), at a node that decides alone, or at one that had passed it on first and heard nothing. `there`: what that node asked for, which may be
    // something else: with other words, less or more.
    const desk = `${it.desk}-1`, changes = Array.from({ length: 1 + pick(4) }, (_, c) => {
      const asks = Array.from({ length: 1 + pick(3) }, (_, i) => some(["payments", "printer", "printer", "locks"][pick(4)], c * 100 + i)), how = chance(0.15) ? "late" : undefined, silent = chance(0.15);
      const kind = ["direct", "alone", "alone", "both"][pick(4)], node = machines[pick(machines.length)], one = loan(desk, asks, { how, silent });
      const there = kind !== "alone" ? asks : asks.flatMap((it, i) => (chance(0.08) ? [some(it.system, c * 100 + 50 + i)] : chance(0.05) ? [] : [it])).concat(chance(0.08) ? [some("printer", c * 100 + 90)] : []);
      return { ...one, id: kind === "alone" ? one.id : ask({ op: "once", scope: "main", token: "", key: one.id, method: "POST", path: "/loans", body: one.body }).id, key: one.id, asks, silent, kind, node, there, told: [], became: null };
    });
    /** Somebody sends it until it became something, or for so many times. */
    const sends = async (one, request, most = Infinity) => {
      for (let n = 0; n < most && !one.became; n++) {
        const said = await it.asks(request(), 6), replay = said?.headers.get("x-appd-replay");
        if (!said) had.ended++; else if (said.status === 503) had.again++; else if (replay || one.kind === "direct") Object.assign(one, { became: replay ?? (said.status < 400 ? "applied" : "refused"), said: await said.json() });
        if (!one.became) await nap(pick(1_000));
      }
    };
    const makes = async (one) => {
      const { id, key, body, kind, node, there } = one, by = keys[node.n];
      await nap(pick(3_000));
      if (kind !== "alone") await sends(one, () => direct(it.app, { id: key, body }, kind === "both" || chance(0.5) ? by : undefined), kind === "both" ? 1 + pick(3) : Infinity);
      if (kind === "direct") return;
      had[kind]++;
      one.told = told(id, there, there.map(({ system, says }, n) => hears(node, { name: nameOf(id, n), system, path: "/", body: says, idempotent: names(system) })));
      await sends(one, () => made(it.app, one, one.told, by));
    };
    try {
      const undos = async () => (await it.lists((list) => list.ctx.storage.sql.exec("SELECT COUNT(*) AS n FROM undos").toArray()[0].n)).some((n) => n);
      await it.until((async () => {
        const all = machines.map(works);
        await Promise.all(changes.map(makes));
        calm = true;
        for (let n = 0; await undos(); n++) { assert.ok(n < 4_000, "something is still to be undone"); await nap(1_000); }
        over = true;
        await Promise.all(all);
      })());
      const claims = (await it.lists((one) => one.claims())).flat();
      for (const one of changes) {
        const { id, kind, asks, there, became, said } = one, mine = claims.filter((claim) => claim.id === id || claim.id.startsWith(`${id}~`)), all = new Map([...asks, ...there].map((it) => [about(it), it.system]));
        had.claims += mine.length; had.besides += mine.filter((claim) => claim.id !== id).length;
        for (const [what, system] of all) {
          const n = asks.findIndex((it) => about(it) === what), stands = became === "applied" && n >= 0 && typeof said.heard[n] !== "string", much = times(what);
          if (much === (stands ? 1 : 0)) continue;
          // What the component did here and never said how to undo is its own affair.
          if (became === "refused" && one.silent && much === 1 && ["refusal", undefined].includes(one.told[there.findIndex((it) => about(it) === what)]?.heard.is)) continue;
          had.other++;
          const why = `${what} of ${kind} ${id}, which was ${became}, was done ${much} times: ${JSON.stringify([one, mine], null, 1)}`;
          // Of anything else a person hears, or whoever made the change: that nobody knows.
          assert.ok(mine.some(({ reason }) => reason?.includes(`"${system}"`)) || (kind !== "alone" && became === "refused" && said.error.message.includes("unknown")), why);
          // And twice it was done only where a node did it that had passed it on before, and this host had another machine do it then, for a system that knows no names.
          assert.ok(much < 2 || (kind === "both" && !names(system)), why);
        }
        // Nobody is called for nothing. (Unless it was refused here before the node said that it had done it too: which question it was that was undone here is not known.)
        for (const claim of mine) if (claim.id !== id && !(kind === "both" && became === "refused")) assert.ok(claim.reason.includes("nobody knows") || [...all].some(([what, system]) => claim.reason.includes(`"${system}"`) && times(what)), `a claim for nothing: ${claim.reason}`);
      }
      had.undone += [...done.values()].filter((n) => !n).length;
    } catch (e) { throw new Error(`SEED=${seed}: ${e.message}`, { cause: e }); } finally { over = true; }
  }
  if (seeds >= 300) for (const [what, n] of Object.entries(had)) assert.ok(n > 0, `there was no history in which something was ${what}`);
  t.diagnostic(JSON.stringify(had));
});
