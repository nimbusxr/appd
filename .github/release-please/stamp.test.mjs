// SPDX-License-Identifier: Apache-2.0
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { test } from "node:test";
import { Stamp, day, register, released, stamped } from "./stamp.mjs";

const require = createRequire(import.meta.url);
const { Version } = require("release-please/build/src/version");
const { buildStrategy } = require("release-please/build/src/factory");
const { TagName } = require("release-please/build/src/util/tag-name");
const { Manifest, setLogger } = require("release-please");

const v = (s) => Version.parse(s);
const quiet = { error() {}, warn() {}, info() {}, debug() {}, trace() {} };
setLogger(quiet);

test("a day is a number, in UTC", () => {
  assert.equal(day(new Date("2026-11-21T23:59:59Z")), 20261121);
  assert.equal(day(new Date("2026-01-05T00:00:00Z")), 20260105);
});

test("a version is appd's major and minor, the day and the release's number that day", () => {
  assert.equal(stamped(v("0.8.4"), v("0.7.2026112001"), 20261121), "0.8.2026112101");
  assert.equal(stamped(v("0.8.4"), v("0.8.2026112001"), 20261121), "0.8.2026112101");
  // A second release the same day.
  assert.equal(stamped(v("0.8.4"), v("0.8.2026112101"), 20261121), "0.8.2026112102");
  // The versions release-please counted, before the stamps.
  assert.equal(stamped(v("0.7.9"), v("0.3.12"), 20261121), "0.7.2026112101");
  assert.equal(stamped(v("1.0.0"), undefined, 20270104), "1.0.2027010401");
  assert.throws(() => stamped(v("0.8.4"), v("0.8.2026112199"), 20261121), /99 releases a day/);
});

test("versions sort as they were released", () => {
  const order = ["0.3.12", "0.7.2026112101", "0.7.2026112102", "0.7.2026112201", "0.8.2026112201", "1.0.2027010401"];
  assert.deepEqual([...order].reverse().sort((a, b) => v(a).compare(v(b))), order);
  // The third number fits the 32 bits a store may keep it in, for this century and the next.
  assert.ok(2147123199 < 2 ** 31);
});

test("a component is released when it changed, or appd is on another major or minor", () => {
  assert.equal(released(v("0.8.4"), v("0.8.2026112001"), false), false);
  assert.equal(released(v("0.8.4"), v("0.8.2026112001"), true), true);
  assert.equal(released(v("0.9.0"), v("0.8.2026112001"), false), true);
  assert.equal(released(v("1.0.0"), v("0.9.2026112001"), false), true);
  assert.equal(released(v("0.8.4"), undefined, false), true);
});

// release-please itself, with the plugin between its commits and its release pull requests: no
// GitHub, the strategies it builds for the packages below.
async function plan({ appd, commits, latest, now }) {
  const github = { repository: { owner: "nimbusxr", repo: "appd", defaultBranch: "main" } };
  const packages = {
    ".": { releaseType: "simple", bumpMinorPreMajor: true, bumpPatchForMinorPreMajor: true },
    "sdk": { releaseType: "simple", component: "sdk", includeComponentInTag: true },
    "starters": { releaseType: "simple", component: "starters", includeComponentInTag: true },
  };
  const strategies = {}, releases = {};
  for (const [path, config] of Object.entries(packages)) {
    strategies[path] = await buildStrategy({ ...config, github, path, targetBranch: "main" });
    const version = path === "." ? appd : latest[path];
    if (version) {
      releases[path] = { tag: new TagName(v(version), config.component, "-", true), sha: "abc", notes: "" };
    }
  }
  const byPath = Object.fromEntries(Object.keys(packages).map((path) => [path, (commits[path] ?? []).map((message, i) => ({ sha: `${path}${i}`, message }))]));
  const plugin = new Stamp(github, "main", packages, ["sdk", "starters"], { logger: quiet, now: () => new Date(now) });
  const planned = await plugin.preconfigure(strategies, byPath, releases);
  const { parseConventionalCommits } = require("release-please/build/src/commit");
  const versions = {};
  for (const path of Object.keys(packages)) {
    const pr = await planned[path].buildReleasePullRequest(parseConventionalCommits(byPath[path], quiet), releases[path]);
    versions[path] = pr?.version?.toString();
  }
  return versions;
}

test("release-please releases a changed component with its stamp, and leaves the others", async () => {
  assert.deepEqual(
    await plan({
      appd: "0.8.4",
      latest: { "sdk": "0.8.2026111501", "starters": "0.8.2026111501" },
      commits: { "sdk": ["fix: the Testing view lists a feature once"] },
      now: "2026-11-21T10:00:00Z",
    }),
    { ".": undefined, "sdk": "0.8.2026112101", "starters": undefined },
  );
});

test("release-please releases every component when appd moves to another minor", async () => {
  assert.deepEqual(
    await plan({
      appd: "0.8.4",
      latest: { "sdk": "0.8.2026111501", "starters": "0.8.2026111501" },
      // A breaking change of appd's, before 1.0: its minor.
      commits: { ".": ["feat!: a run reads appd.yaml's services in the order it gives them"] },
      now: "2026-11-21T10:00:00Z",
    }),
    { ".": "0.9.0", "sdk": "0.9.2026112101", "starters": "0.9.2026112101" },
  );
});

test("release-please takes the components from the versions it counted to appd's", async () => {
  assert.deepEqual(
    await plan({
      appd: "0.7.9",
      latest: { "sdk": "0.1.0", "starters": "0.1.7" },
      commits: {},
      now: "2026-11-21T10:00:00Z",
    }),
    { ".": undefined, "sdk": "0.7.2026112101", "starters": "0.7.2026112101" },
  );
});

// All of release-please, with this repository's own release-please-config.json, on a history that is made up: the newest commit first, each what it
// says and the files it changed, or the tags of a release that was made there. What the release pull request would release, and what it says of each.
async function propose(history) {
  register(() => new Date("2026-11-21T10:00:00Z"));
  const config = JSON.parse(readFileSync(new URL("../../release-please-config.json", import.meta.url), "utf8"));
  // (That file names the SDKs and the starters once there are accounts to publish them with.)
  for (const component of ["sdk", "starters"]) config.packages[component] ??= { "release-type": "simple", "package-name": `appd-${component}`, component, "include-component-in-tag": true, "changelog-path": "CHANGELOG.md" };
  const commits = history.map((it, i) => (Array.isArray(it) ? { sha: `sha${i}`, message: "chore: release main", files: [".release-please-manifest.json", "CHANGELOG.md", "sdk/CHANGELOG.md", "starters/CHANGELOG.md"], tags: it } : { sha: `sha${i}`, ...it }));
  const releases = commits.flatMap(({ sha, tags = [] }) => tags.map((tagName) => ({ tagName, sha, name: tagName, notes: "", url: "" }))), manifest = {};
  for (const { tagName } of releases) { const { component, version } = TagName.parse(tagName); manifest[component ?? "."] ??= version.toString(); }
  const each = async function* (list) { yield* list; };
  const github = {
    repository: { owner: "nimbusxr", repo: "appd", defaultBranch: "main" },
    getFileJson: async (path) => (path === "release-please-config.json" ? config : manifest),
    releaseIterator: () => each(releases), tagIterator: () => each(releases.map(({ tagName, sha }) => ({ name: tagName, sha }))), mergeCommitIterator: () => each(commits),
  };
  const [pr] = await (await Manifest.fromManifest(github, "main", "release-please-config.json", ".release-please-manifest.json", { logger: quiet })).buildPullRequests();
  return Object.fromEntries((pr?.body.releaseData ?? []).map((it) => [it.component || "appd", { version: it.version.toString(), notes: it.notes }]));
}
const versions = (proposed) => Object.fromEntries(Object.entries(proposed).map(([component, { version }]) => [component, version]));
const LAST = ["v0.1.4", "sdk-v0.1.2026112001", "starters-v0.1.2026112001"];

test("a fix of the edge host, or of what it is built from, releases the SDKs with appd, and says so there", async () => {
  for (const file of ["framework/edge/src/node.rs", "framework/core/src/data.rs", "framework/engine/src/types.rs", "Cargo.lock"]) {
    const proposed = await propose([{ message: "fix: Somebody who signed in is not asked to sign in", files: [file] }, LAST]);
    assert.deepEqual(versions(proposed), { appd: "0.1.5", sdk: "0.1.2026112101" }, file);
    assert.match(proposed.sdk.notes, /Somebody who signed in is not asked/);
  }
});

test("a fix of anything else releases what it is in", async () => {
  const released = async (message, ...files) => versions(await propose([{ message, files }, LAST]));
  assert.deepEqual(await released("fix: a", "framework/host/src/index.ts"), { appd: "0.1.5" });
  assert.deepEqual(await released("fix: a", "framework/edges/of-another-name.rs"), { appd: "0.1.5" });
  assert.deepEqual(await released("fix: a", "sdk/web/src/press.ts"), { sdk: "0.1.2026112101" });
  assert.deepEqual(await released("fix: a", "starters/react/src/table.tsx"), { starters: "0.1.2026112101" });
  assert.deepEqual(await released("test: a", "framework/edge/src/node.rs"), {});
  assert.deepEqual(await released("docs: a", "docs/README.md"), {});
});

test("a fix is said once, and only in the first release that has it", async () => {
  const both = await propose([{ message: "fix: In both", files: ["framework/edge/src/node.rs", "sdk/swift/Sources/Appd/Node.swift"] }, LAST]);
  assert.equal(both.sdk.notes.match(/In both/g).length, 1);
  // The SDKs were released after appd was, with the first fix.
  const later = await propose([{ message: "fix: The second", files: ["sdk/web/src/press.ts"] }, ["sdk-v0.1.2026112002"], { message: "fix: The first", files: ["framework/edge/src/node.rs"] }, LAST]);
  assert.deepEqual(versions(later), { appd: "0.1.5", sdk: "0.1.2026112101" });
  assert.match(later.sdk.notes, /The second/);
  assert.doesNotMatch(later.sdk.notes, /The first/);
});
