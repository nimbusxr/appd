// What becomes of a number that a finger or a press moves, on a made-up phone: one that says a moment later what was set, as real ones do.
import assert from "node:assert/strict";
import { registerHooks } from "node:module";
import { test } from "node:test";

/** What the phone has yet to report, and what is on its way there. */
let late = [], going = [];
class Value {
  tells = new Set(); now;
  constructor(now) { this.now = now; }
  is(value) { this.now = value; for (const tell of this.tells) tell({ value }); }
  setValue(value) { this.stopAnimation(); this.is(value); late.push(() => this.is(value)); }
  stopAnimation() { for (const one of going.filter((one) => one.value === this)) { going = going.filter((other) => other !== one); one.over({ finished: false }); } }
  addListener(tell) { this.tells.add(tell); }
  interpolate() { return this; }
}
const goes = (value, { toValue }) => ({ start: (over) => { value.stopAnimation(); going.push({ value, to: toValue, over }); } });
globalThis.phone = { Animated: { Value, divide: (value) => value, add: (value) => value, timing: goes, spring: goes }, Easing: { out: () => 0 } };
registerHooks({ resolve: (name, context, next) => (name === "react-native" ? { url: "data:text/javascript,export const { Animated, Easing } = globalThis.phone", shortCircuit: true } : next(name, context)) });
const { Stage } = await import("../src/stage.ts");

const reports = () => { const all = late; late = []; for (const one of all) one(); };
/** It gets so far on its way, as a part of it. */
const frame = (part) => { const [{ value, to }] = going; value.is(value.now + (to - value.now) * part); };
const arrives = () => { const [one] = going; going = []; one.value.is(one.to); one.over({ finished: true }); reports(); };

/** A panel with a sheet: it is closed where `sheet` is 1, and 300 points high. */
function sheet(t) {
  late = []; going = [];
  const has = new Map(), heeds = new Set(), stage = new Stage(), full = (name) => (name.includes("/") ? name : `loans/${name}`), said = [];
  stage.panel = { id: "loans", given: (name) => has.get(full(name)), put: (name, value) => { has.set(full(name), value); said.push(value); for (const tell of heeds) tell(full(name)); }, heeds: (tell) => { heeds.add(tell); return () => heeds.delete(tell); } };
  t.after(stage.begin());
  stage.learns([{ column: { children: [] }, values: { sheet: 1 }, drag: { y: { name: "sheet", ofSize: true, stops: [{ at: 0 }, { at: 1 }] } } }]);
  reports(); said.length = 0;
  return { stage, said, it: stage.moving("loans/sheet"), now: () => has.get("loans/sheet") };
}
const opened = (t) => { const all = sheet(t); void all.stage.does({ put: { sheet: 0 } }); all.stage.sized("loans/sheet", 300); reports(); arrives(); all.said.length = 0; return all; };

test("a sheet that comes up is not taken for a closed one by what the phone says late", (t) => {
  const { stage, said, now } = sheet(t);
  void stage.does({ put: { sheet: 0 } });
  assert.equal(now(), 0.999); assert.equal(going.length, 0, "it waits until it is known how large it is");
  stage.sized("loans/sheet", 300); reports();
  assert.ok(now() > 0.99 && now() < 1, `it is ${now()}`);
  frame(0.5); reports(); assert.ok(Math.abs(now() - 0.4995) < 1e-6);
  arrives(); assert.equal(now(), 0); assert.ok(!said.includes(1));
});
test("what a finger adds counts from where it was, up to the moment it lets go, and no further than it ends", (t) => {
  const { stage, it, now } = opened(t); let over = 0;
  assert.equal(stage.catches("loans/sheet"), false);
  it.pull.is(-60); assert.equal(now(), 0); it.pull.is(150); assert.equal(now(), 0.5);
  stage.lets("loans/sheet", 180); assert.equal(now(), 0.6);
  stage.runs("loans/sheet", 1, 0, () => over++); reports(); assert.equal(now(), 0.6);
  frame(0.5); assert.equal(now(), 0.8);
  arrives(); assert.equal(now(), 1); assert.equal(over, 1);
});
test("one that is caught on its way stays under the finger", (t) => {
  const { stage, it, now } = opened(t); let over = 0;
  stage.runs("loans/sheet", 1, 0, () => over++); frame(0.5);
  assert.equal(stage.catches("loans/sheet"), true); reports(); assert.equal(now(), 0.5); assert.equal(going.length, 0);
  it.pull.is(-30); assert.equal(now(), 0.4); assert.equal(over, 0);
});
test("one that gets another size on its way goes on from where it is", (t) => {
  const { stage, now } = opened(t);
  stage.runs("loans/sheet", 1, 0, () => {}); frame(0.5); stage.sized("loans/sheet", 600); reports();
  assert.equal(now(), 0.5); arrives(); assert.equal(now(), 1);
});
test("where nothing of it is ever on the screen, it is there all the same", (t) => {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const { stage, now } = sheet(t);
  void stage.does({ put: { sheet: 0 } }); assert.equal(now(), 0.999);
  t.mock.timers.tick(500); assert.equal(now(), 0);
});
test("an input has what its component said for it, until somebody types", (t) => {
  const field = { input: { name: "title" } };
  for (const says of [(value) => ({ ...field, values: { title: value } }), (value) => ({ column: { children: [field] }, values: { title: value } }), (value) => ({ input: { name: "title", value } }), (value) => ({ input: { name: "title", value }, values: { title: "Another" } })]) {
    const { stage } = sheet(t), title = () => stage.panel.given("title");
    stage.learns([says("Emma")]); assert.equal(title(), "Emma");
    stage.panel.put("title", "Emma, or");
    stage.learns([{ column: { children: [says("Emma"), { text: { value: "Something else is new" } }] } }]); assert.equal(title(), "Emma, or");
    // (What comes later, further down a list, takes back nothing.)
    stage.learns([field], true); assert.equal(title(), "Emma, or");
    stage.learns([says("Persuasion")]); assert.equal(title(), "Persuasion");
    stage.learns([field]); assert.equal(title(), undefined);
  }
});
test("one that nobody said anything of is what it is while nobody touches it", (t) => {
  const { stage } = sheet(t);
  stage.learns([{ slider: { name: "weeks", min: 1, max: 6 } }, { column: { children: [{ switch: { name: "post" } }, { choice: { name: "branch", options: [{ value: "north" }, { value: "south" }] } }] } }]);
  assert.deepEqual(["weeks", "post", "branch"].map((name) => stage.panel.given(name)), [1, false, "north"]);
});
