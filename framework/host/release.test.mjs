// What a release asks of others, and what it leaves to changes that had begun: node --test framework/host/release.test.mjs
//
// An application's supervisor and the registry as the host has them (src/supervisor.ts, src/registry.ts). There is one registry for every
// application, so whoever asks it for something waits until it is done with whoever came before.
import assert from "node:assert/strict";
import { beforeEach, test } from "node:test";
import { clock, load, stored } from "./test-object.mjs";

const { ask, FINISHING_MS, goesBy, Registry, show, Supervisor } = await load(["registry.ts", "supervisor.ts", "runtime.ts", "core.ts"]), { Ledger } = await load("ledger.ts");
const MANY = 50, APP = "library";
let asked, supervisor, registry, halls = 0;
const object = (Of, env, { storage } = stored()) => new Of({ id: Of.name, storage: { ...storage, put: async (key, value) => { for (const [k, v] of typeof key === "object" ? Object.entries(key) : [[key, value]]) storage.kv.put(k, v); } }, waitUntil: () => {}, blockConcurrencyWhile: (does) => does(), abort: (why) => { throw new Error(why); } }, env);
/** Something that was released: by a team with this key, or by nobody who said who they are. */
const released = (name, signer = null, version = "1.0.0") => registry.ctx.storage.sql.exec("INSERT INTO released (name, version, digest, manifest, signer, at) VALUES (?, ?, ?, ?, ?, 0)", name, version, `digest-of-${name}-${version}`, JSON.stringify({ name, version }), signer);
const shelves = (n) => Object.fromEntries(Array.from({ length: n }, (_, i) => [`shelf-${i}`, `shelf-${i}@1.0.0`]));
beforeEach(() => {
  asked = [];
  registry = object(Registry, {});
  const nobody = { idFromName: (name) => name, get: () => new Proxy({}, { get: () => async () => null }) };
  const known = { idFromName: (name) => name, get: () => new Proxy({}, { get: (_, what) => async (...with_) => { asked.push(what); return structuredClone(await registry[what](...with_)); } }) };
  supervisor = object(Supervisor, { REGISTRY: known, WATCH: nobody });
  for (let i = 0; i < MANY; i++) released(`shelf-${i}`);
});
/** What is asked before whoever releases something has an answer. (That something else runs now the registry is told afterwards.) */
const waited = () => asked.filter((what) => what !== "runs");
/** An object that still runs in a version of appd in which there was no such question, as workerd says it. */
const older = (object, unknown) => new Proxy({}, { get: (_, what) => async (...given) => { asked.push(what); if (unknown.includes(what)) throw new TypeError(`The RPC receiver does not implement the method "${what}".`); return structuredClone(await object[what](...given)); } });

test("a release asks the registry one thing, however many components it names", async () => {
  const { ok } = await supervisor.apply(APP, { scopes: { main: { components: shelves(MANY) } } }, false);
  assert.equal(Object.keys(ok.components).length, MANY);
  assert.deepEqual(waited(), ["several"]);
});

test("what a component names besides itself is in the same question", async () => {
  released("shelf-by-colour");
  const { ok } = await supervisor.apply(APP, { scopes: { main: { components: { shelf: { artifact: "shelf-1@1.0.0", variants: { colour: { artifact: "shelf-by-colour@1.0.0", audience: { percent: 10 } } } } } } } }, false);
  assert.ok(ok, "it was released");
  assert.deepEqual(waited(), ["several"]);
});

/** One that says all that can be said of an application. */
const WHOLE = {
  scopes: {
    all: { abstract: true, components: { "shelf-1": "shelf-1@1.0.0" } },
    main: {
      extends: "all", imports: { children: ["shelf-3"] },
      components: {
        lent: { artifact: "shelf-2@1.0.0", config: { days: 21, outside: { texts: { url: "https://texts.example", key: [{ $secret: "texts/key" }, { $secret: "texts/backup-key" }] } } }, audience: { percent: 50 }, limits: { memory: 64 }, embed: false,
          variants: { longer: { artifact: "shelf-4@1.0.0", config: { days: 28 }, audience: { subjects: ["ada"] } } } },
      },
    },
    children: { components: { "shelf-3": { artifact: "shelf-3@1.0.0", when: ["shelf-5"] }, "shelf-5": "shelf-5@1.0.0" } },
  },
  follows: { each: 7 },
};

test("an application is given back as it was written, and applying that changes nothing", async () => {
  assert.deepEqual((await supervisor.composition(APP)).composition, { scopes: {} }, "there is none yet");
  const { ok, error } = await supervisor.apply(APP, WHOLE, false);
  assert.ok(ok, JSON.stringify(error));
  const it = await supervisor.composition(APP);
  assert.deepEqual(it.composition, WHOLE);
  const again = await supervisor.apply(APP, it.composition, false, [], it.fingerprint), now = await supervisor.composition(APP);
  assert.deepEqual([again.ok.generation, now.composition, now.fingerprint], [it.generation, it.composition, it.fingerprint]);
  // What is changed by a command is in it too.
  await supervisor.replace(APP, "main", "lent", { config: { days: 14 } }, ["config"], false);
  assert.deepEqual((await supervisor.composition(APP)).composition.scopes.main.components.lent.config, { days: 14 });
});

test("who changes an application as they read it changes nothing where somebody was quicker, and is asked twice in vain where nobody was", async () => {
  await supervisor.apply(APP, { scopes: { main: { components: shelves(2) } } }, false);
  const { fingerprint } = await supervisor.composition(APP), mine = { scopes: { main: { components: shelves(3) } } };
  const [first, second] = await Promise.all([supervisor.apply(APP, mine, false, [], fingerprint), supervisor.apply(APP, { scopes: { main: { components: shelves(4) } } }, false, [], fingerprint)]);
  assert.deepEqual([!!first.ok, second.error?.code], [true, "CHANGED"]);
  // (Said once more, as by whoever did not hear the answer, it is what is there.)
  assert.ok((await supervisor.apply(APP, mine, false, [], fingerprint)).ok);
  assert.equal(Object.keys((await supervisor.composition(APP)).composition.scopes.main.components).length, 3);
  // Without having read it, whoever comes last has it their way, as ever.
  assert.ok((await supervisor.apply(APP, { scopes: { main: { components: shelves(1) } } }, false)).ok);
});

test("the files of an application are given back as its composition says them", () => {
  const known = (files) => ask({ op: "knownFiles", files }).ok, files = { "assetlinks.json": "[]", "security.txt": { text: "Contact: us", root: false } };
  registry.claims?.(APP, ["assetlinks.json"]);
  registry.puts(APP, known(files));
  assert.deepEqual(registry.filesOf(APP), files);
  assert.deepEqual(registry.filesOf("other"), {});
});

test("a registry that still runs in an older appd is asked what it knows, and the release is made", async () => {
  supervisor.env.REGISTRY = { idFromName: (name) => name, get: () => older(registry, ["several"]) };
  const { ok } = await supervisor.apply(APP, { scopes: { main: { components: shelves(3) } } }, false);
  assert.deepEqual(Object.keys(ok.components).length, 3);
  assert.deepEqual(waited(), ["several", "trusted", "describe", "describe", "describe"]);
});

test("the first that cannot be released is named, and nothing of the rest runs", async () => {
  const refused = async (components) => (await supervisor.apply(APP, { scopes: { main: { components } } }, false)).error;
  const { code, message } = await refused({ ...shelves(2), lost: "lost@1.0.0", wrong: "wrong" });
  assert.deepEqual([code, message], ["NO_ARTIFACT", "artifact lost@1.0.0 has not been published"]);
  for (const nothing of ["wrong", "shelf-1", "shelf-1@1", undefined, null, 7, {}, { artifact: null }]) {
    assert.equal((await refused({ wrong: nothing, lost: "lost@1.0.0" })).code, "BAD_REFERENCE", JSON.stringify(nothing));
  }
  assert.equal(supervisor.published.generation, 0);
});

/** An application whose `hall` installs these when it starts, each of which may install some too (`{ name, config, installs, ...more }`). What runs of it, and what its components were told of their
 *  configurations. `on`: the application that is there already, which gets this in its place. */
async function installs(all, own = {}, on = object(Supervisor, { ...supervisor.env })) {
  hall = { all, told: {} };
  for (const name of ["hall", "desk"]) registry.ctx.storage.sql.exec("INSERT OR IGNORE INTO released (name, version, digest, manifest, signer, at) VALUES (?, '1.0.0', ?, ?, NULL, 0)", name, `digest-of-${name}`, JSON.stringify({ name, version: "1.0.0", activate: "Main" }));
  on.env.LOADER = { get: () => ({ getEntrypoint: (_, { props }) => ({ activate: (_, host) => starts(JSON.parse(props.META), host) }) }) };
  const { ok } = await on.apply(on.app || `library-${++halls}`, { scopes: { main: { components: { hall: { artifact: "hall@1.0.0", config: own } } } } }, false);
  return { runs: ok.components, told: hall.told, on, episodes: Object.values(on.published.episodes) };
}
let hall;
/** (What a component is loaded with is kept, so it asks here what it does.) */
async function starts({ entry, config }, host) {
  hall.told[entry] = config;
  const mine = entry.split(">").slice(1).reduce((among, name) => among.find((one) => one.name === name).installs ?? [], hall.all);
  for (const { name, config = null, installs, ...more } of mine) await host.install({ name, artifact: "desk@1.0.0", config, ...more });
  return null;
}
const HALL = { "main/hall": "active" }, BOTH = { ...HALL, "main/hall>desk": "active" }, NONE = { "main/hall": "failed" };

test("a component gives one that it installs no secret and no system that it was not given itself", async () => {
  registry.setSecret("elsewhere/key", "nobody-is-told-this");
  const key = { $secret: "elsewhere/key" }, log = { tcp: "log.example:1", password: key }, gives = (config, own) => installs([{ name: "desk", config }], own);
  for (const config of [{ sign: key }, { deep: [{ sign: key }] }, { outside: { log: { tcp: "log.example:1" } } }, { outside: { log } }]) {
    const { runs, told } = await gives(config);
    assert.deepEqual([runs, told], [NONE, { "main/hall": {} }], JSON.stringify(config));
  }
  // The same system at another address is another one.
  assert.deepEqual((await gives({ outside: { log: { ...log, tcp: "elsewhere.example:1" } } }, { outside: { log } })).runs, NONE);
  assert.deepEqual((await gives({ outside: { log } }, { outside: { log } })).runs, BOTH);
  assert.deepEqual((await gives({ label: "Desk" })).runs, BOTH);
  const { runs, told } = await gives({ sign: key }, { key });
  assert.deepEqual([runs, told["main/hall>desk"]], [BOTH, { sign: "nobody-is-told-this" }]);
});

test("what a component was given counts as it is now, and for what it installs, not for what that installs in turn", async () => {
  const key = { $secret: "elsewhere/key" }, desk = [{ name: "desk", config: { sign: key } }];
  const { runs, on } = await installs(desk, { key });
  assert.deepEqual(runs, BOTH);
  assert.deepEqual((await installs(desk, {}, on)).runs, NONE);
  // The hall has it, and the desk has not.
  const drawer = [{ name: "drawer", config: { sign: key } }];
  assert.deepEqual((await installs([{ name: "desk", config: {}, installs: drawer }], { key })).runs, { ...HALL, "main/hall>desk": "failed" });
  assert.deepEqual((await installs([{ name: "desk", config: { key }, installs: drawer }], { key })).runs, { ...BOTH, "main/hall>desk>drawer": "active" });
});

test("a component says which one it installs and how that is configured, and nothing else of it", async () => {
  const more = { limits: { steps: 9000, memory: 512 }, when: ["is-admin"], embed: true, web: "shelf-1@1.0.0", audience: { percent: 10 }, variants: { next: { artifact: "shelf-2@1.0.0", audience: { percent: 10 } } } };
  const plain = await installs([{ name: "desk", config: { label: "Desk" } }]), said = await installs([{ name: "desk", config: { label: "Desk" }, ...more }]);
  const desk = ({ runs, episodes }) => [runs, episodes.filter(({ entry }) => entry === "main/hall>desk")];
  assert.deepEqual(plain.runs, BOTH);
  assert.deepEqual(desk(said), desk(plain));
});

test("where an application says whom it trusts, only what one of them signed runs", async () => {
  released("signed", "key-of-the-shelves"); released("strange", "key-of-somebody");
  registry.ctx.storage.kv.put(`trust:${APP}`, { payload: JSON.stringify({ app: APP, teams: { shelves: "key-of-the-shelves" } }) });
  const release = (ref) => supervisor.apply(APP, { scopes: { main: { components: { it: ref } } } }, false);
  assert.ok((await release("signed@1.0.0")).ok);
  assert.match((await release("strange@1.0.0")).error.message, /signed by a key this application does not trust/);
  assert.match((await release("shelf-1@1.0.0")).error.message, /is not signed/);
});

// What was published before is there for the changes that had begun (ADR 149).

/** The library runs with this loan period, in this version. */
const runs = async (days, version = "1.0.0") => { assert.ok((await supervisor.apply(APP, { scopes: { main: { components: { "shelf-1": { artifact: `shelf-1@${version}`, config: { days } } } } } }, false)).ok); return supervisor.published; };
const daysOf = (published) => published && Object.values(published.episodes).map(({ config }) => config.days);
const earlier = () => [...supervisor.ctx.storage.kv.list({ prefix: "before:" })].map(([key]) => key);

test("what was published before is kept for a minute, and then it is gone though nothing is released any more", async (t) => {
  const time = clock();
  t.after(time.stop);
  const all = [structuredClone(await runs(14))];
  assert.deepEqual([earlier(), supervisor.before(1)], [[], null]);
  all.push(structuredClone(await runs(7)));
  time.now += FINISHING_MS / 2;
  await runs(3);
  const [first, second] = [supervisor.before(1), supervisor.before(2)];
  assert.deepEqual([daysOf(first.old), first.holds, daysOf(second.old), second.holds, supervisor.before(3)], [[14], FINISHING_MS / 2, [7], FINISHING_MS, null]);
  // Each is as it was, though only what was another way in it is written down.
  assert.deepEqual([first.old, second.old], all);
  // (Its alarm is played here: nobody does anything any more.)
  const kept = supervisor.ctx.storage, wakes = async () => { time.now = await kept.getAlarm(); await supervisor.alarm(); };
  await wakes();
  assert.deepEqual([earlier(), supervisor.before(1)], [["before:2"], null]);
  await wakes();
  assert.deepEqual([earlier(), await kept.getAlarm()], [[], null]);
});

test("where a component was replaced by another version, what was published before is not kept, nor once that is taken back", async (t) => {
  const time = clock();
  t.after(time.stop);
  released("shelf-1", null, "2.0.0");
  await runs(14);
  await runs(7);
  assert.deepEqual(earlier(), ["before:1"]);
  await runs(7, "2.0.0");
  assert.deepEqual(earlier(), []);
  // Of two runs of one change the first would go by another composition than the second.
  await runs(14);
  assert.deepEqual([supervisor.before(1), supervisor.before(2)], [null, null]);
});

test("a change goes by what was published when it began, for a minute, and each thread asks for that once", async (t) => {
  const time = clock(), questions = [], days = async (app, within, now) => { show(app, now); return daysOf(await goesBy(env(), app, within, now)); };
  let answers = (within) => supervisor.before(within);
  const env = () => ({ SUPERVISOR: { idFromName: (name) => name, get: () => ({ before: async (within) => { questions.push(within); return structuredClone(await answers(within)); } }) } });
  t.after(time.stop);
  const first = structuredClone(await runs(14));
  assert.equal(await days("a", first.generation, first), null);
  const second = structuredClone(await runs(7));
  // (Null: what is published now. That is what one goes by of which nobody knows when it began.)
  assert.deepEqual([await days("a", 1, second), await days("a", 1, second), await days("a", 2, second), await days("a", null, second), questions], [[14], [14], null, null, [1]]);
  const third = structuredClone(await runs(3));
  assert.deepEqual([await days("a", 1, third), await days("a", 2, third), questions], [[14], [7], [1, 1, 2]]);
  time.now += FINISHING_MS;
  assert.deepEqual([await days("a", 1, third), await days("a", 2, third), questions.length], [null, null, 3]);
  // The application's supervisor cannot be reached: nor is it known then what the change goes by. It is asked again.
  answers = () => { throw new Error("Network connection lost."); };
  await assert.rejects(days("b", 1, third), /Network connection lost/);
  // It runs in an older appd still, which keeps nothing of it.
  answers = () => { throw new TypeError('The RPC receiver does not implement the method "before".'); };
  assert.equal(await days("b", 1, third), null);
});

test("a machine is enrolled anew each time: what it asked outside is replaced or taken away, and one that an earlier appd enrolled asks nothing", async () => {
  const kv = registry.ctx.storage.kv, enrol = (name, said) => registry.enrol(APP, ask({ op: "enrolling", name, said }));
  const asks = async () => Object.fromEntries((await registry.fleet(APP, -1, 0)).fleet.nodes.map(({ name, asks }) => [name, asks ?? null]));
  kv.put(`node:${APP}:old`, { name: "cellar", key: "old", scopes: ["main"] });
  await enrol("desk", { key: "new", scopes: ["main"], asks: ["printer", "payments", "printer"] });
  assert.deepEqual(await asks(), { cellar: null, desk: ["payments", "printer"] });
  await enrol("desk", { key: "new", scopes: ["main"], asks: ["printer"] });
  assert.deepEqual(await asks(), { cellar: null, desk: ["printer"] });
  await enrol("desk", { key: "new", scopes: ["main"] });
  // Nothing is left of it, for whoever runs in an earlier appd as well.
  assert.deepEqual([await asks(), kv.get(`node:${APP}:new`)], [{ cellar: null, desk: null }, { name: "desk", key: "new", scopes: ["main"] }]);
  assert.throws(() => ask({ op: "enrolling", name: "desk", said: { key: "new", scopes: ["main"], asks: ["a,b"] } }));
});

test("a ledger that an earlier appd made notes what is wrong at a node as well, and one of that appd is asked for it without harm", () => {
  const disk = stored(), wrong = "a new outside.json is on 10.0.0.1:7000, and not on 10.0.0.2:7000 yet";
  disk.db.exec("CREATE TABLE asked (key TEXT PRIMARY KEY, enrolled INTEGER, says TEXT, generation INTEGER, first INTEGER, seen INTEGER)");
  disk.db.exec("INSERT INTO asked VALUES ('desk', 1, 'the desk', 7, 1000, 1000)");
  // (Twice: it is made anew whenever nobody has asked it for a while.)
  const [, ledger] = [object(Ledger, {}, disk), object(Ledger, {}, disk)], desk = () => ledger.contacts(2_000).enrolled.desk;
  assert.deepEqual(desk(), { says: "the desk", has: 7, first: 1_000, asked: 1_000 });
  // It is said at once, and is over as soon as the node says nothing of it any more. So does a process of an earlier appd, which knows of none.
  ledger.contact("desk", true, "the desk", 7, 2_000, wrong);
  assert.deepEqual(desk(), { says: "the desk", has: 7, first: 1_000, asked: 2_000, problem: wrong });
  ledger.contact("desk", true, "the desk", 7, 2_001);
  assert.deepEqual(desk(), { says: "the desk", has: 7, first: 1_000, asked: 2_001 });
});
