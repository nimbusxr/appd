// SPDX-License-Identifier: Apache-2.0
import assert from "node:assert/strict";
import { test } from "node:test";
import { refusal } from "./by-hand.mjs";

const may = (version, more = {}) => refusal(version, { ref: "refs/heads/main", released: undefined, first: "0.1.0", tags: [], ...more });

test("the first release is the one the config names, or a pre-release of it", () => {
  for (const version of ["0.1.0", "0.1.0-rc.1", "0.1.0-beta.12"]) assert.equal(may(version), null);
  assert.equal(may("0.2.0"), "0.2.0 does not come next: there is no release yet, so it has to be 0.1.0, or a pre-release of it.");
  assert.match(may("0.0.1"), /does not come next/);
});
test("after a release comes the next patch or the next minor, and none is left out", () => {
  const more = { released: "0.1.0", tags: ["v0.1.0", "sdk-v0.1.2026122701"] };
  for (const version of ["0.1.1", "0.2.0", "0.2.0-rc.1"]) assert.equal(may(version, more), null);
  assert.equal(may("0.3.0", more), "0.3.0 does not come next: the last release is 0.1.0, so it has to be 0.1.1 or 0.2.0, or a pre-release of one of them.");
  for (const version of ["0.1.0", "0.1.0-rc.1", "0.1.2", "1.0.0"]) assert.match(may(version, more), /does not come next/);
  assert.equal(may("2.0.0", { released: "1.4.2" }), null);
});
test("nothing is released twice", () => {
  assert.equal(may("0.1.0-rc.1", { tags: ["v0.1.0-rc.1"] }), "v0.1.0-rc.1 is there already. A version is released once: take the next pre-release.");
  assert.equal(may("0.1.0-rc.2", { tags: ["v0.1.0-rc.1"] }), null);
});
test("a release that main does not know of is to be written down first", () => {
  for (const version of ["0.1.0", "0.1.1", "0.1.0-rc.2"]) assert.match(may(version, { tags: ["v0.1.0"] }), /v0\.1\.0 is released already, .* needs \{ "\.": "0\.1\.0" \} before the next one/);
});
test("only from main", () => {
  assert.equal(may("0.1.0", { ref: "refs/heads/try" }), "A release is made from main, and this run is on refs/heads/try.");
  assert.match(may("0.1.0", { ref: "refs/tags/v0.1.0" }), /made from main/);
});
test("only what is written as a version", () => {
  for (const version of ["", "v0.1.0", "0.1", "0.1.0 ", "00.1.0", "0.1.0-rc", "0.1.0-rc.0", "0.1.0-next.1", "0.1.0+1", "0.1.0\n0.1.1", "0.1.0;id", "$(id)"]) assert.match(may(version), /is no version that can be released/, JSON.stringify(version));
});
