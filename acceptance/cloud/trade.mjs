#!/usr/bin/env node
// A store trading while something happens to what it runs on, and its books afterwards.
//
//   node acceptance/cloud/trade.mjs <app> [--compose <file>] [--seconds 30] [--pos 6] [--pace <ms>] [--store <edge host>] [--during "<what happens>; until <it>; ..."]
//
// <app> is a store composed from examples/omnichannel/compositions/retail.yaml, here with --compose
// (what `appd composition` writes of it), or by somebody before. At the POS terminals of store-001 shirts are sold for cash, and two shoppers buy mugs online. Each does as the shop's
// page and the app do: a change has a key, and is asked for again under it until it is answered.
// With --store the POS terminals talk to the store's own machine (a node of that edge host, enrolled
// here), as a store's devices do, and it to the origin: they sell on while the origin is away.
// A POS begins a sale once a second there, and twice a second at the origin (--pace), which is still
// many times what anybody at a POS does: whatever is lost is lost in the middle of several.
//
// What happens is said in the words of meanwhile.mjs, and one more: `until` waits for what people have been told for five
// seconds without a second in which nobody was: `trading`, anything; `east` or `west`, all of it from there.
//
// At the end every book is compared with what was confirmed to somebody (a sale is a number, a
// shirt off the shelf, cash, an order, a count at the register), and the books with each other:
//   confirmed   what somebody was told had been done
//   missing     how much of that the books do not have
//   agree       whether the books say the same: no sale is half done
//   twice       order numbers that two confirmed orders have
//   refused     answers that were errors
//   look        the keys of what went wrong, to look for in the traces of a cloud that keeps them (README.md)
//   claims      what a store's machine did alone and the origin could not do after it
//   silence     the longest time, in seconds, in which nobody was answered; atThePos: no POS
//   alone       sales the store's machine made while it could not reach the origin
//   caughtUp    how long after closing, in seconds, the origin had all of those; null: not yet
//   what is printed is kept in .data/trades/<app>.json too, until that store trades again
//   regions     where the answers came from, in order: ["east", "west"] means that once the
//               second had answered, the first never did again
import { randomUUID } from "node:crypto";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { DEFAULT_URL, ROOT, api, patiently } from "../host.mjs";
import { meanwhile, nap } from "./meanwhile.mjs";

const flags = { seconds: "30", pos: "6", during: "" }, args = [];
for (let i = 2; i < process.argv.length; i++) process.argv[i].startsWith("--") ? (flags[process.argv[i].slice(2)] = process.argv[++i]) : args.push(process.argv[i]);
const [app] = args, TERMINALS = Number(flags.pos), PACE = Number(flags.pace ?? (flags.store ? 1000 : 500)), base = `${DEFAULT_URL}/${app}`, node = `${app}-store`;
const pos = flags.store ? `${flags.store.replace(/\/$/, "")}/@${node}/${app}` : base;
if (!app) { console.error("trade <app> [--seconds n] [--pos n] [--pace ms] [--store url] [--during \"...\"]"); process.exit(2); }
const as = (key) => ({ authorization: `Bearer ${key}`, "content-type": "application/json" });
const MAYA = as("key-maya-70c3e9d2"), SHOPPERS = [["acct_7f3a9c2e41b8d605", as("key-ada-5d0c81f3")], ["acct_c41d0e97a2365bf8", as("key-bob-92ae4b17")]];

const refused = {}, look = [], answers = []; // answers: [when, region, how long it took]
let asked = 0, again = 0;
async function ask(method, path, body, headers, at = base) {
  const key = method === "GET" ? {} : { "idempotency-key": randomUUID() }, from = Date.now();
  for (let wait = 300; ; wait = Math.min(wait * 1.6, 2500)) {
    asked++;
    try {
      const r = await fetch(at + path, { method, headers: { ...headers, ...key }, body: body === undefined ? undefined : JSON.stringify(body), signal: AbortSignal.timeout(9000) });
      const text = await r.text();
      if (!r.headers.get("retry-after")) {
        let said; try { said = JSON.parse(text); } catch { said = text; }
        answers.push([Date.now(), r.headers.get("x-appd-region") ?? "", Date.now() - from, at === pos && path.endsWith("/sales")]);
        if (r.status >= 400) { const what = `${method} ${path.replace(/acct_\w+/, ":account")} ${r.status} ${said?.error?.message ?? text}`.slice(0, 200); refused[what] = (refused[what] ?? 0) + 1; look.push(key["idempotency-key"]); }
        return { status: r.status, body: said, key: key["idempotency-key"], alone: r.headers.has("x-appd-offline") };
      }
    } catch { /* nobody is there: ask again */ }
    again++;
    await nap(wait);
  }
}
async function books() {
  const registers = await Promise.all(Array.from({ length: TERMINALS }, (_, i) => ask("GET", `/store-001/registers/pos-${i}`, undefined, MAYA)));
  const [shelf, online, ...lists] = await Promise.all([ask("GET", "/store-001/inventory/tee", undefined, MAYA), ask("GET", "/ecommerce/inventory/online/mug", undefined, MAYA), ...SHOPPERS.map(([, who]) => ask("GET", "/ecommerce/orders", undefined, who))]);
  const sum = (of) => registers.reduce((n, r) => n + (r.body[of] ?? 0), 0);
  return { sales: sum("sales"), takings: sum("takings"), shirts: -shelf.body.onHand, orders: lists.reduce((n, l) => n + (l.body.orders?.length ?? 0), 0), mugs: online.body.reserved, ordered: lists.flatMap((l) => l.body.orders ?? []).flatMap((o) => o.lines).reduce((n, l) => n + l.quantity, 0) };
}

async function until(what) {
  for (const began = Date.now(); ; await nap(200)) {
    const late = answers.filter(([at]) => at > Math.max(began, Date.now() - 5000)), seconds = new Set(late.map(([at]) => Math.floor((Date.now() - at) / 1000)));
    if (seconds.size >= 5 && (what === "trading" || late.every(([, region]) => !region || region === what))) return;
    if (Date.now() - began > 180_000) throw new Error(`not ${what} after three minutes`);
  }
}

// ------------------------------------------------------------------ the store's machine

async function control(method, what = "", body) {
  const r = await fetch(`${flags.store.replace(/\/$/, "")}/_edge/nodes/${node}${what}`, { method, headers: { "content-type": "application/json" }, body: body && JSON.stringify(body) });
  return r.json();
}
async function enrol() {
  const scopes = ["store-001", "ecommerce"], { key } = await control("PUT", "", { origin: DEFAULT_URL, app, scopes });
  const r = await api("PUT", `/_admin/apps/${app}/nodes/${node}`, { key, scopes });
  if (r.status !== 200) throw new Error(`the store's machine was not enrolled: ${JSON.stringify(r.body)}`);
  await synced();
}
/** Its machine has the origin's copy of what the store needs: nobody opens a store before that. */
async function synced() {
  for (const until = Date.now() + 120_000; ; await nap(1000)) {
    const { problem, error } = await control("POST", "/sync");
    if (!problem && !error) return;
    if (Date.now() > until) throw new Error(`the store's machine could not catch up with the origin: ${problem ?? error.message ?? error}`);
  }
}
/** Until the origin has everything the store's machine did alone. How long that took, or null:
 *  it still has not, after ten minutes. */
async function caughtUp() {
  for (const from = Date.now(); Date.now() - from < 600_000; await nap(500)) { const { outbox, link, problem } = await control("GET"); if (link === "up" && !problem && !outbox.pending) return Number(((Date.now() - from) / 1000).toFixed(1)); }
  return null;
}

// ------------------------------------------------------------------ the day

if (flags.compose) { const r = await patiently(() => api("PUT", `/_admin/apps/${app}/composition`, JSON.parse(readFileSync(flags.compose, "utf8")))); if (r.status !== 200) throw new Error(JSON.stringify(r.body)); }
await ask("POST", "/store-001/inventory/tee/receive", { quantity: 100000 }, MAYA);
await ask("PUT", "/ecommerce/inventory/online/mug", { onHand: 100000 }, MAYA);
if (flags.store) await enrol();
for (let i = 0; i < TERMINALS; i++) await ask("POST", `/store-001/registers/pos-${i}/open`, undefined, MAYA, pos);
if (flags.store) {
  // What the POS terminals look at is what their machine keeps a copy of.
  for (const path of ["/store-001/account", "/store-001/inventory/tee", ...Array.from({ length: TERMINALS }, (_, i) => `/store-001/registers/pos-${i}`)]) await ask("GET", path, undefined, MAYA, pos);
  await synced();
}
const before = await books(), sold = [], placed = [];
answers.length = 0;
const opened = Date.now();
let closing = false, closed;
const trading = Promise.all([
  ...Array.from({ length: TERMINALS }, async (_, i) => {
    while (!closing) {
      const began = Date.now(), r = await ask("POST", `/store-001/registers/pos-${i}/sales`, { lines: [{ sku: "tee", quantity: 1 }], tender: { type: "cash", tendered: 5000 }, cashier: "Maya" }, MAYA, pos);
      if (r.status === 201) sold.push({ ...r.body.order, key: r.key, alone: r.alone });
      await nap(Math.max(40, began + PACE - Date.now()));
    }
  }),
  ...SHOPPERS.map(async ([account, who]) => {
    while (!closing) {
      await ask("POST", `/ecommerce/carts/${account}/items`, { sku: "mug", quantity: 1 }, who);
      const r = await ask("POST", `/ecommerce/checkout/${account}`, { fulfillment: "shipping", payment: { method: "card", token: "tok_visa" }, customer: { name: "A Shopper" } }, who);
      if (r.status === 201) placed.push({ ...r.body, key: r.key });
      await nap(40);
    }
  }),
]);
await nap(3000);
const happened = await meanwhile(flags.during, { until });
// Some time to trade after the last of it, and at least as long as was asked for.
await nap(Math.max(5000, opened + Number(flags.seconds) * 1000 - Date.now()));
closing = true; await trading; closed = Date.now();
const caught = flags.store ? await caughtUp() : undefined;
// A request that was left half done when a region was lost is finished within seconds.
let after = await books();
const book = () => { const price = sold[0]?.totals.total ?? 1, n = { sales: after.sales - before.sales, shirts: after.shirts - before.shirts, takings: (after.takings - before.takings) / price, orders: after.orders - before.orders, ordered: after.ordered - before.ordered, mugs: after.mugs - before.mugs }; return { ...n, agree: n.sales === n.shirts && n.sales === n.takings && n.ordered === n.mugs }; };
for (let tries = 0; !book().agree && tries < 15; tries++) { await nap(2000); after = await books(); }

const all = [...sold, ...placed], numbers = all.map((o) => o.id), n = book(), during = answers.filter(([at]) => at <= closed);
const orders = new Map(); for (const o of all) { if (orders.has(o.id)) look.push(orders.get(o.id), o.key); orders.set(o.id, o.key); }
const quiet = (those) => Number((those.reduce((most, [at], i) => Math.max(most, at - (i ? those[i - 1][0] : opened)), 0) / 1000).toFixed(1));
const { claims } = (await api("GET", `/_admin/apps/${app}/claims`)).body;
const took = during.map(([, , ms]) => ms).sort((a, b) => a - b);
const regions = during.map(([, region]) => region).filter((region, i, all) => region && region !== all[i - 1]);
const record = JSON.stringify({
  confirmed: { sales: sold.length, orders: placed.length }, missing: { sales: sold.length - n.sales, orders: placed.length - n.orders }, agree: n.agree, books: n, twice: numbers.length - new Set(numbers).size,
  refused, look: look.slice(0, 10), claims: claims.length, silence: quiet(during), atThePos: quiet(during.filter(([, , , sale]) => sale)), alone: sold.filter((o) => o.alone).length, caughtUp: caught, median: took[took.length >> 1], asked, again, regions, happened: happened.map(({ said, took, answered }) => ({ said, took, answered })),
}, null, 2);
mkdirSync(join(ROOT, ".data", "trades"), { recursive: true });
writeFileSync(join(ROOT, ".data", "trades", `${app}.json`), record);
console.log(record);
process.exit(0);
