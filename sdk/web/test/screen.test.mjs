// What a page has of its screens when somebody goes on, comes back, or is somebody else: node sdk/web/test/screen.test.mjs
import assert from "node:assert/strict";
import { test } from "node:test";
import { kept as same } from "../src/screen.ts";
import { App, asked, at, intervals, drawn, goes, hurried, opened, said, says, screen, soon } from "./browser.mjs";

const tickets = "/app/main/desk/tickets";

test("whoever goes on does not wait for the screen they left", async () => {
  const { app, home } = await opened();
  void home.load(); await soon();
  const next = goes(app, home, "tickets"); await soon();
  assert.deepEqual(asked.map((a) => a.path), ["/app/main/desk", tickets]);
  assert.ok(asked[0].given, "the read of the screen before is given up");
  assert.equal(next.view.state, "opening");
  await asked[1].says(says("tickets"));
  await asked[0].says(says("home", "home, late"));
  assert.equal(drawn(next), "tickets");
  assert.equal(drawn(home), "home");
  assert.equal(asked.length, 2);
});

test("a screen that is read is read once more for all that asked meanwhile", async () => {
  const { home } = await opened();
  void home.load(); void home.load(); void home.load(); await soon();
  assert.equal(asked.length, 1);
  await asked[0].says(says("home", "first"));
  assert.equal(asked.length, 2);
  await asked[1].says(says("home", "second"));
  assert.equal(drawn(home), "second");
  assert.equal(asked.length, 2);
});

test("a place has one screen, by whichever name", async () => {
  const { app, home } = await opened();
  assert.equal(app.screen(app.home), home);
  assert.equal(app.screen("home"), home);
  assert.equal(app.href("home"), "/app/main/desk");
  const next = goes(app, home, "tickets"); await soon();
  assert.equal(app.screen("tickets"), next);
  assert.equal(app.place("/app/main/desk/tickets"), next.place);
  assert.equal(app.screen(app.home), home, "whoever goes back finds it");
});

test("whoever goes back to a screen finds what it had, at once, and it is asked for", async () => {
  const { app, home } = await opened();
  const next = goes(app, home, "tickets"); await soon(); await asked[0].says(says("tickets"));
  asked.length = 0; await soon();
  void home.load(); said({ changed: ["screen"] }); await soon(); assert.equal(asked.length, 0, "nobody shows it: it is not asked for");
  const back = goes(app, next, app.home); assert.deepEqual([back.view.state, drawn(back)], ["here", "home"]); await soon();
  assert.deepEqual(asked.map((a) => [a.path, /have=/.test(a.url)]), [["/app/main/desk", true]]);
  await asked[0].says({ ...says("home"), panels: [{ from: "main/one", id: "said", same: true }] });
  assert.deepEqual([back.view.state, drawn(back)], ["here", "home"]);
});

test("the last forty screens are kept, and those that are shown", async () => {
  const { app, home } = await opened(), all = [];
  for (let i = 0; i < 41; i++) { const it = app.screen(`ticket/${i}`), leave = it.subscribe(() => {}); all.push(it); leave(); await new Promise((on) => setTimeout(on)); }
  assert.deepEqual([app.screen(app.home) === home, app.screen("ticket/40") === all[40], app.screen("ticket/2") === all[2], app.screen("ticket/0") === all[0]], [true, true, true, false]);
});

test("a screen that nobody shows in the end is given up", async () => {
  const { app } = await opened();
  await hurried(async () => { app.screen("tickets"); await soon(); });
  assert.equal(asked[0].given, true);
});

test("each screen that is shown is watched, and only the one that changed is read again", async () => {
  const { app, home } = await opened();
  const beside = app.screen("tickets"); beside.subscribe(() => {}); await soon();
  const read = (a) => /^w1\/(\w+);n=(\d+)$/.exec(a.watch).slice(1);
  const [name, n] = read(asked[0]);
  assert.equal(name, "screen1");
  await asked[0].says(says("tickets")); asked.length = 0;
  said({ changed: ["screen1"] }); await soon();
  assert.deepEqual(asked.map((a) => a.path), [tickets]);
  assert.deepEqual(read(asked[0]), [name, n]);
  await asked[0].says(says("tickets")); asked.length = 0;
  said({ changed: ["screen"] }); await soon();
  assert.deepEqual(asked.map((a) => a.path), ["/app/main/desk"]);
  await asked[0].says(says("home")); asked.length = 0;
  // What is installed is another now: all of them.
  said({ generation: 7 }); await soon();
  assert.equal(asked.length, 2);
});

test("the next screen is watched by the name of the one before it, and as another read; what reads none is not", async () => {
  const { app, home } = await opened();
  void home.load(); await soon();
  goes(app, home, "tickets"); await soon(); await soon();
  void app.ask("GET", "tools/desk"); await soon();
  const [first, next, tools] = asked.map((a) => a.watch), n = (watch, name) => Number(new RegExp(`^w1/${name};n=(\\d+)$`).exec(watch)[1]);
  assert.ok(n(next, "screen1") > n(first, "screen"));
  assert.equal(tools, undefined);
  const third = app.screen("more"); third.subscribe(() => {}); await soon();
  assert.ok(n(asked.at(-1).watch, "screen") > n(next, "screen1"));
});

test("what is said of the application is asked for once, and again only when it is another", async () => {
  const about = (name, shell) => ({ ...says(name), shell }), red = { home: "home", accent: "red", version: "r" }, blue = { home: "home", accent: "blue", version: "b" };
  const { app, home } = await opened(about("home", red)), has = (a) => new URL(a.url, "http://here").searchParams.get("have");
  assert.equal(new App().view.shell.version, undefined, "another application, or this one opened anew, has nothing yet");
  void home.load(); await soon();
  assert.match(has(asked[0]), /^shell=r\|main\/one#said=/);
  const was = app.view;
  await asked[0].says(about("home", { same: true, version: "r" }));
  assert.equal(app.view, was);
  // A screen that has nothing yet says what the application has.
  const next = goes(app, home, "tickets"); await soon();
  assert.equal(has(asked[1]), "shell=r");
  await asked[1].says(about("tickets", blue));
  assert.deepEqual([app.view.shell.accent, drawn(next)], ["blue", "tickets"]);
  // It is said to be as it was, and here it is another by now: it is asked for by what is here.
  void next.load(); await soon();
  await asked[2].says(about("tickets", { same: true, version: "r" })); await soon();
  assert.deepEqual([app.view.shell.accent, has(asked[3])], ["blue", "shell=b"]);
  await asked[3].says(about("tickets", { same: true, version: "b" }));
  assert.deepEqual([app.view.shell.accent, asked.length, app.screen("home") === home], ["blue", 4, true]);
});

test("what has not changed is the same object, and nobody is told", async () => {
  const table = { id: "loans", blocks: [{ table: { rows: [["Emma", "Ada"]] } }, { text: "One" }] };
  const { home } = await opened(screen("home", { id: "said", blocks: [{ text: "Hello" }] }, table));
  const [hello, loans] = home.view.panels;
  void home.load(); await soon();
  await asked[0].says(screen("home", { id: "said", blocks: [{ text: "Hello" }] }, { ...table, blocks: [table.blocks[0], { text: "Two" }] }));
  assert.equal(home.view.panels[0], hello);
  assert.notEqual(home.view.panels[1], loans);
  assert.equal(home.view.panels[1].pieces[0], loans.pieces[0]);
});

test("a screen that cannot be asked for says so, unless it is there already", async () => {
  const { app, home } = await opened(), refused = { error: { code: "OFFLINE", message: "not without a connection" } };
  void home.load(); await soon(); await asked[0].says(refused, 503);
  assert.deepEqual([home.view.state, drawn(home)], ["here", "home"]);
  const next = goes(app, home, "tickets"); await soon(); await asked[1].says(refused, 503);
  assert.equal(next.view.state, "away");
});

test("a screen, its panels and the ways in say whose they are, and of which release if the application says that", async () => {
  const { app, home } = await opened(), of = (version) => ({ name: "desk", version }), first = says("home");
  void home.load(); await soon();
  await asked[0].says({ ...first, screen: { ...first.screen, from: "main/desk", team: "Front desk", release: of("1.0.0") }, nav: [{ id: "home", from: "main/desk", label: "Desk", to: "home", release: of("1.0.0") }], panels: [{ ...first.panels[0], team: null, release: of("1.1.0") }] });
  assert.deepEqual([home.view.from, home.view.team, home.view.release, home.view.panels[0].release, app.view.ways[0].release], ["main/desk", "Front desk", of("1.0.0"), of("1.1.0"), of("1.0.0")]);
  // And no longer once it does not.
  void home.load(); await soon();
  await asked.at(-1).says(first);
  assert.deepEqual([home.view.from, home.view.team, home.view.release], [undefined, undefined, undefined]);
});

test("a panel that this device does not have stays where it was, if it was there", async () => {
  const three = ["a", "b", "c"].map((id) => ({ id, blocks: [{ text: id }] })), { app, home } = await opened(screen("home", ...three));
  const cut = screen("home", three[0], three[2]); cut.screen.away = ["main/one#b"];
  void home.load(); await soon(); await asked[0].says(cut);
  assert.deepEqual([home.view.state, drawn(home)], ["here", "a,b,c"]);
  const other = goes(app, home, "tickets"); await soon(); await asked[1].says({ ...cut, screen: { ...cut.screen, name: "tickets" } });
  assert.deepEqual([other.view.state, drawn(other)], ["away", "a,c"]);
});

test("what somebody was answered before they signed in is not shown to whoever they are now", async () => {
  const { app, home } = await opened();
  await app.signed("visitor"); await soon();
  void home.load(); await soon();
  const before = asked.length;
  await app.signed("ada"); await soon();
  assert.ok(asked[before - 1].given);
  assert.equal(asked.at(-1).by, "Bearer ada");
  await asked.at(-1).says(says("home", "Hello Ada"));
  assert.equal(drawn(home), "Hello Ada");
});

test("what somebody was shown is not there for whoever comes after them, with no connection neither", async () => {
  const { app, home } = await opened();
  await app.signed("ada"); void home.load(); await soon(); await asked.at(-1).says(says("home", "Hello Ada"));
  const next = goes(app, home, "tickets"); await soon(); await asked.at(-1).says(says("tickets", "Ada's tickets"));
  assert.equal(drawn(home), "Hello Ada");
  navigator.onLine = false;
  await app.signed("emma"); await soon();
  assert.deepEqual([home.view.state, drawn(home)], ["opening", ""], "somebody may have kept it");
  assert.notEqual(app.screen(app.home), home);
  await asked.findLast((a) => a.path.endsWith("/tickets")).breaks();
  assert.deepEqual([next.view.state, drawn(next)], ["away", ""]);
  navigator.onLine = true;
});

test("a way in knows the places that are its own", async () => {
  const { app } = await opened({ ...says("home"), nav: [{ id: "h", to: "home", label: "Home" }, { id: "t", to: "tickets", label: "Tickets" }] });
  const [home, tickets] = app.view.ways, held = (place) => [home.holds(place), tickets.holds(place)];
  assert.deepEqual(held(app.home), [true, false]);
  assert.deepEqual(held("tickets"), [false, true]);
  assert.deepEqual(held(app.place("/app/main/desk/tickets/T-7")), [false, true]);
  assert.deepEqual(held("ticketsales"), [false, false]);
});

test("one place has one text, however somebody wrote it", async () => {
  const { app } = await opened(), shelf = app.place("/app/main/desk/shelf/caf%C3%A9%20&%2050%25%2Fx=1");
  assert.equal(shelf, "shelf/caf%C3%A9%20&%2050%25%2Fx=1");
  for (const way of ["shelf/caf\u00e9 & 50%25%2fx=1", "shelf/caf%c3%a9%20%26%2050%25%2Fx%3D1", app.to("shelf/{id}", { id: "caf\u00e9 & 50%/x=1" })]) {
    assert.equal(app.place(app.href(way)), shelf);
    assert.equal(app.screen(way), app.screen(shelf));
  }
  assert.equal(asked.at(-1).url.split("?")[0], `/app/main/desk/${shelf}`);
  // What nobody can read is asked for as it stands: whoever answers says so.
  assert.equal(app.place("/app/main/desk/shelf/%FF"), "shelf/%FF");
});

test("what a place leaves open is filled in, whatever is in it", async () => {
  const { app } = await opened(), at = app.to("shelf/{id}/{of.n}", { id: "50% off?/a b", of: { n: 7 } });
  assert.equal(at, "shelf/50%25%20off%3F%2Fa%20b/7");
  assert.equal(app.place(app.href(at)), at);
});

test("the place at an address behind a node", () => {
  at.pathname = "/@phone/app/main/desk/book/42";
  const app = new App();
  assert.equal(app.place(), "book/42");
  assert.equal(app.href("book/43"), "/@phone/app/main/desk/book/43");
  assert.equal(app.href(app.home), "/@phone/app/main/desk");
});

test("only what somebody did says that it waits, and not what is asked for now and then", async () => {
  const { app, home } = await opened(); app.watch = "";
  await hurried(async () => {
    intervals.findLast((one) => one.ms === 3000).run(); await soon();
    for (let i = 0; i < 4; i++) await asked.at(-1).breaks();
    assert.ok(asked.length > 4 && !app.view.notice);
    await asked.at(-1).says(says("home", "Back")); assert.equal(drawn(home), "Back");
    void home.load(); await soon();
    for (let i = 0; i < 4; i++) await asked.at(-1).breaks();
    assert.equal(app.view.notice.what, "waiting");
    await asked.at(-1).says(says("home"));
    assert.equal(app.view.notice, null, "nobody waits any more");
  });
});

test("what answers in appd's place takes no screen away", async () => {
  const { home } = await opened(says("home", "Two books"));
  void home.load(); await soon();
  await hurried(async () => { await asked[0].instead('{ "screen": { "name": "home" }, "panels": [] }'); });
  assert.equal(drawn(home), "Two books");
  await asked[1].says(says("home", "One book"));
  assert.equal(drawn(home), "One book");
});

test("whoever is refused asks again at a time of their own, and not before they are told they may", async () => {
  const { app } = await opened();
  const waits = await hurried(async () => {
    const answer = app.ask("POST", "close");
    for (const left of ["1", "1", "1", "5", "5"]) { await soon(); void asked.at(-1).says({}, 503, { "retry-after": left }); }
    await soon(); void asked.at(-1).says({ closed: true });
    assert.deepEqual((await answer).body, { closed: true });
    assert.equal(asked.length, 6);
  });
  const [first, second, third, ...told] = waits;
  for (const [ms, about] of [[first, 300], [second, 480], [third, 768]]) assert.ok(ms >= about / 2 && ms < about * 1.5, `${ms} is not about ${about}`);
  for (const ms of told) assert.ok(ms >= 5000 && ms < 10_000, `${ms}: it was told to wait five seconds`);
  assert.ok(new Set(waits.map((ms) => ms % 1)).size > 1, "everybody else who was refused comes back at another time");
});

const rows = (from, to) => Array.from({ length: to - from + 1 }, (_, i) => ({ key: `r${from + i}`, text: { value: `Loan ${from + i}` } }));
const loans = (children, more) => screen("home", { id: "loans", blocks: [{ blocks: [{ column: { children: [{ text: { value: "Loans" } }, { scroll: { children, more } }] } }] }] });
const shows = (it) => it.view.panels[0].pieces[0].blocks[0].column.children[1].scroll;

test("a list goes on where it ends, and leaves nothing out when a row comes in at its top", async () => {
  const { home } = await opened(loans(rows(1, 3), { after: 3 })), [panel] = home.view.panels, [first] = shows(home).children;
  void panel.more(); void panel.more(); await soon();
  assert.equal(asked.length, 1, "it is asked once");
  assert.equal(asked[0].url.split("?")[1], new URLSearchParams({ panel: "loans", part: "blocks", more: '{"after":3}' }).toString());
  await asked[0].says([{ blocks: rows(4, 6), more: { after: 6 } }]);
  assert.deepEqual(shows(home).children, rows(1, 6)); assert.deepEqual(shows(home).more, { after: 6 });
  assert.equal(shows(home).children[0], first, "what was there is the same");
  void home.load(); await soon();
  await asked[1].says(loans([{ key: "r0", text: { value: "Loan 0" } }, ...rows(1, 2)], { after: 2 }));
  assert.deepEqual(shows(home).children, rows(0, 6)); assert.deepEqual(shows(home).more, { after: 6 });
  assert.equal(shows(home).children[1], first, "and still is, one further down");
  void home.view.panels[0].more(); await soon();
  await asked[2].says([{ blocks: rows(7, 7) }]);
  assert.deepEqual(shows(home).children, rows(0, 7)); assert.equal(shows(home).more, undefined);
  void home.view.panels[0].more(); await soon();
  assert.equal(asked.length, 3, "that was all");
});

test("what somebody sees of a list is asked for again when something changed, and the rest when they come to it", async () => {
  const { home } = await opened(loans(rows(1, 3), { after: 3 })), more = async (from, to, next) => { void home.view.panels[0].more(); await soon(); await asked.at(-1).says([{ blocks: rows(from, to), more: next }]); };
  await more(4, 6, { after: 6 }); await more(7, 9, { after: 9 });
  home.view.panels[0].sees(["r5", "r6"]); await soon();
  assert.equal(asked.length, 2, "nothing changed, nothing is asked");
  const [, , , , , sixth] = shows(home).children, marked = (all, key) => all.map((one) => (one.key === key ? { ...one, text: { value: "Marked" } } : one));
  void home.load(); await soon(); await asked.at(-1).says(loans(rows(1, 3), { after: 3 })); await soon();
  assert.equal(asked.length, 4, "one part is in sight"); assert.match(asked[3].url, /after%22%3A3/);
  await asked[3].says([{ blocks: marked(rows(4, 6), "r5"), more: { after: 6 } }]); await soon();
  assert.deepEqual(shows(home).children, marked(rows(1, 9), "r5")); assert.equal(shows(home).children[5], sixth, "what is as it was is the same");
  assert.equal(asked.length, 4, "what is out of sight waits");
  home.view.panels[0].sees(["r8"]); await soon();
  assert.equal(asked.length, 5); assert.match(asked[4].url, /after%22%3A6/);
  await asked[4].says([{ blocks: [rows(7, 9)[0], rows(7, 9)[2]] }]);
  assert.deepEqual(shows(home).children.map((one) => one.key), ["r1", "r2", "r3", "r4", "r5", "r6", "r7", "r9"], "one that is gone is gone"); assert.equal(shows(home).more, undefined);
});

test("a list that has become short is as short on the page", async () => {
  const { home } = await opened(loans(rows(1, 3), { after: 3 }));
  void home.view.panels[0].more(); await soon(); await asked.at(-1).says([{ blocks: rows(4, 6), more: { after: 6 } }]);
  home.view.panels[0].sees(["r2", "r5"]);
  void home.load(); await soon(); await asked.at(-1).says(loans(rows(1, 2))); await soon();
  assert.deepEqual(shows(home).children, rows(1, 2)); assert.equal(shows(home).more, undefined);
  assert.equal(asked.length, 2, "there is no later part to ask for");
});

test("a list that goes on asks again after the connection was gone, and begins anew when it is another", async () => {
  const { app, home } = await opened(loans(rows(1, 3), { after: 3 }));
  void home.view.panels[0].more(); await soon();
  navigator.onLine = false; await asked[0].breaks(); navigator.onLine = true;
  assert.deepEqual(shows(home).children, rows(1, 3)); assert.ok(!app.view.notice, "nobody pressed anything");
  const before = asked.length;
  void home.view.panels[0].more(); await soon();
  assert.equal(asked.length, before + 1);
  await asked.at(-1).says([{ blocks: rows(4, 6), more: { after: 6 } }]);
  assert.equal(shows(home).children.length, 6);
  void home.load(); await soon();
  await asked.at(-1).says(loans(rows(20, 22), { after: 22 }));
  assert.deepEqual(shows(home).children, rows(20, 22)); assert.deepEqual(shows(home).more, { after: 22 });
  void home.view.panels[0].more(); await soon();
  goes(app, home, "tickets"); await soon();
  assert.ok(asked.find((one) => one.url.includes("after%22%3A22")).given, "whoever goes on does not wait for the rest of a list");
});

test("what a component says again as it was is the same object as before, wherever it stands now", () => {
  const book = (key, title, on = true) => ({ key, row: { children: [{ text: { value: title } }] }, ...(on ? { style: { gap: 8 } } : {}) }), copy = (it) => JSON.parse(JSON.stringify(it));
  const was = [book("a", "Emma"), book("b", "Persuasion"), book("c", "Cranford")];
  assert.equal(same(copy(was), was), was);
  const other = same([book("a", "Emma"), book("b", "Persuasion, again"), book("c", "Cranford")], was);
  assert.deepEqual([other === was, other[0] === was[0], other[1] === was[1], other[1].style === was[1].style, other[2] === was[2]], [false, true, false, true, true]);
  assert.equal(other[1].row.children[0].text.value, "Persuasion, again"); assert.equal(was[1].row.children[0].text.value, "Persuasion");
  const moved = same([book("c", "Cranford"), book("a", "Emma")], was);
  assert.deepEqual([moved.length, moved[0] === was[2], moved[1] === was[0]], [2, true, true]);
  // What is gone, or came, is another thing: fewer of them, a word less, a word that is there and says nothing.
  assert.deepEqual(same(copy(was.slice(0, 2)), was), was.slice(0, 2)); assert.deepEqual(same([], was), []); assert.deepEqual(same({}, { a: 1 }), {});
  assert.deepEqual(same([book("a", "Emma", false)], was)[0], book("a", "Emma", false)); assert.ok("gap" in same({ gap: undefined }, {}));
  assert.deepEqual([same([], {}), same({}, []), same({ 0: "a" }, ["a"]), same(null, was)], [[], {}, { 0: "a" }, null]);
});
