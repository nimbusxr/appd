// What a press that the device signs leaves on a screen, and what one device handed another. `node --test sdk/react-native/test/signed.test.mjs`
import assert from "node:assert/strict";
import { test } from "node:test";
import { over, screen, shows } from "./phone.mjs";

const words = () => [...screen.texts];
/** A piece that keeps what it was told, and through which something happens. */
const piece = () => { const it = { told: [] }; it.view = (told) => { it.told.push(told.says); it.happens = told.happened; return null; }; return it; };

test("a piece is told what stands under a name, and again when that is something else", async (t) => {
  const code = piece(), panel = await shows(t, [{ piece: { name: "code", says: { text: { $value: "code" }, size: 3 } } }], { pieces: { code: code.view } });
  assert.deepEqual(code.told.at(-1), { text: undefined, size: 3 });
  panel.put("code", "APPD1:ABC"); await over(); assert.deepEqual(code.told.at(-1), { text: "APPD1:ABC", size: 3 });
});
test("the sentence that was agreed to is there as soon as this device knows it, and so is its own word on what it did", async (t) => {
  let known = {}; const code = piece(), asks = [];
  const panel = await shows(t, [{ text: { $agreed: "l-7" } }, { piece: { name: "code", says: { text: { $slip: "l-7" } } } }], { pieces: { code: code.view } }, { handed: (id) => { asks.push(id); return known; } });
  assert.deepEqual(words(), []); assert.deepEqual([...new Set(asks)], ["l-7"]);
  known = { agrees: "Hand back Emma" }; panel.tells("$handed/l-7"); await over(); assert.deepEqual(words(), ["Hand back Emma"]); assert.deepEqual(code.told.at(-1), { text: undefined });
  known = { ...known, slip: "APPD1:SLIP" }; panel.tells("$handed/l-7"); await over(); assert.deepEqual(code.told.at(-1), { text: "APPD1:SLIP" });
});
test("what another device handed over is this one's to read: no name on the screen has it, and the component does nothing with it", async (t) => {
  const camera = piece(), pressed = [], panel = await shows(t, [{ piece: { name: "scanner", says: { name: "code" } }, on: { found: { press: async () => { pressed.push(panel.given("code")); return { what: "done", fields: {} }; } } } }],
    { pieces: { scanner: camera.view } }, { takes: (value) => String(value).startsWith("APPD1:") });
  camera.happens("found", { code: "APPD1:ABC" }); await over(); assert.equal(panel.given("code"), undefined); assert.deepEqual(pressed, []);
  camera.happens("found", { code: "9780141439587" }); await over(); assert.equal(panel.given("code"), "9780141439587"); assert.deepEqual(pressed, ["9780141439587"]);
});
test("what lies over a screen waits until a question is answered, and one that was open stays under it", async (t) => {
  let asked = true; const sheet = { over: { children: [{ text: { value: "A sheet" } }] } }, panel = await shows(t, [sheet], {}, { asked: () => asked });
  assert.deepEqual(words(), []); asked = false; panel.tells("$asked"); await over(); assert.deepEqual(words(), ["A sheet"]);
  asked = true; panel.tells("$asked"); await over(); assert.deepEqual(words(), ["A sheet"]);
});
