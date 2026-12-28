// How `"format": "day"` writes a day on a phone, by the cases that every SDK goes through that draws. `node --test sdk/react-native/test/days.test.mjs`
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { screen, shows } from "./phone.mjs";

const { TZ } = process.env; test.afterEach(() => { if (TZ === undefined) delete process.env.TZ; else process.env.TZ = TZ; });
for (const { name, zone, now, time, date, is } of JSON.parse(readFileSync(new URL("../../schemas/days.json", import.meta.url), "utf8")).cases) test(`a day: ${name}`, async (t) => {
  process.env.TZ = zone; t.mock.timers.enable({ apis: ["Date"], now: Date.parse(now) });
  await shows(t, [{ text: { ...(date ? { date } : { time: Date.parse(time) }), format: "day" } }]);
  assert.ok(screen.texts.has(is), [...screen.texts].join(", "));
});
