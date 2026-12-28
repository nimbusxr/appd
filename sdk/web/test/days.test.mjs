// How `"format": "day"` writes a day, by the cases that every SDK goes through that draws: node --test sdk/web/test/days.test.mjs
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { written } from "../blocks/says.ts";

const { cases } = JSON.parse(readFileSync(new URL("../../schemas/days.json", import.meta.url), "utf8")), { TZ } = process.env;
test.afterEach(() => { if (TZ === undefined) delete process.env.TZ; else process.env.TZ = TZ; });
for (const { name, zone, now, time, date, is } of cases) test(`a day: ${name}`, (t) => {
  process.env.TZ = zone; t.mock.timers.enable({ apis: ["Date"], now: Date.parse(now) });
  assert.equal(written(date ? { date, format: "day" } : { time: Date.parse(time), format: "day" }), is);
});
test("a date has its year always", () => assert.deepEqual([written({ date: `${new Date().getFullYear()}-01-07` }), written({ date: "2020-01-07", format: "date" })], [`Jan 7, ${new Date().getFullYear()}`, "Jan 7, 2020"]));
