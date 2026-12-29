#!/usr/bin/env node
// People shopping at Hartwell. Each begins to fill a bag, looks at how they could have it, and
// orders or leaves. Nothing fails for anybody. Most will pay $5 to have it sent, few $25; and
// whoever is in a hurry does not wait a week, also not for nothing.
//
//   node examples/mission/shoppers.mjs [application] [--people 150] [--hurry 10] [--at-once 4] [--until-the-door]
//
//   --hurry           so many of a hundred want it this week
//   --until-the-door  what was ordered is sent, or put together at the store, and handed over; a
//                     little of it comes back
//
// Says how many ordered, for each way of sending it they were offered.
import { randomUUID } from "node:crypto";
import { parseArgs } from "node:util";
import { DEFAULT_URL } from "../host.mjs";

const { values: flags, positionals: [app = "hartwell"] } = parseArgs({ allowPositionals: true, options: { people: { type: "string", default: "150" }, hurry: { type: "string", default: "10" }, "at-once": { type: "string", default: "4" }, "until-the-door": { type: "boolean" } } });
const asked = {}, orders = [];
async function ask(method, path, token, body, scope = "ecommerce") {
  const headers = { accept: "application/json", "content-type": "application/json", ...(token ? { authorization: `Bearer ${token}` } : {}), ...(method === "GET" ? {} : { "idempotency-key": randomUUID() }) };
  for (let tries = 0; ; tries++) {
    // (Whoever answers may be gone in the middle of it. Under the same key it is asked again.)
    const r = await fetch(`${DEFAULT_URL}/${app}/${scope}${path}`, { method, headers, body: body && JSON.stringify(body) }).then(async (r) => ({ ok: r.ok, status: r.status, later: r.headers.get("retry-after"), said: await r.text() })).catch(() => null);
    if (r && !r.later) { if (!r.ok) throw new Error(`${method} ${path} -> ${r.status} ${r.said}`); return JSON.parse(r.said); }
    if (tries > 100) throw new Error(`${method} ${path}: nobody answers${r ? `, last ${r.status} ${r.said}` : ""}`);
    await new Promise((on) => setTimeout(on, 500));
  }
}
/** Of a hundred people in a row, is this one of the first `n`? Spread out, and the same each time. */
const oneOf = (n, i, by) => (i * by) % 100 < n;

async function shopper(i) {
  const { session: { token } } = await ask("GET", "/shop"), me = (await ask("GET", "/shop", token)).who, bag = `/carts/${me}`;
  await ask("POST", `${bag}/items`, token, { sku: "mug", quantity: 1 });
  const { fulfillment } = await ask("GET", `/checkout/${me}/options`, token), sent = fulfillment.find((o) => o.method === "shipping"), pickup = fulfillment.find((o) => o.kind === "pickup");
  const one = (asked[[`$${sent.cost / 100}`, sent.days && `${sent.days} days`].filter(Boolean).join(", ")] ??= { people: 0, ordered: 0 });
  one.people++;
  const buys = oneOf(68, i, 37), near = pickup && oneOf(pickup.note ? 24 : 14, i, 61), hurries = oneOf(Number(flags.hurry), i, 23);
  // Of those who would buy one in five pays anything to have it sent; the others up to $10.
  const by = !buys ? null : near ? pickup : sent.cost > 1000 && !oneOf(20, i, 7) ? null : sent.days >= 5 && hurries ? null : sent;
  if (!by) return;
  const order = await ask("POST", `/checkout/${me}`, token, { fulfillment: by.method, customer: { name: "A shopper" }, payment: { method: "card", token: "tok_visa_4242" } });
  one.ordered++;
  orders.push({ id: order.id, by, i });
}
/** From the order to the door: a few are still on their way, and a few come back. */
async function toTheDoor({ id, by, i }, token) {
  if (oneOf(3, i, 29)) return;
  if (by.kind === "pickup") await ask("POST", `/fulfillment/${id}/ready`, token, {}, "store-001"); else await ask("POST", `/shipments/${id}/ship`, null, {});
  if (oneOf(4, i, 31)) return;
  if (by.kind === "pickup") await ask("POST", "/pickup/confirm", token, { orderId: id }, "store-001"); else await ask("POST", `/shipments/${id}/deliver`, null, {});
  if (oneOf(7, i, 41)) await ask("POST", "/returns", token, { orderId: id, sku: "mug", quantity: 1 }, "store-001");
}
const each = async (all, what) => { let next = 0; await Promise.all(Array.from({ length: Number(flags["at-once"]) }, async () => { while (next < all.length) await what(all[next++]); })); };

// Enough of them on the shelves: that somebody leaves is to be about how they can have it.
await ask("PUT", "/inventory/online/mug", null, { onHand: 5000 });
const { token: staff } = await ask("POST", "/sessions", null, { login: "1001", password: "2468" }, "store-001");
await ask("POST", "/inventory/mug/receive", staff, { quantity: 500 }, "store-001");
await each(Array.from({ length: Number(flags.people) }, (_, i) => i), shopper);
if (flags["until-the-door"]) await each(orders, (order) => toTheDoor(order, staff));
console.log(JSON.stringify(asked, null, 2));
