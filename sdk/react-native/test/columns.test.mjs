// How wide the columns of a table are, and how many a grid has. `node --test sdk/react-native/test/columns.test.mjs`
import assert from "node:assert/strict";
import { test } from "node:test";
import { beside, columns } from "../src/columns.ts";

test("what is left is shared by all of them", () => assert.deepEqual(columns([undefined, undefined], [100, 50], 10, 200), [120, 70]));
test("the one with the highest rank goes first, and one without stays", () => {
  assert.deepEqual(columns([undefined, 1, 2], [100, 60, 60], 10, 200), [115, 75, undefined]);
  assert.deepEqual(columns([undefined, 1, 2], [100, 60, 60], 10, 100), [100, undefined, undefined]);
});
test("what is missing is taken from the widest, and a narrow one keeps what it has", () => {
  assert.deepEqual(columns([undefined, undefined], [300, 50], 10, 200), [140, 50]);
  assert.deepEqual(columns([undefined, undefined, undefined], [500, 48, 400], 0, 300), [126, 48, 126]);
  assert.deepEqual(columns([undefined, undefined], [300, 50], 10, 0), [0, 0]);
});
test("a grid has as many as fit, each at least that wide, and no fewer than it says", () => {
  assert.deepEqual([359, 805, 806].map((room) => beside(2, 260, 13, room)), [2, 2, 3]);
  assert.deepEqual([beside(undefined, 260, 13, 359), beside(3, undefined, 13, 359), beside(undefined, undefined, 13, 359)], [1, 3, 1]);
  assert.deepEqual([beside(0, 260, 13, 359), beside(-2, undefined, 13, 359), beside(2, 0, 13, 359)], [1, 1, 2]);
});
