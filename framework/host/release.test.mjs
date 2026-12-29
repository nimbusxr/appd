// What a release asks of others: node --test framework/host/release.test.mjs
//
// An application's supervisor and the registry as the host has them (src/supervisor.ts, src/registry.ts). There is one registry for every
// application, so whoever asks it for something waits until it is done with whoever came before.
import assert from "node:assert/strict";
import { beforeEach, test } from "node:test";
import { load, stored } from "./test-object.mjs";

const { Registry, Supervisor } = await load(["registry.ts", "supervisor.ts"]);
const MANY = 50, APP = "library";
let asked, supervisor, registry, halls = 0;
const object = (Of, env, { storage } = stored()) => new Of({ id: Of.name, storage: { ...storage, put: async (key, value) => storage.kv.put(key, value) }, waitUntil: () => {}, blockConcurrencyWhile: (does) => does(), abort: (why) => { throw new Error(why); } }, env);
/** Something that was released: by a team with this key, or by nobody who said who they are. */
const released = (name, signer = null) => registry.ctx.storage.sql.exec("INSERT INTO released (name, version, digest, manifest, signer, at) VALUES (?, '1.0.0', ?, ?, ?, 0)", name, `digest-of-${name}`, JSON.stringify({ name, version: "1.0.0" }), signer);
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
