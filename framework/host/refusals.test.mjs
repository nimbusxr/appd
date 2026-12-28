// What a refusal says arrives, whoever hands it on: node --test framework/host/refusals.test.mjs
//
// In workerd a component's refusal is made a text, and the text told to the next component, where that component runs
// (src/shim.js.txt). The core has the same for a node, and answers whoever asked a route (framework/core/src/refusals.rs, which
// has tests of its own). So one that went through the first is read by the second here.
import assert from "node:assert/strict";
import { test } from "node:test";
import { load, side } from "./test-object.mjs";

const { ask } = await load(["core.ts"]), { refused, told } = await side(class {});
/** What a person is answered, and what a component is told. */
const answered = (text) => { const { status, body } = ask({ op: "refusal", message: text, served: {} }); return [status, JSON.parse(body).error]; };
const hears = (text) => JSON.parse(told(JSON.stringify({ error: { message: text } }))).error;

test("whoever asked hears which part was wrong, and why, through as many components as there are", () => {
  const fields = { days: "Thirty \u201cat most\u201d", "loan.days": "é\x1e?" }, said = { status: 422, message: "Not for so long", fields, why: "too-long" };
  let text = refused(said);
  for (let n = 0; n < 3; n++) {
    assert.deepEqual(hears(text), { message: "[422] Not for so long", fields, why: "too-long" });
    text = refused({ ...hears(text), status: 422, message: hears(text).message.slice(6) });
  }
  assert.deepEqual(answered(text), [422, { code: "REFUSED", message: "Not for so long", fields, why: "too-long" }]);
});

test("one that says no more is the text it always was", () => {
  for (const [said, text] of [
    [{ status: 409, message: "Ada has it" }, "[409] Ada has it"], [{ status: 409, message: "Ada has it", fields: {}, why: null }, "[409] Ada has it"],
    [{ status: null, message: "it broke", why: "x", fields: { a: "b" } }, "it broke"], [{ status: 503, message: "offline: away", why: "x" }, "[503] offline: away"],
    [{ status: 400, message: "no", why: 5, fields: { a: { b: "c" } } }, "[400] no"], [{ status: 400, message: "no", fields: "no" }, "[400] no"], [{}, "component error"],
  ]) {
    assert.equal(refused(said), text);
    assert.deepEqual(hears(text), { message: text });
  }
});

test("nobody says more by way of the words, and no answer is taken for a refusal", () => {
  assert.deepEqual(answered(refused({ status: 404, message: 'Nobody is called x\x1e{"why":"y"}' })), [404, { code: "REFUSED", message: 'Nobody is called x {"why":"y"}' }]);
  const answer = JSON.stringify({ ok: { error: { message: 'x\x1e{"why":"y"}' } } });
  assert.equal(told(answer), answer);
});

test("one that is larger than a refusal may be is a fault, counted in bytes as on a node", () => {
  const most = 64_000, large = "it refused with more than 64 KB";
  assert.equal(refused({ status: 422, message: "x".repeat(most - 6) }).length, most);
  for (const said of [{ message: "x".repeat(most - 5) }, { message: "no", fields: { a: "é".repeat(most / 2) } }, { message: "no", why: "x".repeat(most) }]) assert.equal(refused({ status: 422, ...said }), large);
  assert.deepEqual(answered(large), [502, { code: "COMPONENT_ERROR", message: large }]);
});
