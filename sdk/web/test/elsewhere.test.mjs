// The SDK where there is no browser: in plain Node, against a small host over real HTTP and a real WebSocket. All that is handed in is a
// device. Whoever asks for something of a browser's all the same finds out at once.
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { createServer } from "node:http";
import { after, test } from "node:test";

for (const name of ["window", "document", "localStorage", "sessionStorage", "location", "history", "navigator", "crypto", "addEventListener"])
  Object.defineProperty(globalThis, name, { configurable: true, get() { throw new Error(`"${name}" is a browser's`); } });
const real = { setTimeout, setInterval };
// (An app has no end. The test has.)
for (const name of ["setTimeout", "setInterval"]) globalThis[name] = (...of) => real[name](...of).unref();
const { App } = await import("../src/index.ts");

const until = async (is, what) => { for (let n = 0; n < 1000; n++) { if (is()) return; await new Promise((on) => real.setTimeout(on, 10)); } assert.fail(`in ten seconds it did not happen that ${what}`); };
const LEND = { label: "Lend", method: "POST", path: "/loans", body: { book: { $value: "book" } }, done: "{book} is lent" };
const IN = { label: "Sign in", method: "POST", path: "/sessions", body: { name: { $value: "name" } }, session: "token" };

/** A host with one screen: who is there, and which books are lent. */
async function host(port = 0) {
  const lent = [], asked = [], sockets = new Set();
  const screen = (who) => ({ shell: { home: "home" }, screen: { name: "home", title: "Loans" }, nav: [], panels: [{ from: "main/loans", id: "loans", slot: "main", version: `${who} ${lent}`, blocks: [{ text: `${who}: ${lent}` }, { lend: LEND }, { enter: IN }] }] });
  const server = createServer(async (from, to) => {
    let body = ""; for await (const some of from) body += some;
    const { headers, method, url } = from, who = headers.authorization?.slice(7) ?? "nobody", one = { method, url, who, key: headers["idempotency-key"], body: body && JSON.parse(body), kept: { ...it.kept } };
    asked.push(one);
    const says = (said, status = 200) => to.writeHead(status, { "x-appd": "1", "content-type": "application/json" }).end(JSON.stringify(said));
    if (method === "GET") return says(url.startsWith("/library/main/desk") ? screen(who) : {}, url.startsWith("/library/main/desk") ? 200 : 404);
    // (With an answer goes the screen, for whoever wants both at once.)
    const answers = (answer) => says(headers["x-then"] ? { status: 201, answer, then: screen(who) } : answer, 201);
    if (url.startsWith("/library/main/sessions")) return answers({ token: one.body.name });
    if (!lent.includes(one.body.book)) lent.push(one.body.book);
    if (it.breaks) { it.breaks = false; return from.socket.destroy(); }
    answers({ book: one.body.book });
  });
  server.on("connection", (socket) => { sockets.add(socket); socket.on("close", () => sockets.delete(socket)); socket.on("error", () => {}); });
  server.on("upgrade", (from, socket) => {
    const accept = createHash("sha1").update(`${from.headers["sec-websocket-key"]}258EAFA5-E914-47DA-95CA-C5AB0DC85B11`).digest("base64"), said = Buffer.from('{"watch":"w1"}');
    socket.write(`HTTP/1.1 101 Switching Protocols\r\nupgrade: websocket\r\nconnection: upgrade\r\nsec-websocket-accept: ${accept}\r\n\r\n`);
    socket.write(Buffer.concat([Buffer.from([0x81, said.length]), said]));
    it.watches++;
  });
  const it = {
    lent, asked, kept: {}, breaks: false, watches: 0,
    opens: () => new Promise((on) => server.listen(port, "127.0.0.1", () => { ({ port } = server.address()); on(); })),
    /** Nobody is there any more. */
    goes: async () => { const gone = new Promise((on) => server.close(on)); for (const socket of sockets) socket.destroy(); await gone; },
    get at() { return `http://127.0.0.1:${port}`; },
  };
  await it.opens();
  after(it.goes);
  return it;
}
/** What an app hands in that keeps its things on a disk, which takes a moment. */
const device = (there, more = {}) => ({
  up: true, address: () => `${there.at}/library/main/desk`, seen: () => true, online() { return this.up; },
  get: (name) => there.kept[name] ?? "", set: async (name, value) => { await new Promise((on) => real.setTimeout(on, 5)); there.kept[name] = value; },
  random: (bytes) => { for (let i = 0; i < bytes.length; i++) bytes[i] = Math.floor(Math.random() * 256); return bytes; }, ...more,
});
const shows = (app, place = app.place()) => { const it = app.screen(place); it.subscribe(() => {}); return it; };
const text = (screen) => screen.view.panels[0]?.pieces[0].text, lend = (screen) => screen.view.panels[0].pieces[1].lend;

test("an app that is no page opens a screen, presses, is cut off, comes back and signs in", async () => {
  const there = await host(), phone = device(there), app = new App(phone), home = shows(app);
  await until(() => text(home) === "nobody: " && there.watches === 1, "the screen is there");
  const first = await lend(home).press({ book: "Emma" });
  assert.deepEqual([first.what, first.said, text(home)], ["done", "Emma is lent", "nobody: Emma"]);
  const [change] = there.asked.filter((a) => a.method === "POST");
  assert.match(change.key, /^[0-9a-f]{32}$/);
  assert.ok(Object.entries(change.kept).some(([name, value]) => name === "appd:library/main/desk:unanswered" && value.includes(change.key)), "its key was on the disk before it was sent");

  // It is done, and the answer is lost. Then nobody is there.
  there.breaks = true; phone.up = false;
  const lost = lend(home).press({ book: "Persuasion" });
  await until(() => there.lent.length === 2, "it arrived");
  await there.goes();
  assert.equal((await lost).what, "unreachable");
  assert.equal(text(home), "nobody: Emma", "what was there stays there");

  await there.opens(); phone.up = true;
  await until(() => there.watches === 2 && text(home) === "nobody: Emma,Persuasion", "it hears that it is back, and what became of it");
  assert.equal((await lend(home).press({ book: "Persuasion" })).what, "done");
  const both = there.asked.filter((a) => a.body?.book === "Persuasion");
  assert.deepEqual([both.length, both[0].key === both[1].key, there.lent], [2, true, ["Emma", "Persuasion"]], "asked for again it is the same change");

  assert.equal((await home.view.panels[0].pieces[2].enter.press({ name: "ada" })).what, "done");
  await until(() => text(home) === "ada: Emma,Persuasion", "the screen is hers");
  // The app is closed, and opened again.
  await until(() => there.kept["appd:library/main/desk:session"] === "ada", "it is kept who she is");
  const next = shows(new App(device(there)));
  await until(() => text(next) === "ada: Emma,Persuasion", "she is still signed in");
});

test("through a node inside the app every request says the word, and an address of the origin is a place all the same", async () => {
  const there = await host(), said = [], node = "@library-1";
  const app = new App(device(there, {
    address: () => `${there.at}/${node}/library/main/desk/book/42?x=1#y`,
    ask: (address, request) => { said.push(address); return fetch(address.replace(`/${node}`, ""), { ...request, headers: { ...request?.headers, "x-appd-word": "w" } }); },
    hear: (address) => { said.push(address); return {}; },
  }));
  const at = shows(app, app.home);
  await until(() => text(at) === "nobody: ", "the screen is there");
  assert.equal(app.place(), "book/42");
  assert.deepEqual(["https://library.example/library/main/desk/book/42?from=mail", `${there.at}/${node}/library/main/desk/book/42`, "/library/main/desk/book/42"].map((address) => app.place(address)), Array(3).fill("book/42"));
  assert.equal(app.href("book/42"), `/${node}/library/main/desk/book/42`);
  assert.ok(said.includes(`${there.at.replace("http", "ws")}/${node}/library/main/_watch`) && said.every((address) => address.startsWith(there.at) || address.startsWith("ws://")), said.join());
});
