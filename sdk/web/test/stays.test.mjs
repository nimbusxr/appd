// By how much a page is scrolled so that what somebody looks at stays where it is, by the cases that Flutter goes through too. `node --test sdk/web/test/stays.test.mjs`
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { stays } from "../src/stays.ts";

const { cases } = JSON.parse(readFileSync(new URL("../../schemas/stays.json", import.meta.url), "utf8"));
for (const { name, was, now, top, room, gone, by } of cases) test(name, () => assert.equal(stays(new Map(Object.entries(was)), new Map(Object.entries(now)), top, room, gone), by));
