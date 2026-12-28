// An answer read against the last one is what JSON.parse says of it, and what was there before is the same object: node sdk/web/test/read.test.mjs
import assert from "node:assert/strict";
import { test } from "node:test";
import { Reader } from "../src/read.ts";
import { kept as same } from "../src/screen.ts";
import { asked, drawn, goes, kept, listens, opened, screen, soon } from "./browser.mjs";

/** Pages that nobody would write: every kind of value, and texts that look like the ends and the beginnings of things. */
function chance(seed) {
  const next = () => (seed = (seed * 1103515245 + 12345) % 2147483648) / 2147483648, of = (n) => Math.floor(next() * n), one = (all) => all[of(all.length)];
  const word = () => one(["a", 'b"c', "\\", 'x\\"y', "{", "}]", '[1,2', '{"blocks":', ',"from":"main/one"', '"version":', "", 'é,"', "\n", "7", "books"]) + (next() < 0.3 ? of(100) : "");
  const thing = (deep = 0) => [() => of(1000) - 500, word, () => one([true, false, null, 0.5, 1e21]), word, () => Array.from({ length: of(6) }, () => thing(deep + 1)),
    () => Object.fromEntries(Array.from({ length: of(5) }, () => [word(), thing(deep + 1)])), () => ({ button: { label: word(), method: "POST", path: word() } })][of(deep > 4 ? 4 : 7)]();
  /** The same with something in it that is another way. (Which row it is stays.) */
  const other = (it) => {
    if (!it || typeof it !== "object" || next() < 0.1) return thing(3);
    if (!Array.isArray(it)) { const name = one(Object.keys(it).filter((name) => name !== "key")); return name === undefined || next() < 0.1 ? { ...it, [word()]: thing(3) } : { ...it, [name]: other(it[name]) }; }
    const all = [...it], at = of(all.length + 1); all.splice(at, one([0, 1, 1, 1]), ...(next() < 0.2 ? [] : [at < all.length ? other(all[at]) : thing(3)])); return all;
  };
  const rows = () => Array.from({ length: 20 + of(120) }, (_, i) => ({ key: `row ${i}`, row: thing(1) }));
  return { of, one, thing, other, rows, happens: (part) => next() < part };
}
/** Answers that come one after the other, as a host says them: of a panel that is as it was only that it is the same. */
function* answers({ of, one, thing, other, rows, happens }, many) {
  const panel = (id) => ({ blocks: rows(), from: one(["main/one", "main/two"]), id, title: null }), hash = (it) => { let n = 7; for (const c of JSON.stringify(it)) n = (n * 31 + c.charCodeAt(0)) | 0; return `${n}`; };
  let all = [panel("a"), panel("b")], had = new Map();
  for (let i = 0; i < many; i++) {
    if (i) all = all.map((it) => (happens(0.5) ? { ...it, blocks: happens(0.1) ? rows() : other(it.blocks) } : happens(0.05) ? { ...it, title: "Another" } : it)).map((it) => (Array.isArray(it.blocks) ? it : { ...it, blocks: [] }));
    if (happens(0.05)) all = [...all.slice(0, 3), panel(`c${i}`)].sort(() => of(3) - 1); else if (happens(0.05)) all = all.slice(1);
    const now = new Map(all.map((it) => [`${it.from}#${it.id}`, hash(it)]));
    const panels = all.map((it) => { const { blocks, from, id, title } = it, key = `${from}#${id}`, version = now.get(key); return had.get(key) === version ? { from, id, same: true, title, version } : { blocks, from, id, title, version }; });
    had = now;
    const page = { nav: [], panels, screen: { name: "home", title: "Home" } };
    yield happens(0.5) ? page : { answer: happens(0.1) ? { panels: [panels[0] ?? null] } : thing(), status: 200, then: happens(0.05) ? null : page };
  }
}

test("whatever comes after whatever, it is read as JSON.parse reads it, and what was read before stays as it was", () => {
  for (let seed = 1; seed <= 60; seed++) {
    const reader = new Reader(); let before, then;
    for (const it of answers(chance(seed), 25)) {
      const text = JSON.stringify(it), said = reader.read(text);
      assert.deepEqual(said, JSON.parse(text), `seed ${seed}`);
      if (before) assert.equal(JSON.stringify(before), then, `seed ${seed}: the one before`);
      before = said; then = text;
    }
  }
});

test("whatever is the same object on the page where all of it is read and compared is the same this way too", () => {
  /** A button is another one each time it is another way, as on a page. */
  const alive = (it, was) => (typeof it.method === "string" && !it.alive ? (was?.path === it.path && was?.label === it.label ? was : { ...it, alive: true }) : it);
  const stays = (a, b, was, before) => {
    if (!a || typeof a !== "object") return;
    if (b === before) { stayed++; assert.equal(a, was); }
    for (const name in a) if (typeof a[name] === "object" && was && typeof was === "object") stays(a[name], b[name], was[name], before[name]);
  };
  let stayed = 0;
  for (let seed = 1; seed <= 60; seed++) {
    const reader = new Reader(); let a = new Map(), b = new Map();
    for (const it of answers(chance(seed), 25)) {
      const text = JSON.stringify(it), of = (all, had) => new Map(((all?.then ?? all).panels ?? []).map((p) => { const key = `${p.from}#${p.id}`, was = had.get(key); return [key, p.same ? same(was, was, alive) : same(p.blocks, was, alive)]; }));
      const next = [of(reader.read(text), a), of(JSON.parse(text), b)];
      assert.deepEqual(next[0], next[1], `seed ${seed}`);
      for (const [key, now] of next[0]) stays(now, next[1].get(key), a.get(key), b.get(key));
      [a, b] = next;
    }
  }
  assert.ok(stayed > 10_000, "and most of it is");
});

const books = (title = "Emma", version = "1") => ({ nav: [], panels: [{ blocks: [{ column: { children: Array.from({ length: 200 }, (_, i) => ({ key: `book-${i}`, text: { value: i === 120 ? title : `Book ${i}`, style: { font_weight: 600 } } })) } }], from: "main/books", id: "all", version }], screen: { name: "home" } });
const rows = (all) => (all.then ?? all).panels[0].blocks[0].column.children;

test("of a long list in which one thing is another only that is new, after a press as well", () => {
  const reader = new Reader(), first = reader.read(JSON.stringify(books()));
  for (const it of [books("Persuasion", "2"), { answer: { lent: 1 }, status: 200, then: books("Middlemarch", "3") }]) {
    const now = reader.read(JSON.stringify(it));
    assert.deepEqual(now, it);
    assert.deepEqual(rows(now).flatMap((row, i) => (row === rows(first)[i] ? [] : [i])), [120]);
  }
});

test("what breaks off is no answer, and the next one is read all the same", () => {
  const reader = new Reader(), text = JSON.stringify(books()); reader.read(text);
  for (const broken of [text.slice(0, -1), text.slice(0, 9000), text.replace('"Book 90"', '"Book 90'), text.replace("600}", "600}}"), `${text}}`]) assert.throws(() => reader.read(broken), SyntaxError);
  assert.deepEqual(reader.read(JSON.stringify(books("Persuasion"))), books("Persuasion"));
});

test("nothing is remembered of a page that nobody looks at any more, nor of whoever was there before", async () => {
  /** Whether a text is anywhere in what the app holds. */
  const holds = (on, word) => { const seen = new Set(), all = [on]; for (const it of all) for (const inside of it instanceof Map || it instanceof Set ? [...it].flat() : Object.values(it)) if (typeof inside === "string") { if (inside.includes(word)) return true; } else if (inside && typeof inside === "object" && !seen.has(inside)) { seen.add(inside); all.push(inside); } return false; };
  const long = (whose) => { // (The names in the order of the alphabet, as a host writes them.)
    const it = screen("home", { id: "said", blocks: [{ text: whose }, { action: { label: "Lend", method: "POST", path: "/loans" } }, ...Array.from({ length: 200 }, (_, i) => ({ text: `${whose} ${i}, and more of it` }))] });
    return { ...it, panels: it.panels.map(({ blocks, version, ...rest }) => ({ blocks, ...rest, version: "1" })) };
  };
  const { app, home } = await opened(long("Nobody"));
  await app.signed("ada"); void home.load(); await soon(); await asked.at(-1).says(long("Ada")); await soon();
  assert.deepEqual([drawn(home), holds(home, "Ada 7,")], ["Ada", true]);
  void home.view.panels[0].pieces[1].action.press(); await soon(); const late = asked.at(-1); assert.equal(late.method, "POST");
  await app.signed("emma"); assert.equal(holds(home, "Ada 7,"), false, "at once");
  await late.says({ answer: {}, status: 200, then: long("Ada") }); await soon(); assert.equal(holds(home, "Ada 7,"), false, "nor when what they pressed is answered late");
  await asked.findLast((a) => a.method === "GET" && a.by === "Bearer emma").says(long("Emma")); await soon();
  assert.equal(holds(home.reader, "Emma 7,"), true);
  kept.set("appd:app/main/desk:session", "paul"); for (const tell of listens.storage) tell({});
  assert.equal(holds(home, "Emma 7,"), false, "somebody else signed in in another tab"); await soon();
  await asked.findLast((a) => a.method === "GET" && a.by === "Bearer paul").says(long("Paul")); await soon();
  assert.equal(holds(home.reader, "Paul 7,"), true);
  goes(app, home, "tickets"); await soon(5); assert.equal(holds(home.reader, "Paul 7,"), false, "somewhere else by now");
});
