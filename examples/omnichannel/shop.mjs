#!/usr/bin/env node
// Hartwell, the retail store, on a running host (`mise run serve`): composes the application,
// puts stock on the shelves and opens the POS. Then it says where everything is.
//
//   node examples/omnichannel/shop.mjs [application name]
import assert from "node:assert/strict";
import { DEFAULT_URL, api, appd, open } from "../host.mjs";

const name = process.argv[2] ?? "hartwell";
// The key to the payment provider. The composition names it; its value is kept by the origin.
appd(["secret", "payments/provider-key", "sk_test_hartwell"]);
const components = open("examples/omnichannel/compositions/retail.yaml", name);

const send = async (method, path, body, token) => {
  const r = await api(method, `/${name}${path}`, body, DEFAULT_URL, token ? { authorization: `Bearer ${token}` } : {});
  assert.ok(r.status < 300, `${method} ${path} -> ${r.status} ${JSON.stringify(r.body)}`);
  return r.body;
};

// The warehouse that ships online orders. A few things are nearly gone, and one is.
const few = { watch: 3, camera: 0, towels: 2 };
const { products } = await send("GET", "/ecommerce/products");
for (const p of products) await send("PUT", `/ecommerce/inventory/online/${p.sku}`, { onHand: few[p.sku] ?? 40 });

// The store. Its scope is closed: stock is received and the POS opened by someone on shift.
// The composition has only what is kept of a password; these two are what the demonstration says.
const staff = { login: "1001", password: "2468" }, customer = { login: "ada@example.com", password: "lovelace-1843" };
const { token } = await send("POST", "/store-001/sessions", { login: staff.login, password: staff.password });
for (const p of products) await send("POST", `/store-001/inventory/${p.sku}/receive`, { quantity: p.sku === "camera" ? 4 : 8 }, token);
await send("POST", "/store-001/registers/pos-1/open", undefined, token);
await send("DELETE", "/store-001/sessions/current", { session: token }, token);

console.log(`${name}: ${Object.keys(components).length} components active, ${products.length} products stocked

  The shop            ${DEFAULT_URL}/${name}/ecommerce/shop
    sign in as        ${customer.login} / ${customer.password}
  Store handheld      ${DEFAULT_URL}/${name}/store-001/handheld
  Store register      ${DEFAULT_URL}/${name}/store-001/register
    badge and PIN     ${staff.login} / ${staff.password}
`);
