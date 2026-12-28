// Where blocks are, as in a browser: the cases that the tests in Swift, Kotlin and Dart go through as well. React Native's own way of laying out is asked
// (`places.cpp`), so its packages are needed: `mise run react-native:test`.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { registerHooks } from "node:module";
import { test } from "node:test";
import { createElement } from "react";
import { over, screen, shows } from "./phone.mjs";

const { PLACES } = process.env, { cases } = JSON.parse(readFileSync(new URL("../../schemas/widths.json", import.meta.url), "utf8"));
/** What says nothing of where something is. */
const LOOKS = /^(background\w+|borderColor|borderRadius|boxShadow|opacity|zIndex|transform\w*)$/;

/** Where each view of a page is that is so wide. */
function places(page, wide) {
  const all = [], lines = [`0 width ${wide}`];
  const goes = (one, depth) => { all.push(one); lines.push([depth, ...Object.entries(JSON.parse(one.says["data-lays"])).filter(([word]) => !LOOKS.test(word)).flat()].join(" ")); for (const inside of one.children) goes(inside, depth + 1); };
  for (const one of page.children) goes(one, 1);
  const said = execFileSync(PLACES, { input: `${lines.join("\n")}\n`, encoding: "utf8" }).trim().split("\n").slice(1).map((line) => line.split(" ").map(Number));
  return new Map(all.map((one, i) => [one, said[i]]));
}

/** Where those are that have a name. (It is said where a phone reads what lies over what.) */
const named = (page, wide) => Object.fromEntries([...places(page, wide)].map(([view, place]) => [JSON.parse(view.says["data-lays"]).zIndex, place.join(" ")]).filter(([name]) => typeof name === "string"));
const skip = !PLACES && "React Native's packages are not asked: mise run react-native:test";

for (const { name, panel: wide, at, blocks } of cases) test(name, { skip }, async (t) => {
  const { View } = globalThis.phone, root = (one) => { while (one.up) one = one.up; return one; };
  screen.size = (view) => places(root(view), wide).get(view).slice(2);
  const piece = ({ says }) => createElement(View, { style: { width: says.wide, height: says.tall, zIndex: says.name } });
  const { page } = await shows(t, blocks, { pieces: { at: piece } });
  // (Whoever is another size hears of it, until nobody is.)
  for (let before; before !== (before = JSON.stringify([...places(page, wide).values()]));) { for (const [heard, view] of [...screen.laid]) { const [x, y, width, height] = places(page, wide).get(view) ?? []; if (width !== undefined) heard({ nativeEvent: { layout: { x, y, width, height } } }); } await over(); }
  assert.deepEqual(named(page, wide), at);
});

registerHooks({ resolve: (name, context, next) => next(name === "@nimbusxr/appd-react-native" ? new URL("../src/piece.tsx", import.meta.url).href : name, context) });
const { AppleMap } = await import("../map/src/index.tsx");
test("what stands on a map has the middle of its lower edge at the corner from where the map moves it, or its own middle", { skip }, async (t) => {
  const { View } = globalThis.phone, block = (name) => ({ column: { children: [{ piece: { name: "at", says: { name } } }] }, style: { padding: 5 } });
  const markers = [{ at: [0, 0], block: block("foot") }, { at: [0, 0], anchor: "center", block: block("middle") }];
  const { page } = await shows(t, [{ piece: { name: "map", says: { center: [0, 0], markers } } }], { pieces: { map: AppleMap, at: ({ says }) => createElement(View, { style: { width: 60, height: 20, zIndex: says.name } }) } });
  assert.deepEqual(named(page, 300), { foot: "-30 -25 60 20", middle: "-30 -10 60 20" });
});
