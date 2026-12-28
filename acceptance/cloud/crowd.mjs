#!/usr/bin/env node
// Many people at once: how much they are given in a second, and whether what they were told is so.
//
//   node acceptance/cloud/crowd.mjs <app> [--compose <file>] [--people 96] [--seconds 8] [--what both|browse|pages|saves|product|same|shelf] [--pace <ms>] [--patience <s>] [--releases <n>] [--during "<what happens>; ..."]
//
// <app> is a store composed of examples/omnichannel/compositions/retail.yaml, as for trade.mjs. Everybody comes in for the first
// time and has a bag of their own. They open the page of a backpack, again and again, and hear when what they look at has
// changed, as a page does; one time in ten they put a backpack in their bag instead (--what both). With `browse` they
// wander about: any page of the shop, and one time in ten any product into their bag. `pages` and
// `saves` are only the one and only the other, `product` is one small answer of one component that asks no record, `same`
// has all of them change one and the same record, how many there are on the shelf, and `shelf` has all of them look at it.
//
// Everybody asks again as soon as they have their answer: that is how much it can carry. With --pace each asks once in so
// many milliseconds, unless they still wait: that is how people fare while something happens (--during, in the words of
// meanwhile.mjs, or --releases: so many new compositions, one after the other). A change has a key, and is asked for again under
// it until it is answered; so is a page. What is printed:
//   perSecond   answers in a second, `half` of them within so many milliseconds, and 95 of 100 within `most`
//   bytes       how long an answer was on the way, on average: packed, where it was
//   told        changes that somebody was told had been done
//   missing     how many of those are nowhere afterwards; `twice`, how many are there once more than anybody asked
//   older       answers made with an older composition than somebody had been shown before they were asked for
//   releases    how long each took, in milliseconds, from asking for it until it was there for everybody
//   heard       how often somebody heard that what they look at had changed
//   silent      the longest that somebody had no connection to hear it at, in seconds, where one was lost
//   waiting     with --pace, for each second: how many had waited for a page, and for a change, for over two seconds
//   longest     the longest somebody waited, in seconds, for a page and for a change
//   tooLong     with --patience: how many answers took longer than so many seconds
import { randomUUID } from "node:crypto";
import { readFileSync } from "node:fs";
import http from "node:http";
import { Worker, isMainThread, parentPort, workerData } from "node:worker_threads";
import { gunzipSync } from "node:zlib";
import { DEFAULT_URL, api, patiently } from "../host.mjs";
import { meanwhile, nap } from "./meanwhile.mjs";

const o = isMainThread ? { people: 96, seconds: 8, what: "both", releases: 0, during: "" } : workerData.o;
if (isMainThread) for (let i = 2; i < process.argv.length; i++) process.argv[i].startsWith("--") ? (o[process.argv[i].slice(2)] = process.argv[++i]) : (o.app = process.argv[i]);
if (!o.app) { console.error("crowd <app> [--compose file] [--people n] [--seconds n] [--what both|browse|pages|saves|product|same|shelf] [--pace ms] [--patience s] [--releases n] [--during \"...\"]"); process.exit(2); }
const { hostname, port } = new URL(DEFAULT_URL), PAGE = "/ecommerce/shop/product/backpack";
const MAYA = "key-maya-70c3e9d2";
const PRODUCTS = ["tee", "mug", "headphones", "backpack", "poncho", "kettle", "speaker", "bottle", "coat", "sneakers", "sunglasses", "watch", "lamp", "candle", "towels", "planter", "keyboard", "camera", "mat", "boots"];
const PLACES = ["", "/shop", "/bag", "/department/clothing", "/department/home", "/department/electronics", "/department/outdoors", ...PRODUCTS.map((sku) => `/product/${sku}`)];
const any = (all) => all[Math.floor(Math.random() * all.length)];

/** One question, once. Asked as a browser asks it, which takes an answer packed. */
const put = (agent, path, { method = "GET", body, token, key, watch } = {}) => new Promise((on) => {
  const text = body && JSON.stringify(body);
  const r = http.request({ hostname, port, path: `/${o.app}${path}`, method, agent, timeout: 30_000, headers: { accept: "application/json", "accept-encoding": "gzip", ...(token && { authorization: `Bearer ${token}` }), ...(key && { "idempotency-key": key }), ...(watch && { "x-watch": watch }), ...(text && { "content-type": "application/json", "content-length": Buffer.byteLength(text) }) } }, (a) => {
    const parts = [];
    a.on("data", (d) => parts.push(d)).on("end", () => on({ status: a.statusCode, bytes: parts.reduce((n, part) => n + part.length, 0), said: () => (a.headers["content-encoding"] === "gzip" ? gunzipSync(Buffer.concat(parts)) : Buffer.concat(parts)).toString(), again: !!a.headers["retry-after"], generation: Number(a.headers["x-generation"] ?? 0) })).on("error", () => on({ status: "cut", again: true }));
  });
  r.on("timeout", () => r.destroy(new Error("late"))).on("error", (e) => on({ status: e.code ?? e.message, again: true }));
  r.end(text);
});
/** The same as a page asks it: again until it is answered, for a minute. */
async function ask(agent, path, more) {
  const from = performance.now();
  for (let wait = 300, again = 0; ; wait = Math.min(wait * 1.6, 2500), again++) {
    const r = await put(agent, path, more);
    if (!r.again || performance.now() - from > 60_000) return { ...r, ms: performance.now() - from, again };
    await nap(wait * (0.5 + Math.random()));
  }
}
const KINDS = {
  pages: (p) => [PAGE, { token: p.token, watch: p.watch && `${p.watch}/screen;n=${++p.n}` }],
  saves: (p) => [`/ecommerce/carts/${p.id}/items`, { method: "POST", body: { sku: "backpack", quantity: 1 }, token: p.token, key: randomUUID() }],
  wander: (p) => [`/ecommerce/shop${any(PLACES)}`, KINDS.pages(p)[1]],
  picks: (p) => [KINDS.saves(p)[0], { ...KINDS.saves(p)[1], body: { sku: any(PRODUCTS), quantity: 1 } }],
  product: () => ["/ecommerce/products/backpack", {}],
  same: () => ["/store-001/inventory/backpack/receive", { method: "POST", body: { quantity: 1 }, token: MAYA, key: randomUUID() }],
  shelf: () => ["/store-001/inventory/backpack", { token: MAYA }],
};
/** What needs nobody in particular to ask it. */
const NOBODY = new Set(["product", "same", "shelf"]);
const MIXED = { both: ["saves", "pages"], browse: ["picks", "wander"] }, SAVES = new Set(["saves", "picks", "same"]);
const kindOf = () => (MIXED[o.what] ? MIXED[o.what][Math.random() < 0.1 ? 0 : 1] : o.what);

if (!isMainThread) {
  // Some of the people. `newest`: the last composition that somebody was shown, whichever of these threads had it.
  const { mine, newest, stop, share } = workerData, agent = new http.Agent({ keepAlive: true, maxSockets: 1024 }), from = Date.now(), seen = [], older = [];
  const over = () => Atomics.load(new Int32Array(stop), 0) === 1, last = new Int32Array(newest);
  parentPort.on("message", ({ id, watch }) => { mine.find((p) => p.id === id).watch = watch; }).unref();
  const one = async (p) => {
    const kind = kindOf(), [path, more] = KINDS[kind](p), before = Atomics.load(last, 0), at = Date.now();
    const r = await ask(agent, path, more), saved = SAVES.has(kind);
    if (r.generation) {
      if (r.generation < before) older.push([at, r.generation, before]);
      for (let now = Atomics.load(last, 0); r.generation > now; now = Atomics.load(last, 0)) Atomics.compareExchange(last, 0, now, r.generation);
    }
    seen.push([at, r.ms, saved, r.status, r.again, r.bytes ?? 0]);
    if (saved) r.status === 200 || r.status === 201 ? p.told++ : p.unsure++;
  };
  await Promise.all(mine.map(async (p, i) => {
    Object.assign(p, { n: 0, told: 0, unsure: 0 });
    if (o.pace) await nap((i / mine.length) * o.pace);
    for (let next = Date.now(); !over(); ) { await one(p); if (o.pace) { next = Math.max(next + Number(o.pace), Date.now()); await nap(next - Date.now()); } }
  }));
  parentPort.postMessage({ seen, older, people: mine, s: (Date.now() - from) / 1000, share });
  agent.destroy();
} else {
  if (o.compose) { const r = await patiently(() => api("PUT", `/_admin/apps/${o.app}/composition`, JSON.parse(readFileSync(o.compose, "utf8")))); if (r.status !== 200) throw new Error(JSON.stringify(r.body)); }
  const agent = new http.Agent({ keepAlive: true, maxSockets: 32 }), people = [];
  // Everybody comes in, and is somebody of their own from then on.
  const enter = async () => {
    while (people.length < Number(o.people)) {
      const p = {}; people.push(p);
      if (NOBODY.has(o.what)) continue;
      const first = JSON.parse((await ask(agent, PAGE)).said()); p.token = first.session.token;
      const me = JSON.parse((await ask(agent, PAGE, { token: p.token })).said()).who; p.id = typeof me === "string" ? me : me.id ?? me.subject;
    }
  };
  const came = performance.now();
  await Promise.all(Array.from({ length: 16 }, enter));
  const visits = Math.round(people.length / ((performance.now() - came) / 1000));
  // As a page does, everybody has a connection at which they hear that what they look at has changed, and gets another
  // when that one is gone (`listen` in sdk/web/src/index.ts).
  let heard = 0, silent = 0, ended = false; const sockets = new Set(), without = new Map(), asks = new Map();
  const listen = (p, wait, first) => {
    const socket = new WebSocket(`${DEFAULT_URL.replace(/^http/, "ws")}/${o.app}/ecommerce/_watch`); sockets.add(socket);
    const has = (watch) => { p.watch = watch; asks.get(p)?.postMessage({ id: p.id, watch }); };
    socket.onmessage = ({ data }) => {
      const { watch } = JSON.parse(data); if (!watch) return void heard++;
      if (without.has(p)) silent = Math.max(silent, performance.now() - without.get(p));
      without.delete(p); wait = 500; has(watch); first?.on();
    };
    socket.onclose = () => {
      sockets.delete(socket); if (ended) return;
      // The first one is asked for again too: Docker's port on a Mac turns some away where hundreds come in the same moment.
      if (first && !p.watch) return ++first.tries < 10 ? void setTimeout(() => listen(p, wait, first), wait * Math.random()) : first.no(new Error("nobody can listen for changes"));
      if (!without.has(p)) without.set(p, performance.now());
      has(""); wait = Math.min(wait * 2, 8000); setTimeout(() => ended || listen(p, wait), wait * (0.5 + Math.random()));
    };
    socket.onerror = () => {};
  };
  if (o.what === "pages" || MIXED[o.what]) await Promise.all(people.map((p) => new Promise((on, no) => listen(p, 500, { on, no, tries: 0 }))));
  const shelf = async () => JSON.parse((await ask(agent, "/store-001/inventory/backpack", { token: MAYA })).said()).onHand;
  const had = o.what === "same" ? await shelf() : 0;

  const newest = new SharedArrayBuffer(4), stop = new SharedArrayBuffer(4), threads = Math.min(4, people.length), began = Date.now();
  const going = Promise.all(Array.from({ length: threads }, (_, share) => new Promise((on, no) => {
    const mine = people.filter((_, i) => i % threads === share), w = new Worker(new URL(import.meta.url), { workerData: { o, newest, stop, share, mine }, argv: [] });
    for (const p of mine) asks.set(p, w);
    w.on("message", on); w.on("error", no);
  })));
  const releases = [];
  const release = async () => {
    // The same component with another word in its configuration: everything that is made of it is made again.
    const at = `/_admin/apps/${o.app}/scopes/ecommerce/components/company-device`, before = (await api("GET", `/_admin/apps/${o.app}`)).body.generation;
    for (let i = 0; i < Number(o.releases); i++) {
      const from = performance.now(), r = await patiently(() => api("PATCH", at, { config: { release: `${began}-${i}` } }));
      if (r.status !== 200) throw new Error(`release ${i + 1}: ${JSON.stringify(r.body)}`);
      releases.push(Math.round(performance.now() - from));
      await nap(Math.random() * 200);
    }
    return (await api("GET", `/_admin/apps/${o.app}`)).body.generation - before;
  };
  const [generations, happened] = await Promise.all([release(), meanwhile(o.during), nap(Number(o.seconds) * 1000)]);
  Atomics.store(new Int32Array(stop), 0, 1);
  const got = await going, seen = got.flatMap((g) => g.seen), took = seen.map(([, ms]) => ms).sort((a, b) => a - b), at = (q) => +took[Math.min(took.length - 1, Math.floor(took.length * q))].toFixed(1);
  const codes = {}; for (const [, , , status] of seen) codes[status] = (codes[status] ?? 0) + 1;
  ended = true; for (const since of without.values()) silent = Math.max(silent, performance.now() - since);
  for (const socket of sockets) socket.close();

  // Afterwards, with nothing going on: is everything where somebody was told it is?
  let told = 0, missing = 0, twice = 0; const all = got.flatMap((g) => g.people);
  const compared = (has, sure, unsure) => { told += sure; missing += Math.max(0, sure - has); twice += Math.max(0, has - sure - unsure); };
  if (o.what === "same") compared(await shelf() - had, all.reduce((n, p) => n + p.told, 0), all.reduce((n, p) => n + p.unsure, 0));
  else if (!NOBODY.has(o.what)) await Promise.all(Array.from({ length: 16 }, async () => { for (let p; (p = all.pop()); ) if (p.told || p.unsure) compared(JSON.parse((await ask(agent, `/ecommerce/carts/${p.id}`, { token: p.token })).said()).lines.reduce((n, l) => n + l.quantity, 0), p.told, p.unsure); }));
  const longest = (saved) => +(seen.reduce((most, [, ms, s]) => (s === saved ? Math.max(most, ms) : most), 0) / 1000).toFixed(1);
  const late = (saved) => Array.from({ length: Math.ceil((Date.now() - began) / 1000) }, (_, s) => seen.filter(([at, ms, one]) => one === saved && at + 2000 < began + (s + 1) * 1000 && at + ms > began + s * 1000 && ms > 2000).length);
  const trimmed = (all) => { while (all.length && !all.at(-1)) all.pop(); return all; };
  const older = got.flatMap((g) => g.older);
  console.log(JSON.stringify({
    what: o.what, people: people.length, ...(visits && Number.isFinite(visits) && people[0].token ? { cameIn: `${visits} a second` } : {}), perSecond: Math.round(seen.length / Math.max(...got.map((g) => g.s))), half: at(0.5), most: at(0.95), bytes: Math.round(seen.reduce((n, one) => n + one[5], 0) / seen.length), answers: codes, told, missing, twice, heard, ...(silent && { silent: +(silent / 1000).toFixed(1) }),
    older: older.length, ...(older.length && { look: older.slice(0, 5).map(([at, was, before]) => ({ second: (at - began) / 1000, was, before })) }), ...(releases.length && { releases, generations }),
    ...(o.pace && { happened: happened.map(({ said, at }) => ({ said, second: Math.round((at - began) / 1000) })), waiting: { pages: trimmed(late(false)), changes: trimmed(late(true)) } }), longest: { pages: longest(false), changes: longest(true) }, ...(o.patience && { tooLong: took.filter((ms) => ms > o.patience * 1000).length }),
  }));
  process.exit(missing || twice || older.length ? 1 : 0);
}
