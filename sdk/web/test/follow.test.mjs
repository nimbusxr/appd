// What goes along with a finger or a scroll, by the numbers a component said: node sdk/web/test/follow.test.mjs
import assert from "node:assert/strict";
import { test } from "node:test";

globalThis.matchMedia = () => ({ matches: false }); // (Asked once, when it is loaded.)
const { along, lines, offers, seen } = await import("../blocks/says.ts");
const said = (says) => lines(says, (name) => `panel/${name}`);

test("a word goes straight from one point to the next, and is held at the ends", () => {
  const line = { from: [0, 100, 300], to: [1, 0.5, 0] };
  assert.deepEqual([-50, 0, 50, 100, 200, 300, 900].map((at) => along(line, at)), [1, 1, 0.75, 0.5, 0.25, 0, 0]);
});
test("without points a word is the number itself", () => assert.equal(along({}, 42), 42));
test("two numbers for one point are a jump: from there on it is the second", () => {
  const line = { from: [0, 100, 100, 200], to: [0, 0, 1, 1] };
  assert.deepEqual([99, 100, 101].map((at) => along(line, at)), [0, 1, 1]);
});
test("a block follows a name on its own panel, by each of the five words", () => {
  assert.deepEqual(said({ translateY: { $value: "sheet" }, opacity: { $value: "sheet", from: [0, 300], to: [1, 0] } }), [
    { word: "translateY", name: "panel/sheet", share: false },
    { word: "opacity", name: "panel/sheet", share: false, from: [0, 300], to: [1, 0] },
  ]);
  assert.deepEqual(said({ width: { $value: "sheet" }, color: { $value: "sheet" } }), []);
});
test("only a way can be a share of the block's own size", () => {
  const share = (word) => said({ [word]: { $value: "sheet", from: [0, 1], to: [0, 1], ofSize: true } })[0].share;
  assert.deepEqual(["translateX", "translateY", "scale", "rotate", "opacity"].map(share), [true, true, false, false, false]);
});
test("what cannot be done is left out, and the rest holds", () => {
  const wrong = [
    { $value: 7 }, { from: [0, 1], to: [0, 1] }, { $value: "sheet", from: [0, 1] }, { $value: "sheet", from: [0], to: [0] },
    { $value: "sheet", from: [0, 1, 2], to: [0, 1] }, { $value: "sheet", from: [1, 0], to: [0, 1] }, { $value: "sheet", from: [0, NaN], to: [0, 1] }, null,
  ];
  for (const scale of wrong) assert.deepEqual(said({ scale, rotate: { $value: "sheet" } }).map(({ word }) => word), ["rotate"], JSON.stringify(scale));
  assert.deepEqual([undefined, null, "sheet"].flatMap(said), []);
});
test("how much of a block is in sight is told in points of its scroll", () => {
  // One of 200 that begins at 1000, where 500 are in sight: it comes in from 500 on, all of it is there from 700 to 1000, and at 1200 it is gone.
  const at = (line, ...scrolled) => scrolled.map((one) => along(seen(line, 1000, 200, 500), one));
  assert.deepEqual(at({}, 0, 500, 600, 700, 850, 1000, 1050, 1200, 5000), [1, 1, 0.5, 0, 0, 0, -0.25, -1, -1]);
  assert.deepEqual(at({ from: [0, 1], to: [1, 0.9] }, 0, 500, 600, 700, 1000, 1200).map((v) => Math.round(v * 1000) / 1000), [0.9, 0.9, 0.95, 1, 1, 1]);
  assert.deepEqual(at({ from: [-1, 0, 0.5], to: [0, 1, 0] }, 500, 600, 650, 700, 1000, 1100, 1200), [0, 0, 0.5, 1, 1, 0.5, 0]);
  // A jump: from the half of it on.
  assert.deepEqual(at({ from: [0.5, 0.5], to: [1, 0] }, 599, 601), [0, 1]);
});
test("one that is larger than its place is all there while it fills it", () => {
  assert.deepEqual([600, 750, 1000, 1500, 1750, 2000].map((one) => along(seen({}, 1000, 1000, 500), one)), [0.8, 0.5, 0, 0, -0.5, -1]);
});
test("a stop with a label is there for whoever does not drag", () => {
  assert.equal(offers({ drag: { y: { stops: [{ at: 0 }, { at: 300, label: "Close" }] } } }), true);
  assert.equal(offers({ drag: { y: { stops: [{ at: 0 }, { at: 300 }] } } }), false);
  assert.equal(offers({ drag: { x: { stops: [{ label: "Nowhere" }] } } }), false);
  assert.equal(offers({}), false);
});
