// The rows of an open list, while a team adds a column to it or takes one away: node --test examples/kafka/web/rows.test.mjs
import { deepStrictEqual } from "node:assert";
import { test } from "node:test";
import { Growing } from "./rows.ts";

/** A list whose component answers when it is let. Each message is a row; its cells are what the columns are that the component has at that moment. */
function list(...columns) {
  const waits = [];
  const it = { label: "messages", columns: columns.map((name) => ({ name })), filled: { from: "oldest" }, asked: [], lets: async () => { waits.shift()(); await new Promise((on) => setImmediate(on)); } };
  it.ask = { press: (filled) => new Promise((on) => {
    it.asked.push(filled);
    const rows = [1, 2].map((n) => ({ cells: it.columns.map(({ name }) => `${name} ${n}`) }));
    waits.push(() => on({ what: "done", answer: { rows, next: "after 2" } }));
  }) };
  it.has = (...names) => { it.columns = names.map((name) => ({ name })); };
  return it;
}
/** Under which column each cell stands. */
const shown = (all) => all.rows.map((row) => Object.fromEntries(row.cells.map((cell, i) => [all.columns[i]?.name ?? "none", cell])));

test("where a column comes, the rows are asked for anew, and stand under what they had until they are there", async () => {
  const it = list("key", "value"), all = new Growing(it);
  all.comes(); await it.lets();
  const before = [{ key: "key 1", value: "value 1" }, { key: "key 2", value: "value 2" }];
  deepStrictEqual(shown(all), before);
  it.has("key", "payment", "value"); all.heeds(it); all.comes();
  deepStrictEqual(shown(all), before);
  // (More of them were on their way, with other columns. They come first, and too late.)
  await it.lets(); deepStrictEqual(shown(all), before);
  await it.lets();
  deepStrictEqual(shown(all), [{ key: "key 1", payment: "payment 1", value: "value 1" }, { key: "key 2", payment: "payment 2", value: "value 2" }]);
  deepStrictEqual(it.asked.at(-2), { from: "oldest" }, "with what is filled in");
});
test("where one goes, so do its cells", async () => {
  const it = list("key", "payment", "value"), all = new Growing(it);
  all.comes(); await it.lets();
  it.has("key", "value"); all.heeds(it); all.comes(); await it.lets(); await it.lets();
  deepStrictEqual(shown(all)[0], { key: "key 1", value: "value 1" });
});
test("where only what is said of a column is another way, nothing is asked for again", async () => {
  const it = list("key", "value"), all = new Growing(it);
  all.comes(); await it.lets();
  const { length } = it.asked;
  it.columns = [{ name: "key", as: "code" }, { name: "value" }]; all.heeds(it); all.comes();
  deepStrictEqual([it.asked.length, all.columns[0].as], [length, "code"]);
});
