// The systems outside that are shown a certificate, or that show one from an authority of the operator's own (docs/adrs/0161): node --test framework/host/tls.test.mjs
//
// The host's side of it is as it is (src/tls.ts, src/authorities.ts, src/outside.ts, src/lines.ts, src/registry.ts). The helper beside it is played: what that does has
// tests of its own (framework/tls/src/tests.rs).
import assert from "node:assert/strict";
import { test } from "node:test";
import { load, stored } from "./test-object.mjs";

const { asks, Refused, opens, Nobody, TELLS, tells, Registry } = await load(["tls.ts", "authorities.ts", "registry.ts"]);
const PEM = (of) => `-----BEGIN CERTIFICATE-----\n${of}\n-----END CERTIFICATE-----\n`, known = (of) => [{ name: of, until: "2030-01-01T00:00:00Z", fingerprint: of }];
const registry = () => new Registry({ id: "registry", ...stored() }, {});
const only = (object) => ({ idFromName: (name) => name, get: () => object });

test("the helper is told how to connect, and where it says that there is no answer nobody takes that for one", async () => {
  const sent = [], says = (answer) => ({ TLS: { fetch: async (url, init) => { sent.push([url, init.headers]); return answer; } }, OUTSIDE: { fetch: async (url, init) => { sent.push([url, init.headers]); return new Response("as ever"); } } });
  const how = { certificate: `of ä library\n${PEM("a")}`, own: null }, init = { method: "POST", body: "{}", headers: { accept: "*/*" } };
  assert.equal(await (await asks(says(new Response("paid")), how, "https://bank.example:8443/payments?of=1", init)).text(), "paid");
  const [[url, headers]] = sent;
  assert.equal(url, "https://bank.example:8443/payments?of=1");
  // (A header takes nothing but plain characters, and no end of a line.)
  assert.match(headers[TELLS], /^[ -~]+$/);
  assert.deepEqual([JSON.parse(headers[TELLS]), headers.accept], [{ to: "https://bank.example:8443", ...how }, "*/*"]);
  const none = (what) => new Response("it has run out", { status: 502, headers: { [TELLS]: what } });
  await assert.rejects(asks(says(none("refused")), how, "https://bank.example/", init), (e) => e instanceof Refused && e.message === "it has run out");
  await assert.rejects(asks(says(none("broken")), how, "https://bank.example/", init), (e) => !(e instanceof Refused));
  // Whoever is asked like everybody goes nowhere near it.
  assert.equal(await (await asks(says(none("refused")), null, "https://books.example/", init)).text(), "as ever");
  assert.equal(TELLS in sent.at(-1)[1], false);
});

/** A helper that says this on a line, in pieces of so many bytes, once it was told where to. */
const line = (says, piece = 1000) => {
  const heard = [], text = new TextEncoder().encode(says);
  let begins, closed = 0;
  const socket = { opened: Promise.resolve({}), close: async () => { closed++; }, readable: new ReadableStream({ async start(to) { await new Promise((on) => { begins = on; }); for (let at = 0; at < text.length; at += piece) to.enqueue(text.slice(at, at + piece)); to.close(); } }),
    writable: new WritableStream({ write: (part) => { heard.push(new TextDecoder().decode(part)); begins(); } }) };
  return { env: { TLS: { connect: () => socket } }, heard, closed: () => closed };
};
const within = (_, for_) => for_;

for (const piece of [1, 7, 1000]) test(`what the other side says first is not lost behind what the helper says (${piece} at a time)`, async () => {
  const it = line('{"there":true}\nwelcome', piece), open = await opens(it.env, "log.example:9093", { certificate: PEM("a"), own: [] }, within);
  let all = new TextDecoder().decode(open.left);
  for (;;) { const { done, value } = await open.from.read(); if (done) break; all += new TextDecoder().decode(value); }
  assert.equal(all, "welcome");
  const said = JSON.parse(it.heard[0]);
  assert.ok(it.heard[0].endsWith("}\n") && it.heard[0].indexOf("\n") === it.heard[0].length - 1);
  assert.deepEqual([said.to, said.certificate, said.own, said.id], ["log.example:9093", PEM("a"), [], open.id]);
});

test("a line that is not opened is closed, and it is known whether anybody was there", async () => {
  for (const [says, kind] of [['{"no":"it has run out","there":true}\n', Refused], ['{"no":"connection refused","there":false}\n', Nobody], ["", Nobody], ['{"there"', Nobody]]) {
    const it = line(says);
    await assert.rejects(opens(it.env, "log.example:9093", {}, within), (e) => e instanceof kind);
    if (says.endsWith("\n")) assert.equal(it.closed(), 1);
  }
});

test("authorities are added, taken away and taken back, and nobody goes by one after it was taken away", async (t) => {
  const it = registry(), names = (r) => r.ok?.map(({ name }) => name) ?? r.error.code, env = { REGISTRY: only(it) }, tls = { certificate: null, own: true };
  const told = async () => (await tells(env, tls, false)).own;
  assert.deepEqual([await told(), await tells(env, { certificate: "c", own: false }, false)], [[], { certificate: "c", own: null }]);
  assert.equal(names(await it.changeAuthorities({ back: true })), "NOTHING_BEFORE");
  assert.deepEqual(names(await it.changeAuthorities({ add: "library", text: `by hand\n${PEM("a")}`, known: known("a") })), ["library"]);
  assert.deepEqual(names(await it.changeAuthorities({ add: "archive", text: PEM("b"), known: known("b") })), ["archive", "library"]);
  await new Promise((on) => setTimeout(on, 1_100));
  assert.deepEqual(await told(), [PEM("b"), PEM("a")]);
  assert.equal(names(await it.changeAuthorities({ remove: "nobody" })), "NOT_FOUND");
  // Somebody asks all the while: from when it is said to be gone, nobody is told of it any more.
  let gone = false, late = 0, over = false;
  const asking = (async () => { while (!over) { const before = gone; if ((await told()).includes(PEM("a")) && before) late++; await new Promise((on) => setTimeout(on, 1)); } })();
  await new Promise((on) => setTimeout(on, 200));
  assert.deepEqual(names(await it.changeAuthorities({ remove: "library" })), ["archive"]);
  gone = true;
  await new Promise((on) => setTimeout(on, 300));
  over = true;
  await asking;
  assert.equal(late, 0);
  assert.deepEqual(names(await it.changeAuthorities({ back: true })), ["archive", "library"]);
  // Once: what it was changed to is kept nowhere.
  assert.equal(names(await it.changeAuthorities({ back: true })), "NOTHING_BEFORE");
});

test("a registry in an older appd has none, and that stops nobody", async () => {
  // (Another thread's: this one has asked already.)
  const { tells } = await load("authorities.ts");
  const env = { REGISTRY: only(new Proxy({}, { get: (_, what) => async () => { throw new TypeError(`The RPC receiver does not implement the method "${what}".`); } })) };
  assert.deepEqual(await tells(env, { certificate: null, own: true }, false), { certificate: null, own: [] });
});
