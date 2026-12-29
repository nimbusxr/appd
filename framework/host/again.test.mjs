// What is asked again, and when: node --test framework/host/again.test.mjs
import assert from "node:assert/strict";
import { test } from "node:test";
import { about, away, busy, why } from "./src/again.ts";

const error = (message, more = {}) => Object.assign(new Error(message), more);

test("what could not be reached is asked again, and what was refused is not", () => {
  // As workerd says it, and as it reads after it has been through a component, which hands on no more than the words.
  for (const e of [error("x", { retryable: true }), error("Network connection lost."), error("Durable Object reset because its code was updated."),
    error("cluster: the owner is unavailable"), new TypeError('The RPC receiver does not implement the method "lends".'), error("moving: the entity loan/1 is moving"), "moving: it is", error("Loans: moving: it is")])
    assert.ok(away(e), String(e.message ?? e));
  for (const e of [error("[409] the book is lent"), error("TypeError: x is undefined"), error("removing: nothing to remove"), error('[422] Not that room\x1e{"fields":{"room":"busy: until noon"}}'), "[404] no such loan", undefined, null])
    assert.ok(!away(e), String(e?.message ?? e));
});

test("what has too much to do is known for that, wherever its answer has been through, and nothing was done of it either", () => {
  for (const e of [error("Durable Object is overloaded. Too many requests queued.", { overloaded: true }), error("busy: the entity loan/1 has too much to do"), "Loans: busy: it has"]) {
    assert.ok(busy(e)); assert.ok(away(e)); assert.equal(why(e), "busy");
  }
  // One that is both is not asked again at once: that is what would keep it busy.
  assert.equal(why(error("x", { retryable: true, overloaded: true })), "busy");
  assert.equal(why(error("x", { retryable: true })), "away");
});

test("no two who were refused together come back together", () => {
  const all = Array.from({ length: 1000 }, () => about(200)).sort((a, b) => a - b);
  assert.ok(all[0] >= 100 && all[999] <= 300, `${all[0]} to ${all[999]}`);
  // Of a thousand who all waited 200 ms, no more than a few are back in any one of these 200 ms.
  const each = new Map(); for (const ms of all) each.set(Math.floor(ms), (each.get(Math.floor(ms)) ?? 0) + 1);
  assert.ok(Math.max(...each.values()) < 25, String(Math.max(...each.values())));
});
