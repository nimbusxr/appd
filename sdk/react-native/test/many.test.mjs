// What of many rows is drawn. `node --test sdk/react-native/test/many.test.mjs`
import assert from "node:assert/strict";
import { test } from "node:test";
import { over, screen, Scrolled, shows, Value } from "./phone.mjs";

const books = (from, to) => Array.from({ length: to - from }, (_, i) => ({ key: `book-${from + i}`, text: { value: `Book ${from + i}` } }));
/** The page that they are on, 800 high; each row is 50. */
function scrolls(t) { const page = new Scrolled(new Value(), false); page.room = 800; page.content.current = {}; t.after(page.begins()); return { page, async to(y) { page.raw.setValue(y); await over(); } }; }
const drawn = () => [...screen.texts].filter((text) => text.startsWith("Book ")).map((text) => Number(text.slice(5))).sort((a, b) => a - b);

test("of a thousand rows those are drawn that somebody sees or is about to", async (t) => {
  const { page, to } = scrolls(t); await shows(t, books(0, 1000), { page });
  assert.equal(drawn()[0], 0); assert.ok(drawn().length < 60, `${drawn().length} are drawn`);
  await to(25000);
  for (let at = 500; at <= 516; at++) assert.ok(drawn().includes(at), `book ${at} is in sight`);
  assert.ok(drawn().length < 80 && !drawn().includes(0), `${drawn().length} are drawn`);
  await to(49200); assert.ok(drawn().includes(999)); await to(0); assert.ok(drawn().includes(0));
});
test("nobody is pulled back because a row is a pixel higher where it stands now", async (t) => {
  const { page, to } = scrolls(t), pulled = [], high = [50, 50 + 1 / 2.625, 50 - 1 / 2.625]; let n = 0; page.by = (more) => pulled.push(more);
  await shows(t, books(0, 1000), { page });
  for (let y = 0; y < 5000; y += 500) { await to(y); for (const heard of [...screen.laid.keys()]) heard({ nativeEvent: { layout: { width: 390, height: high[n++ % 3] } } }); await over(); }
  assert.deepEqual(pulled, []);
});
test("a few are all drawn", async (t) => { const { page } = scrolls(t); await shows(t, books(0, 30), { page }); assert.equal(drawn().length, 30); });
test("one that stays at the edge is there however far somebody is", async (t) => {
  const { page, to } = scrolls(t); await shows(t, [{ key: "head", sticky: true, text: { value: "Books" } }, ...books(0, 1000)], { page });
  await to(25000); assert.ok(screen.texts.has("Books")); assert.ok(!drawn().includes(0));
});
test("a table's first row is there however far somebody is, and its columns are known without all of it", async (t) => {
  const { page, to } = scrolls(t), row = (key, ...cells) => ({ key, row: { children: cells.map((value) => ({ text: { value } })) } });
  await shows(t, [{ table: { header: true, columns: [{}, {}], rows: [row("head", "Title", "Pages"), ...Array.from({ length: 1000 }, (_, i) => row(`${i}`, `Book ${i}`, `${i}`))] } }], { page });
  assert.ok(drawn().length < 60, `${drawn().length} are drawn`);
  await to(25000); assert.ok(screen.texts.has("Title")); assert.ok(drawn().includes(505)); assert.ok(!drawn().includes(0));
});
test("of a grid whole lines are drawn, those that are in sight and as much again", async (t) => {
  const { page, to } = scrolls(t); await shows(t, [{ grid: { columns: 2, children: books(0, 1000) } }], { page });
  await to(10000); for (let at = 400; at < 432; at++) assert.ok(drawn().includes(at), `book ${at} is in sight`);
  assert.equal(drawn().length % 2, 0); assert.ok(drawn().length < 160 && !drawn().includes(0), `${drawn().length} are drawn`);
});
test("a list that goes on asks for more when its end is near, and says which are in sight", async (t) => {
  let asked = 0, sees = []; const { page, to } = scrolls(t);
  const panel = await shows(t, [{ scroll: { children: books(0, 100), more: { from: "100" } } }], { page }, { more: async () => { asked++; }, sees: (keys) => { sees = keys; } });
  assert.equal(asked, 0); assert.equal(sees[0], "book-0");
  await to(2500); assert.equal(asked, 0); assert.ok(sees.includes("book-50") && !sees.includes("book-0"));
  await to(4000); assert.ok(asked > 0, "nobody asked for more");
  await panel.draw([{ scroll: { children: books(0, 200) } }]); asked = 0; await to(9200); assert.equal(asked, 0, "there is no more"); assert.ok(drawn().includes(199));
});
