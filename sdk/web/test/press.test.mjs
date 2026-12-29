// What somebody hears of what they pressed, in each case there is: node sdk/web/test/press.test.mjs
import assert from "node:assert/strict";
import { test } from "node:test";
import { App, asked, clock, drawn, goes, hurried, kept, opened, said, says, screen, soon, waits } from "./browser.mjs";

/** A library's desk: a button that lends, one that only takes note, and one of which each press counts. */
const LEND = { label: "Lend", method: "POST", path: "/loans", body: { book: { $value: "book" }, to: { name: { $value: "reader" } }, desk: "one" }, done: "{book} is lent" };
const desk = (text = "home", ...more) => screen("home", { id: "said", blocks: [{ text }, { action: LEND }, { action: { label: "1", method: "POST", path: "/keys", body: { key: 1 }, each: true } }, { items: [{ title: "Emma", remove: { label: "Remove", method: "DELETE", path: "/loans/emma" } }] }, ...more] });
const lend = (it) => it.view.panels[0].pieces[1].action, one = (it) => it.view.panels[0].pieces[2].action, remove = (it) => it.view.panels[0].pieces[3].items[0].remove;
const REFUSED = { error: { code: "REFUSED", message: "That does not work", why: "held", fields: { book: "Nobody has it", "to.name": "Who is that?", due: "Not before today" } } };
const keyOf = () => Object.values(JSON.parse(kept.get("appd:app/main/desk:unanswered") ?? "{}")).flat().map((one) => one.key);
/** What was pressed at the same moment, or while something was on its way, is in one request. */
const LIST = "/app/_together";

test("a button is what the component said, and can be pressed", async () => {
  const { home } = await opened(desk());
  assert.deepEqual(JSON.parse(JSON.stringify(lend(home))), LEND);
  assert.deepEqual([lend(home).sending, lend(home).underway, lend(home).outcome], [false, false, undefined]);
});

test("done: the words, the answer and the screen come at once, and only the button that was pressed is another", async () => {
  const { app, home } = await opened(desk()), other = remove(home), pressed = lend(home).press({ book: "Emma", reader: "Ada" });
  assert.deepEqual([lend(home).sending, lend(home).underway, home.updates], [true, true, 1]);
  assert.equal(remove(home), other);
  await soon();
  assert.deepEqual(asked[0].body, { book: "Emma", to: { name: "Ada" }, desk: "one" });
  assert.match(asked[0].then, /^desk\?have=/);
  await asked[0].with({ book: "Emma" }, desk("One is lent"));
  assert.deepEqual(await pressed, { what: "done", said: "Emma is lent", answer: { book: "Emma" }, go: undefined, change: undefined });
  assert.deepEqual([drawn(home), lend(home).sending, lend(home).underway, lend(home).outcome.what, home.updates], ["One is lent", false, false, "done", 2]);
  assert.equal(app.view.notice.said, "Emma is lent");
  assert.equal(asked.length, 1);
  assert.deepEqual(keyOf(), []);
});

test("refused: in words, as a word, and a reason for each input by the name it was handed over by", async () => {
  const { app, home } = await opened(desk()), pressed = lend(home).press({ book: "Emma", reader: "Ada" }); await soon();
  await asked[0].with(REFUSED, desk("Somebody was quicker"), 422);
  const outcome = await pressed;
  assert.deepEqual(outcome, { what: "refused", said: "That does not work", why: "held", status: 422, fields: { book: "Nobody has it", reader: "Who is that?", due: "Not before today" } });
  assert.equal(lend(home).outcome, outcome);
  assert.deepEqual([drawn(home), lend(home).underway, app.view.notice.what], ["Somebody was quicker", false, "refused"]);
  void lend(home).press({ book: "Persuasion", reader: "Ada" });
  assert.equal(lend(home).outcome, undefined, "pressed again, what was said of the last time is gone");
});

test("whatever did it died over it, and nobody knows how far it got: that is said, and no refusal; it is not sent again by itself, and pressed again it is that change", async () => {
  const said = "this was begun, and how far it got is not known: a person has to look", answer = { error: { code: "HALF_DONE", message: said } }, posts = () => asked.filter((a) => a.method === "POST");
  const { app, home } = await opened(desk());
  await hurried(async () => {
    const pressed = lend(home).press({ book: "Emma", reader: "Ada" }); await soon();
    await asked[0].with(answer, desk("As it is"), 409);
    assert.deepEqual(await pressed, { what: "unreachable", said });
    assert.deepEqual([lend(home).outcome, lend(home).sending, lend(home).underway, drawn(home)], [{ what: "unreachable", said }, false, false, "As it is"]);
    assert.deepEqual([app.view.notice.what, app.view.notice.said], ["unreachable", said]);
    await soon(); await soon();
    assert.equal(posts().length, 1);
  });
  void lend(home).press({ book: "Emma", reader: "Ada" }); await soon();
  assert.deepEqual([posts().length, posts()[1].key], [2, posts()[0].key]);
});

test("a component that breaks down has answered: pressed again, it is another change", async () => {
  const { home } = await opened(desk()), pressed = lend(home).press(); await soon();
  await asked[0].with({ error: { code: "COMPONENT_ERROR", message: "it broke" } }, null, 502);
  const { what, status, said, why, fields } = await pressed;
  assert.deepEqual([what, status, said, why, fields], ["refused", 502, "it broke", undefined, {}]);
  await soon(); await asked[1].says(desk());
  void lend(home).press(); await soon();
  assert.notEqual(asked[2].key, asked[0].key);
});

test("kept: whoever pressed hears so at once, and later what the origin decided", async () => {
  const { app, home } = await opened(desk());
  let outcome;
  await hurried(async () => {
    const pressed = lend(home).press({ book: "Emma", reader: "Ada" }); await soon();
    await asked[0].with({ pending: true, id: "c1" }, desk(), 202, { "x-appd-pending": "c1" });
    outcome = await pressed;
    assert.deepEqual([outcome.what, outcome.change.id, lend(home).sending, lend(home).underway, app.view.notice.what], ["kept", "c1", false, true, "kept"]);
    // The same request, under the same key: that is how this device is asked what became of it.
    assert.deepEqual([asked[1].path, asked[1].key, asked[1].body], [asked[0].path, asked[0].key, asked[0].body]);
    void asked[1].with({ pending: true, id: "c1" }, desk(), 202); await soon();
    void asked[2].with(REFUSED, desk("Not lent"), 409); await soon();
  });
  const settled = await outcome.change.settled;
  assert.deepEqual([settled.what, settled.status, settled.fields.reader], ["refused", 409, "Who is that?"]);
  assert.deepEqual([lend(home).outcome, lend(home).underway, drawn(home)], [settled, false, "Not lent"]);
});

test("done on this device: what the origin makes of it is asked when somebody wants to know", async () => {
  const { home } = await opened(desk()), pressed = lend(home).press({ book: "Emma", reader: "Ada" }); await soon();
  await asked[0].with({ book: "Emma" }, desk(), 200, { "x-appd-pending": "c2", "x-appd-offline": "true" });
  const { what, change } = await pressed; await soon();
  assert.deepEqual([what, change.id], ["done", "c2"]);
  assert.ok(!asked.some((a) => a.path.endsWith("/_changes")));
  const settled = change.settled; await soon();
  await asked.find((a) => a.path === "/app/main/_changes").says({ changes: [{ id: "c2", state: "refused", status: 409, reason: "Ada has it", answer: { error: { fields: { book: "Lent", "to.name": "Not this one" } } } }] });
  assert.deepEqual(await settled, { what: "refused", said: "Ada has it", why: undefined, status: 409, fields: { book: "Lent", reader: "Not this one" } });
});

test("what became of a change is asked as whoever is signed in, and somebody else is told nothing of it", async () => {
  const { app, home } = await opened(desk());
  await app.signed("ada"); await soon();
  const done = async (id) => {
    const pressed = lend(home).press({ book: "Emma", reader: "Ada" }); await soon();
    await asked.findLast((a) => a.method === "POST" && a.path.endsWith("/loans")).with({ book: "Emma" }, desk(), 200, { "x-appd-pending": id, "x-appd-offline": "true" });
    return (await pressed).change;
  };
  const list = () => asked.filter((a) => a.path === "/app/main/_changes").at(-1);
  const first = (await done("c1")).settled; await soon();
  assert.equal(list().by, "Bearer ada");
  await list().says({ changes: [{ id: "c1", state: "applied", status: 201, answer: { book: "Emma" } }] });
  assert.deepEqual(await first, { what: "done", answer: { book: "Emma" } });
  const second = (await done("c2")).settled; await soon();
  await list().says({ changes: [] });
  assert.deepEqual(await second, { what: "unreachable" });
});

test("unreachable: pressed again it is the same change, and what waited behind it was never sent", async () => {
  const { app, home } = await opened(desk());
  navigator.onLine = false;
  const first = lend(home).press({ book: "Emma", reader: "Ada" }); await soon();
  const second = remove(home).press(); await soon();
  assert.equal(asked.length, 1);
  await asked[0].breaks();
  assert.deepEqual([(await first).what, (await second).what, remove(home).outcome.what, app.view.notice.what], ["unreachable", "unreachable", "unreachable", "unreachable"]);
  navigator.onLine = true; await soon();
  assert.deepEqual(asked.map((a) => a.method), ["POST", "GET"], "the screen is asked for, and nothing else");
  void lend(home).press({ book: "Emma", reader: "Ada" }); await soon();
  assert.equal(asked[2].key, asked[0].key);
  await asked[2].with({ book: "Emma" }, desk());
  void lend(home).press({ book: "Emma", reader: "Ada" }); await soon();
  assert.notEqual(asked.at(-1).key, asked[0].key, "it was answered: from now on it is another");
});

test("what answers in appd's place is nobody: it is asked again, and is still that change", async () => {
  const { home } = await opened(desk()), pressed = lend(home).press({ book: "Emma", reader: "Ada" });
  await soon();
  await hurried(async () => {
    // A proxy's page with status 200, a firewall, and a page to sign in to a network that is JSON besides.
    await asked[0].instead("<p>Back soon</p>"); await asked[1].instead("no", 403); await asked[2].instead('{ "status": 200, "answer": {} }');
  });
  assert.deepEqual(asked.map((a) => a.key), Array(4).fill(asked[0].key));
  assert.deepEqual([lend(home).sending, lend(home).outcome], [true, undefined]);
  await asked[3].with({ book: "Emma" }, desk());
  assert.equal((await pressed).what, "done");
  void lend(home).press({ book: "Emma", reader: "Ada" }); await soon();
  assert.notEqual(asked.at(-1).key, asked[0].key, "it was answered: from now on it is another");
});

test("an answer that breaks off in the middle is none: it is asked again, and is still that change", async () => {
  const { home } = await opened(desk()), pressed = lend(home).press({ book: "Emma", reader: "Ada" }); await soon();
  await hurried(() => asked[0].halfway());
  assert.deepEqual([asked.length, asked[1].key, lend(home).sending], [2, asked[0].key, true]);
  await asked[1].with({ book: "Emma" }, desk());
  assert.deepEqual([(await pressed).what, lend(home).outcome.answer], ["done", { book: "Emma" }]);
});

test("unreachable: what this device cannot do without a connection, in its words", async () => {
  const { home } = await opened(desk()), pressed = lend(home).press(); await soon();
  await asked[0].says({ error: { code: "OFFLINE", message: "not without a connection" } }, 503);
  assert.deepEqual(await pressed, { what: "unreachable", said: "not without a connection" });
});

test("pressed twice before anything came of it, it is one change; with other values it is another, and comes after it", async () => {
  const { home } = await opened(desk()), emma = { book: "Emma", reader: "Ada" };
  const all = [lend(home).press(emma), lend(home).press(emma), lend(home).press({ ...emma, book: "Persuasion" })]; await soon();
  assert.deepEqual([asked.length, asked[0].asks.map((one) => one.body.book)], [1, ["Emma", "Persuasion"]]);
  await asked[0].each([[{ book: "Emma" }], [{ book: "Persuasion" }]], desk());
  assert.deepEqual((await Promise.all(all)).map((o) => o.answer.book), ["Emma", "Emma", "Persuasion"]);
  assert.deepEqual([asked.length, lend(home).underway, keyOf()], [1, false, []]);
});

test("whoever changes their mind and back has what they pressed last, also with no connection", async () => {
  const size = (is) => ({ size: { label: is, method: "POST", path: "/size", body: { is } } }), PICK = { label: "Size", method: "POST", path: "/size", body: { is: { $value: "is" } } };
  const page = () => screen("home", { id: "said", blocks: [{ text: "home" }, size("small"), size("large"), { pick: PICK }] });
  const { app, home } = await opened(page()), small = () => home.view.panels[0].pieces[1].size, large = () => home.view.panels[0].pieces[2].size, pick = () => home.view.panels[0].pieces[3].pick;
  for (const press of [() => [small(), large(), small()].map((it) => it.press()), () => ["small", "large", "small"].map((is) => pick().press({ is }))]) {
    asked.length = 0; const all = press();
    await soon(); const [{ asks, each }] = asked;
    await each([0, 1, 2].map((n) => [{ n }]), page());
    assert.deepEqual([asks.map((a) => a.body.is), new Set(asks.map((a) => a.key)).size, (await Promise.all(all)).map((o) => o.answer.n)], [["small", "large", "small"], 3, [0, 1, 2]]);
  }
  // This device keeps all three. What was pressed last is what counts from now on, as when each had gone by itself.
  asked.length = 0; const kept = [small(), large(), small()].map((it) => it.press()); await soon();
  await asked[0].each([1, 2, 3].map((id) => [{ pending: true, id }, 202]), page());
  assert.deepEqual([(await Promise.all(kept)).map((o) => o.what), keyOf()], [["kept", "kept", "kept"], [asked[0].asks[2].key]]);
  asked.length = 0; const last = () => asked.findLast((a) => a.method === "POST"), keys = [];
  for (const it of [small, large, small]) { const pressed = it().press(); await soon(); keys.push(last().key); await last().with({ pending: true, id: last().key }, null, 202); assert.equal((await pressed).what, "kept"); }
  assert.deepEqual([new Set(keys).size, keyOf()], [3, [keys[2]]]);
  app.ask = () => new Promise(() => {}); // (Nothing comes of a page that is closed.)
});

test("where each press counts, ten quick ones are ten, in their order: the first at once, the others together, with the screen", async () => {
  const { home } = await opened(desk()), first = one(home).press(); await soon();
  assert.deepEqual([asked[0].path, asked[0].body], ["/app/main/keys", { key: 1 }], "it goes as if nothing came after it");
  const rest = []; for (let i = 1; i < 10; i++) { rest.push(one(home).press()); if (i === 5) await soon(); }
  assert.equal(asked.length, 1, "one request at a time");
  await asked[0].says({ n: 0 }); await first;
  assert.deepEqual([asked.length, asked[1].url, asked[1].method, asked[1].body.scope, asked[1].key], [2, LIST, "POST", "main", undefined]);
  assert.deepEqual(asked[1].asks.map(({ method, path, body }) => [method, path, body]), Array(9).fill(["POST", "/keys", { key: 1 }]));
  assert.deepEqual([asked[1].then.startsWith("desk?have="), asked[1].watch.startsWith("w1/")], [true, true]);
  assert.equal(new Set([asked[0].key, ...asked[1].asks.map((one) => one.key)]).size, 10);
  await asked[1].each(Array.from({ length: 9 }, (_, i) => [{ n: i + 1 }]), desk("ten"));
  assert.deepEqual((await Promise.all(rest)).map((o) => o.answer.n), [1, 2, 3, 4, 5, 6, 7, 8, 9]);
  await soon(); assert.deepEqual([drawn(home), one(home).underway, one(home).sending, asked.length], ["ten", false, false, 2]);
});

test("one of several is refused: whoever pressed that hears so, and the others are done", async () => {
  const { home } = await opened(desk()), all = [one(home).press(), lend(home).press({ book: "Emma", reader: "Ada" }), one(home).press(), remove(home).press()]; await soon();
  await asked[0].each([[{ n: 1 }], [REFUSED, 422], [{ n: 2 }], [null, 204]], desk("later"));
  const [first, refused, next, last] = await Promise.all(all);
  assert.deepEqual([first.what, refused.what, refused.fields.reader, next.answer.n, last.what], ["done", "refused", "Who is that?", 2, "done"]);
  assert.deepEqual([lend(home).outcome, remove(home).underway, drawn(home), keyOf()], [refused, false, "later", []]);
  await soon(); assert.equal(asked.length, 1, "the screen came with them");
});

test("what was not begun goes out in the next request, before what was pressed meanwhile, and under the key it had", async () => {
  const { home } = await opened(desk()), press = () => one(home).press(), all = [press(), press(), remove(home).press()]; await soon();
  const late = lend(home).press({ book: "Emma", reader: "Ada" }), [{ asks }] = asked;
  await asked[0].each([[{ n: 1 }]], desk("one"));
  assert.deepEqual([(await all[0]).answer.n, drawn(home), one(home).underway, asked.length], [1, "one", true, 2], "whoever waits sees what is done by now");
  assert.deepEqual([asked[1].asks.map((one) => one.path), asked[1].asks.slice(0, 2).map((one) => one.key)], [["/keys", "/loans/emma", "/loans"], asks.slice(1).map((one) => one.key)]);
  await asked[1].each([[{ n: 2 }], [{}], [{ book: "Emma" }]], desk("all"));
  assert.deepEqual([(await Promise.all([...all, late])).map((o) => o.what), drawn(home), keyOf()], [Array(4).fill("done"), "all", []]);
});

test("a place where several cannot be asked for gets the same ones one by one, and never several again", async () => {
  const { home } = await opened(desk()), all = [one(home).press(), remove(home).press()]; await soon();
  await asked[0].says({ error: { code: "NO_ROUTE", message: "nothing serves POST /" } }, 404);
  assert.deepEqual([asked[1].path, asked[1].key, asked[1].then], ["/app/main/keys", asked[0].asks[0].key, undefined]);
  await asked[1].says({ n: 1 });
  assert.deepEqual([asked[2].path, asked[2].key], ["/app/main/loans/emma", asked[0].asks[1].key]);
  assert.ok(asked[2].then); await asked[2].with({}, desk("two"));
  assert.deepEqual([(await Promise.all(all)).map((o) => o.what), drawn(home), keyOf()], [["done", "done"], "two", []]);
  asked.length = 0; void one(home).press(); void one(home).press(); await soon();
  assert.deepEqual(asked.map((a) => a.path), ["/app/main/keys"]);
});

test("whatever else is no answer to several, each is asked for by itself, and the next go together again", async () => {
  const { home } = await opened(desk()), all = [one(home).press(), one(home).press()]; await soon();
  await asked[0].says({ error: { code: "BAD_LIST", message: "no" } }, 400);
  await asked[1].says({ n: 1 }); await asked[2].with({ n: 2 }, desk("two"));
  assert.deepEqual([(await Promise.all(all)).map((o) => o.answer.n), asked.map((a) => a.path)], [[1, 2], [LIST, "/app/main/keys", "/app/main/keys"]]);
  void one(home).press(); void one(home).press(); await soon();
  assert.equal(asked.at(-1).url, LIST);
});

test("nobody answers several: they are asked for again, all of them the same; pressed again each is still that change", async () => {
  const { app, home } = await opened(desk()), emma = { book: "Emma", reader: "Ada" }, press = () => [lend(home).press(emma), lend(home).press({ ...emma, book: "Persuasion" }), one(home).press()], all = press();
  await hurried(async () => { await soon(); await asked[0].instead("no", 502); await soon(); });
  assert.deepEqual(asked[1].body, asked[0].body);
  navigator.onLine = false; await asked[1].breaks(); navigator.onLine = true; await soon();
  assert.deepEqual([(await Promise.all(all)).map((o) => o.what), app.view.notice.what, keyOf()], [Array(3).fill("unreachable"), "unreachable", asked[0].asks.slice(0, 2).map((one) => one.key)]);
  await asked.at(-1).says(desk());
  // The page was closed meanwhile, or not: it was written down.
  void press(); await soon();
  const again = asked.at(-1).asks, [{ asks }] = asked;
  assert.deepEqual([again[0].key, again[1].key, again[2].key === asks[2].key], [asks[0].key, asks[1].key, false], "where each press counts it is one more");
  await asked.at(-1).each([[{}], [{}], [{}]], desk());
  assert.deepEqual(keyOf(), []);
});

test("something cannot be reached in the middle: what was pressed after it is not sent any more", async () => {
  const { app, home } = await opened(desk()), all = [one(home).press(), lend(home).press({ book: "Emma", reader: "Ada" }), remove(home).press()]; await soon();
  await asked[0].each([[{ n: 1 }], [{ error: { code: "OFFLINE", message: "not without a connection" } }, 503]], desk("one"), { "x-appd-offline": "true" });
  assert.deepEqual([(await Promise.all(all)).map((o) => o.what), app.view.notice.said, asked.filter((a) => a.method === "POST").length], [["done", "unreachable", "unreachable"], "not without a connection", 1]);
  assert.deepEqual(keyOf().length, 2, "neither has an answer");
});

test("what goes by itself still does, and what was pressed on another screen; no more go together than are taken in", async () => {
  const OUT = { label: "Sign out", method: "DELETE", path: "/sessions", session: "" }, { app, home } = await opened(desk("home", { action: OUT })), press = () => one(home).press();
  void press(); void press(); void home.view.panels[0].pieces[4].action.press(); void press(); await soon();
  assert.deepEqual(asked[0].asks.map((one) => one.path), ["/keys", "/keys"]);
  await asked[0].each([[{}], [{}]]);
  assert.deepEqual([asked[1].path, asked[1].asks], ["/app/main/sessions", undefined]);
  const more = await opened(desk()), next = () => one(more.home).press();
  for (let i = 0; i < 34; i++) void next(); await soon();
  assert.deepEqual([asked[0].asks.length, asked[0].then], [32, undefined], "others wait: the last of them ask for the screen");
  await asked[0].each(Array(32).fill([{}]));
  assert.deepEqual([asked[1].asks.length, !!asked[1].then], [2, true]);
  await asked[1].each([[{}], [{}]], desk()); asked.length = 0;
  const long = "a".repeat(600_000), lent = (book) => void lend(more.home).press({ book, reader: long });
  lent("Emma"); lent("Persuasion"); await soon();
  assert.deepEqual([asked[0].path, asked[0].body.book], ["/app/main/loans", "Emma"], "together they would be too much");
  await asked[0].says({}); await asked[1].with({}, desk()); asked.length = 0;
  void next(); const tickets = goes(more.app, more.home, "tickets"); await soon();
  const books = asked.findLast((a) => a.method === "GET"); await books.says(desk("tickets"));
  void next(); void one(tickets).press(); void one(tickets).press();
  await asked.find((a) => a.path.endsWith("/keys")).with({}, null);
  assert.equal(asked.filter((a) => a.path.endsWith("/keys")).length, 2, "the second of the first screen by itself");
  await asked.at(-1).with({}, null);
  assert.equal(asked.at(-1).asks.length, 2);
});

test("what is done aside waits for its turn, and nobody waits for it", async () => {
  const LONG = { label: "Count the shelf", method: "POST", path: "/counts", aside: true, done: "{n} books" }, { app, home } = await opened(desk("home", { action: LONG })), count = () => home.view.panels[0].pieces[4].action;
  const first = one(home).press(), long = count().press(), next = one(home).press(); await soon();
  assert.deepEqual(asked.map((a) => a.path), ["/app/main/keys"], "it goes by itself, and waits for what was pressed before it");
  await asked[0].says({ n: 1 }); await first;
  assert.deepEqual(asked.map((a) => a.path), ["/app/main/keys", "/app/main/counts", "/app/main/keys"], "and nobody waits for it");
  assert.deepEqual([asked[1].then, !!asked[2].then], [undefined, true]);
  await asked[2].with({ n: 2 }, desk("two", { action: LONG })); await next;
  assert.deepEqual([drawn(home), count().sending, one(home).underway, asked.length], ["two", true, false, 3]);
  void count().press(); await soon(); assert.equal(asked.length, 3, "it is one change until it has an answer");
  await asked[1].says({ n: 90 });
  assert.equal((await long).said, "90 books");
  assert.deepEqual([count().sending, count().underway, app.view.notice.said, asked[3].path], [false, true, "90 books", "/app/main/desk"]);
  await asked[3].says(desk("ninety", { action: LONG }));
  assert.deepEqual([drawn(home), count().underway], ["ninety", false]);
});

test("what is done aside and is not answered takes nothing else with it", async () => {
  const LONG = { label: "Count the shelf", method: "POST", path: "/counts", aside: true }, { home } = await opened(desk("home", { action: LONG }));
  const long = home.view.panels[0].pieces[4].action.press(), next = one(home).press(), last = one(home).press(); await soon();
  await asked[0].says({ error: { code: "OFFLINE", message: "not without a connection" } }, 503);
  assert.equal((await long).what, "unreachable");
  await asked[1].each([[{ n: 1 }], [{ n: 2 }]], desk("two", { action: LONG }));
  assert.deepEqual([(await next).what, (await last).what], ["done", "done"]);
});

test("what is done aside is not sent any more either, where it waits behind something that nobody answered", async () => {
  const LONG = { label: "Count the shelf", method: "POST", path: "/counts", aside: true }, { home } = await opened(desk("home", { action: LONG }));
  const first = one(home).press(), long = home.view.panels[0].pieces[4].action.press(); await soon();
  await asked[0].says({ error: { code: "OFFLINE", message: "not without a connection" } }, 503);
  assert.deepEqual([(await first).what, (await long).what, asked.filter(({ method }) => method === "POST").length], ["unreachable", "unreachable", 1]);
});

test("what only looks with a body has what is handed over in that, and nothing of it in its address", async () => {
  const CHECK = { label: "Check", method: "QUERY", path: "/would?of=book", body: { text: { $value: "text" } }, done: "{n} parts" }, { app, home } = await opened(desk("home", { action: CHECK })), check = () => home.view.panels[0].pieces[4].action;
  const lent = lend(home).press({ book: "Emma", reader: "Ada" }), long = "a".repeat(200_000); await soon();
  assert.deepEqual([check().looks, lend(home).looks], [true, false], "whoever empties inputs once something is done leaves what was typed for it");
  const first = check().press({ text: "{" }), last = check().press({ text: long }); await soon();
  assert.deepEqual(asked.slice(1).map((a) => [a.method, a.url, a.body, a.key, a.then, a.watch]), ["{", long].map((text) => ["QUERY", "/app/main/would?of=book", { text }, undefined, undefined, undefined]));
  await asked[2].says({ n: 2 }); await asked[1].says({ error: { message: "No", fields: { text: "It ends too soon" } } }, 400);
  assert.deepEqual([(await last).said, (await first).fields.text, check().outcome], ["2 parts", "It ends too soon", await last]);
  await soon(); assert.equal(asked.length, 3, "nobody waited for the change, and no screen is asked for again");
  await asked[0].with({ book: "Emma" }, desk("One is lent", { action: CHECK })); assert.equal((await lent).what, "done");
});

test("what only looks: what is handed over goes into its address, and it waits for nobody and changes nothing", async () => {
  const MORE = { label: "More", method: "GET", path: "/books?shelf=3", body: { after: { $value: "after" }, no: null }, done: "{books.length} more" }, { app, home } = await opened(desk("home", { action: MORE })), more = () => home.view.panels[0].pieces[4].action;
  const lent = lend(home).press({ book: "Emma", reader: "Ada" }); await soon();
  const first = more().press({ after: "a b", find: ["x", "y"] }), same = more().press({ after: "a b", find: ["x", "y"] }), last = more().press({ after: 7 }); await soon();
  assert.deepEqual(asked.slice(1).map((a) => [a.method, a.url, a.body, a.key, a.then, a.watch]), [
    ["GET", "/app/main/books?shelf=3&find=%5B%22x%22%2C%22y%22%5D&after=a+b", undefined, undefined, undefined, undefined], ["GET", "/app/main/books?shelf=3&after=7", undefined, undefined, undefined, undefined]]);
  assert.deepEqual([more().sending, lend(home).sending], [true, true]);
  await asked[2].says({ books: ["Emma", "Persuasion"] });
  assert.deepEqual([(await last).answer.books.length, more().sending, app.view.notice.said], [2, true, "2 more"]);
  await asked[1].says(REFUSED, 422);
  assert.deepEqual([(await first).fields.book, await same, more().sending], ["Nobody has it", await first, false]);
  assert.equal(more().outcome, await last, "it was answered first, and pressed last");
  await soon(); assert.equal(asked.length, 3, "no screen is asked for again");
  await asked[0].with({ book: "Emma" }, desk("One is lent", { action: MORE })); assert.equal((await lent).what, "done");
  assert.deepEqual([asked.length, keyOf()], [3, []]);
});

test("a press is the same function while it does the same, so that what is run when it changes is run once", async () => {
  const more = (it) => it.view.panels[0].pieces[0].more, list = (label, path = "books") => screen("home", { id: "list", blocks: [{ more: { method: "GET", path, label } }] });
  const { home } = await opened(list("More")), had = more(home), { press } = had;
  const pressed = press(); await soon();
  assert.ok(more(home) !== had && more(home).sending && more(home).press === press);
  await asked[0].says({ rows: [1] }); await pressed;
  assert.ok(more(home).outcome && more(home).press === press);
  void home.load(); await soon(); await asked.at(-1).says(list("More books"));
  assert.ok(more(home).label === "More books" && more(home).press === press);
  void home.load(); await soon(); await asked.at(-1).says(list("More books", "books?of=ada"));
  assert.notEqual(more(home).press, press);
  void more(home).press(); await soon();
  assert.match(asked.at(-1).url, /books\?of=ada$/);
});

test("what only looks is given up when the person leaves the screen, and when somebody else is there", async () => {
  const MORE = { label: "More", method: "GET", path: "/books" }, page = desk("home", { action: MORE }), { app, home } = await opened(page), more = (it) => it.view.panels[0].pieces[4].action;
  await app.signed("ada");
  const left = more(home).press(); await soon();
  const next = goes(app, home, "tickets"); await soon();
  assert.deepEqual([asked[0].given, (await left).what, app.view.notice], [true, "unreachable", null]);
  const back = goes(app, next, app.home); await soon(); await asked.at(-1).says(page);
  assert.deepEqual([more(back).sending, more(back).outcome], [false, undefined]);
  const from = asked.length, hers = more(back).press(); await soon();
  app.tell("done", "For Ada");
  await app.signed("emma"); await soon(); await asked.at(-1).says(page);
  assert.deepEqual([asked[from].given, (await hers).what, more(back).outcome, app.view.notice], [true, "unreachable", undefined, null]);
});

test("a button says what came of its last press, though one before it is answered later", async () => {
  const LONG = { label: "Count", method: "POST", path: "/counts", aside: true, body: { shelf: { $value: "shelf" } } }, { home } = await opened(desk("home", { action: LONG })), count = () => home.view.panels[0].pieces[4].action;
  const first = count().press({ shelf: 1 }), last = count().press({ shelf: 2 }); await soon();
  await asked[1].says({ n: 20 }); await last; await asked[0].says({ n: 10 });
  assert.deepEqual([(await first).answer.n, count().outcome.answer.n, count().sending], [10, 20, false]);
});

test("what is being removed stays under way until a screen without it is there", async () => {
  const { home } = await opened(desk()), gone = remove(home).press(); await soon();
  const next = one(home).press(); await asked[0].says({}); await gone;
  assert.deepEqual([remove(home).sending, remove(home).underway, remove(home).outcome.what], [false, true, "done"]);
  await asked[1].with({}, desk("later")); await next;
  assert.equal(remove(home).underway, false);
});

test("the person goes on meanwhile: whoever waits hears it, nobody is led anywhere, and the new screen is not the old one", async () => {
  const GO = { label: "Lend and look", method: "POST", path: "/loans/look", go: "book/{id}" }, { app, home } = await opened(desk("home", { action: GO })), went = [];
  app.onGo = (place) => went.push(place);
  const look = () => home.view.panels[0].pieces[4].action;
  const first = look().press(); await soon();
  await asked[0].says({ id: 7 });
  assert.deepEqual([(await first).go, went], ["book/7", ["book/7"]]);
  await soon(); await asked[1].says(desk("home", { action: GO }));
  const second = look().press(); await soon(); const third = lend(home).press({ book: "Emma", reader: "Ada" });
  const next = goes(app, home, "tickets"); await soon();
  await asked[3].says(says("tickets"));
  await asked[2].says({ id: 8 }); assert.equal((await second).go, "book/8");
  await asked[4].with({ book: "Emma" }, desk("One is lent")); assert.equal((await third).what, "done");
  assert.deepEqual([went, drawn(next)], [["book/7"], "tickets"]);
  await soon();
  assert.deepEqual([asked[5].path, asked.length], ["/app/main/desk/tickets", 6], "it may show there too");
});

test("whoever comes back finds what they pressed still under way", async () => {
  const { app, home } = await opened(desk()), pressed = lend(home).press(); await soon();
  const next = goes(app, home, "tickets"); await soon();
  const back = goes(app, next, app.home); await soon(); await asked.at(-1).says(desk());
  assert.equal(back, home);
  assert.equal(lend(back).sending, true);
  assert.equal((void lend(back).press(), asked.filter((a) => a.path.endsWith("/loans")).length), 1);
  await asked[0].with({ book: "Emma" }, desk("One is lent")); await pressed;
  assert.deepEqual([lend(back).sending, drawn(back)], [false, "One is lent"]);
});

test("the app is killed before the answer: its key was written down, and the same press is the same change", async () => {
  const { home } = await opened(desk());
  void lend(home).press({ book: "Emma", reader: "Ada" }); await soon(); void one(home).press(); await soon();
  assert.deepEqual(keyOf(), [asked[0].key]);
  const [first] = asked.splice(0), again = new App(), it = again.screen(again.home); it.subscribe(() => {}); await soon(); await asked[0].says(desk());
  void lend(it).press({ book: "Emma", reader: "Ada" }); await soon();
  assert.deepEqual([asked.at(-1).key, asked.at(-1).body], [first.key, first.body]);
});

test("the app is closed after a change was kept: this device still has it, and says so; pressed once more, it is that change", async () => {
  const { app, home } = await opened(desk());
  const pressed = lend(home).press({ book: "Emma", reader: "Ada" }); await soon();
  const { key } = asked[0]; await asked[0].with({ pending: true, id: "c1" }, desk(), 202, { "x-appd-offline": "true" });
  assert.equal((await pressed).what, "kept");
  assert.deepEqual(keyOf(), [key]);
  // (Nothing comes of a page that is closed.)
  app.ask = () => new Promise(() => {}); await soon(); asked.length = 0;
  // Somebody opens it again, still without a connection: this device answers.
  const again = new App(), it = again.screen(again.home); it.subscribe(() => {}); await soon();
  await asked[0].says(desk(), 200, { "x-appd-offline": "true" }); await soon();
  assert.deepEqual([it.view.state, lend(it).underway], ["here", false], "the button does not know of it any more");
  await asked.find((a) => a.path === "/_edge/nodes/default").says({ link: "down", behind: false, components: ["main/desk 1.0.0"], outbox: { pending: 1, refused: 0, held: 0 } });
  assert.deepEqual(again.view.link, { down: true, ready: true, waiting: 1, unapplied: 0 });
  assert.equal(it.view.panels[0].away, true, "and each panel knows that there is no connection");
  await hurried(async () => {
    const once = lend(it).press({ book: "Emma", reader: "Ada" }); await soon();
    const [first] = asked.filter((a) => a.path.endsWith("/loans")); assert.equal(first.key, key);
    await first.with({ pending: true, id: "c1" }, desk(), 202, { "x-appd-offline": "true" });
    const { what, change } = await once; assert.deepEqual([what, change.id], ["kept", "c1"]);
    // There is a connection again, and the origin has decided.
    const asks = asked.filter((a) => a.path.endsWith("/loans")).at(-1); assert.equal(asks.key, key);
    void asks.with({ book: "Emma" }, desk("One is lent"));
    assert.equal((await change.settled).what, "done");
  });
  assert.deepEqual([drawn(it), lend(it).underway, keyOf()], ["One is lent", false, []]);
});

test("what this device keeps goes on, whatever else gets no answer", async () => {
  const { home } = await opened(desk()), loans = () => asked.filter((a) => a.path.endsWith("/loans"));
  await hurried(async () => {
    const pressed = lend(home).press({ book: "Emma", reader: "Ada" }); await soon();
    await loans()[0].with({ pending: true, id: "c1" }, desk(), 202, { "x-appd-offline": "true" });
    const { change } = await pressed;
    // This device cannot do this one by itself.
    const other = remove(home).press(); await soon();
    await asked.findLast((a) => a.method === "DELETE").says({ error: { code: "OFFLINE", message: "This needs a connection" } }, 503);
    assert.equal((await other).what, "unreachable");
    // It is asked for again, for as long as it is only kept.
    await loans()[1].with({ pending: true, id: "c1" }, desk(), 202);
    assert.deepEqual(loans().map((a) => a.key), Array(3).fill(loans()[0].key));
    // The origin has decided. It names a part of the request, and the button an input.
    void loans()[2].with(REFUSED, desk(), 409);
    const settled = await change.settled;
    assert.deepEqual([settled.what, settled.fields.reader, lend(home).underway], ["refused", "Who is that?", false]);
  });
});

test("somebody signs in: nothing is known of what was kept before, and it is not asked for in their name", async () => {
  for (const before of ["", "ada"]) {
    const { app, home } = await opened(desk()), loans = () => asked.filter((a) => a.path.endsWith("/loans"));
    await app.signed(before); await soon();
    await hurried(async () => {
      const pressed = lend(home).press({ book: "Emma", reader: "Ada" }); await soon();
      await loans()[0].with({ pending: true, id: "c1" }, desk(), 202, { "x-appd-offline": "true" });
      const { change } = await pressed;
      void app.signed("grace"); await soon(); await asked.find((a) => a.path.endsWith("/leave"))?.says({});
      void loans()[1].with({ pending: true, id: "c1" }, desk(), 202);
      assert.equal((await change.settled).what, "unreachable");
    });
    void home.load(); await soon(); await asked.findLast((a) => a.method === "GET" && !a.given && a.by === "Bearer grace").says(desk());
    assert.deepEqual([lend(home).underway, lend(home).outcome, loans().map((a) => a.by)], [false, undefined, Array(2).fill(before ? `Bearer ${before}` : undefined)]);
  }
});

test("what goes well takes away that something else was refused", async () => {
  const { app, home } = await opened(desk());
  void lend(home).press({ book: "Emma", reader: "Ada" }); await soon(); await asked[0].with(REFUSED, desk(), 409);
  assert.equal(app.view.notice.what, "refused");
  void remove(home).press(); await soon(); await asked.at(-1).with({}, desk());
  assert.equal(app.view.notice, null);
});

test("somebody signs in or out: what was pressed before and not sent yet is not sent in another's name", async () => {
  const OUT = { label: "Sign out", method: "DELETE", path: "/sessions", session: "" }, { app, home } = await opened(desk("home", { action: OUT }));
  await app.signed("ada");
  const out = home.view.panels[0].pieces[4].action.press(), late = lend(home).press({ book: "Emma", reader: "Ada" }); await soon();
  assert.deepEqual([asked[0].body, asked[0].by], [{ session: "ada" }, "Bearer ada"]);
  await asked[0].says({});
  assert.deepEqual([(await out).what, (await late).what, app.session, app.view.who], ["done", "unreachable", "", 1]);
  assert.deepEqual(asked.filter((a) => a.method === "POST").length, 0);
  // The other way round, with somebody there already.
  const IN = { label: "Sign in", method: "POST", path: "/sessions", session: "token" }; await app.signed("visitor");
  // (What nobody had asked for is no answer for a visitor: it is asked for once more.)
  for (let i = 0; i < 2; i++) await asked.at(-1).says(desk("home", { action: IN }));
  asked.length = 0;
  const enters = home.view.panels[0].pieces[4].action.press({ badge: 7 }), early = one(home).press(); await soon();
  await asked[0].says({ token: "emma" });
  assert.deepEqual([(await enters).what, (await early).what, app.session, asked.filter((a) => a.path.endsWith("/keys")).length], ["done", "unreachable", "emma", 0]);
});

test("whoever signs in has their screen with the answer that let them in: nothing more is asked for it", async () => {
  const IN = { label: "Sign in", method: "POST", path: "/sessions", session: "token" }, entry = (text) => screen("home", { id: "said", blocks: [{ text }, { action: IN }] }), enter = (on) => on.view.panels[0].pieces[1].action.press({ badge: 7 });
  for (const before of ["", "visitor"]) {
    const { app, home } = await opened(entry("For anybody"));
    await app.signed(before);
    asked.length = 0;
    const enters = enter(home); await soon();
    assert.deepEqual([asked[0].by, asked[0].then, asked[0].theirs], [before ? "Bearer visitor" : undefined, undefined, "token desk"], "of what the one before had nothing is said to be here");
    await asked[0].with({ token: "emma" }, entry("For Emma"));
    assert.deepEqual([(await enters).what, app.session, drawn(home), home.view.state], ["done", "emma", "For Emma", "here"]);
    await soon();
    assert.deepEqual(asked.length, 1);
    // It hears what changes, as before.
    void home.load(); await soon();
    assert.deepEqual([asked[1].by, asked[1].url.includes("have=")], ["Bearer emma", true]);
    await asked[1].says(entry("For Emma"));
  }
});

test("an older host, or a machine that answers by itself, says only who somebody is: then their screen is asked for", async () => {
  const IN = { label: "Sign in", method: "POST", path: "/sessions", session: "token" }, entry = (text) => screen("home", { id: "said", blocks: [{ text }, { action: IN }] });
  const { app, home } = await opened(entry("For anybody")); await app.signed("visitor");
  const enters = home.view.panels[0].pieces[1].action.press(); await soon(); await asked[0].says({ token: "emma" });
  assert.deepEqual([(await enters).what, home.view.state, asked[1].method, asked[1].by], ["done", "opening", "GET", "Bearer emma"]);
  await asked[1].says(entry("For Emma")); assert.equal(drawn(home), "For Emma");
  // Refused, somebody is who they were. And whose answer has a name that no header takes has it as before.
  asked.length = 0;
  void home.view.panels[0].pieces[1].action.press(); await soon(); await asked[0].says({ error: { message: "Nobody is called that" } }, 422);
  assert.deepEqual([app.session, drawn(home)], ["emma", "For Emma"]);
  const odd = await opened(screen("home", { id: "said", blocks: [{ text: "Hello" }, { action: { ...IN, session: "clé" } }] }));
  void odd.home.view.panels[0].pieces[1].action.press(); await soon();
  assert.equal(asked.at(-1).theirs, undefined);
});

test("through a machine that carries the application whoever signs in is asked for once more, so that it knows who is there", async () => {
  const IN = { label: "Sign in", method: "POST", path: "/sessions", session: "token" }, entry = (text) => screen("home", { id: "said", blocks: [{ text }, { action: IN }] });
  const { app, home } = await opened(entry("For anybody")); await app.signed("visitor");
  void home.load(); await soon(); await asked.at(-1).says(entry("For a visitor"), 200, { "x-appd-offline": "true" }); await soon();
  asked.length = 0;
  void home.view.panels[0].pieces[1].action.press(); await soon();
  await asked.find((a) => a.method === "POST").with({ token: "emma" }, entry("For Emma"));
  const leaves = asked.find((a) => a.path.endsWith("/leave"));
  assert.equal(leaves.by, undefined); await leaves.says({}); await soon();
  assert.equal(drawn(home), "For Emma", "she sees it before the machine is asked");
  const again = asked.findLast((a) => a.path === "/app/main/desk");
  assert.deepEqual([again.by, again.url.includes("have=")], ["Bearer emma", true]);
});

test("what is handed over goes where the component asks for it, and what is besides under its own name", async () => {
  const INK = { label: "Sign", method: "POST", path: "/lines", body: { ink: { $value: "ink/colour" }, by: "desk" } }, { home } = await opened(screen("home", { id: "said", blocks: [{ action: INK }] }, { id: "ink", blocks: [] }));
  const sign = () => home.view.panels[0].pieces[0].action, sent = async (given) => { void sign().press(given); await soon(); const { body } = asked.at(-1); await asked.at(-1).with({}, null); await soon(); return body; };
  assert.deepEqual(await sent({ says: "Hello", copies: 2, by: "me" }), { says: "Hello", copies: 2, by: "desk", ink: null });
  const { updates } = home;
  home.view.panels[1].put("colour", "blue");
  assert.equal(home.updates, updates, "nothing is drawn again for it");
  assert.deepEqual(await sent(), { ink: "blue", by: "desk" });
  assert.deepEqual(await sent({ "ink/colour": "black" }), { ink: "black", by: "desk" });
  const form = new FormData(); form.append("says", "Hello"); form.append("tag", "a"); form.append("tag", "b");
  assert.deepEqual(await sent(form), { says: "Hello", tag: ["a", "b"], ink: "blue", by: "desk" });
  assert.deepEqual(await sent(new Event("click")), { ink: "blue", by: "desk" }, "a click hands over nothing");
  assert.deepEqual(await sent({ nativeEvent: { pageX: 1 }, target: 7 }), { ink: "blue", by: "desk" }, "nor does a touch, as React Native tells of one");
  form.set("says", new File([""], "a.txt"));
  await assert.rejects(sign().press(form), /"says" is a file/);
});

test("a code that is read goes with what a scan asks for", async () => {
  const { app, home } = await opened(screen("home", { id: "said", blocks: [{ scan: { label: "Scan", method: "POST", path: "/returns", body: { desk: "one" } } }] }));
  void app.read("4006381", home.view.panels[0].pieces[0].scan); await soon();
  assert.deepEqual(asked[0].body, { code: "4006381", desk: "one" });
});

test("a press that wants the device's owner goes out with their yes, and else nothing was pressed", async () => {
  const { app, home } = await opened(screen("home", { id: "said", blocks: [{ text: "home" }, { action: { ...LEND, owner: "To lend this book" } }] })), press = () => lend(home).press({ book: "Emma", reader: "Ada" }), had = asked.length;
  const refused = { what: "refused", status: 0, why: "owner", fields: {} };
  assert.deepEqual(await press(), refused, "the app has no way to ask");
  assert.equal(app.view.notice.what, "unasked");
  const heard = []; let says;
  app.owner = (reason) => { heard.push(reason); return new Promise((on) => { says = on; }); };
  const no = press(), meanwhile = press(); says("no");
  assert.deepEqual([await no, await meanwhile, heard, app.view.notice.what], [refused, refused, ["To lend this book"], "denied"], "one question at a time");
  assert.deepEqual([asked.length, lend(home).sending, lend(home).outcome], [had, false, undefined]);
  app.owner = () => { throw new Error("it broke"); };
  assert.deepEqual(await press(), refused);
  app.owner = async () => "yes";
  void press(); await soon();
  assert.deepEqual(asked[had].body, { book: "Emma", to: { name: "Ada" }, desk: "one" });
});

test("what takes longer than three seconds says so, until it is answered; what does not, says nothing", async (t) => {
  const { app, home } = await opened(desk()), after = clock(t);
  const first = lend(home).press({ book: "Emma", reader: "Ada" }); await soon(); await after(2900);
  assert.deepEqual([waits(app), lend(home).sending], [false, true]);
  await asked[0].with({}, desk()); await first; await after(5000);
  assert.ok(!waits(app));
  const second = one(home).press(); await soon(); await after(2900); assert.ok(!waits(app));
  await after(200); assert.ok(waits(app));
  await asked.at(-1).with({}, desk()); await second;
  assert.ok(!waits(app), "it goes with the answer");
});

test("the three seconds begin with the press, also where it waits for one before it", async (t) => {
  const { app, home } = await opened(desk()), after = clock(t);
  const first = lend(home).press({ book: "Emma", reader: "Ada" }); await soon(); await after(2000);
  const second = one(home).press(); await soon(); await after(900);
  await asked[0].with({}, desk()); await first; await after(2000);
  assert.deepEqual([waits(app), asked.length], [false, 2], "it was sent two seconds ago, and pressed 2.9 seconds ago");
  await after(200); assert.ok(waits(app));
  await asked[1].with({}, desk()); await second; assert.ok(!waits(app));
});

test("where several take longer, it is said until the last is answered; and never of what nobody waits for", async (t) => {
  const LONG = { label: "Count the shelf", method: "POST", path: "/counts", aside: true }, { app, home } = await opened(desk("home", { action: LONG })), after = clock(t);
  void home.view.panels[0].pieces.at(-1).action.press(); await soon(); await after(4000);
  assert.ok(!waits(app));
  const first = one(home).press(); await soon(); const second = remove(home).press(); await soon(); await after(3100);
  assert.ok(waits(app));
  await asked[1].with({}, desk()); await first; assert.ok(waits(app));
  await asked[2].with({}, desk()); await second; assert.ok(!waits(app));
});

test("where the device knows that there is no connection it says that, and not that it takes a moment longer", async (t) => {
  const { app, home } = await opened(desk()), after = clock(t), link = async (link) => {
    await asked.findLast((a) => a.path === "/_edge/nodes/default").says({ link, behind: false, components: ["main/desk 1.0.0"], outbox: { pending: 0, refused: 0, held: 0 } });
  };
  // (Whatever this device answers by itself, it says so: then the page asks how it is with the connection.)
  void app.ask("GET", "loans"); await soon(); await asked.at(-1).says({}, 200, { "x-appd-offline": "true" }); await after(60); await link("up");
  const first = lend(home).press({ book: "Emma", reader: "Ada" }); await soon(); await after(3100); assert.ok(waits(app));
  void app.ask("GET", "loans"); await soon(); await asked.at(-1).says({}, 200, { "x-appd-offline": "true" }); await after(60); await link("down");
  assert.deepEqual([app.view.link.down, waits(app)], [true, false]);
  const second = one(home).press(); await soon(); await after(3100); assert.ok(!waits(app));
  void app.ask("GET", "loans"); await soon(); await asked.at(-1).says({}); await after(60); await link("up"); await after(3100);
  assert.deepEqual([app.view.link.down, waits(app)], [false, false], "neither is said of what was pressed before");
  await asked.find((a) => a.path.endsWith("/loans") && a.method === "POST").with({ pending: true, id: "c1" }, desk(), 202); assert.equal((await first).what, "kept");
  assert.equal(app.view.notice.what, "kept"); void second;
});
