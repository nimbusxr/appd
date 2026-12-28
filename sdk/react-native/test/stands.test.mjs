// What stands somewhere in a view of the phone's own, in three dimensions or on a map: which block it is, where it hangs, and what is heard and pressed of it.
import assert from "node:assert/strict";
import { registerHooks } from "node:module";
import { test } from "node:test";
import { natives, over, screen, shows } from "./phone.mjs";
registerHooks({ resolve: (name, context, next) => next(name === "@nimbusxr/appd-react-native" ? new URL("../src/piece.tsx", import.meta.url).href : name, context) });
const { SolidScene } = await import("../scene/src/index.tsx"), { AppleMap } = await import("../map/src/index.tsx");

const words = (value) => ({ text: { value } }), says = { name: "copy", chosen: "accent", things: [
  { key: "left", label: "The left shelf", color: "#123456", box: { size: [1, 1, 1] }, at: [0, 0, 0] },
  { block: words("Emma"), at: [0, 1, 0] },
  { hologram: {}, fallback: { block: words("Walden"), at: [1, 1, 0] } },
  { hologram: {} },
] };
const scene = { piece: { name: "scene", says }, on: { pressed: { event: "chosen" } }, fallback: words("A list of the shelves") };

test("a view in three dimensions is told what there is to see, and which of the things each of its children is", async (t) => {
  const panel = await shows(t, [scene], { pieces: { scene: SolidScene }, theme: { accent: "#ff0000" } }), { AppdScene } = natives;
  assert.equal(AppdScene.scene, says); assert.deepEqual(AppdScene.stands, [0, 1, 2]); assert.deepEqual(AppdScene.colors, { line: AppdScene.colors.line, accent: "#ff0000", "#123456": "#123456" });
  assert.ok(screen.texts.has("Emma")); assert.ok(screen.texts.has("Walden"));
  AppdScene.onPressed({ nativeEvent: { key: "left" } }); await over();
  assert.equal(panel.given("copy"), "left"); assert.equal(natives.AppdScene.chosen, "left");
});
test("where nothing can draw it its fallback is there", async (t) => {
  await shows(t, [scene], { pieces: { scene: SolidScene } }); natives.AppdScene.onCannot(); await over();
  assert.ok(screen.texts.has("A list of the shelves")); assert.ok(!screen.texts.has("Emma"));
});
test("a map is told where each of its markers stands, and leaves out what stands nowhere", async (t) => {
  const markers = [{ at: [16.37, 48.2], key: "main", block: words("Main library") }, { at: "here", block: words("Nowhere") }, { at: [16.4, 48.21], block: words("The other one") }];
  await shows(t, [{ piece: { name: "map", says: { center: [16.37, 48.2], markers } } }], { pieces: { map: AppleMap } });
  assert.deepEqual([natives.AppdMap.center, natives.AppdMap.zoom, natives.AppdMap.places], [[16.37, 48.2], 13, [16.37, 48.2, 16.4, 48.21]]);
  assert.ok(screen.texts.has("Main library")); assert.ok(!screen.texts.has("Nowhere"));
});
