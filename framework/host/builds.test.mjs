// What was released is there, whole and unchanged, before anybody can find it on the list; and its code is made ready to
// run once, not by everybody who runs it: node --test framework/host/builds.test.mjs
//
// These are the registry and the builds as the host has them (src/registry.ts, src/builds.ts), with a bucket that is played, and a
// clock that goes as fast as it is told to.
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { afterEach, beforeEach, test } from "node:test";
import { bucket, clock, load, stored } from "./test-object.mjs";

const { Registry, ask, beginsAfter, codeOf, everywhere, keepBuild, piece, released } = await load(["builds.ts", "registry.ts", "regions.ts", "core.ts"]);
const DAY = 24 * 3_600_000, MAY = ask({ op: "share" });
/** A module with a memory and a function that says what it was given. */
const CODE = Uint8Array.fromHex("0061736d01000000" + "0106" + "0160017f017f" + "03020100" + "0503010001" + "070f02066d656d6f72790200" + "02676f0000" + "0a0601040020000b");
const MANIFEST = '{"name":"reader","version":"1.0.0"}';
const digestOf = (manifest, bytes) => createHash("sha256").update(`${manifest}\n`).update(bytes).digest("hex");
const DIGEST = digestOf(MANIFEST, CODE);

let time, files, env;
beforeEach(() => { time = clock(); const BUILDS = bucket(); ({ files } = BUILDS); env = { BUILDS }; });
afterEach(() => time.stop());
/** Where there are two regions, and what the followers there answer. */
const regions = (answer) => ({ REGION: "east", FOLLOWERS: "a@http://one:7100 b@http://two:7100", FOLLOWERS_KEY: "k".repeat(32), OUTSIDE: { fetch: async (url) => answer(url) } });
/** What was made of a build, once so much is there: whoever runs it does not wait until it is written down. */
const made = async (digest, many) => {
  for (;;) { const names = [...files.keys()].filter((name) => name.startsWith(`${digest}/`)); if (names.length === many) return names; await new Promise((on) => setImmediate(on)); }
};

test("what was released comes back as it was, and what is there under its name stays", async () => {
  const large = Uint8Array.from({ length: 2_500_000 }, (_, i) => (i * 7) % 251), digest = digestOf(MANIFEST, large);
  await keepBuild(env, digest, MANIFEST, large);
  const first = files.get(digest);
  await keepBuild(env, digest, MANIFEST, large);
  assert.equal(files.get(digest), first);
  const { manifest, bytes } = await released(env, digest);
  assert.equal(manifest, MANIFEST);
  assert.ok(Buffer.from(bytes).equals(Buffer.from(large)));
  await assert.rejects(released(env, DIGEST), /there is no build/);
});

test("a build that only the other region's bucket has is brought here when somebody needs it", async () => {
  const other = bucket(), brings = (said) => { const file = new URL(said).searchParams.get("file").replace("services/r2/builds/", ""); if (other.files.has(file)) files.set(file, other.files.get(file)); return new Response(null, { status: 204 }); };
  await keepBuild({ BUILDS: other }, DIGEST, MANIFEST, CODE);
  env = { ...env, ...regions(brings) };
  assert.equal((await released(env, DIGEST)).manifest, MANIFEST);
  await assert.rejects(released(env, digestOf(MANIFEST, new Uint8Array(3))), /there is no build/);
});

test("a file of a web app is read out of the middle, whatever letters its manifest has", async () => {
  const manifest = '{"name":"bücher","version":"1.0.0"}', all = new TextEncoder().encode("<html>body{}"), digest = digestOf(manifest, all), at = beginsAfter(manifest);
  await keepBuild(env, digest, manifest, all);
  assert.equal(await (await piece(env, digest, at + 6, at + 12)).text(), "body{}");
  assert.equal(await (await piece(env, digest, at + 6, at + 6)).text(), "");
});

test("code is made ready to run once, and only read by all who ask later", async () => {
  await keepBuild(env, DIGEST, MANIFEST, CODE);
  const codes = await Promise.all(Array.from({ length: 5 }, () => codeOf(env, DIGEST, MAY)));
  await made(DIGEST, 1);
  const { exports } = new WebAssembly.Instance(new WebAssembly.Module(codes[0]));
  exports[Object.keys(exports).find((name) => typeof exports[name].value === "bigint")].value = 1_000n;
  assert.equal(exports.go(7), 7);
  // What it was made of is not looked at any more.
  files.delete(DIGEST);
  assert.deepEqual(await codeOf(env, DIGEST, MAY), codes[0]);
  await assert.rejects(codeOf(env, DIGEST, { ...MAY, memory: 32 }), /there is no build/);
});

test("one that is given more steps has code of its own beside that of all others, and each finds its own again", async () => {
  await keepBuild(env, DIGEST, MANIFEST, CODE);
  const more = { ...MAY, steps: MAY.steps + 1 }, usual = await codeOf(env, DIGEST, MAY), pauses = await codeOf(env, DIGEST, more);
  await made(DIGEST, 2);
  assert.notDeepEqual(usual, pauses);
  // Raised again, and put back: both are there already, as what they were made of need not be.
  files.delete(DIGEST);
  assert.deepEqual(await codeOf(env, DIGEST, { ...more, steps: 10 * more.steps }), pauses);
  assert.deepEqual(await codeOf(env, DIGEST, { ...MAY, steps: 1 }), usual);
});

test("nothing runs that is not what was released, or what was made of it", async () => {
  await keepBuild(env, DIGEST, MANIFEST, CODE);
  const other = digestOf(MANIFEST, new Uint8Array(3));
  await assert.rejects(keepBuild(env, other, MANIFEST, CODE), /SHA-256/);
  files.set(other, files.get(DIGEST));
  await assert.rejects(codeOf(env, other, MAY), /is not what was released/);
  await assert.rejects(released(env, other), /is not what was released/);
  await codeOf(env, DIGEST, MAY);
  const [name] = await made(DIGEST, 1);
  files.get(name).bytes = new Uint8Array(1);
  await assert.rejects(codeOf(env, DIGEST, MAY), /is not what was made of it/);
});

test("what an earlier version of appd made ready goes, but not while that may still run", async () => {
  await keepBuild(env, DIGEST, MANIFEST, CODE);
  const earlier = `${DIGEST}/earlier/64`;
  files.set(earlier, { ...files.get(DIGEST), at: time.now });
  time.now += DAY - 1;
  await codeOf(env, DIGEST, MAY);
  assert.ok((await made(DIGEST, 2)).includes(earlier));
  time.now += 2;
  await codeOf(env, DIGEST, { ...MAY, memory: 32 });
  while (files.has(earlier)) await new Promise((on) => setImmediate(on));
  assert.equal((await made(DIGEST, 2)).length, 2);
});

/** A web app of one file, as it is released. */
const artifact = (text, version = "1.0.0") => ask({ op: "artifact", name: "reader", version, body: { files: Buffer.from(text).toString("base64"), manifest: { name: "reader", version, files: { "index.html": { type: "text/html", bytes: text.length } } } } }).ok;

test("a release is on the list once it is kept, and never changes", () => {
  const list = new Registry({ storage: stored().storage }, {}), [one, other] = [artifact("a"), artifact("b")];
  assert.equal(list.publish(one, null, null), "everywhere");
  assert.equal(list.describe("reader", "1.0.0"), null);
  // Two at once under one name: both were told to keep theirs, and whoever comes second finds the first there.
  assert.equal(list.publish(other, null, null), "everywhere");
  assert.equal(list.publish(one, null, "everywhere").ok.created, true);
  assert.equal(list.publish(other, null, "everywhere").error.code, "IMMUTABLE");
  assert.equal(list.publish(one, null, null).ok.created, false);
  assert.deepEqual(list.shipped([one.digest, other.digest]).map(({ digest, manifest }) => ({ digest, manifest })), [{ digest: one.digest, manifest: one.manifest }]);
  assert.equal(digestOf(one.manifest, "a"), one.digest);
  assert.deepEqual([one, other].map(({ digest }) => list.web(digest)), [one.manifest, null]);
});

test("one follower is asked, and another only when that one cannot do it or takes long", async () => {
  let asked = [];
  const says = (...answers) => regions((url) => { asked.push(new URL(url).hostname); return answers[asked.length - 1](); }), done = () => new Response(null, { status: 204 }), refused = () => new Response("it is out of reach", { status: 503 });
  assert.equal(await everywhere(says(done), "a"), true);
  assert.deepEqual(asked, ["one"]);
  for (const first of [refused, () => Promise.reject(new Error("nobody is there")), () => new Promise(() => {})]) {
    asked = [];
    assert.equal(await everywhere(says(first, done), "a"), true);
    assert.deepEqual(asked, ["one", "two"]);
  }
  asked = [];
  assert.equal(await everywhere(says(refused, refused), "a"), false);
  // One region has no other, and nobody to ask.
  assert.equal(await everywhere({}, "a"), true);
});

test("what was released while the other region was gone is brought there once it is back", async () => {
  let gone = true;
  const kept = stored(), list = new Registry({ storage: kept.storage }, regions(() => new Response(null, { status: gone ? 503 : 204 }))), everywhere = () => ["1.0.0", "1.0.1"].map((version) => list.describe("reader", version).everywhere);
  assert.equal(list.publish(artifact("a"), null, null), "everywhere");
  assert.equal(list.publish(artifact("a"), null, "here").ok.everywhere, false);
  // Whoever releases something now does not wait for it.
  time.now += 10_000;
  assert.equal(list.publish(artifact("b", "1.0.1"), null, null), "here");
  list.publish(artifact("b", "1.0.1"), null, "here");
  await time.passes(60_000, kept, () => list);
  assert.deepEqual(everywhere(), [false, false]);
  gone = false;
  await time.passes(15_000, kept, () => list);
  assert.deepEqual(everywhere(), [true, true]);
  assert.equal(kept.alarm, null);
  assert.equal(list.publish(artifact("c", "1.0.2"), null, null), "everywhere");
});

test("whoever starts hears what runs here, what changed last first", () => {
  const list = new Registry({ storage: stored().storage }, {});
  assert.deepEqual(list.ready(), { ready: false, runs: [] });
  for (const [app, builds] of [["library", ["a|64"]], ["archive", ["b|64"]], ["library", ["a|64", "c|32"]], ["archive", ["b|64"]]]) { time.now += 1; list.runs(app, builds); }
  list.markReady();
  assert.deepEqual(list.ready(), { ready: true, runs: [{ app: "library", builds: ["a|64", "c|32"] }, { app: "archive", builds: ["b|64"] }] });
});

test("a component goes back to what it was before while it is being written, and a node is told the name and version its manifest says", () => {
  const list = new Registry({ storage: stored().storage }, { DEV_BUILDS: "1" }), [one, other] = [artifact("a"), artifact("b")];
  for (const build of [one, other, one]) assert.equal(list.publish(build, null, "everywhere").ok.created, true);
  assert.deepEqual(list.shipped([one.digest, other.digest]).map(({ name, version, digest }) => [`${name}@${version}`, digest]), [["reader@1.0.0", one.digest], ["reader@1.0.0", other.digest]]);
});
