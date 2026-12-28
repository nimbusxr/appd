#!/usr/bin/env node
// A shift at Distribution's center in Columbus: trucks come in, pallets go away, and what people
// ordered leaves on time. Now and then a shelf has one fewer than the books say.
//
//   node examples/mission/shift.mjs [application] [--trucks 8]
import { parseArgs } from "node:util";
import { DEFAULT_URL, api } from "../host.mjs";
import { KEYS, work } from "../distribution/people.mjs";

const { values: flags, positionals: [app = "distribution"] } = parseArgs({ allowPositionals: true, options: { trucks: { type: "string", default: "8" } } });
const as = (key) => (method, path, body) => api(method, `/${app}/columbus${path}`, body, DEFAULT_URL, key ? { authorization: `Bearer ${key}` } : {});
const does = (key) => async (...asked) => { const r = await as(key)(...asked); if (r.status >= 300) throw new Error(`${asked[0]} ${asked[1]} -> ${r.status} ${JSON.stringify(r.body)}`); return r.body; };
const { token } = await does()("POST", "/sessions", { login: "1618", password: "1618" });
const planning = does(KEYS.planning), ines = does(token), run = Date.now().toString(36).toUpperCase();
let done = 0;
const everything = async () => { for (let one; (one = await work(as(token))).kind; done++) if (one.status >= 300) throw new Error(`${one.kind}: ${one.said}`); };

for (let truck = 0; truck < Number(flags.trucks); truck++) {
  const sku = ["coffee", "mug"][truck % 2], pallet = `P-${run}-${truck}`;
  await planning("POST", "/deliveries", { id: `T-${run}-${truck}`, from: "Alder Trading", pallets: [{ pallet, sku, batch: `B-${run}-${truck}`, quantity: 24, ...(sku === "coffee" ? { best: "2027-09-30" } : {}) }] });
  await ines("POST", "/pallets/received", { code: pallet });
  await everything();
  if (!truck) continue;
  for (const [i, lines] of [[["coffee", 4], ["mug", 5]], [["mug", 3], ["coffee", 4]], [["coffee", 3], ["mug", 3]]].entries()) await planning("POST", "/shipments", { id: `S-${run}-${truck}-${i}`, to: "Harbor Road", due: Date.now() + (180 + 10 * i) * 60_000, lines: lines.map(([sku, quantity]) => ({ sku, quantity })) });
  await everything();
  await ines("POST", "/doors/D-1/depart", {});
}
console.log(`${done} pieces of work done in Columbus, by one person.`);
