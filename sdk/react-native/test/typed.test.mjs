// What a field is told while somebody types. `node --test sdk/react-native/test/typed.test.mjs`
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { flushSync, over, shows, typing } from "./phone.mjs";

const pages = (body) => [{ input: { name: "pages", kind: "number", ...body } }];
// (A phone has React draw at once when a key was pressed. So it is with one that has it draw when there is time for that.)
for (const [when, draws] of [["at once", flushSync], ["when there is time", (does) => does()]]) test(`whoever types is never told what was there before, drawn ${when}`, async (t) => {
  const panel = await shows(t, pages({})); typing.urgent = draws;
  assert.equal(typing.field.value, "");
  for (const text of ["3", "3.", "3.5", "3.5,", "3.5", "3,", "3,5", "", "1"]) { typing.field.types(text); await over(); assert.deepEqual(typing.told.filter((one) => one !== text), [], `after "${text}"`); assert.equal(typing.field.value, text); }
  assert.equal(panel.given("pages"), 1);
});
test("what somebody else puts there is there", async (t) => {
  const panel = await shows(t, pages({ value: 7 }));
  assert.equal(typing.field.value, "7"); typing.field.types("7."); await over(); assert.equal(typing.field.value, "7."); assert.equal(panel.given("pages"), 7);
  panel.put("pages", 12); await over(); assert.equal(typing.field.value, "12");
});
test("once it is done, what was typed for it is gone, and what was chosen for it stays", async (t) => {
  let shelf; const lend = { asks: ["pages", "shelf"], press: async () => ({ what: "done" }) };
  const panel = await shows(t, [...pages({}), { piece: { name: "shelves" }, on: { pressed: lend } }], { pieces: { shelves: ({ happened }) => { shelf = happened; return null; } } });
  typing.field.types("7"); await over(); shelf("pressed", { shelf: "left" }); await over();
  assert.equal(panel.given("shelf"), "left"); assert.equal(panel.given("pages"), undefined); assert.equal(typing.field.value, "");
});
// The cases that every SDK goes through that draws.
for (const { name, kind, typed, is } of JSON.parse(readFileSync(new URL("../../schemas/typed.json", import.meta.url), "utf8")).cases) test(`an input: ${name}`, async (t) => {
  const panel = await shows(t, [{ input: { name: "it", kind } }]);
  for (const text of typed) { typing.field.types(text); await over(); }
  assert.deepEqual(panel.given("it") ?? null, is); assert.equal(typing.field.value, typed.at(-1) ?? "");
});
