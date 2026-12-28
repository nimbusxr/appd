// What a condition says of a value on the screen, by the cases that every SDK goes through that draws: node sdk/web/test/condition.test.mjs
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { meets } from "../blocks/says.ts";
import { opened, screen, soon } from "./browser.mjs";

const { across, cases } = JSON.parse(readFileSync(new URL("../../schemas/conditions.json", import.meta.url), "utf8"));
for (const { name, condition, holds, not } of cases) test(`a condition: ${name}`, () => {
  for (const value of [...holds, ...not]) assert.equal(meets(condition, value), holds.includes(value), JSON.stringify(value));
  assert.equal(meets(condition, undefined), false, "a value that nobody said");
});
// (What a component says it begins with is put there by whoever draws it, in a browser.)
for (const { name, put, sees } of across.filter((one) => !one.begins && !one.late)) test(`whose value that is: ${name}`, async () => {
  const { home } = await opened(screen("home", { id: "loan", blocks: [{ text: "loan" }] }, { id: "desk", blocks: [{ text: "desk" }] })), panel = (id) => home.view.panels.find((one) => one.id === id), heard = [];
  panel("desk").heeds((one) => heard.push(one));
  for (const [by, under, value] of put) { panel(by).put(under, value); await soon(); }
  for (const [by, under, value] of sees) {
    assert.equal(panel(by).given(under) ?? null, value, `${under} in ${by}`);
    if (value !== null) { assert.ok(meets({ $value: under, equals: value }, panel(by).given(under))); assert.ok(heard.includes(under.includes("/") ? under : `${by}/${under}`), "and whoever draws another panel hears of it"); }
  }
});
