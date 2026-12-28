// Where many rows are, of which a few are drawn. `node --test sdk/react-native/test/rows.test.mjs`
import assert from "node:assert/strict";
import { test } from "node:test";
import { Rows } from "../src/rows.ts";

const many = (n) => Array.from({ length: n }, (_, i) => `row-${i}`);
test("what nobody saw yet is as high as the first one was, and what was seen as it was", () => {
  const rows = new Rows(); rows.has(many(100), 10);
  assert.equal(rows.begin(100), 1000, "nobody knows how high they are");
  rows.is("row-0", 40); rows.is("row-1", 90);
  assert.equal(rows.begin(1), 50); assert.equal(rows.begin(2), 150); assert.equal(rows.begin(3), 200); assert.equal(rows.begin(100), 150 + 98 * 50);
  rows.is("row-1", 90.4); assert.equal(rows.begin(2), 150, "a pixel more is no other height");
  assert.equal(rows.room(2, 5), 140, "three of 40 and the two gaps between them");
  assert.deepEqual([-5, 0, 49, 50, 149, 150, 1e9].map((y) => rows.at(y)), [0, 0, 0, 1, 1, 2, 99]);
});
test("one that comes or goes takes nothing from the others", () => {
  const rows = new Rows(); rows.has(many(3), 0); for (const [i, high] of [10, 20, 30].entries()) rows.is(`row-${i}`, high);
  rows.has(["new", "row-0", "row-2"], 0); assert.deepEqual([0, 1, 2, 3].map((at) => rows.begin(at)), [0, 10, 20, 50]);
});
test("as much is drawn before and after what is in sight, and it stays for whoever goes back a little", () => {
  const rows = new Rows(); rows.has(many(1000), 0); rows.is("row-0", 50);
  const first = rows.drawn(0, 800, [0, 0]); assert.deepEqual(first, [0, 33]);
  assert.deepEqual(rows.drawn(400, 1200, first), [0, 41]); assert.deepEqual(rows.drawn(300, 1100, [0, 41]), [0, 41]);
  assert.deepEqual(rows.drawn(20000, 20800, [0, 41]), [384, 433], "far away, nothing of it is kept");
  assert.deepEqual(rows.drawn(49200, 50000, [960, 990]), [960, 1000]);
});
