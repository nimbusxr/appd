// What somebody looks at stays where it is on a screen when a panel comes late. (By how much: sdk/web/test/stays.test.mjs.) `node --test sdk/react-native/test/stays.test.mjs`
import assert from "node:assert/strict";
import { test } from "node:test";
import { createElement } from "react";
import { createRoot } from "react-dom/client";
import { over, screen } from "./phone.mjs";

/** Each view is as high as it was told, or as those in it, which stand one under the other; a text is 50 high. */
const lays = (it) => JSON.parse(it.says["data-lays"] ?? "{}"), high = (it) => lays(it).height ?? (it.children.length ? it.children.reduce((sum, one) => sum + high(one), 0) : 50);
const down = (it) => { let y = 0; for (let one = it; one.up; one = one.up) for (const over of one.up.children) { if (over === one) break; y += high(over); } return y; };
// (A text is none of the views that are made up here: so each is in a box.)
const row = (n) => ({ key: `row-${n}`, column: { children: [{ text: { value: `Row ${n}` } }] } }), rows = (from, to) => Array.from({ length: to - from }, (_, i) => row(from + i));

const text = (value) => ({ text: { value } });

/** A screen with a list in one of its panels, between two others: these are its blocks. `shows` draws it with others, and more panels above, and says where the page was scrolled to. */
async function page(t, first, room = {}) {
  let raw, far = 0; phone.Animated.add = phone.Animated.divide = (one) => one; phone.Animated.event = ([{ nativeEvent }]) => { raw ??= nativeEvent.contentOffset.y; return () => {}; };
  const { BlockScreen } = await import("../src/screen.tsx"), tells = new Set(), subscribe = (tell) => { tells.add(tell); return () => tells.delete(tell); };
  const panel = (key, blocks) => ({ key, id: key, pieces: [{ blocks }], given: () => undefined, heeds: () => () => {}, asked: () => false, sees() {}, takes: () => false });
  const says = (list, ...above) => ({ state: "here", panels: [...above.map((key) => panel(key, [text(key)])), panel("title", [text("Title")]), panel("list", list), panel("end", [text("End")])] });
  const its = { view: { ...says(first), ...room }, subscribe }, app = { view: { shell: {} }, subscribe, device: { address: () => "https://library.example/", says: {} }, screen: () => its };
  // (React Native may say of a view where it is seen, and not where it stands: a heading at the edge is 0 down then, with all that is in it.)
  const seen = (it) => { for (let one = it; one.up; one = one.up) if (lays(one).zIndex === 1 && lays(one).transform) return Math.max(down(one), far) + down(it) - down(one); return down(it); };
  Object.assign(screen, { size: (it) => [390, high(it)], down, seen, scrolled: [], laid: new Map(), texts: new Set() });
  const paper = document.createElement(), root = createRoot(paper, { onUncaughtError: (why) => { throw why; } }); t.after(() => { root.unmount(); screen.seen = undefined; });
  const settles = async () => { for (let n = 0; n < 3; n++) { for (const [heard, it] of [...screen.laid]) heard({ nativeEvent: { layout: { width: 390, height: it.children.length === 1 && !it.up?.up?.up ? 700 : high(it) } } }); await over(); } };
  root.render(createElement(BlockScreen, { app, place: "home" })); await over(); raw.addListener(({ value }) => { far = value; }); await settles();
  const around = (it) => { const { gap, padding, paddingTop, paddingBottom } = lays(it); return gap === undefined ? it.children.map(around).find(Boolean) : { gap, padding, paddingTop, paddingBottom }; };
  return {
    around: () => around(paper),
    async to(y) { raw.setValue(y); await settles(); },
    async shows(...now) { screen.scrolled = []; its.view = says(...now); for (const tell of tells) tell(); await over(); const [to = null] = screen.scrolled; if (to !== null) raw.setValue(to); await settles(); return to; },
  };
}

// (All of a few are drawn, and of many those that are near.)
for (const [count, first, heading] of [[36, 97], [90, 69], [36, 97, true], [90, 69, true]]) test(`somebody reads the same row when others come at the top of a list of ${count}${heading ? ", under a heading that stays at the edge" : ""}`, async (t) => {
  const all = (list) => (heading ? [{ column: { children: [{ key: "all", sticky: true, column: { children: [text("All of them")] } }, ...list] } }] : [text("All of them"), { column: { children: list } }]), upTo = 100 + count;
  const { to, shows } = await page(t, all(rows(100, upTo)));
  // (Two texts stand above the list: from 1410 on the 27th row is the first in view, and begins above that.)
  await to(1410); assert.ok(screen.texts.has("Row 126"));
  assert.equal(await shows(all(rows(99, upTo))), 1460); assert.ok(screen.texts.has("Row 126"));
  assert.equal(await shows(all(rows(first, upTo))), 1410 + (100 - first) * 50); assert.ok(screen.texts.has("Row 126"));
  assert.equal(await shows(all(rows(first + 1, upTo)), "late"), null, "one went, and as much came above the list");
  assert.equal(await shows(all([...rows(first + 1, upTo), row(500)]), "late"), null, "one at the end moves nothing");
  assert.equal(await shows(all(rows(100, upTo))), 1410);
  await to(0); assert.equal(await shows(all(rows(99, upTo))), null, "at the top of the page it is seen");
});
test("a row that comes in a list which is scrolled by itself does not scroll the page", async (t) => {
  const all = (from) => [text("All of them"), { scroll: { children: rows(from, 120) }, style: { height: 1000 } }], { to, shows } = await page(t, all(100));
  await to(410); assert.equal(await shows(all(99)), null); assert.equal(await shows(all(98), "late"), 460, "and a panel that comes above it does");
});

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

// (The other three for phones leave as much: `BlockScreen` in Swift and in Kotlin, `BlockPanels` in Dart.)
test("a page has 16 around it and between its panels, unless whoever owns the screen says how much", async (t) => {
  assert.deepEqual((await page(t, [text("Row")])).around(), { gap: 16, padding: 16, paddingTop: 16, paddingBottom: 16 });
  assert.deepEqual((await page(t, [text("Row")], { gap: 24, padding: 0 })).around(), { gap: 24, padding: 0, paddingTop: 0, paddingBottom: 0 });
});
