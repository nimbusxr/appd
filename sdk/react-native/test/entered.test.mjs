// What was slid or chosen. `node --test sdk/react-native/test/entered.test.mjs`
import assert from "node:assert/strict";
import { test } from "node:test";
import { day, stepped, way, written } from "../src/entered.ts";

test("a slider goes in whole steps from the least, and never beyond either end", () => {
  const tenths = way({ min: 0, max: 1, step: 0.1 }), weeks = way({ min: 1, max: 6, step: 2 });
  assert.equal(stepped(0.31, tenths), 0.3); assert.equal(stepped(7, tenths), 1); assert.equal(stepped(undefined, weeks), 1);
  assert.equal(stepped(6, weeks), 5); assert.equal(stepped(33.3333, way({})), 33); assert.equal(stepped(5.9683544304, way({ min: 1, max: 6 })), 5.95); assert.equal(stepped(4, way({ min: 5, max: 1 })), 5);
});
test("a day is the same day wherever the device is", () => {
  for (const words of ["2027-01-17", "2024-02-29", "2027-03-28", "2027-11-07"]) assert.equal(written(day(words)), words);
  for (const words of ["2027-02-30", "tomorrow", "", undefined, null]) assert.equal(day(words), undefined);
});
