// What somebody looks at stays where it is when a panel comes late, by the cases that Flutter goes through too, and on a screen. `node --test sdk/react-native/test/stays.test.mjs`
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { createElement } from "react";
import { createRoot } from "react-dom/client";
import { over, screen } from "./phone.mjs";

const { stays } = await import("../src/stays.ts"), { cases } = JSON.parse(readFileSync(new URL("../../schemas/stays.json", import.meta.url), "utf8"));
for (const { name, was, now, top, room, gone, by } of cases) test(name, () => assert.equal(stays(new Map(Object.entries(was)), new Map(Object.entries(now)), top, room, gone), by));

test("a page is scrolled by as much as came above what is in view, and not where somebody is at its top", async (t) => {
  let raw; phone.Animated.add = phone.Animated.divide = (one) => one; phone.Animated.event = ([{ nativeEvent }]) => { raw = nativeEvent.contentOffset.y; return () => {}; };
  const { BlockScreen } = await import("../src/screen.tsx"), tells = new Set(), subscribe = (tell) => { tells.add(tell); return () => tells.delete(tell); };
  const says = (...names) => ({ state: "here", panels: names.map((key) => ({ key, id: key, pieces: [], given: () => undefined, heeds: () => () => {}, asked: () => false })) });
  const its = { view: says("a", "b", "c", "d"), subscribe }, app = { view: { shell: {} }, subscribe, device: { address: () => "https://library.example/", says: {} }, screen: () => its };
  // (Each is 200 high, one under the other.)
  Object.assign(screen, { size: () => [390, 200], down: (it) => it.up.children.indexOf(it) * 200, scrolled: [] });
  const root = createRoot(document.createElement(), { onUncaughtError: (why) => { throw why; } }); t.after(() => root.unmount());
  root.render(createElement(BlockScreen, { app, place: "home" })); await over();
  const lays = (count) => { for (const [heard, it] of screen.laid) heard({ nativeEvent: { layout: { width: 390, height: it.children.length > 1 ? count * 200 : 500 } } }); }; lays(4);
  const shows = async (...names) => { its.view = says(...names); for (const tell of tells) tell(); await over(); lays(names.length); return screen.scrolled.splice(0); };
  assert.deepEqual(await shows("new", "a", "b", "c", "d"), [], "at the top it is seen");
  raw.setValue(300);
  assert.deepEqual(await shows("late", "new", "a", "b", "c", "d"), [500]); raw.setValue(500);
  assert.deepEqual(await shows("late", "new", "a", "b", "more", "c", "d"), [700], "and between two that are in view"); raw.setValue(900);
  assert.deepEqual(await shows("last", "late", "new", "a", "b", "more", "c", "d"), [1100, 1100], "at its end once more, when the page is as long as it is to be");
});
