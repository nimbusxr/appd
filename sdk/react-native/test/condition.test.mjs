// What is there only while a value is as it says, by the cases that every SDK goes through that draws. `node --test sdk/react-native/test/condition.test.mjs`
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { over, screen, shows } from "./phone.mjs";

test("what a condition says of a value on the screen", async (t) => {
  const { cases } = JSON.parse(readFileSync(new URL("../../schemas/conditions.json", import.meta.url), "utf8"));
  const all = cases.flatMap(({ name, condition, holds, not }) => [...holds, ...not].map((value) => ({ says: `${name}: ${JSON.stringify(value)}`, condition, value, so: holds.includes(value) })));
  const panel = await shows(t, all.map(({ says, condition }, i) => ({ text: { value: says }, show: { ...condition, $value: `it${i}` } })));
  all.forEach(({ value }, i) => { if (value !== null) panel.put(`it${i}`, value); }); await over();
  assert.deepEqual(all.filter(({ says }) => screen.texts.has(says)).map(({ says }) => says), all.filter(({ so }) => so).map(({ says }) => says));
});

test("whose value that is, of several panels on a screen", async (t) => {
  const { across } = JSON.parse(readFileSync(new URL("../../schemas/conditions.json", import.meta.url), "utf8"));
  for (const { name, begins = {}, put, sees, late } of across) await t.test(name, async (t) => {
    const on = { has: new Map(), heeds: new Set() }, panels = {};
    // Each draws a text for every value that it is to have, by a condition and as it is.
    const draws = async (id) => { panels[id] = await shows(t, [{ column: { children: sees.filter(([by, , value]) => by === id && value !== null).flatMap(([, under, value]) => [{ text: { value: `${id} has ${under}` }, show: { $value: under, equals: value } }, { text: { spans: [{ value: `${id}: ${under}: ` }, { $value: under }] } }]) }, values: begins[id] ?? {} }], {}, { id, on }); };
    for (const id of ["loan", "desk"]) if (id !== late) await draws(id);
    for (const [by, under, value] of put) { panels[by].put(under, value); await over(); }
    if (late) await draws(late);
    for (const [by, under, value] of sees) {
      assert.equal(panels[by].given(under) ?? null, value, `${under} in ${by}`);
      if (value !== null) assert.ok(screen.texts.has(`${by} has ${under}`), `${by} goes by ${under}: ${[...screen.texts]}`);
    }
  });
});
