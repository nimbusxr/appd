// What somebody looks at stays where it is in a window: with two columns, things that stick to its edge, other screens and a page that gets shorter. By how much
// a page is scrolled in one column is in sdk/web/test/stays.test.mjs. `node --test starters/react/test/stays.test.mjs`
import assert from "node:assert/strict";
import { beforeEach, test } from "node:test";

// A window 600 high, under whose upper 60 the head of the page lies, and a page that is laid out as style.css says: 10 between two panels, and the side column sticks at 60.
let page, asked;
/** A panel is so high, or has these rows in it, each 30 high. */
const tallness = (has) => (Array.isArray(has) ? has.length * 30 : has), glass = (from, high) => ({ top: from - page.y, bottom: from - page.y + high });
class HTMLElement { constructor(more) { Object.assign(this, { children: [], offsetTop: 0, offsetLeft: 0, offsetWidth: 0, offsetHeight: 0, offsetParent: null }, more); } }
/** A row, which stays the same one as long as it is called so. One that is called a heading sticks under the head of the page. */
const rows = new Map(), row = (name) => rows.get(name) ?? rows.set(name, ({ closest: () => page.at.get(name).panel, clientHeight: 100, get scrollHeight() { return page.at.get(name).high; }, get parentElement() { return page.at.get(name).around; }, getBoundingClientRect: () => glass(page.at.get(name).from, page.at.get(name).high), get children() { return page.at.get(name).children; }, get isConnected() { return page.at.has(name); } })).get(name);
const lays = (now) => {
  page = { wide: true, y: page?.y ?? 0, main: {}, side: {}, under: {}, ...now };
  const body = new HTMLElement(), long = (all) => Object.values(all).reduce((sum, has) => sum + tallness(has) + 10, 0), tall = long(page.main), beside = page.wide && tall > 0 && long(page.side) > 0, both = new HTMLElement({ offsetTop: 100, offsetParent: body, offsetHeight: beside ? Math.max(tall, long(page.side)) : tall + long(page.side) });
  const sticks = Math.min(Math.max(0, page.y + 60 - 100), both.offsetHeight - long(page.side));
  const slots = { main: { offsetTop: 100, offsetWidth: tall ? 500 : 0, offsetHeight: tall }, side: beside ? { offsetTop: 100 + sticks, offsetLeft: 500, offsetWidth: 300, offsetHeight: long(page.side) } : { offsetTop: 100 + tall, offsetWidth: long(page.side) ? 500 : 0, offsetHeight: long(page.side) }, wide: { offsetTop: 100 + both.offsetHeight } };
  page.has = {}; page.at = new Map();
  for (const [id, of] of Object.entries(slots)) {
    const slot = new HTMLElement({ offsetParent: body, parentElement: both, ...of }), own = id === "side" && beside; let at = own ? 0 : slot.offsetTop; page.has[id] = { slot, panels: [] };
    for (const [key, has] of Object.entries(page[id === "wide" ? "under" : id])) {
      const from = at + (own ? slot.offsetTop : 0), high = tallness(has), panel = new HTMLElement({ dataset: { key }, offsetTop: at, offsetHeight: high, offsetParent: own ? slot : body, getBoundingClientRect: () => glass(from, high) });
      if (Array.isArray(has)) {
        panel.children = [row(`all of ${key}`)]; page.at.set(`all of ${key}`, { panel, from, high, around: panel, children: has.map(row) });
        for (const [n, name] of has.entries()) page.at.set(name, { panel, get from() { return name === "heading" ? Math.max(from + n * 30, this.its.y + 60) : from + n * 30; }, its: page, high: 30, around: row(`all of ${key}`), children: [] });
      }
      page.has[id].panels.push(panel); at += high + 10;
    }
  }
  // (The browser goes back where the page is shorter now.)
  page.long = 100 + both.offsetHeight + long(page.under); page.y = Math.min(page.y, Math.max(0, page.long - 600));
};
Object.assign(globalThis, {
  HTMLElement, getComputedStyle: (it) => ({ position: it === rows.get("heading") ? "sticky" : "static", overflowY: it === rows.get("all of box") ? "auto" : "visible" }), innerHeight: 600,
  scrollTo: ({ top }) => { page.y = Math.min(top, page.long - 600); asked.to.push(top); },
  document: { documentElement: { style: {} }, getElementById: (id) => page.has[id].slot, querySelector: () => ({ getBoundingClientRect: () => ({ bottom: 60 }) }), querySelectorAll: (of) => { asked.looked++; return page.has[/^#(\w+)/.exec(of)?.[1]]?.panels ?? []; } },
});
Object.defineProperty(globalThis, "scrollY", { get: () => page.y });
const { Stays } = await import("../src/stays.ts");

/** The page is drawn. What this returns draws it again: the same screen, or another. */
function draws(now) {
  const panels = () => ["main", "side", "under"].flatMap((of) => Object.keys(page[of])).map((key) => ({ key }));
  lays(now); const stays = new Stays({ screen: "home", panels: panels() });
  return (now, screen = stays.props.screen) => {
    const was = stays.props, before = page; lays({ wide: page.wide, ...now }); const after = page; stays.props = { screen, panels: panels() };
    page = before; const had = stays.getSnapshotBeforeUpdate(was); asked.off = anchors() === "none"; after.y = Math.min(before.y, Math.max(0, after.long - 600)); page = after; stays.componentDidUpdate(was, {}, had);
    return asked.to.splice(0);
  };
}
/** What the browser is told of its own way of doing this. */
const anchors = () => document.documentElement.style.overflowAnchor ?? "";
const scrolls = (y) => { page.y = y; }, some = (n, of = "p") => Object.fromEntries(Array.from({ length: n }, (_, i) => [`${of}${i}`, 90]));
beforeEach(() => { page = undefined; asked = { to: [], looked: 0 }; document.documentElement.style = {}; });

test("one column: what is under a new panel stays", () => {
  const again = draws({ main: some(30) }); scrolls(1000);
  assert.deepEqual(again({ main: { late: 90, ...some(30) } }), [1100]);
  // (From 1160 on, which is what the head of the page leaves: p10 is the first in view. p12 is, too.)
  const { p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, ...rest } = some(30), first = { late: 90, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11 };
  assert.deepEqual(again({ main: { ...first, more: 140, ...rest } }), [1250]);
  assert.deepEqual(again({ main: { ...first, more: 140, ...rest } }), []);
});
test("nothing scrolls while a page is drawn for the first time, at its top, or where another screen comes", () => {
  const again = draws({ main: {} });
  assert.deepEqual(again({ main: some(30) }), []);
  assert.deepEqual(again({ main: { late: 90, ...some(30) } }), []);
  scrolls(1000); assert.deepEqual(again({ main: { other: 300, ...some(30) } }, "book/42"), []);
  // The browser goes back to where somebody was, and draws the first screen again: that is none that came late. What comes then is.
  scrolls(700); assert.deepEqual(again({ main: { late: 90, ...some(30) } }, "home"), []);
  assert.deepEqual(again({ main: { later: 90, late: 90, ...some(30) } }), [800]);
});
test("whatever grows by itself is the browser's to make up for, and what comes or goes is not", () => {
  const again = draws({ main: some(30) }); scrolls(1000); asked.looked = 0;
  assert.deepEqual(again({ main: { ...some(30), p2: 150 } }), []); assert.equal(asked.off, false); assert.equal(asked.looked, 0, "nor is it asked where anything is");
  // The browser keeps out of the layout in which one comes, and of no other.
  assert.deepEqual(again({ main: { late: 90, ...some(30), p2: 150 } }), [1100]); assert.equal(asked.off, true); assert.equal(anchors(), "");
});
test("a row that comes at the top of a list together with a panel is made up for with it", () => {
  const list = Array.from({ length: 40 }, (_, i) => `r${i}`), again = draws({ main: { p0: 90, list, p1: 90 } }); scrolls(800);
  assert.deepEqual(again({ main: { late: 90, p0: 90, list: ["new", ...list], p1: 90 } }), [930]);
  // Under what somebody reads one may come, and what they read may be gone.
  assert.deepEqual(again({ main: { late: 90, p0: 90, list: ["new", ...list, "last"], p1: 90, p2: 90 } }), []);
  assert.deepEqual(again({ main: { late: 90, p0: 90, list: [], p1: 90 } }), []);
});
test("a heading that sticks to the edge is not what somebody reads", () => {
  const list = ["heading", ...Array.from({ length: 40 }, (_, i) => `r${i}`)], again = draws({ main: { p0: 90, list, p1: 90 } }); scrolls(800);
  assert.deepEqual(again({ main: { late: 90, p0: 90, list, p1: 90 } }), [900]);
  assert.deepEqual(again({ main: { late: 90, later: 90, p0: 90, list: ["heading", "new", ...list.slice(1)], p1: 90 } }), [1030]);
});
test("nor is what is scrolled by itself in something that stands on the page", () => {
  const box = Array.from({ length: 40 }, (_, i) => `b${i}`), again = draws({ main: { p0: 90, box, p1: 90 } }); scrolls(800);
  assert.deepEqual(again({ main: { late: 90, p0: 90, box: ["new", ...box.slice(1)], p1: 90 } }), [900]);
  assert.deepEqual(again({ main: { late: 90, later: 90, p0: 90, box: ["newer", "new", ...box.slice(1, 39)], p1: 90 } }), [1000]);
});
test("at its end a page that gets shorter goes back once, and not twice", () => {
  const again = draws({ main: some(30) }); scrolls(page.long - 600); const { p0, ...rest } = some(30), y = page.y;
  assert.deepEqual(again({ main: rest }), [y - 100]);
});
test("two columns beside each other: what comes in the side one scrolls nothing for whoever reads the main one", () => {
  const again = draws({ main: some(30), side: some(3, "s") });
  for (const y of [30, 300, 1000]) { scrolls(y); assert.deepEqual(again({ main: some(30), side: { late: 90, ...some(3, "s") } }), []); assert.deepEqual(again({ main: some(30), side: some(3, "s") }), []); }
  assert.deepEqual(again({ main: { late: 90, ...some(30) }, side: some(3, "s") }), [1100], "and what comes in the main one does, though the side one sticks");
});
test("nor where the side one is further down than the main one", () => {
  const again = draws({ main: some(5), side: some(9, "s") }); scrolls(100);
  assert.deepEqual(again({ main: some(5), side: { late: 90, ...some(9, "s") } }), []);
});
test("nor by what a side column that is the taller one pushes down under both", () => {
  const under = some(8, "u"), again = draws({ main: some(5), side: some(8, "s"), under }); scrolls(350);
  assert.deepEqual(again({ main: some(5), side: { late: 90, ...some(8, "s") }, under }), []);
  scrolls(450); assert.deepEqual(again({ main: some(5), side: { late: 90, ...some(8, "s") }, under: { more: 90, ...under } }), [550], "what comes under both is another thing");
  scrolls(700); assert.deepEqual(again({ main: some(5), side: { later: 90, late: 90, ...some(8, "s") }, under: { more: 90, ...under } }), [800], "nor is it so for whoever is past the main one");
});
test("whoever reads the end of a long side column finds it where it was", () => {
  const again = draws({ main: some(3), side: some(20, "s") }); scrolls(1000);
  assert.deepEqual(again({ main: some(3), side: { late: 90, ...some(20, "s") } }), [1100]);
});
test("under each other they are one column", () => {
  const again = draws({ wide: false, main: some(5), side: some(20, "s") }); scrolls(300);
  assert.deepEqual(again({ main: some(5), side: { late: 90, ...some(20, "s") } }), [400]);
});
test("a second column that comes for the first time scrolls nothing", () => {
  const again = draws({ main: some(30), under: some(3, "u") }); scrolls(300);
  assert.deepEqual(again({ main: some(30), side: some(4, "s"), under: some(3, "u") }), []);
});
