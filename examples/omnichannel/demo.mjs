#!/usr/bin/env node
// The omnichannel story, end to end, against a running host (`mise run serve`).
// Every step checks what it claims; the script exits non-zero if one does not hold.
import assert from "node:assert/strict";
import { DEFAULT_URL, api, appd, open, told } from "../host.mjs";

const here = "examples/omnichannel", app = `commerce-${Date.now().toString(36)}`;
const say = (title) => console.log(`\n\x1b[1m${title}\x1b[0m`);
const show = (label, value) => console.log(`  ${label}: ${typeof value === "string" ? value : JSON.stringify(value)}`);
/** What somebody asks of the application: `subject`, a session, where it matters who. */
const request = (method, path, body, subject) => api(method, `/${app}${path}`, body, DEFAULT_URL, subject ? { "x-subject": subject } : {});
const send = async (method, path, body, expected = [200, 201]) => {
  const r = await request(method, path, body);
  assert.ok(expected.includes(r.status), `${method} ${path} -> ${r.status} ${JSON.stringify(r.body)}`);
  return r;
};
const methods = async (cart) => (await send("GET", `/ecommerce/checkout/${cart}/options`)).body.fulfillment.map((m) => m.method);

say("1. An online store, composed from nine components");
let components = open(`${here}/compositions/ecommerce.yaml`, app);
show("components", `${Object.keys(components).length}, all ${[...new Set(Object.values(components))].join("/")}`);
await send("PUT", "/ecommerce/inventory/online/tee", { onHand: 20 });
await send("POST", "/ecommerce/carts/ada/items", { sku: "tee", quantity: 2 });
show("ways to receive an order", await methods("ada"));
const shipped = (await send("POST", "/ecommerce/checkout/ada", { reference: "web-1", fulfillment: "shipping", payment: { method: "card" }, customer: { email: "ada@example.com" } })).body;
show("order web-1", `${shipped.status}, total ${shipped.totals.total}`);

say("2. Two physical stores join the same application");
components = open(`${here}/compositions/omnichannel.yaml`, app);
show("components", Object.keys(components).length);
for (const store of ["store-001", "store-002"]) {
  await send("POST", `/${store}/inventory/tee/receive`, { quantity: 6 });
  await send("POST", `/${store}/registers/front/open`);
  const sale = await send("POST", `/${store}/registers/front/sales`, { lines: [{ sku: "tee", quantity: 1 }], tender: { type: "cash", tendered: 3000 }, cashier: "Robin" });
  show(`${store} sale`, `served by ${sale.headers["x-served-by"]}, change ${sale.body.change}, order visible online: ${(await send("GET", `/ecommerce/orders/${sale.body.order.id}`)).body.channel}`);
}

say("3. Buy online, pick up in store: nobody built it into checkout");
await send("POST", "/ecommerce/carts/bo/items", { sku: "tee", quantity: 2 });
show("ways to receive an order", await methods("bo"));
await send("POST", "/ecommerce/checkout/bo", { reference: "web-2", fulfillment: "pickup-store-001", payment: { method: "card" }, customer: { email: "bo@example.com" } });
show("store-001 stock", (await send("GET", "/store-001/inventory/tee")).body);
await send("POST", "/store-001/fulfillment/web-2/ready");
show("order web-2", (await send("POST", "/store-001/pickup/confirm", { orderId: "web-2" })).body.status);

say("4. A component nobody had heard of is built and installed while the application runs");
for (const { artifact, bytes } of told(["publish", `${here}/extensions/loyalty`]).published) show("published", `${artifact}, ${bytes} bytes of WebAssembly`);
appd(["install", app, "ecommerce", "loyalty@1.0.0"]);
const quote = (await send("POST", "/ecommerce/quotes", { lines: [{ sku: "mug", quantity: 5 }] })).body;
show("quote for 5 mugs", `${quote.subtotal} - ${quote.discount} (${quote.discounts[0].label}) = ${quote.total}`);

say("5. Payments is replaced; nothing else is touched and no payment is lost");
appd(["replace", app, "ecommerce", "payments", "2.0.0"]);
const payment = (await send("GET", `/ecommerce/payments/${shipped.payment.id}`)).body;
show("payment for web-1", `taken by ${payment.processor}, now served by ${payment.servedBy}`);
assert.equal((await request("POST", `/ecommerce/payments/${shipped.payment.id}/void`)).status, 404);
show("refund 500 of it (new in 2.0.0)", (await send("POST", `/ecommerce/payments/${shipped.payment.id}/refund`, { amount: 500 })).body.status);

say("6. Store pickup is withdrawn while an order is waiting");
await send("POST", "/ecommerce/carts/cy/items", { sku: "tee", quantity: 1 });
await send("POST", "/ecommerce/checkout/cy", { reference: "web-3", fulfillment: "pickup-store-001", payment: { method: "card" }, customer: { email: "cy@example.com" } });
({ components } = told(["remove", app, "store-001", "store-pickup", "--json"]));
show("store-pickup", components["store-001/store-pickup"]);
show("ways to receive an order", await methods("cy"));
await send("POST", "/store-001/fulfillment/web-3/ready");
show("order web-3", (await send("POST", "/store-001/pickup/confirm", { orderId: "web-3" })).body.status);
assert.equal(told(["structure", app]).structure.components["store-001/store-pickup"], undefined);
show("store-pickup", "gone, once the last order was collected");

say("7. A bigger promotion goes to a tenth of the shoppers first, then to everyone");
appd(["install", app, "ecommerce", "promotion@1.0.0", "--as", "sale", "--config", '{"label":"Sale","percentOff":10}']);
({ components } = told(["variant", app, "ecommerce", "sale", "next", "promotion@1.0.0", "--percent", 10, "--config", '{"label":"Sale, bigger","percentOff":25}', "--json"]));
show("running side by side", Object.keys(components).filter((c) => c.includes("sale")));
const tees = { lines: [{ sku: "tee", quantity: 4 }] };
const quoteFor = async (shopper) => (await request("POST", "/ecommerce/quotes", tees, shopper)).body;
const shoppers = Array.from({ length: 200 }, (_, i) => `shopper-${i}`);
const sides = shoppers.map((s) => told(["assignment", app, "--subject", s]).components["ecommerce/sale"].arm);
const chosen = shoppers.filter((_, i) => sides[i] === "ecommerce/sale~next");
show("of 200 shoppers, on the bigger one", chosen.length);
const [inside, outside] = [chosen[0], shoppers.find((s) => !chosen.includes(s))];
show(`${inside} pays`, `${(await quoteFor(inside)).total}, and again ${(await quoteFor(inside)).total}`);
show(`${outside} pays`, (await quoteFor(outside)).total);
assert.ok(chosen.length > 5 && chosen.length < 40);
assert.equal((await quoteFor(inside)).discounts.find((d) => d.by.includes("sale")).by, "ecommerce/sale~next");
assert.equal((await quoteFor(outside)).discounts.find((d) => d.by.includes("sale")).by, "ecommerce/sale");
({ components } = told(["promote", app, "ecommerce", "sale", "next", "--json"]));
show("after promoting it", `${Object.keys(components).filter((c) => c.includes("sale"))}; ${outside} pays ${(await quoteFor(outside)).total}`);
assert.equal((await quoteFor(outside)).total, (await quoteFor(inside)).total);
appd(["remove", app, "ecommerce", "sale"]);

say("8. What the application is now");
const after = told(["structure", app]);
show("summary", after.summary);
show("structural fingerprint", after.fingerprint);
const status = told(["status", app]);
assert.deepEqual(status.violations, []);
show("invariant violations", status.violations.length);
console.log("\nEvery step held.");
