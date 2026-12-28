// The worker that lets a page go on with no connection, as the page sees it: how one gets it.
import assert from "node:assert/strict";
import { test } from "node:test";
import { browser } from "../src/browser.ts";

test("a page that was opened as its worker began, and has none, says that it is there", async () => {
  const told = [], heard = {}, its = { postMessage: (it) => told.push(it) };
  const workers = { controller: null, register: async () => ({}), ready: Promise.resolve({ active: its }), addEventListener: (name, does) => { heard[name] = does; } };
  const give = (name, value) => Object.defineProperty(globalThis, name, { value, configurable: true, writable: true });
  give("navigator", { serviceWorker: workers }); give("addEventListener", () => {}); give("document", { querySelector: () => ({ href: "worker.js" }), addEventListener() {} });
  WebAssembly.Suspending ??= class {};
  const taken = [], on = { taken: (node) => taken.push(node), said() {}, woke() {} };

  await browser.carrier.begin("/app/main/", on);
  assert.deepEqual([told, taken], [[{ appd: "here" }], []]);
  // The worker takes it, and the browser says so.
  workers.controller = { ...its, scriptURL: "http://here/app/main/_web/1/worker.js" }; heard.controllerchange();
  assert.deepEqual(taken, ["browser"]);

  // One that has its worker from the start asks for nothing.
  told.length = 0; taken.length = 0;
  await browser.carrier.begin("/app/main/", on);
  assert.deepEqual([told, taken], [[], ["browser"]]);
});
