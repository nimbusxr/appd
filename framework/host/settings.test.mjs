// What an operator changes while appd runs counts from the answer on, everywhere: node --test framework/host/settings.test.mjs
//
// These are the registry, the supervisors, the door of the management API and what each thread keeps of a component's configuration, as they are
// (src/registry.ts, src/supervisor.ts, src/manage.ts, src/runtime.ts; docs/adrs/0160), with a clock of their own: what is asked is on its way for as long as it likes,
// and whoever is asked may be gone just then.
import assert from "node:assert/strict";
import { createHash, generateKeyPairSync, randomUUID, sign } from "node:crypto";
import { afterEach, beforeEach, test } from "node:test";
import { dice, load, stored, unlessCancelled } from "./test-object.mjs";

const FILES = ["registry.ts", "supervisor.ts", "manage.ts", "runtime.ts", "core.ts"], [{ ask, Management, Registry, Supervisor }, ...threads] = [await load(FILES), await load(FILES), await load(FILES)];
const SEEDS = Number(process.env.SEEDS ?? 20), SECOND = 1_000;

const real = { now: Date.now, setTimeout: globalThis.setTimeout, clearTimeout: globalThis.clearTimeout, warn: console.warn };
let now, waiting, order, over;
beforeEach(({ signal }) => {
  now = Date.UTC(2027, 0, 5, 9); waiting = new Map(); order = 0; over = signal;
  Date.now = () => now;
  globalThis.setTimeout = (what, ms = 0, ...more) => { waiting.set(++order, { at: now + Math.ceil(Math.max(0, ms)), what: () => what(...more) }); return order; };
  globalThis.clearTimeout = (one) => { waiting.delete(one); };
  console.warn = () => {};
});
afterEach(() => { Date.now = real.now; console.warn = real.warn; Object.assign(globalThis, { setTimeout: real.setTimeout, clearTimeout: real.clearTimeout }); });
const wait = (ms) => new Promise((on) => { globalThis.setTimeout(on, ms); });
const turns = async (n) => { while (n-- > 0) await new Promise((on) => setImmediate(on)); };
/** Time goes by until this is done, from one thing that waits to the next. */
async function until(work) {
  let done = false;
  const said = work.finally(() => { done = true; });
  said.catch(() => {});
  for (await turns(2); !done; await turns(2)) {
    over.throwIfAborted();
    const next = [...waiting].reduce((a, b) => (a && (a[1].at < b[1].at || (a[1].at === b[1].at && a[0] < b[0])) ? a : b), null);
    if (!next) continue;
    now = Math.max(now, next[1].at);
    waiting.delete(next[0]);
    next[1].what();
  }
  return said;
}

/** One instance of appd: its registry, a supervisor for each application, and what any thread finds them by. `slow`: how long a question is on its way, and its
 *  answer. `gone`: whether whoever is asked cannot be reached. `older`: the questions that a supervisor or the registry does not know, as it runs in an older appd still. */
function instance({ slow = () => 0, gone = () => false, older = [] } = {}) {
  const it = { older, kept: new Map(), objects: new Map() };
  const made = (name, Of) => {
    if (!it.objects.has(name)) {
      const kept = stored(), { storage } = kept;
      const put = async (key, value) => { for (const [k, v] of typeof key === "object" ? Object.entries(key) : [[key, value]]) storage.kv.put(k, v); };
      it.kept.set(name, kept);
      it.objects.set(name, new Of({ id: name, storage: { ...storage, put }, waitUntil: () => {}, blockConcurrencyWhile: (does) => does(), abort: (why) => { throw new Error(why); } }, it.env));
    }
    return it.objects.get(name);
  };
  const only = (Of, kind) => ({ idFromName: (name) => `${kind} ${name}`, get: (name) => new Proxy({}, { get: (_, what) => (what === "then" ? undefined : async (...given) => {
    await wait(slow());
    if (gone(kind, what)) throw new Error("Network connection lost.");
    if (it.older.includes(what)) throw new TypeError(`The RPC receiver does not implement the method "${what}".`);
    const said = structuredClone(await made(name, Of)[what](...structuredClone(given)));
    await wait(slow());
    return said;
  }) }) });
  const quiet = { idFromName: (name) => name, get: () => new Proxy({}, { get: (_, what) => (what === "then" ? undefined : async () => null) }) };
  it.env = { REGISTRY: only(Registry, "registry"), SUPERVISOR: only(Supervisor, "supervisor"), WATCH: quiet, CLOCK: quiet, LEDGER: quiet, LOADER: { get: () => ({ getEntrypoint: () => ({ there: async () => {} }) }) } };
  it.registry = () => made("registry registry", Registry);
  it.supervisor = (app) => made(`supervisor ${app}`, Supervisor);
  /** Whoever is to be woken by now is. */
  it.rings = async () => { for (const [name, kept] of it.kept) if (kept.alarm !== null && kept.alarm <= now) { kept.alarm = null; await it.objects.get(name).alarm(); } };
  return it;
}
const releases = (registry, name) => registry.ctx.storage.sql.exec("INSERT INTO released (name, version, digest, manifest, signer, at) VALUES (?, '1.0.0', ?, ?, NULL, 0)", name, `digest-of-${name}`, JSON.stringify({ name, version: "1.0.0" }));

// ------------------------------------------------------------------ a secret that a component is given

const secret = (name) => ({ $secret: name });
/** A library whose desk is given two secrets, and whose shelves are given none. */
const composed = (n) => ({ scopes: { main: { components: { desk: { artifact: "desk@1.0.0", config: { n, door: secret("door"), deep: [{ stamp: secret("stamp") }] } }, shelves: { artifact: "shelves@1.0.0", config: { n: 1 } } } } } });
/** What its desk is told of its configuration in this thread, as whoever asks something of it finds it: said again, if it said that before. */
async function told({ published, propsOf, remembered }, env, app) {
  const { episodes } = await published(env, app), ep = Object.values(episodes).find(({ entry }) => entry === "main/desk");
  const said = await remembered(env).call({
    episode: `${app}|${ep.key}`, build: ep.artifact.digest, what: "Desk.look", request: "{}", answers: async () => { throw new Error("it asks nothing"); },
    runs: async () => { const { config } = JSON.parse((await propsOf(env, app, ep)).META); return { told: JSON.stringify({ ok: { door: config.door, stamp: config.deep[0].stamp } }), used: 0, here: [], logs: [], never: null, dice: false }; },
    logs: () => {}, differs: (how) => { throw new Error(`the desk ${how}, asked the same`); },
  });
  return JSON.parse(said.told).ok;
}

test("a changed secret is what a component is given from the answer on, in every thread, whoever could be reached and whoever could not", async (t) => {
  let seen = 0, again = 0, later = 0, backs = 0;
  for (let seed = 1; seed <= SEEDS; seed++) {
    await unlessCancelled(t);
    const roll = dice(seed), away = seed % 2 ? 0.2 : 0, apps = [`library-${seed}`, `archive-${seed}`], it = instance({ slow: () => Math.floor(roll() * 20), gone: (kind, what) => what === "renews" && roll() < away });
    for (const name of ["desk", "shelves"]) releases(it.registry(), name);
    // All that a secret ever was, one after the other; and for each application how much of it is over.
    const was = { door: ["door 0"], stamp: ["stamp 0"] }, since = new Map(apps.map((app) => [app, { door: 0, stamp: 0 }])), going = [];
    await until((async () => {
      for (const name of ["door", "stamp"]) await it.registry().setSecret(name, was[name][0]);
      for (const app of apps) assert.ok((await it.supervisor(app).apply(app, composed(0), false)).ok);
      const ends = now + 60 * SECOND;
      for (const app of apps) for (const thread of [...threads, threads[0]]) going.push((async () => {
        while (now < ends) {
          await wait(roll() * 400);
          const from = { ...since.get(app) }, is = await told(thread, it.env, app);
          for (const name of ["door", "stamp"]) assert.ok(was[name].indexOf(is[name], from[name]) >= 0 || was[name].lastIndexOf(is[name]) >= from[name], `seed ${seed}: ${app} was told ${is[name]} after ${was[name][from[name]]}`);
          seen++;
        }
      })());
      // Whoever changes them, one after the other.
      going.push((async () => {
        for (let n = 1; now < ends; n++) {
          await wait(roll() * 6 * SECOND);
          const name = roll() < 0.5 ? "door" : "stamp", back = roll() < 0.3, all = was[name], at = all.length;
          const before = it.kept.get("registry registry").keys.get(`was:${name}`)?.value;
          if (back) backs += before === undefined ? 0 : 1;
          if (!back || before !== undefined) all.push(back ? before : `${name} ${n}`);
          const { ok, error } = await (back ? it.registry().secretBack(name) : it.registry().setSecret(name, all[at]));
          if (error) { assert.deepEqual([back, before, error.code], [true, undefined, "NOTHING_BEFORE"]); continue; }
          later += ok.later.length;
          for (const app of apps) if (!ok.later.includes(app)) since.get(app)[name] = at;
          if (roll() < 0.3) { const app = apps[Math.floor(roll() * 2)]; assert.ok((await it.supervisor(app).apply(app, composed(n), false)).ok); }
        }
      })());
      going.push((async () => { while (now < ends) { await wait(SECOND); await it.rings(); } })());
      await Promise.all(going);
      // Nobody is away any more: whoever had to be told is told.
      for (let n = 0; n < 200 && it.registry().owed().length; n++) { await wait(5 * SECOND); await it.rings(); }
      assert.deepEqual(it.registry().owed(), []);
      for (const app of apps) for (const thread of threads) assert.deepEqual(await told(thread, it.env, app), { door: was.door.at(-1), stamp: was.stamp.at(-1) }, `seed ${seed}`);
    })());
    again += [...it.kept].filter(([name]) => name.startsWith("supervisor")).reduce((sum, [, { keys }]) => sum + keys.get("published").generation, 0);
  }
  assert.ok(seen > 1_000 * SEEDS / 40 && later > 0 && backs > 0 && again > 4 * SEEDS, JSON.stringify({ seen, again, later, backs }));
});

test("a secret keeps its value from before until the next change, says so once, and no name of appd's own is taken", async () => {
  const it = instance(), registry = it.registry();
  const set = async (name, value) => { const { ok, error } = await until(registry.setSecret(name, value)); return error?.code ?? ok.later; };
  const back = async (name) => { const { ok, error } = await until(registry.secretBack(name)); return error?.code ?? ok.later; };
  assert.deepEqual([await set("door", "1"), await back("door"), await set("door", "1"), await back("door")], [[], "NOTHING_BEFORE", [], "NOTHING_BEFORE"]);
  assert.deepEqual([await set("door", "2"), await set("door", "2"), await back("door"), registry.secret("door"), await back("door")], [[], [], [], "1", "NOTHING_BEFORE"]);
  assert.deepEqual([await set("appd:operators", { added: {} }), await set("door", null), await set("door", undefined)], ["BAD_SECRET", "BAD_SECRET", "BAD_SECRET"]);
  // Nor is anybody given what appd keeps under one: a component in its configuration (it is one of the library's), or a system outside as its key.
  registry.ctx.storage.kv.put("secret:appd:operators", { added: {}, removed: {} });
  for (const app of ["library", undefined]) assert.deepEqual(await until(threads[0].withSecrets(it.env, { theirs: secret("appd:operators"), door: secret("door") }, app)), { theirs: null, door: "1" });
});

test("an application whose supervisor runs in an older appd is told of a changed secret once it runs in this one", async () => {
  const it = instance({ older: ["renews"] }), app = "library-older", registry = it.registry(), [thread] = threads;
  for (const name of ["desk", "shelves"]) releases(registry, name);
  await until((async () => {
    for (const name of ["door", "stamp"]) await registry.setSecret(name, `${name} 0`);
    await it.supervisor(app).apply(app, composed(0), false);
    assert.deepEqual(await told(thread, it.env, app), { door: "door 0", stamp: "stamp 0" });
    assert.deepEqual((await registry.setSecret("door", "door 1")).ok, { secret: "door", set: true, later: [app] });
    it.older = it.older.slice(0, 0);
    for (let n = 0; n < 30 && registry.owed().length; n++) { await wait(SECOND); await it.rings(); }
  })());
  assert.deepEqual([registry.owed(), await until(told(thread, it.env, app))], [[], { door: "door 1", stamp: "stamp 0" }]);
});

// ------------------------------------------------------------------ who the operators are

const newKey = () => { const { publicKey, privateKey } = generateKeyPairSync("ed25519"); return { key: publicKey.export({ format: "der", type: "spki" }).subarray(-32).toString("base64"), secret: privateKey }; };
/** What somebody asks of the management API of one server (`operators`: whom it was started with), signed as `appd` does it (RFC 9421). */
async function manages(it, operators, key, method, path, body) {
  const url = `http://127.0.0.1:8786${path}`, bytes = body === undefined ? undefined : JSON.stringify(body), digest = bytes && `sha-256=:${createHash("sha256").update(bytes).digest("base64")}:`;
  const covers = Object.entries({ "@method": method, "@authority": "127.0.0.1:8786", "@path": path, ...(digest && { "content-digest": digest }) });
  const says = `(${covers.map(([name]) => `"${name}"`).join(" ")});created=${Math.floor(now / 1000)};nonce="${randomUUID()}";keyid="${key.key}";tag="appd-manage"`;
  const base = [...covers.map(([name, value]) => `"${name}": ${value}`), `"@signature-params": ${says}`].join("\n");
  const headers = { host: "127.0.0.1:8786", "signature-input": `appd=${says}`, signature: `appd=:${sign(null, Buffer.from(base), key.secret).toString("base64")}:`, ...(digest && { "content-digest": digest }) };
  const said = await new Management({ exports: {} }, { ...it.env, OPERATORS: operators }).fetch(new Request(url, { method, headers, body: bytes }));
  const answer = await said.json();
  return { status: said.status, code: answer.error?.code ?? null, answer };
}

test("whoever is made an operator is one on each server from the answer on, and whoever is removed is none though a server is started with them", async () => {
  const it = instance(), [ada, robin, eve, kim] = Array.from({ length: 4 }, newKey), started = `ada=${ada.key},eve=${eve.key}`;
  const asks = (key, method, path, body, by = started) => until(manages(it, by, key, method, path, body)), looks = async (key, by) => (await asks(key, "GET", "/_admin/operators", undefined, by)).code ?? "ok";
  assert.equal(await looks(robin), "UNKNOWN_KEY");
  assert.deepEqual((await asks(ada, "PUT", "/_admin/operators/robin", { key: robin.key })).answer, { did: "add robin", changed: true, theirs: [] });
  // (One server is started with Ada alone: whom she adds is an operator there too.)
  assert.deepEqual([await looks(robin), await looks(robin, `ada=${ada.key}`), await looks(eve, `ada=${ada.key}`)], ["ok", "ok", "UNKNOWN_KEY"]);
  assert.equal((await asks(robin, "PUT", "/_admin/operators/kim", { key: kim.key })).status, 200);
  assert.deepEqual((await asks(ada, "DELETE", "/_admin/operators/eve")).answer, { did: "remove eve", changed: true, theirs: [] });
  assert.equal(await looks(eve), "REMOVED_KEY");
  // Whoever goes says whom they had let in.
  assert.deepEqual((await asks(ada, "DELETE", "/_admin/operators/robin")).answer.theirs, ["kim"]);
  assert.deepEqual([await looks(robin), await looks(kim)], ["REMOVED_KEY", "ok"]);
  // The last change is taken back, and only that.
  assert.deepEqual((await asks(ada, "POST", "/_admin/operators", { back: true })).answer.did, "not remove robin");
  assert.deepEqual([await looks(robin), await looks(eve), (await asks(ada, "POST", "/_admin/operators", { back: true })).code], ["ok", "REMOVED_KEY", "NOTHING_BEFORE"]);
  // What is wrong is refused, and changes nothing.
  assert.deepEqual([(await asks(ada, "PUT", "/_admin/operators/x", { key: "x" })).code, (await asks(ada, "DELETE", "/_admin/operators/ada")).code, (await asks(ada, "DELETE", "/_admin/operators/nobody")).code], ["BAD_OPERATOR", "OWN_KEY", "NOT_FOUND"]);
  const { answer } = await asks(kim, "GET", "/_admin/operators");
  assert.deepEqual([answer.operators.map(({ name, by }) => [name, by ?? null]), answer.removed.map(({ name, by }) => [name, by])], [[["ada", null], ["kim", "robin"], ["robin", "ada"]], [["eve", "ada"]]]);
  // It is written down who did what, with the key that was let in, and what came of it.
  const lines = (await asks(ada, "GET", "/_admin/asked")).answer.asked.map(({ who, method, path, what, status, code }) => [who, method, path.slice("/_admin/operators".length), what, status, code]);
  assert.deepEqual(lines.slice(0, 3), [["ada", "PUT", "/robin", robin.key, 200, null], ["robin", "PUT", "/kim", kim.key, 200, null], ["ada", "DELETE", "/eve", null, 200, null]]);
  assert.deepEqual(lines.at(-1), ["ada", "DELETE", "/nobody", null, 404, "NOT_FOUND"]);
  // Everybody that a server is started with was removed, and whoever was added has lost their key: a new one in its place counts.
  assert.equal((await asks(kim, "DELETE", "/_admin/operators/ada")).status, 200);
  assert.deepEqual([await looks(ada), await looks(ada, `ada=${ada.key}`)], ["REMOVED_KEY", "REMOVED_KEY"]);
  const found = newKey();
  assert.equal(await looks(found, `ada=${found.key}`), "ok");
});

test("a server that runs an older appd's registry goes by whom it was started with, and says of a change that it cannot be done yet", async () => {
  const it = instance({ older: ["operators", "secretBack"] }), ada = newKey(), robin = newKey(), started = `ada=${ada.key}`;
  assert.equal((await until(manages(it, started, ada, "GET", "/_admin/operators"))).status, 200);
  const { status, code } = await until(manages(it, started, ada, "PUT", "/_admin/operators/robin", { key: robin.key }));
  assert.deepEqual([status, code], [503, "MOVING"]);
  assert.equal((await until(manages(it, started, robin, "GET", "/_admin/operators"))).code, "UNKNOWN_KEY");
});

test("histories of operators who add and remove each other at once: whoever was told is right, and somebody always is one", async (t) => {
  let refused = 0, did = 0;
  for (let seed = 1; seed <= SEEDS; seed++) {
    await unlessCancelled(t);
    const roll = dice(seed), it = instance({ slow: () => Math.floor(roll() * 40) }), all = ["ada", "robin", "eve", "kim"].map((name) => ({ name, ...newKey() })), started = all.slice(0, 2).map(({ name, key }) => `${name}=${key}`).join(",");
    const pick = () => all[Math.floor(roll() * all.length)];
    // What was changed, each with when it was asked and when it was answered; and what somebody found out about themselves.
    const changed = [], found = [];
    const one = async () => {
      await wait(roll() * 3_000);
      const me = pick(), other = pick(), way = roll(), from = now;
      if (way < 0.5) { const { code } = await manages(it, started, me, "GET", "/_admin/operators"); found.push({ name: me.name, is: code === null, from, to: now }); return; }
      const [method, path, body] = way < 0.75 ? ["PUT", `/${other.name}`, { key: other.key }] : ["DELETE", `/${other.name}`];
      const { status, code, answer } = await manages(it, started, me, method, `/_admin/operators${path}`, body);
      if (status === 200 && answer.changed) { did++; changed.push({ name: other.name, is: method === "PUT", from, to: now }); } else refused++;
      if (status === 200) assert.ok(code === null);
    };
    await until(Promise.all(Array.from({ length: 60 }, one)));
    for (const { name, is, from, to } of found) {
      const about = changed.filter((change) => change.name === name), over = about.filter((change) => change.to < from), during = about.filter((change) => change.to >= from && change.from <= to);
      // (Of two that were asked at once either may have been the last.)
      const last = over.filter((change) => !over.some((later) => later.from > change.to));
      const may = new Set([...during.map((change) => change.is), ...(last.length ? last.map((change) => change.is) : [all.findIndex((of) => of.name === name) < 2])]);
      assert.ok(may.has(is), `seed ${seed}: ${name} ${is ? "was still" : "was not yet"} an operator, between ${from} and ${to}: ${JSON.stringify(about)}`);
    }
    const left = [];
    for (const one of all) if ((await until(manages(it, started, one, "GET", "/_admin/operators"))).status === 200) left.push(one.name);
    assert.ok(left.length > 0, `seed ${seed}: nobody is an operator any more`);
  }
  // Something happened in them. (How much is chance, and how quickly this machine signs: about six changes in each.)
  assert.ok(did > SEEDS && refused > SEEDS, JSON.stringify({ did, refused }));
});
