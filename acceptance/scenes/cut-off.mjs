#!/usr/bin/env node
// The scene features/examples/omnichannel/offline/presence.feature starts from, for an application of its own:
// a shopper (Ada) bought some mugs online, and is in the store with her phone. A member of
// staff (Maya) has one of the store's handhelds. Both devices were in reach of the origin a
// moment ago, and now neither is: nor can they reach each other.
//
//   node acceptance/scenes/cut-off.mjs <app> [--quantity 2] [--handhelds 1] [--connected] [--whole] [--promo]
//
// The shopper's phone is the node {app}-phone, the handhelds {app}-hand, {app}-hand-2, ...
// `--connected` leaves them in reach. `--promo` adds a scope that has nothing to do with the
// shop or the store, whose own accounts hold someone under Ada's id (key-promo-1c7e40aa), also
// signed in on that phone. Prints the order's number, and the two devices' keys.
//
// The application is the retail store, without the teams whose components this has nothing to
// do with, which is less to compose. `--whole` composes all of it, for a scenario that opens pages.
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { parseArgs } from "node:util";
import { DEFAULT_URL, ROOT, api } from "../host.mjs";

const { values: flags, positionals: [app] } = parseArgs({ allowPositionals: true, options: { quantity: { type: "string", default: "2" }, handhelds: { type: "string", default: "1" }, connected: { type: "boolean", default: false }, whole: { type: "boolean", default: false }, promo: { type: "boolean", default: false } } });
const EDGE = "http://127.0.0.1:8790";
const ADA = { id: "acct_7f3a9c2e41b8d605", key: "key-ada-5d0c81f3", name: "Ada Lovelace" }, MAYA = { key: "key-maya-70c3e9d2" };
const send = async (method, path, body, who, url = DEFAULT_URL) => {
  const r = await api(method, path, body, url, who ? { authorization: `Bearer ${who.key}` } : {});
  assert.ok(r.status < 300, `${method} ${path} -> ${r.status} ${JSON.stringify(r.body)}`);
  return r.body;
};

const store = JSON.parse(readFileSync(join(ROOT, "acceptance/compositions/retail.json"), "utf8"));
const aside = { ecommerce: ["look", "drawing", "accounts-ui", "catalog-ui", "deals-ui", "inventory-ui", "cart-ui", "payments-ui", "checkout-ui", "shipping"], "store-001": ["staff-sign-in-handheld", "staff-sign-in-register", "pos", "pos-ui", "cart", "cash-payments", "payment-terminals", "receipts"] };
if (!flags.whole) for (const [scope, names] of Object.entries(aside)) for (const name of names) {
  assert.ok(store.scopes[scope].components[name], `the store has no ${name} any more`);
  delete store.scopes[scope].components[name];
}
const promo = { key: "key-promo-1c7e40aa" };
if (flags.promo) store.scopes.promo = { components: { accounts: { artifact: "accounts@1.0.0", config: { people: [{ id: ADA.id, login: "anyone@example.com", name: ADA.name, keyHash: createHash("sha256").update(promo.key).digest("hex") }] } } } };
await send("PUT", `/_admin/apps/${app}/composition`, store);
await send("POST", `/${app}/store-001/inventory/mug/receive`, { quantity: Number(flags.quantity) + 5 }, MAYA);
await send("POST", `/${app}/ecommerce/carts/${ADA.id}/items`, { sku: "mug", quantity: Number(flags.quantity) }, ADA);
const placed = await send("POST", `/${app}/ecommerce/checkout/${ADA.id}`, { fulfillment: "pickup-store-001", customer: { name: ADA.name }, payment: { method: "card", token: "tok_visa" } }, ADA);
const order = placed.order?.id ?? placed.id;
for (let n = 0; n < Number(flags.quantity); n++) await send("POST", `/${app}/store-001/pick/${order}`, { code: "mug" }, MAYA);
await send("POST", `/${app}/store-001/fulfillment/${order}/ready`, {}, MAYA);
await send("POST", `/${app}/store-001/pickup/confirm`, { code: order }, MAYA);

const phone = `${app}-phone`, hands = Array.from({ length: Number(flags.handhelds) }, (_, n) => `${app}-hand${n ? `-${n + 1}` : ""}`);
const keys = {};
await Promise.all([phone, ...hands].map(async (node) => {
  const mine = node === phone, scopes = ["store-001", "ecommerce"];
  ({ key: keys[node] } = await send("PUT", `/_edge/nodes/${node}`, { origin: DEFAULT_URL, app, ...(mine ? {} : { scopes }) }, null, EDGE));
  // The operator enrols the store's machines. A shopper's phone needs nobody's leave.
  if (!mine) await send("PUT", `/_admin/apps/${app}/nodes/${node}`, { key: keys[node], scopes });
  await send("GET", `/@${node}/${app}/${mine ? "ecommerce" : "store-001"}/account`, undefined, mine ? ADA : MAYA, EDGE);
  if (mine && flags.promo) await send("GET", `/@${node}/${app}/promo/account`, undefined, promo, EDGE);
  await send("POST", `/_edge/nodes/${node}/sync`, {}, null, EDGE);
  if (!flags.connected) await send("POST", `/_edge/nodes/${node}/link`, { up: false }, null, EDGE);
}));
console.log(JSON.stringify({ order, phone: keys[phone], handheld: keys[hands[0]] }, null, 2));
