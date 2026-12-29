// What a release asks of others: node --test framework/host/release.test.mjs
//
// An application's supervisor and the registry as the host has them (src/supervisor.ts, src/registry.ts). There is one registry for every
// application, so whoever asks it for something waits until it is done with whoever came before.
import assert from "node:assert/strict";
import { beforeEach, test } from "node:test";
import { load, stored } from "./test-object.mjs";

const { Registry, Supervisor } = await load(["registry.ts", "supervisor.ts"]);
const MANY = 50, APP = "library";
let asked, supervisor, registry;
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

test("where an application says whom it trusts, only what one of them signed runs", async () => {
  released("signed", "key-of-the-shelves"); released("strange", "key-of-somebody");
  registry.ctx.storage.kv.put(`trust:${APP}`, { payload: JSON.stringify({ app: APP, teams: { shelves: "key-of-the-shelves" } }) });
  const release = (ref) => supervisor.apply(APP, { scopes: { main: { components: { it: ref } } } }, false);
  assert.ok((await release("signed@1.0.0")).ok);
  assert.match((await release("strange@1.0.0")).error.message, /signed by a key this application does not trust/);
  assert.match((await release("shelf-1@1.0.0")).error.message, /is not signed/);
});
