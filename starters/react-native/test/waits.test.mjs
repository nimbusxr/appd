// What somebody sees who pressed something that takes long: at once that it was pressed, after three seconds that it takes a moment longer, until there is an
// answer. `node --test starters/react-native/test/waits.test.mjs`
import assert from "node:assert/strict";
import { registerHooks } from "node:module";
import { after, test } from "node:test";
import { createElement } from "react";
import { createRoot } from "react-dom/client";
import { over, screen } from "../../../sdk/react-native/test/phone.mjs";

const { setInterval: every, setTimeout: later } = globalThis, awake = every(() => {}, 1000); after(() => clearInterval(awake));
globalThis.setInterval = (...all) => every(...all).unref();
// A clock of its own for all that takes a second or longer: it goes on when a test says so.
const clock = { now: 0, waits: new Set() };
globalThis.setTimeout = (does, ms = 0, ...all) => { if (ms < 1000) return later(does, ms, ...all); const one = { does, at: clock.now + ms, unref() {} }; clock.waits.add(one); return one; };
const { clearTimeout: forgets } = globalThis; globalThis.clearTimeout = (one) => { if (!clock.waits.delete(one)) forgets(one); };
async function passes(ms) { clock.now += ms; for (const one of [...clock.waits]) if (one.at <= clock.now) { clock.waits.delete(one); one.does(); } await over(); }

const LEND = { text: { value: "Lend it" }, press: { method: "POST", path: "/loans", body: {} } }, asked = [];
const desk = { shell: { home: "home" }, nav: [], screen: { name: "home", title: "Home" }, panels: [{ from: "main/loans", id: "loans", version: "1", blocks: [{ blocks: [LEND] }] }] };
const says = (body) => new Response(JSON.stringify(body), { headers: { "x-appd": "1" } });
globalThis.WebSocket = class {}; globalThis.fetch = (to, { method = "GET" } = {}) => (method === "GET" ? Promise.resolve(says(desk)) : new Promise((then) => asked.push(() => then(says({ answer: {}, then: desk })))));

phone.Animated.add = phone.Animated.divide = (one) => one;
Object.assign(phone, {
  ActivityIndicator: () => null, StatusBar: () => null, SafeAreaProvider: ({ children }) => children, useSafeAreaInsets: () => ({ bottom: 0 }), ScreenStack: ({ children }) => children, ScreenStackItem: ({ children }) => children,
  Alert: {}, AppState: { currentState: "active" }, BackHandler: { addEventListener: () => ({ remove() {} }) }, Linking: { getInitialURL: async () => null, addEventListener: () => ({ remove() {} }) },
  TurboModuleRegistry: { getEnforcing: () => ({ random: (n) => Buffer.alloc(n, 7).toString("base64"), kept: () => "", keep: () => true, id: () => "example.library", development: () => false, was: async () => "", remember() {} }) },
});
registerHooks({ resolve: (name, context, next) => next(name === "@nimbusxr/appd-react-native" ? new URL("../../../sdk/react-native/src/index.ts", import.meta.url).href : name, context) });
const { AppdScreens } = await import("../src/index.tsx");

test("a button is pale at once, and what takes longer than three seconds says so until it is answered", async (t) => {
  const root = createRoot(document.createElement(), { onUncaughtError: (why) => { throw why; } }); t.after(() => root.unmount());
  root.render(createElement(AppdScreens, { at: "https://library.example/library/main/desk" })); await over(); await over();
  assert.ok(screen.texts.has("Lend it"), [...screen.texts].join());
  const pale = () => [screen.button.style].flat(9).find((one) => one?.opacity !== undefined)?.opacity, waits = () => screen.texts.has("One moment…");
  assert.equal(pale(), undefined);
  screen.button.onPress(); await over(); assert.equal(pale(), 0.6);
  await passes(2900); assert.ok(!waits());
  await passes(200); assert.ok(waits());
  await passes(20_000); assert.ok(waits(), "however long that is"); assert.equal(pale(), 0.6);
  asked[0](); await over(); await over(); assert.ok(!waits(), "it goes with the answer"); assert.notEqual(pale(), 0.6);
});
