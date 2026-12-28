// What the origin says of a request that a node sent later (ADR 118). Whatever it does not say, the node does not take for settled.
import { test } from "node:test";
import assert from "node:assert/strict";
import { gunzipSync } from "node:zlib";
import { UNTOLD, became, json, moving, pack, packing, parted, sentBefore, shown as sent, unfinished } from "./src/answers.ts";
import { load, side } from "./test-object.mjs";

const answer = (status, headers = {}) => new Response(null, { status, headers });
const shown = (answer, told, asked = {}) => sent(answer, told, new Headers(asked));

test("what became of it is what the component's host said", () => {
  for (const word of ["applied", "refused", "held", "settled", "failed"]) assert.equal(became(answer(word === "applied" ? 201 : 409, { "x-appd-replay": word })), word);
});
test("one that was turned away before anybody looked whose it is was refused", () => {
  for (const status of [400, 401, 404, 409, 413]) assert.equal(became(answer(status)), "refused");
});
test("what nobody has decided is not said to be anything: not either where a component broke down over it, or this host", () => {
  for (const status of [200, 500, 502, 503]) assert.equal(became(answer(status)), null);
  for (const later of [moving(), moving("busy"), answer(503, { [UNTOLD]: "1" })]) assert.deepEqual([became(later), unfinished(later)], [null, true]);
});
test("an answer keeps what it says itself of what is added to all of them", async () => {
  const said = await shown(new Response("x", { headers: { "content-security-policy": "its own" } }), [["x-appd", "1"], ["content-security-policy", "none"]]);
  assert.deepEqual([said.headers.get("x-appd"), said.headers.get("content-security-policy")], ["1", "its own"]);
  const kept = async (headers) => (await shown(new Response("x", { headers }), [["cache-control", "no-store"]])).headers.get("cache-control");
  assert.deepEqual([await kept({}), await kept({ "cache-control": "public, max-age=60" })], ["no-store", "public, max-age=60"]);
});
test("data says that it depends on what was asked for, for there may be a page at the same address; pictures, words and a web app's files do not", async () => {
  const told = [["content-security-policy", "none"], ["vary", "accept"]], by = (type, headers = {}) => shown(new Response("x", { headers: { "content-type": type, ...headers } }), told);
  assert.equal((await by("application/json")).headers.get("vary"), "accept");
  assert.equal((await by("application/json; charset=utf-8", { vary: "accept-encoding" })).headers.get("vary"), "accept-encoding, accept");
  for (const type of ["image/png", "text/html; charset=utf-8", "application/pdf"]) assert.equal((await by(type)).headers.get("vary"), null, type);
  assert.equal((await by("application/json", { "content-security-policy": "its own" })).headers.get("vary"), null);
  // Two hosts, one behind the other, say it once.
  assert.equal((await shown(await by("application/json"), told)).headers.get("vary"), "accept");
});

const long = () => json({ books: Array.from({ length: 200 }, (_, n) => ({ title: `Book ${n}` })) }), GZIP = { "accept-encoding": "br, gzip" };
const packed = async (answer, asked) => { const { headers } = await shown(answer, [["vary", "accept"]], asked); return [headers.get("content-encoding"), headers.get("vary")]; };
test("an answer is one line", async () => {
  assert.equal(await json({ book: "emma", to: null }).text(), '{"book":"emma","to":null}\n');
});
test("a long answer is packed for whoever can unpack it, and says that it depends on that", async () => {
  assert.deepEqual(await packed(long(), GZIP), ["gzip", "accept, accept-encoding"]);
  for (const cannot of [{}, { "accept-encoding": "br" }, { "accept-encoding": "identity, gzip;q=0" }, { "accept-encoding": "gzip; q=0.0, br" }]) assert.deepEqual(await packed(long(), cannot), [null, "accept, accept-encoding"]);
  for (const can of ["gzip", "GZIP;q=0.5", "deflate, gzip;q=1.0, *;q=0"]) assert.equal((await packed(long(), { "accept-encoding": can }))[0], "gzip", can);
  // Two hosts, one behind the other, say it once.
  assert.equal((await shown(await shown(long(), [], GZIP), [], GZIP)).headers.get("vary"), "accept-encoding");
});
test("a short one is sent as it is, and so is what is packed in itself", async () => {
  assert.deepEqual(await packed(json({ book: "emma" }), GZIP), [null, "accept"]);
  assert.deepEqual([packing("application/json", 4095), packing("application/json", 4096), packing("image/png", 1 << 20)], [{}, { "content-encoding": "gzip" }, {}]);
  for (const type of ["text/html; charset=utf-8", "text/css", "image/svg+xml", "application/wasm"]) assert.deepEqual(packing(type, 5000), { "content-encoding": "gzip" }, type);
});
test("nothing is packed for a page of another address, which could tell by the length what it may not read", async () => {
  for (const [from, says] of [["cross-site", null], ["same-site", null], ["same-origin", "gzip"], ["none", "gzip"]]) assert.equal((await packed(long(), { ...GZIP, "sec-fetch-site": from }))[0], says, from);
});
test("words that were sent before go out packed once for all, to whoever can unpack them, and as they are to everybody else", async () => {
  let times = 0;
  const words = await long().text(), kept = () => { times++; return pack(words); }, again = () => sentBefore(long(), kept), told = [["vary", "accept"]];
  const said = await shown(again(), told, GZIP), bytes = Buffer.from(await said.arrayBuffer());
  assert.deepEqual([said.status, said.headers.get("content-encoding"), said.headers.get("vary"), said.headers.get("content-type"), gunzipSync(bytes).toString()], [200, "gzip", "accept, accept-encoding", "application/json", words]);
  assert.ok(bytes.length < words.length / 4);
  for (const cannot of [{}, { ...GZIP, "sec-fetch-site": "cross-site" }]) {
    const plain = await shown(again(), told, cannot);
    assert.deepEqual([plain.headers.get("content-encoding"), await plain.text()], [null, words]);
  }
  assert.equal(times, 1, "nobody packs what goes out as it is");
  const short = await shown(sentBefore(json({ book: "emma" }), kept), told, GZIP);
  assert.deepEqual([short.headers.get("content-encoding"), await short.json(), times], [null, { book: "emma" }, 1]);
});
test("a connection that stays open for news is handed on as it is", async () => {
  const open = { status: 101, headers: new Headers(), webSocket: {} };
  assert.equal(await shown(open, [["x-appd", "1"]], GZIP), open);
});

const { ask } = await load(["core.ts"]), { answered } = await side(class {});
test("what a component answered goes out as if the core had seen all of it", () => {
  const served = { "x-served-by": "loans@1.0.0" }, whole = (out, changes) => ask({ op: "answer", out, served, changes }), read = ({ body, ...rest }) => ({ ...rest, body: rest.type === "application/json" ? JSON.parse(body) : body });
  const body = { titles: ["Emma \u2028 \ud83d\ude00", 'a "word"', ""], n: [0, -1.5, 1e21, 2 ** 53], none: null, of: { 2: "b", 1: "a" } };
  const large = "x".repeat(5 << 20), up = "x".repeat(5000);
  for (const out of [{ body }, { status: 201, body: [body] }, { body: null }, { status: 204 }, {}, null, "words", 7, [1], { body, cache: "public, max-age=60" }, { body, cache: 5, status: "no" }, { body, more: body }, { body: large },
    { html: "<p>", body }, { text: "a,b", type: "text/csv", body }, { html: null, body }, { body, follows: "n17" }, { body, follows: up }]) for (const changes of [false, true]) {
    const { out: around, ...as } = parted(out, changes), ours = { ...ask({ op: "answer", out: around, served, changes }), ...as };
    assert.deepEqual(read(ours), read(whole(out, changes)), JSON.stringify(out)?.slice(0, 80));
    assert.equal(ours.body.endsWith("\n"), ours.type === "application/json");
  }
  assert.equal(ask({ op: "answer", out: parted({ body: large }, true).out, served, changes: true }).status, 502);
});
test("a component's answer is handed on as it wrote it, and only if it is JSON and nothing besides", () => {
  for (const is of ["null", "7", '{"b":1, "a" : [ ]}', '"\\u00e9 }"', "[{}]", '{"error":{"message":"x"}}', "12345678901234567890"]) assert.deepEqual(answered(`{"ok":${is}}`), { ok: JSON.parse(is), is });
  for (const other of ['{ "ok": 1 }', '{"ok":1} ', '{"ok":1,"more":2}', '{"ok":1,"error":{"message":"x"}}', '{"error":{"message":"x"}}', "{}"]) assert.deepEqual(answered(other), JSON.parse(other));
  for (const none of ["", '{"ok":}', '{"ok":1}}', '{"ok":1', '{"ok":{"a":1}}{"ok":2}']) assert.throws(() => answered(none));
});
