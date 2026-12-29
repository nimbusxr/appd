// A component that was given more than each may take is put aside after so much, and whoever else waits goes first; any other
// computes in one go (docs/adrs/0148): node --test framework/host/limits.test.mjs
//
// This is the code around a component as the host has it, in the cloud (src/shim.js.txt) and on an edge server (src/guest.js.txt),
// and what a component's own code is made into (framework/core/src/limits.rs). What comes first is asked, never how long something takes.
import assert from "node:assert/strict";
import { join } from "node:path";
import { test } from "node:test";
import { held } from "../edge/src/inside/limits.js";
import { load } from "./test-object.mjs";

const { ask, limited } = await load(["core.ts"]);
const LIMITS = join(import.meta.dirname, "../edge/src/inside/limits.js"), USUAL = ask({ op: "share" }), MORE = { ...USUAL, steps: 5 * USUAL.steps };
/** With what is around it: `Component` or `Guest`, for one module. */
const around = async (file, wasm, may) => {
  globalThis.appdTestModule = new WebAssembly.Module(limited(wasm, may));
  const it = await load(file, (text) => {
    const lines = ['import module from "./component.wasm";', 'import { held } from "./limits.js";'];
    for (const line of lines) assert.ok(text.includes(line), `${file} has no line ${line} any more`);
    return text.replace(lines[0], "const module = globalThis.appdTestModule;").replace(lines[1], `import { held } from ${JSON.stringify(LIMITS)};`) + (file === "shim.js.txt" ? "\nexport { Guest };\n" : "");
  });
  // Each runs it once: so many letters in, and what it said out.
  return file === "shim.js.txt" ? async (letters) => (await new it.Guest().invoke("a".repeat(letters), null, may.steps)).ok
    : async (letters) => JSON.parse(new TextDecoder().decode(await new it.Component().run(new Uint8Array(letters), null, may.steps))).ok;
};
/** (module (import "appd" "input_len" (func (result i32))) (import "appd" "output" (func (param i32 i32)))
 *    (memory (export "memory") 1) (data (i32.const 0) "{\"ok\":true}")
 *    (func (export "appd_handle") (local i32) (local.set 0 (i32.mul (call 0) (i32.const 1000000)))
 *      (loop (br_if 0 (local.tee 0 (i32.sub (local.get 0) (i32.const 1)))))
 *      (call 1 (i32.const 0) (i32.const 11)))): some 29 million steps for each letter of what it is given. */
const COUNTS = Uint8Array.fromHex("0061736d01000000010d036000017f60027f7f00600000022002046170706409696e7075745f6c656e00000461707064066f75747075740001030201020503010001071802066d656d6f727902000b617070645f68616e646c6500020a21011f01017f100041c0843d6c21000340200041016b22000d000b4100410b10010b0b11010041000b0b7b226f6b223a747275657d");
/** (module (memory (export "memory") 1) (func (loop (br 0))) (start 0) (func (export "appd_handle"))): it never begins. */
const ENDLESS = Uint8Array.fromHex("0061736d0100000001040160000003030200000503010001071802066d656d6f727902000b617070645f68616e646c6500010801000a0c02070003400c000b0b02000b");
const [LITTLE, LONG] = [1, 60];

for (const file of ["shim.js.txt", "guest.js.txt"]) {
  test(`${file}: one that was given more lets whoever waits go first, and says the same`, async () => {
    const counts = await around(file, COUNTS, MORE), order = [];
    setTimeout(() => order.push("somebody else"));
    const long = counts(LONG).then((said) => order.push(["long", said]));
    await Promise.all([long, counts(LITTLE).then((said) => order.push(["little", said]))]);
    assert.deepEqual(order, [["little", true], "somebody else", ["long", true]]);
  });

  test(`${file}: one that has what each has is done in one go`, async () => {
    const counts = await around(file, COUNTS, USUAL), order = [];
    setTimeout(() => order.push("somebody else"));
    await counts(LONG).then((said) => order.push(said));
    assert.deepEqual(order, [true]);
  });

  test(`${file}: whoever takes more than it may is told so in the same words`, async () => {
    for (const may of [USUAL, { ...USUAL, steps: USUAL.steps + 1 }, MORE]) {
      await assert.rejects((await around(file, COUNTS, may))(400), new Error(`it took more than the ${may.steps} million steps it has for one request`));
    }
  });

  test(`${file}: one that never begins is ended, whatever it was given`, async () => {
    for (const may of [USUAL, MORE]) await assert.rejects((await around(file, ENDLESS, may))(LITTLE), /unreachable|suspend/);
  });
}

/** What it may take of a module, as whoever is around it has it, and what is left in its own counter. */
const begun = (may) => {
  const instance = new WebAssembly.Instance(new WebAssembly.Module(limited(COUNTS, may)), { appd: { input_len: () => 1, output() {}, $appd_turn() {} } }), limits = held(instance);
  limits.begin(may.steps);
  return { limits, left: () => Number(instance.exports.$appd_left.value) / 1e6 };
};

test("what is done for it outside its code uses up its slice, and it is put aside when its code goes on", async () => {
  const { limits, left } = begun(MORE);
  // The first slice is a short one.
  const first = left();
  limits.more();
  const slice = left();
  assert.ok(first < slice && slice < MORE.steps);
  // A byte that it says is 50 steps: half a slice, and then more than there is left of it.
  limits.told(slice * 10_000);
  assert.ok(left() > 0 && left() < slice);
  limits.told(slice * 15_000);
  assert.equal(left(), 0);
  const order = [];
  setTimeout(() => order.push("somebody else"));
  await limits.turn();
  assert.deepEqual([order, left()], [["somebody else"], slice]);
  // What was taken off is gone: with the rest of it there is nothing left, and then it ends.
  assert.throws(() => limits.told(MORE.steps * 20_000), /^Error: spent$/);
  await limits.turn();
  assert.ok(left() < 0);
  assert.equal(limits.why(new Error("spent")).message, `it took more than the ${MORE.steps} million steps it has for one request`);
  // The next request has all of it again.
  limits.begin(MORE.steps);
  assert.equal(left(), first);
});

test("of several that were put aside only one goes on before whoever else waits, whoever of them wakes first", async (t) => {
  let due = [];
  t.mock.method(globalThis, "setTimeout", (on) => { due.push(on); });
  const went = [], settled = () => new Promise((on) => setImmediate(on));
  const all = ["a", "b", "c"].map(async (name) => {
    const { limits } = begun(MORE);
    for (let slice = 0; slice < 2; slice++) {
      await limits.turn();
      went.push(name);
    }
  });
  // All that wake at once have the thread one after another; then it is somebody else's turn.
  const turns = [];
  for (let round = 0; due.length; round++) {
    const wake = round % 2 ? due.reverse() : due;
    due = [];
    for (const on of wake) {
      on();
      await settled();
    }
    turns.push(went.splice(0).length);
  }
  await Promise.all(all);
  assert.deepEqual(turns, [1, 1, 1, 1, 1, 1]);
});

test("where it cannot be put aside it has the next slice at once, or all in one", () => {
  const { limits, left } = begun(MORE), first = left();
  limits.told(first * 25_000);
  assert.equal(left(), 0);
  limits.more();
  const slice = left();
  assert.ok(slice > first);
  limits.whole();
  assert.ok(left() > slice && left() < MORE.steps);
  // One that has what each has had all in one from the start.
  assert.equal(begun(USUAL).left(), USUAL.steps);
});
