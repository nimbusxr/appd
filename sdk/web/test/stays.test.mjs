// By how much a page is scrolled so that what somebody looks at stays where it is, by the cases that Flutter goes through too. `node --test sdk/web/test/stays.test.mjs`
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { reads, stays } from "../src/stays.ts";

const { cases } = JSON.parse(readFileSync(new URL("../../schemas/stays.json", import.meta.url), "utf8"));
for (const { name, was, now, top, room, gone, inside, by } of cases) test(name, () => assert.equal(stays(new Map(Object.entries(was)), new Map(Object.entries(now)), top, room, gone, inside), by));

test("somebody reads the first that begins in view, further in than whatever begins above that", () => {
  // Each is so high as it says, or as those that are in it, which stand one under the other.
  const lays = (name, of, from = 0) => { let to = from; const children = (Array.isArray(of) ? of : []).map(([name, of]) => { const one = lays(name, of, to); to = one.to; return one; }); return { name, children, to: to = Array.isArray(of) ? to : from + of, getBoundingClientRect: () => ({ top: from, bottom: to }) }; };
  const page = lays("panel", [["title", 30], ["nothing", 0], ["list", [["heading", 0], ["row 1", 50], ["row 2", [["name", 20], ["words", 40]]], ["row 3", 50]]], ["foot", 30]]);
  // The heading of the list sticks to the edge once somebody has scrolled past where it stands.
  let far = 0; page.children[2].children[0].getBoundingClientRect = () => { const top = Math.max(30, far); return { top, bottom: top + 5 }; };
  const at = (edge) => { far = edge; return reads(page, edge, ({ name }) => name === "heading")?.name; };
  assert.deepEqual([0, 10, 40, 80, 90, 110, 145, 195, 250].map(at), ["title", "title", "row 1", "row 2", "name", "words", "row 3", "foot", undefined]);
});
