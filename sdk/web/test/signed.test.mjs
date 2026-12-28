// A press that the device signs instead of sending it, and what one device hands another: node sdk/web/test/signed.test.mjs
import assert from "node:assert/strict";
import { test } from "node:test";
import { asked, hurried, opened, screen, soon } from "./browser.mjs";

const SIGN = { agrees: "Hand back Emma at the main library", holds: "10m", records: ["main/card/ada"], into: "code", came: "slip" };
const BACK = { label: "Hand it back", method: "POST", path: "/returns", body: { book: { $value: "book" } }, sign: SIGN };
const desk = (...more) => screen("home", { id: "said", blocks: [{ text: "home" }, { action: BACK }, ...more] });
const back = (it) => it.view.panels[0].pieces[1].action, panel = (it) => it.view.panels[0];
const TEXT = "APPD1:SIGNED", made = (more = {}) => ({ id: "c1", made: Date.now(), expires: Date.now() + 600_000, code: TEXT, ...more });
/** The page of somebody who says this to every question, on a device that carries the application. */
async function by(answer, first = desk()) {
  const it = await opened(first), questions = [];
  it.app.agree = async (sentence) => { questions.push(sentence); return typeof answer === "function" ? answer() : answer; };
  return { ...it, questions };
}
const presents = () => asked.filter((a) => a.path.endsWith("/_present") && a.method === "POST"), returns = () => asked.filter((a) => a.path.endsWith("/returns"));

test("nothing is signed without a yes, and nothing without a way to ask", async () => {
  for (const answer of [false, undefined, "yes", 1, () => { throw new Error("the page was closed"); }]) {
    const { home, questions } = await by(answer), { what, why } = await back(home).press({ book: "emma" }); await soon();
    assert.deepEqual([what, why, questions.length, presents().length, panel(home).given("code")], ["refused", "agrees", 1, 0, undefined]);
  }
  const { app, home } = await opened(desk());
  assert.equal((await back(home).press()).what, "refused");
  assert.deepEqual([app.view.notice.what, presents().length], ["unasked", 0]);
});

test("a yes to a sentence has the device sign exactly this request, in the page's own scope, and nothing is sent", async () => {
  const { home, questions } = await by(true), pressed = back(home).press({ book: "emma" }); await soon();
  assert.deepEqual(questions, [SIGN.agrees]);
  assert.deepEqual(presents()[0].body, { for: { scope: "main", method: "POST", path: "/returns", body: { book: "emma" } }, agrees: SIGN.agrees, holds: "10m", records: SIGN.records });
  await presents()[0].says(made(), 201);
  const { what, answer } = await pressed;
  assert.deepEqual([what, Object.keys(answer), panel(home).given("code"), returns().length], ["done", ["id", "made", "expires"], TEXT, 0]);
  assert.equal(back(home).underway, false, "there is nothing to catch up with");
});

test("what was asked is what is signed, whatever is chosen while somebody reads the question", async () => {
  let says; const { home } = await by(() => new Promise((answer) => { says = answer; }));
  panel(home).put("book", "emma");
  void back(home).press(); await soon();
  panel(home).put("book", "persuasion"); says(true); await soon();
  assert.deepEqual(presents()[0].body.for.body, { book: "emma" });
});

test("a yes of somebody who is not here any more signs nothing", async () => {
  let says; const { app, home } = await by(() => new Promise((answer) => { says = answer; }));
  await app.signed("ada"); await soon();
  void back(home).press({ book: "emma" }); await soon();
  await app.signed(""); says(true); await soon();
  assert.equal(presents().length, 0);
});

test("one that cannot sign says why, for the field of that name", async () => {
  const { app, home } = await by(true), pressed = back(home).press({ book: "emma" }); await soon();
  await presents()[0].says({ error: { code: "NO_NODE", message: "only a device that carries the application can do this" } }, 404);
  assert.deepEqual(await pressed, { what: "refused", status: 404, why: undefined, fields: { code: "only a device that carries the application can do this" } });
  assert.deepEqual([app.view.notice.what, app.view.notice.said, panel(home).given("code")], ["refused", undefined, undefined]);
});

test("no request takes along what was signed, under whichever name it is asked for", async () => {
  const send = (body) => ({ action: { label: "Tell", method: "POST", path: "/told", body } });
  const { home } = await by(true, desk(send({ own: { $value: "code" }, of: { this: { $value: "said/code" } } }))), pressed = back(home).press({ book: "emma" }); await soon();
  await presents()[0].says(made(), 201); await pressed;
  void panel(home).pieces[2].action.press(); await soon();
  assert.deepEqual(asked.at(-1).body, { own: null, of: { this: null } });
});

test("nobody changes it, and what was there before is there again once its time is over", async () => {
  const { home } = await by(true), it = panel(home); it.put("code", "");
  const heard = []; it.heeds((name) => { if (name !== "$asked") heard.push(name); });
  await hurried(async () => {
    const pressed = back(home).press({ book: "emma" }); await soon();
    void presents()[0].says(made({ expires: Date.now() + 5000 }), 201); await pressed;
    it.put("code", "another"); assert.equal(it.given("code"), TEXT);
    await soon(); await soon();
  });
  assert.equal(it.given("code"), "");
  assert.deepEqual(heard, ["said/code", "said/code"]);
  it.put("code", "another"); assert.equal(it.given("code"), "another");
});

test("what the other device said to it stands where the component wants it, and the button is there again", async () => {
  const { app, home } = await by(true), it = panel(home); it.put("code", ""); it.put("slip", "");
  const pressed = back(home).press({ book: "emma" }); await soon();
  await presents()[0].says(made(), 201); await pressed;
  const went = []; app.onGo = (place) => went.push(place);
  const reads = app.read("APPD1:SLIP"); await soon();
  await asked.at(-1).says({ slip: { consent: "c1", says: "Emma is back" } }, 201); await reads;
  assert.deepEqual([it.given("code"), it.given("slip"), app.view.notice.what, went], ["", "Emma is back", "read", []]);
});

test("a slip for something that was not signed on this page changes nothing on it", async () => {
  const { app, home } = await by(true), it = panel(home);
  const pressed = back(home).press({ book: "emma" }); await soon();
  await presents()[0].says(made(), 201); await pressed;
  const reads = app.read("APPD1:SLIP"); await soon();
  await asked.at(-1).says({ slip: { consent: "c9", says: "Persuasion is back" } }, 201); await reads;
  assert.deepEqual([it.given("code"), it.given("slip")], [TEXT, undefined]);
});

test("what another device handed over goes to this one, and never to a component", async () => {
  const find = { action: { label: "Find", method: "GET", path: "/copies", body: { code: { $value: "code" } } } }, { app, home } = await by(true, desk(find));
  // Read by a piece, and typed or pasted by a person.
  assert.equal(panel(home).takes("30001000034427"), false);
  assert.equal(panel(home).takes("APPD1:THEIRS"), true); await soon();
  assert.deepEqual([asked.at(-1).path, asked.at(-1).body], ["/app/main/_read", { code: "APPD1:THEIRS" }]);
  void panel(home).pieces[2].action.press({ code: " APPD1:THEIRS" }); await soon();
  assert.deepEqual([asked.at(-1).path, asked.at(-1).body], ["/app/main/_read", { code: "APPD1:THEIRS" }]);
  // Handed over with it by a form, under a name that the component did not ask for.
  void panel(home).pieces[2].action.press({ note: "APPD1:OTHER" }); await soon();
  assert.deepEqual([asked.at(-1).path, asked.at(-1).body], ["/app/main/_read", { code: "APPD1:OTHER" }]);
  assert.ok(!asked.some((a) => a.path.includes("/copies")));
  void app;
});

test("the sentence is asked of this device alone, and heard of when it is there", async () => {
  const { app, home } = await by(true), it = panel(home), heard = [];
  assert.deepEqual(it.handed("c7"), {}, "a page without a device of its own knows nothing, and asks nobody"); await soon();
  assert.ok(!asked.some((a) => a.path.includes("_shown")));
  // An answer that this device gave by itself: from here on it is known to carry the application.
  const load = home.load(); await soon();
  await asked.at(-1).says(desk(), 200, { "x-appd-offline": "true" }); await load; await soon();
  it.heeds((name) => heard.push(name));
  assert.deepEqual(it.handed("c8"), {}); await soon();
  await asked.findLast((a) => a.path.endsWith("/_shown/c8")).says({ agrees: SIGN.agrees, slip: null });
  assert.deepEqual([it.handed("c8"), heard], [{ agrees: SIGN.agrees, slip: undefined }, ["$handed/c8"]]);
  assert.ok(app.shows);
});

test("what the other device said is there again on a page that is opened once more, also where the same was signed again since", async () => {
  const { app, home } = await by(true), it = panel(home); it.put("book", "emma");
  const load = home.load(); await soon();
  await asked.at(-1).says(desk(), 200, { "x-appd-offline": "true" }); await load; await soon();
  const one = (id, book, slip = null) => ({ id, for: { scope: "main", method: "POST", path: "/returns", body: { book } }, slip });
  await asked.findLast((a) => a.path.endsWith("/_present") && a.method === "GET").says({ presentations: [
    one("c3", "emma"), one("c2", "persuasion", { says: "Persuasion is back" }), one("c1", "emma", { says: "Emma is back" }),
  ] }); await soon();
  assert.deepEqual([app.shows, it.given("slip")], [true, "Emma is back"]);
});
