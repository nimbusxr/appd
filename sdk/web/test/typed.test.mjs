// What an input has after somebody typed, by the cases that every SDK goes through that draws: node --test sdk/web/test/typed.test.mjs
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { read } from "../blocks/says.ts";

const { cases } = JSON.parse(readFileSync(new URL("../../schemas/typed.json", import.meta.url), "utf8"));
for (const { name, kind, typed, is } of cases) test(`an input: ${name}`, () => assert.deepEqual(typed.reduce((_, words) => read(words, kind), null), is));
