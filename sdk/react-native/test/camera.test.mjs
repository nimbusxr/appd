// The camera among the blocks: what it read stands on the panel and is acted on, what lies over it is drawn, and where there is none its `fallback` is.
import assert from "node:assert/strict";
import { registerHooks } from "node:module";
import { test } from "node:test";
import { natives, over, screen, shows } from "./phone.mjs";
// (What it needs of the SDK is the place it stands in.)
registerHooks({ resolve: (name, context, next) => next(name === "@nimbusxr/appd-react-native" ? new URL("../src/piece.tsx", import.meta.url).href : name, context) });
const { CameraScanner } = await import("../camera/src/index.tsx");

const scanner = { piece: { name: "scanner", says: { name: "code", formats: ["ean_13"], over: { text: { value: "Hold it over the label" } } } }, on: { found: { event: "found" } }, fallback: { text: { value: "No camera here" } } };
const reads = (code) => natives.AppdCamera.onFound({ nativeEvent: { code } });

test("what it read stands under its name, and what lies over it is a block", async (t) => {
  const panel = await shows(t, [scanner], { pieces: { scanner: CameraScanner } });
  assert.deepEqual(natives.AppdCamera.formats, ["ean_13"]); assert.ok(screen.texts.has("Hold it over the label"));
  reads("9780141439587"); assert.equal(panel.given("code"), "9780141439587");
});
test("what was still being read when it went is not heard any more", async (t) => {
  const panel = await shows(t, [scanner], { pieces: { scanner: CameraScanner } });
  await panel.draw([{ text: { value: "Lend it" } }]);
  reads("9780141439587"); assert.equal(panel.given("code"), undefined);
});
test("where there is no camera its fallback is drawn", async (t) => {
  await shows(t, [scanner], { pieces: { scanner: CameraScanner } });
  natives.AppdCamera.onCannot(); await over();
  assert.ok(screen.texts.has("No camera here")); assert.ok(!screen.texts.has("Hold it over the label"));
});
