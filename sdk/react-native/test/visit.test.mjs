// How somebody gets to an address outside and back on a phone, where Android may end the app meanwhile. `node --test sdk/react-native/test/visit.test.mjs`
import assert from "node:assert/strict";
import { test } from "node:test";
import { registerHooks } from "node:module";
import { readFileSync } from "node:fs";
import { transformSync } from "esbuild";

registerHooks({ load: (url, context, next) => (/\.ts$/.test(url) ? { format: "module", shortCircuit: true, source: transformSync(readFileSync(new URL(url), "utf8"), { loader: "ts" }).code } : next(url, context)) });
const { visiting } = await import("../src/visiting.ts"), AT = "https://library.example/library/main/desk", BACK = "example.library:/back";
/** What a phone keeps outlives the app. */
const phone = (visit = async () => "", came = "") => { const all = new Map(); return { all, kept: (name) => all.get(name) ?? "", keep: (name, value) => (value ? all.set(name, value) : all.delete(name), true), visit, came: () => { const at = came; came = ""; return at; } }; };

test("what was pressed is kept while they are outside, and no longer", async () => {
  let its = () => {}; const native = phone((to, back) => new Promise((over) => { native.went = [to, back]; its = over; })), visits = visiting(native, AT, BACK), pressed = visits.open("https://pay.example/c/7", "the note", visits.back);
  assert.deepEqual([native.went, [...native.all.values()]], [["https://pay.example/c/7", BACK], ["the note"]]);
  its(`${BACK}?paid=yes`);
  assert.deepEqual([await pressed, native.all.size], [`${BACK}?paid=yes`, 0]);
});
test("they closed it, or it could not be opened: they came back to nothing, and nothing is kept", async () => {
  const closed = phone(), broken = phone(async () => { throw new Error("no window"); });
  assert.deepEqual([await visiting(closed, AT, BACK).open("https://pay.example/", "n", BACK), closed.all.size], [null, 0]);
  await assert.rejects(visiting(broken, AT, BACK).open("https://pay.example/", "n", BACK)); assert.equal(broken.all.size, 0);
});
test("Android ended the app: the next one hears once what was pressed and to where they came back, and no other application does", () => {
  const native = phone(undefined, `${BACK}?paid=yes`); native.keep(`visit:${AT}`, "the note");
  assert.equal(visiting(native, "https://library.example/library/east/desk", BACK).came(), null);
  const visits = visiting(native, AT, BACK);
  assert.deepEqual([visits.came(), visits.came(), native.all.size], [{ note: "the note", at: `${BACK}?paid=yes` }, null, 0]);
});
test("it was ended, and they closed the window: what was pressed is over", () => {
  const native = phone(); native.keep(`visit:${AT}`, "the note");
  assert.deepEqual([visiting(native, AT, BACK).came(), native.all.size], [null, 0]);
});
