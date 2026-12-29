// A press that takes somebody to an address outside, and what they come back with: node sdk/web/test/visit.test.mjs
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { App, asked, at, clock, hurried, kept, left, listens, opened, said, says, screen, soon, waits } from "./browser.mjs";
import { asksFirst, broughtBack, leads } from "../src/visit.ts";

const cases = JSON.parse(readFileSync(new URL("../../schemas/visits.json", import.meta.url), "utf8")), BACK = "http://here/app/main/desk";
for (const { name, to, back, answer, asks, is } of cases.leads) test(`where it leads: ${name}`, () => assert.deepEqual([asksFirst(to), leads(to, back, answer)], [asks, is]));
for (const { name, address, back, is } of cases.came) test(`what they came back with: ${name}`, () => assert.deepEqual(broughtBack(address, back), is));

/** Somebody pays the fee of a loan: at an address that the library knows, or at one that it has to ask for. */
const CAME = { $value: "came" }, PAPER = { label: "Sign the paper", method: "POST", path: "/papers", body: { loan: "l-7", as: { $value: "as" }, came: CAME }, go: "loan/{loan}", visit: { to: "https://sign.example/start?paper=7&return={back}", came: "came" } };
const FEE = { label: "Pay the fee", method: "POST", path: "/fees", body: { loan: "l-7", came: CAME }, done: "Paid", visit: { to: "{address}", came: "came" } };
const desk = (text = "home", ...more) => screen("home", { id: "said", blocks: [{ text }, { action: PAPER }, { action: FEE }, ...more] });
const paper = (it) => it.view.panels[0].pieces[1].action, fee = (it) => it.view.panels[0].pieces[2].action, TO = "https://sign.example/start?paper=7&return=http%3A%2F%2Fhere%2Fapp%2Fmain%2Fdesk";
/** They come back: another page of the application, in the same tab, at that address. */
const back = async (more) => {
  asked.length = 0; at.goes(`${BACK}${more}`);
  const app = new App(), it = app.screen(app.place()), went = [];
  app.onGo = (place) => went.push(place); it.leave_ = it.subscribe(() => {}); await soon();
  return { app, it, went };
};

test("the address is known: they leave at once, and nobody is asked for anything before that", async () => {
  const { home } = await opened(desk());
  void paper(home).press({ as: "Ada" }); await soon();
  assert.deepEqual([left.at(-1), asked.length, paper(home).sending], [TO, 0, true]);
});

test("back again, the press is the first thing that is sent, with what they came back with, and the screen is where it leads", async () => {
  const { home, app: before } = await opened(desk());
  before.presses; void paper(home).press({ as: "Ada" }); await soon();
  const { app, it, went } = await back("?paper=signed&by=Ada+L");
  assert.equal(at.href, BACK, "what they came back with is in the address no more");
  assert.deepEqual(asked.map((a) => [a.method, a.path, a.body]), [["POST", "/app/main/papers", { loan: "l-7", as: "Ada", came: { at: BACK, said: { paper: "signed", by: "Ada L" } } }]]);
  await asked[0].says({ loan: "l-7" });
  assert.deepEqual([went, asked.length], [["loan/l-7"], 1]);
  const loan = app.screen(went[0]); loan.subscribe(() => {}); it.leave_(); await new Promise((over) => setTimeout(over, 260));
  assert.deepEqual(asked.slice(1).map((a) => a.url.split("?")[0]), ["/app/main/desk/loan/l-7"], "the screen they had left is not asked for");
});

test("only the answer has the address: one press asks for it, takes them there and is sent once more", async () => {
  const { home } = await opened(desk());
  void fee(home).press(); await soon();
  assert.deepEqual([asked[0].body, asked[0].then], [{ loan: "l-7", came: { at: BACK } }, undefined]);
  await asked[0].says({ address: "https://pay.example/c/7" });
  assert.deepEqual([left.at(-1), fee(home).sending, fee(home).outcome], ["https://pay.example/c/7", true, undefined]);
  const first = asked[0].key, { app, it } = await back("?paid=yes");
  assert.deepEqual(asked.map((a) => [a.path, a.body]), [["/app/main/fees", { loan: "l-7", came: { at: BACK, said: { paid: "yes" } } }]]);
  assert.notEqual(asked[0].key, first, "it is another change than the one that asked where to");
  assert.match(asked[0].then, /^desk/);
  await asked[0].with({ paid: true }, desk("Paid it is"));
  assert.deepEqual([it.view.panels[0].pieces[0].text, fee(it).outcome.what, app.view.notice.said, asked.length], ["Paid it is", "done", "Paid", 1]);
});

test("the answer breaks off when they are back: it is asked again, is still that change, and says what they came back with", async () => {
  const { home } = await opened(desk());
  void paper(home).press({ as: "Ada" }); await soon();
  const { went } = await back("?paper=signed");
  await hurried(() => asked[0].halfway());
  assert.deepEqual([asked.length, asked[1].key, asked[1].body], [2, asked[0].key, asked[0].body]);
  assert.deepEqual([asked[1].body.came.said, went], [{ paper: "signed" }, []]);
  await asked[1].says({ loan: "l-7" });
  assert.deepEqual(went, ["loan/l-7"]);
});

test("whoever is outside waits for nothing here: three seconds count until they leave, and anew once they are back", async (t) => {
  const { app: before, home } = await opened(desk()), after = clock(t);
  void fee(home).press(); await soon(); await after(3100); assert.ok(waits(before), "nobody says where to yet");
  await asked[0].says({ address: "https://pay.example/c/7" }); assert.equal(left.at(-1), "https://pay.example/c/7");
  assert.ok(!waits(before)); await after(60_000); assert.ok(!waits(before));
  const { app } = await back("?paid=yes"); await after(2900); assert.deepEqual([asked.length, waits(app)], [1, false]);
  await after(200); assert.ok(waits(app));
  await asked[0].with({ paid: true }, desk()); assert.equal(app.view.notice.what, "done");
});

test("whoever left at once is not told to wait for that", async (t) => {
  const { app, home } = await opened(desk()), after = clock(t);
  void paper(home).press({ as: "Ada" }); await soon(); await after(4000); assert.deepEqual([left.at(-1), waits(app)], [TO, false]);
});

test("the answer has no address: there was nothing to do outside, and it is done", async () => {
  const { home } = await opened(desk()), were = left.length, pressed = fee(home).press(); await soon();
  await asked[0].says({ paid: true });
  assert.deepEqual([(await pressed).what, left.length], ["done", were]);
});

test("the answer refuses: nobody is sent anywhere", async () => {
  const { home } = await opened(desk()), were = left.length, pressed = fee(home).press(); await soon();
  await asked[0].says({ error: { message: "Nothing to pay", why: "free" }, address: "https://pay.example/c/7" }, 422);
  assert.deepEqual([(await pressed).why, left.length], ["free", were]);
});

test("they went back instead: nothing was pressed, and the button is as it was", async () => {
  const { home } = await opened(desk()), pressed = paper(home).press({ as: "Ada" }); await soon();
  for (const does of listens.pageshow ?? []) does({ persisted: false });
  await soon(); assert.equal(paper(home).sending, true, "a page that is only shown is none that somebody came back to");
  for (const does of listens.pageshow) does({ persisted: true });
  assert.deepEqual([await pressed, asked.length, paper(home).sending], [{ what: "refused", status: 0, why: "visit", fields: {} }, 0, false]);
  const { it } = await back("?paper=signed");
  assert.deepEqual([asked.map((a) => a.method), it.view.state], [["GET"], "opening"], "what comes later is no answer to it");
});

test("the page is opened anew without anything behind its address: they did not come back from there", async () => {
  const { home } = await opened(desk());
  void paper(home).press({ as: "Ada" }); await soon();
  await back(""); assert.deepEqual(asked.map((a) => a.method), ["GET"]);
  await back("?paper=signed"); assert.deepEqual(asked.map((a) => a.method), ["GET"]);
});

test("an address that somebody was sent, or that comes a second time, does nothing", async () => {
  const { home } = await opened(desk());
  await back("?paper=signed"); assert.deepEqual(asked.map((a) => a.method), ["GET"]);
  void paper(home).press({ as: "Ada" }); await soon();
  await back("?paper=signed"); assert.deepEqual(asked.map((a) => a.method), ["POST"]);
  await back("?paper=signed"); assert.deepEqual(asked.map((a) => a.method), ["GET"]);
});

test("for somebody else who is here by now, or after an hour, nothing is sent", async () => {
  const { app, home } = await opened(desk());
  await app.signed("a-session-of-ada"); await soon();
  void paper(home).press({ as: "Ada" }); await soon();
  kept.set("appd:app/main/desk:session", "a-session-of-bob");
  await back("?paper=signed"); assert.deepEqual(asked.map((a) => a.method), ["GET"]);
  const second = await opened(desk()), real = Date.now;
  void paper(second.home).press({ as: "Ada" }); await soon();
  Date.now = () => real() + 3601e3;
  try { await back("?paper=signed"); assert.deepEqual(asked.map((a) => a.method), ["GET"]); } finally { Date.now = real; }
});

test("without a connection nobody is sent away from what they have", async () => {
  const { app, home } = await opened(desk()), were = left.length;
  navigator.onLine = false;
  const outcome = await paper(home).press({ as: "Ada" }); navigator.onLine = true;
  assert.deepEqual([outcome.what, app.view.notice.what, left.length, asked.length], ["unreachable", "unreachable", were, 0]);
});

test("an address that is no page is not opened", async () => {
  const bad = { ...PAPER, visit: { to: "javascript:alert(1)", came: "came" } }, { app, home } = await opened(screen("home", { id: "said", blocks: [{ text: "home" }, { action: bad }] })), were = left.length;
  assert.deepEqual([(await paper(home).press()).why, app.view.notice.what, left.length, asked.length], ["visit", "refused", were, 0]);
});

test("pressed twice, they leave once; and what a page hands over under that name is not what they came back with", async () => {
  const { home } = await opened(desk()), were = left.length;
  void paper(home).press({ as: "Ada", came: { said: { paper: "signed" } } }); void paper(home).press({ as: "Ada" }); await soon();
  assert.equal(left.length, were + 1);
  void fee(home).press({ came: { at: BACK, said: { paid: "yes" } } }); await soon();
  assert.deepEqual(asked[0].body.came, { at: BACK });
});

test("what was refused after they came back is said at the button they had pressed", async () => {
  const { home } = await opened(desk());
  void paper(home).press({ as: "Ada" }); await soon();
  const { app, it, went } = await back("?error=denied");
  await asked[0].says({ error: { message: "They did not sign", fields: { as: "Who is that?" } } }, 422);
  assert.deepEqual(asked.map((a) => a.method), ["POST", "GET"], "it leads nowhere, so the screen is asked for");
  await asked[1].says(desk());
  assert.deepEqual([paper(it).outcome.said, paper(it).outcome.fields, app.view.notice.what, went], ["They did not sign", { as: "Who is that?" }, "refused", []]);
});

test("a way of the app's own: the app stays, and hears to which address they came back", async () => {
  const { home, app } = await opened(desk()), opens = [];
  app.device.visits = { back: "library:/back", open: async (to) => { opens.push(to); return "library:/back?paper=signed"; } };
  try {
    const pressed = paper(home).press({ as: "Ada" }); await soon();
    assert.deepEqual([opens, asked[0].body.came], [["https://sign.example/start?paper=7&return=library%3A%2Fback"], { at: "library:/back", said: { paper: "signed" } }]);
    void paper(home).press({ as: "Ada" }); await soon();
    assert.deepEqual([opens.length, asked.length], [1, 1], "pressed once more while it is sent it is still that one");
    await asked[0].says({ loan: "l-7" });
    const { what, go } = await pressed; assert.deepEqual([what, go], ["done", "loan/l-7"]);
    app.device.visits = undefined; asked.length = 0;
    assert.deepEqual([(await paper(home).press()).why, (await fee(home).press()).why, app.view.notice.what, asked.length], ["visit", "visit", "unasked", 0]);
  } finally { app.device.visits = undefined; }
});
test("the connection went while they were outside: a device that carries the application keeps what they come back with, and says so", async () => {
  const { home, app } = await opened(desk());
  app.device.visits = { back: "library:/back", open: async () => "library:/back?paid=yes" };
  try {
    const pressed = fee(home).press(); await soon();
    await asked[0].says({ address: "https://pay.example/c/7" }); await soon();
    assert.deepEqual(asked[1].body.came, { at: "library:/back", said: { paid: "yes" } });
    await asked[1].with({ pending: true, id: "c1" }, desk(), 202, { "x-appd-offline": "true", "x-appd-pending": "c1" });
    assert.equal((await pressed).what, "kept");
  } finally { app.device.visits = undefined; }
});
