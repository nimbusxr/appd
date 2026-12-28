#!/usr/bin/env node
// Distribution, on a running host (`mise run serve`): composes the application and works a
// morning at the Reno center, so there is something to see. Then it says where everything is.
//
//   node examples/distribution/day.mjs [application name]
import assert from "node:assert/strict";
import { DEFAULT_URL, api, open } from "../host.mjs";
import { KEYS, everything, work } from "./people.mjs";

const name = process.argv[2] ?? "distribution";
open("examples/distribution/compositions/distribution.yaml", name);

const as = (person) => (method, path, body) => api(method, `/${name}/reno${path}`, body, DEFAULT_URL, { authorization: `Bearer ${KEYS[person]}` });
const does = (person) => async (method, path, body) => {
  const r = await as(person)(method, path, body);
  assert.ok(r.status < 300, `${method} ${path} -> ${r.status} ${JSON.stringify(r.body)}`);
  return r.body;
};
const [planning, rosa, devon, marta] = ["planning", "rosa", "devon", "marta"].map(does), minutes = (n) => Date.now() + n * 60_000;
const ship = (id, to, due, lines) => planning("POST", "/shipments", { id, to, due: minutes(due), lines: Object.entries(lines).map(([sku, quantity]) => ({ sku, quantity })) });

// A truck came in. Rosa, who may use the lift, puts five pallets away and fills the shelves.
await planning("POST", "/deliveries", { id: "T-100", from: "Alder Trading", pallets: [
  { pallet: "P-501", sku: "coffee", batch: "K-11", best: "2027-06-30", quantity: 40 }, { pallet: "P-502", sku: "coffee", batch: "K-12", best: "2027-09-30", quantity: 40 },
  { pallet: "P-503", sku: "mug", batch: "M-07", quantity: 40 }, { pallet: "P-504", sku: "towels", batch: "W-20", quantity: 30 }, { pallet: "P-505", sku: "towels", batch: "W-21", quantity: 30 }] });
for (const code of ["P-501", "P-502", "P-503", "P-504", "P-505"]) await rosa("POST", "/pallets/received", { code });
await everything(as("rosa"));
// Another is to come.
await planning("POST", "/deliveries", { id: "T-101", from: "Fennel & Sons", due: minutes(90), pallets: [{ pallet: "P-506", sku: "coffee", batch: "K-13", best: "2027-12-31", quantity: 40 }, { pallet: "P-507", sku: "mug", batch: "M-08", quantity: 40 }] });

// Two shipments have left: one went out with a pallet of towels whose batch is put on hold after that.
await ship("S-1038", "Mission Street", 60, { towels: 30, coffee: 4 });
await everything(as("rosa"));
await devon("POST", "/doors/D-1/depart", {});
await ship("S-1039", "Online orders", 45, { coffee: 2, mug: 3 });
await everything(as("devon"));
await devon("POST", "/doors/D-2/depart", {});
await marta("POST", "/holds", { sku: "towels", batch: "W-21", why: "Dye comes off in the wash" });
await everything(as("rosa"));

// And this is where things stand: one that should have left, one on a truck, one that waits for
// a pallet, and a shelf on which somebody found fewer than there should be.
await ship("S-1040", "Online orders", 25, { mug: 4 });
await everything(as("devon"));
await ship("S-1041", "Mission Street", 150, { mug: 8 });
await work(as("devon"), { quantity: 5 });
await ship("S-1042", "Mission Street", 200, { coffee: 45 });
await ship("S-1037", "Online orders", -20, { coffee: 6 });
// Somebody counted that shelf, and it is not what the books say either.
const { open: jobs } = await rosa("GET", "/work"), count = jobs.find((job) => job.kind === "count");
if (count) await rosa("POST", `/work/${count.id}/done`, { quantity: 2 });

console.log(`Distribution is open.

  The office    ${DEFAULT_URL}/${name}/reno/office      badge 5772, PIN 5772 (Marta, a supervisor), or 6180, PIN 6180 (Sam, assurance)
  A handheld    ${DEFAULT_URL}/${name}/reno/handheld    badge 3141, PIN 3141 (Rosa), or 2718, PIN 2718 (Devon, who may not use the lift)
  Columbus      ${DEFAULT_URL}/${name}/columbus/office  badge 1618, PIN 1618 (Ines)

A new kind of work, while it runs: from now on every carton is opened and counted before it goes.
  framework/cli/appd publish examples/distribution/extensions/sampling
  framework/cli/appd install ${name} reno sampling@1.0.0 --config '{"share":100}'`);
