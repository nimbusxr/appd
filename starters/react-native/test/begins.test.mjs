// Where an app begins, and where a link and the way back lead. `node --test starters/react-native/test/begins.test.mjs`
import assert from "node:assert/strict";
import { registerHooks } from "node:module";
import { after, test } from "node:test";
import { createElement } from "react";
import { createRoot } from "react-dom/client";
import { over } from "../../../sdk/react-native/test/phone.mjs";

const DESK = "https://library.example/library/main/desk", OTHER = "http://localhost:8784/trial/main/desk", link = (at, more = "") => `appd-library://open?at=${at}${more}`;
// (What an app does every few seconds holds no test up.)
const { setInterval: every, setTimeout: later } = globalThis, awake = every(() => {}, 1000); after(() => clearInterval(awake));
globalThis.setInterval = (...all) => every(...all).unref(); globalThis.setTimeout = (...all) => later(...all).unref();
globalThis.WebSocket = class {}; globalThis.fetch = () => Promise.reject(new TypeError("no connection"));

/** What the phone knows: which link the app was opened with, where somebody was, and what is on the screen. */
const device = { link: null, where: "", development: false, shown: [], opens: undefined, back: undefined };
Object.assign(phone, {
  ActivityIndicator: () => null, StatusBar: () => null, SafeAreaProvider: ({ children }) => children, useSafeAreaInsets: () => ({ bottom: 0 }),
  ScreenStack: ({ children }) => { device.shown = children.map((one) => one.props.screenId.replace(/^\d+ /, "")); return children; }, ScreenStackItem: () => null,
  Alert: {}, AppState: { currentState: "active" }, BackHandler: { addEventListener: (_, does) => { device.back = does; return { remove() {} }; } },
  Linking: { getInitialURL: async () => device.link, addEventListener: (_, does) => { device.opens = (url) => does({ url }); return { remove() {} }; } },
  TurboModuleRegistry: { getEnforcing: () => ({ random: (n) => Buffer.alloc(n, 7).toString("base64"), kept: () => "", keep: () => true, id: () => "example.library", development: () => device.development, was: async () => device.where, remember: (where) => { device.where = where; } }) },
});
registerHooks({ resolve: (name, context, next) => next(name === "@nimbusxr/appd-react-native" ? new URL("../../../sdk/react-native/src/index.ts", import.meta.url).href : name, context) });
const { AppdScreens } = await import("../src/index.tsx");

/** Opens the app, until what this returns is called: that is Android, ending it. */
async function opens(t) { device.shown = []; const root = createRoot(document.createElement(), { onUncaughtError: (why) => { throw why; } }); let ended = false; const ends = () => { if (!ended) root.unmount(); ended = true; }; t.after(ends); root.render(createElement(AppdScreens, { at: DESK })); await over(); return ends; }
const follows = async (link) => { device.opens(link); await over(); }, back = async () => { const did = device.back(); await over(); return did; };
const anew = (more) => Object.assign(device, { link: null, where: "", development: false }, more);

test("it begins where the application does, or at the screen that a link names", async (t) => {
  anew(); (await opens(t))(); assert.deepEqual(device.shown, [""]);
  anew({ link: link(`${DESK}/book/42`) }); await opens(t); assert.deepEqual(device.shown, ["", "book/42"]);
  await follows(link(`${DESK}/shelf/7`)); assert.deepEqual(device.shown, ["", "book/42", "shelf/7"]);
  for (const said of [link(`${OTHER}/book/1`), link("nowhere"), "https://elsewhere.example/library/main/desk/book/1"]) { await follows(said); assert.deepEqual(device.shown, ["", "book/42", "shelf/7"], said); }
  assert.equal(await back(), true); assert.deepEqual(device.shown, ["", "book/42"]);
  assert.equal(await back(), true); assert.deepEqual(device.shown, [""]); assert.equal(await back(), false);
});
test("whoever comes back to an app that the phone had ended is where they were, and its first link is not opened once more", async (t) => {
  for (const development of [false, true]) {
    anew({ link: link(`${DESK}/book/42`), development }); let ends = await opens(t); await follows(link(`${DESK}/shelf/7`));
    ends(); ends = await opens(t); assert.deepEqual(device.shown, ["", "book/42", "shelf/7"]);
    await back(); ends(); ends = await opens(t); assert.deepEqual(device.shown, ["", "book/42"]);
    await back(); ends(); ends = await opens(t); assert.deepEqual(device.shown, [""], "the link is not opened once more");
    ends();
  }
});
test("in an app that is still worked on a link opens any application, and that is the one it comes back to", async (t) => {
  anew({ link: link(`${OTHER}/book/1`), development: true }); (await opens(t))(); assert.deepEqual([device.shown, JSON.parse(device.where)], [["", "book/1"], [OTHER, "book/1"]]);
  const ends = await opens(t); assert.deepEqual([device.shown, JSON.parse(device.where)[0]], [["", "book/1"], OTHER]); ends();
  // (The app is released with that still there.)
  device.development = false; await opens(t); assert.deepEqual([device.shown, JSON.parse(device.where)], [[""], [DESK]]);
});
