// The node inside an app: what it is told, and what it is reached by. `node --test sdk/react-native/test/node.test.mjs`
import assert from "node:assert/strict";
import { test } from "node:test";
import { node } from "../src/node.ts";

const phone = (keeps = true) => {
  const has = new Map(); let made = 0;
  return { has, kept: (name) => has.get(name) ?? "", keep: (name, value) => { if (keeps) has.set(name, value); return keeps; }, random: (count) => Buffer.alloc(count, ++made).toString("base64") };
};
const library = (port, told = []) => ({ told, start: (config) => (told.push(JSON.parse(config)), port), folder: () => "/folder", says: () => "Library for iOS 1.0" });
const AT = "https://library.example:8443/library/main/desk";

test("it is reached at the phone itself, as the application was", () => {
  const its = library(4321), safe = phone(), there = node(its, `${AT}/book/emma`, safe), [said] = its.told;
  assert.equal(there.address, "http://127.0.0.1:4321/@library-library-example-8443/library/main/desk/book/emma");
  assert.deepEqual(there.says, { "x-appd-word": said.word });
  assert.deepEqual({ ...said, word: undefined, key: undefined }, { node: "library-library-example-8443", origin: "https://library.example:8443", app: "library", data: "/folder", says: "Library for iOS 1.0", word: undefined, key: undefined });
  for (const secret of [said.word, said.key]) assert.equal(Buffer.from(secret, "base64").length, 32);
});
test("it is the same device the next time, by a key that only the safe has, and the word is nowhere", () => {
  const its = library(1), safe = phone(); node(its, AT, safe); node(its, AT, safe);
  assert.equal(its.told[0].key, its.told[1].key); assert.notEqual(its.told[0].key, its.told[0].word);
  assert.deepEqual([...safe.has.values()], [its.told[0].key]);
});
test("where there can be none, the app talks to its origin", () => {
  const its = library(1);
  assert.equal(node(library(-1), AT, phone()), undefined);
  assert.equal(node(its, AT, phone(false)), undefined, "a key that is not kept");
  assert.equal(node(its, "http://127.0.0.1:8790/@desk-1/library/main/desk", phone()), undefined, "a node already");
  assert.equal(its.told.length, 0);
});
