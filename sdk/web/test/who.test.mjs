// Somebody else signs in while something the one before asked for has no answer yet: node sdk/web/test/who.test.mjs
import assert from "node:assert/strict";
import { test } from "node:test";
import { asked, drawn, hurried, kept, listens, opened, says, screen, soon } from "./browser.mjs";

const COUNT = { label: "Count", method: "POST", path: "/counts", aside: true, done: "{n} of Ada's", go: "count/{n}" }, LEND = { label: "Lend", method: "POST", path: "/loans", done: "Lent" }, SEEN = { label: "Seen", method: "POST", path: "/seen", aside: true };
const desk = (text) => ({ ...screen("home", { id: "said", blocks: [{ text }, { action: COUNT }, { action: LEND }, { action: SEEN }] }), nav: [{ from: "main/one", id: "loans", to: "loans", label: "Loans", badge: "3" }] });
const button = (it, n) => it.view.panels[0].pieces[n].action, count = (it) => button(it, 1), lend = (it) => button(it, 2), seen = (it) => button(it, 3), of = (path) => asked.filter((a) => a.path.endsWith(path));
/** Ada is at the desk, and has seen what is on it. */
async function ada() {
  const { app, home } = await opened(desk("home")), went = [], told = [];
  await app.signed("ada"); void home.load(); await soon(); await asked.at(-1).says(desk("For Ada")); await soon();
  app.onGo = (place) => went.push(place); app.subscribe(() => { const { notice } = app.view; if (notice && told.at(-1) !== notice) told.push(notice); });
  asked.length = 0;
  return { app, home, went, told };
}
/** Emma comes after them, and has a desk of their own. */
async function emma(app, home) {
  await app.signed("emma"); await soon();
  await asked.findLast((a) => a.method === "GET" && a.by === "Bearer emma" && a.path === "/app/main/desk").says(desk("For Emma"));
  assert.equal(drawn(home), "For Emma");
}
const nothing = (app, home, went, told) => assert.deepEqual([told, went, drawn(home), count(home).outcome, count(home).underway], [[], [], "For Emma", undefined, false]);

test("what somebody pressed is answered after another signed in: they are told nothing of it, and led nowhere", async () => {
  for (const [body, status] of [[{ n: 7 }, 200], [{ error: { message: "Ada owes too much" } }, 422], [{ error: { code: "OFFLINE", message: "Ada's needs a connection" } }, 503]]) {
    const { app, home, went, told } = await ada(), theirs = count(home).press(); await soon();
    await emma(app, home);
    await of("/counts")[0].says(body, status); await soon();
    nothing(app, home, went, told);
    assert.deepEqual(await theirs, { what: "unreachable" }, "whoever drew it may have it on the page still");
  }
});

test("what waits of one person is not given up because another's had no answer", async () => {
  const { app, home, told } = await ada(); void lend(home).press(); await soon();
  await emma(app, home);
  const first = lend(home).press(), second = count(home).press(); await soon();
  await of("/loans")[0].says({ error: { code: "OFFLINE" } }, 503); await soon();
  await of("/loans")[1].says({}); await soon();
  assert.equal((await first).what, "done");
  await of("/counts")[0].says({ n: 1 });
  assert.deepEqual([(await second).what, told.map(({ what }) => what)], ["done", ["done", "done"]]);
});

test("whoever comes does not wait for what the one before pressed", async () => {
  const { app, home } = await ada(); void lend(home).press(); await soon();
  await emma(app, home); asked.length = 0;
  const pressed = seen(home).press(); await soon();
  assert.equal(of("/seen").length, 1);
  await of("/seen")[0].says({}); await pressed; await soon();
  assert.equal(asked.at(-1).path, "/app/main/desk", "the screen is asked for once theirs is done");
  await asked.at(-1).says(desk("For Emma, later"));
  assert.deepEqual([drawn(home), seen(home).underway], ["For Emma, later", false]);
});

test("nobody is told to wait for what another pressed", async () => {
  const { app, home, told } = await ada(); void count(home).press(); await soon();
  await emma(app, home);
  await hurried(async () => { for (let i = 0; i < 6; i++) { await of("/counts").at(-1).says({}, 503, { "retry-after": "1" }); await soon(); } });
  assert.ok(of("/counts").length > 5);
  assert.ok(of("/counts").every((a) => a.by === "Bearer ada"));
  assert.deepEqual(told, []);
});

test("what was kept for somebody is decided while another signs in", async () => {
  await hurried(async () => {
    const { app, home, went, told } = await ada(), pressed = count(home).press(); await soon();
    await of("/counts")[0].says({ pending: true, id: "c1" }, 202, { "x-appd-pending": "c1" }); await soon();
    const { change } = await pressed; told.length = 0;
    await emma(app, home);
    await of("/counts")[1].says({ n: 7 }); await soon();
    nothing(app, home, went, told);
    assert.deepEqual(await change.settled, { what: "unreachable" });
  });
});

test("what the origin made of somebody's change is said while another signs in: it is asked for again, as whoever is here", async () => {
  await hurried(async () => {
    const { app, home } = await ada(), pressed = count(home).press(); await soon();
    await of("/counts")[0].says({ n: 7 }, 200, { "x-appd-pending": "c1" });
    const { settled } = (await pressed).change; await soon();
    await emma(app, home);
    await of("/_changes")[0].says({ changes: [{ id: "c1", state: "applied", answer: { n: 7 } }] }); await soon();
    await of("/_changes")[1].says({ changes: [] });
    assert.deepEqual([of("/_changes").map((a) => a.by), await settled], [["Bearer ada", "Bearer emma"], { what: "unreachable" }]);
  });
});

test("what a page asked for by itself is no answer for whoever comes", async () => {
  const { app, home, went, told } = await ada(), offer = { for: { loan: 1 }, records: [] };
  const all = [app.ask("GET", "loans").catch(() => "nobody"), app.present(offer), app.slip("s1"), app.read("APPD1:one"), app.read("APPD1:two"), app.read("APPD1:three")]; await soon();
  await emma(app, home);
  await of("/loans")[0].says({ loans: ["Ada's"] });
  await of("/_present")[0].says({ rows: ["1"], made: 0, expires: 60000 });
  await of("/_shown/s1")[0].says({ slip: { rows: ["1"] } });
  const [one, two, three] = of("/_read"); await one.says({ shown: { id: "x" } }); await two.says({ shown: null }); await three.says({ error: { message: "Not Ada's" } }, 422);
  assert.deepEqual([await Promise.all(all), told, went], [["nobody", null, null, undefined, undefined, undefined], [], []]);
});

test("who signs in late, after another did, is not the one who is here", async () => {
  const IN = { label: "Sign in", method: "POST", path: "/sessions", session: "token" }, { app, home } = await opened(screen("home", { id: "said", blocks: [{ text: "home" }, { action: IN }] }));
  await app.signed("ada"); void home.load(); await soon(); await asked.at(-1).says(screen("home", { id: "said", blocks: [{ text: "For Ada" }, { action: IN }] }));
  void count(home).press(); await soon();
  await app.signed("emma"); await soon();
  await of("/sessions")[0].says({ token: "grace" }); await soon();
  assert.equal(app.session, "emma");
});

test("the application hands out a session while somebody signs in: they are signed in all the same", async () => {
  const IN = { label: "Sign in", method: "POST", path: "/sessions", session: "token", done: "Hello" }, { app, home } = await opened(screen("home", { id: "said", blocks: [{ text: "home" }, { action: IN }] }));
  const pressed = count(home).press(); await soon();
  void home.load(); await soon(); await asked.at(-1).says({ ...says("home"), session: { token: "visitor" } });
  await of("/sessions")[0].says({ token: "ada" });
  assert.deepEqual([(await pressed).what, app.session, app.view.notice.said], ["done", "ada", "Hello"]);
});

test("a device that is cut off, and does not know whose session it is, puts nobody new in their place", async () => {
  const { app, home } = await ada(), had = app.view.who, handed = { ...desk("For anybody"), session: { token: "visitor" } };
  void home.load(); await soon(); await asked.at(-1).says(handed, 200, { "x-appd-offline": "true" });
  assert.deepEqual([app.session, app.view.who, drawn(home)], ["ada", had, "For anybody"]);
  void home.load(); await soon(); const again = of("/desk").at(-1); assert.equal(again.by, "Bearer ada");
  await again.says(handed);
  assert.equal(app.session, "visitor", "the origin says that it is over");
});

test("nothing of somebody is on the page any more from the moment another is signed in, however long their own takes", async () => {
  const { app, home } = await ada();
  // This device carries the application, and takes its time to forget Ada.
  void home.load(); await soon(); await asked.at(-1).says(desk("For Ada"), 200, { "x-appd-offline": "true" });
  const seen = [], badge = () => app.view.ways[0].badge; app.subscribe(() => seen.push([app.view.who, badge()])); home.subscribe(() => seen.push([app.view.who, drawn(home), home.view.title]));
  const [theirs] = home.view.panels; theirs.put("reader", "Ada"); assert.equal(theirs.given("reader"), "Ada");
  const signs = app.signed("emma"); await soon();
  assert.deepEqual([home.view.state, home.view.title, drawn(home), badge(), theirs.given("reader")], ["opening", "", "", undefined, undefined]);
  assert.deepEqual(seen, [[0, "", ""], [1, undefined]], "nor for a moment");
  assert.ok(!asked.some((a) => a.by === "Bearer emma"), "nobody is asked before this device has forgotten Ada");
  await of("/leave")[0].says({}); await signs; await soon();
  await asked.at(-1).says(desk("For Emma"));
  assert.deepEqual([drawn(home), badge()], ["For Emma", "3"]);
});

test("a button that was drawn for somebody else does nothing any more, nor does what is put on the screen from there", async () => {
  const { app, home } = await ada(), theirs = count(home), panel = home.view.panels[0];
  await emma(app, home); asked.length = 0;
  const pressed = theirs.press(); panel.put("reader", "Ada"); await soon();
  assert.deepEqual([asked.length, home.view.panels[0].given("reader"), count(home).outcome], [0, undefined, undefined]);
  assert.deepEqual(await pressed, { what: "unreachable" });
  const own = count(home).press(); await soon(); assert.equal(of("/counts")[0].by, "Bearer emma"); await of("/counts")[0].says({ n: 1 }); assert.equal((await own).what, "done");
});

test("of whoever left, nothing is written down any more: not who they were, nor what they sent and had no answer to", async () => {
  const { app, home } = await ada(); void lend(home).press({ reader: "Ada Lovelace" }); await soon();
  const ours = () => [...kept].filter(([name]) => name.startsWith("appd:")).map(([name, value]) => `${name} ${value}`).join("\n");
  assert.match(ours(), /:session ada\n/); assert.match(ours(), /:unanswered .*Ada Lovelace/, "until then, with all that was typed");
  await app.signed(); await soon();
  assert.doesNotMatch(ours(), /ada/i);
});

test("somebody else signs in in another tab: this one is theirs too, and sees to nothing that the other has seen to", async () => {
  const { app, home } = await ada(); void home.load(); await soon(); await asked.at(-1).says(desk("For Ada"), 200, { "x-appd-offline": "true" }); asked.length = 0;
  kept.set("appd:app/main/desk:session", "emma"); kept.set("appd:app/main/desk:unanswered", `{"/loans":{"what":"of Emma's","key":"k1","at":${Date.now()}}}`);
  for (const tell of listens.storage ?? []) tell({});
  assert.deepEqual([app.session, app.view.who, drawn(home), home.view.title], ["emma", 1, "", ""]); await soon();
  const desks = () => of("/desk").map(({ by }) => by); assert.deepEqual([desks(), of("/leave").length], [["Bearer emma"], 0], "this device is not told once more to forget whoever was there");
  assert.match(kept.get("appd:app/main/desk:unanswered"), /Emma/);
  await of("/desk")[0].says(desk("For Emma")); for (const tell of listens.storage) tell({}); await soon();
  assert.deepEqual([desks().length, app.view.who, drawn(home)], [1, 1, "For Emma"], "it is no news twice");
  kept.delete("appd:app/main/desk:session"); for (const tell of listens.storage) tell({}); await soon();
  assert.deepEqual([app.session, app.view.who, drawn(home), desks()], ["", 2, "", ["Bearer emma", undefined]], "nobody is here any more, in either");
});

test("a session is over and the application hands out another: nothing of whoever's it was is on the page any more", async () => {
  const { app, home } = await ada(), seen = []; app.subscribe(() => seen.push(drawn(home)));
  void home.load(); await soon();
  // (What it says is the same as this page has is so for whoever asked, and what this page has was Ada's.)
  const { blocks: _, ...panel } = desk("For Ada").panels[0]; await asked.at(-1).says({ ...desk("For Ada"), panels: [{ ...panel, same: true }], session: { token: "visitor" } });
  assert.deepEqual([app.session, app.view.who, home.view.state, drawn(home), seen.every((it) => !it)], ["visitor", 1, "opening", "", true]);
  await soon(); assert.equal(asked.at(-1).by, "Bearer visitor"); await asked.at(-1).says(desk("For a visitor"));
  assert.equal(drawn(home), "For a visitor");
});
