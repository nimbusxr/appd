#!/usr/bin/env node
// People at work in a distribution center (examples/distribution), for the scenarios of
// features/examples/distribution: each has a badge, and what they do they do as a handheld does it.
//
//   node acceptance/scenes/floor.mjs open <app> [--empty] [--goods coffee,mug] [--building | --servers] [--handhelds rosa,devon]
//        composes the two centers and expects a truck in Reno with three pallets. Unless --empty,
//        Rosa has received them, put them away and filled the shelves: 30 coffee of batch K-11 at
//        A-01 (and 10 left on pallet P-1; P-2 holds 40 of K-12), and 20 mugs. --goods: only these came,
//        for a scenario that is about nothing else: every pallet is a dozen requests
//        --building: a machine stands in the building, and the handhelds ask it first. --servers: it is
//        three edge servers in containers (acceptance/cloud/edge-servers.mjs), which `close` removes. Each person
//        named with --handhelds has one, enrolled and signed in on: the node {app}-{person}
//   node acceptance/scenes/floor.mjs work <app> <person> [--at <code>] [--quantity <n>] [--times <n>] [--handheld]
//        they are given the next piece of work, scan what it says (or --at instead of the last
//        thing), and say it is done; --times: so many, one after the other
//   node acceptance/scenes/floor.mjs ship <app> <id> <what=n,...> [--in <minutes>]
//        planning asks for a shipment to Mission Street, due in four hours unless it says otherwise
//   node acceptance/scenes/floor.mjs hold <app> <person> <what> <batch> [--handheld]
//   node acceptance/scenes/floor.mjs depart <app> <person> <door> [--handheld]
//        they put a batch on hold, or say that the truck at a door can go; both say what came of it
//   node acceptance/scenes/floor.mjs issue <app> <person> take | close [<what was done about it>]
//        the first thing that assurance has open, once there is one
//   node acceptance/scenes/floor.mjs signal <app> <person>... (--off | --on)
//        their handhelds reach nothing, or have a signal again and have sent it everything, in that
//        order. With `building` among them it is the building's way out that is gone: they reach
//        its machine as before, and nobody reaches the origin
//   node acceptance/scenes/floor.mjs power <app> --off
//        of the three edge servers the one in charge loses its power
//   node acceptance/scenes/floor.mjs close <app>
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { parseArgs } from "node:util";
import { DEFAULT_URL, ROOT, api } from "../host.mjs";
import * as servers from "../cloud/edge-servers.mjs";
import { KEYS, everything, work } from "../../examples/distribution/people.mjs";

const { values: flags, positionals: [what, app, ...rest] } = parseArgs({ allowPositionals: true, options: {
  empty: { type: "boolean" }, goods: { type: "string", default: "coffee,mug" }, building: { type: "boolean" }, servers: { type: "boolean" }, handhelds: { type: "string", default: "" }, at: { type: "string" }, quantity: { type: "string" }, times: { type: "string", default: "1" },
  handheld: { type: "boolean" }, off: { type: "boolean" }, on: { type: "boolean" }, in: { type: "string", default: "240" } } });
const EDGE = "http://127.0.0.1:8790";
/** As somebody in Reno: at the origin, or on their handheld. */
const as = (person, method, path, body) =>
  api(method, `${flags.handheld ? `/@${app}-${person}` : ""}/${app}/reno${path}`, body, flags.handheld ? EDGE : DEFAULT_URL, { authorization: `Bearer ${KEYS[person]}` });
const well = async (asked) => { const r = await asked; assert.ok(r.status < 300, `${r.status} ${JSON.stringify(r.body)}`); return r.body; };

const until = async (is, why) => { for (let i = 0; i < 200; i++) { if (await is()) return; await new Promise((on) => setTimeout(on, 100)); } throw new Error(`not in 20 s: ${why}`); };
const node = (name) => `${app}-${name}`;
/** The building's machine is three servers, if there are any for this application. */
const three = async () => what === "open" ? flags.servers : (await servers.standing()).includes(`${app}-reno`);
const sync = async (name) => name === "building" && await three() ? servers.sync(app, "reno") : well(api("POST", `/_edge/nodes/${node(name)}/sync`, {}, EDGE));
const enrol = async (name, first = []) => {
  const { key } = await well(api("PUT", `/_edge/nodes/${node(name)}`, { origin: DEFAULT_URL, app, scopes: ["reno"], first }, EDGE));
  await well(api("PUT", `/_admin/apps/${app}/nodes/${node(name)}`, { key, scopes: ["reno"] }));
};

if (what === "open") {
  await well(api("PUT", `/_admin/apps/${app}/composition`, JSON.parse(readFileSync(join(ROOT, "acceptance/compositions/distribution.json"), "utf8"))));
  const pallets = [
    { pallet: "P-1", sku: "coffee", batch: "K-11", best: "2098-03-31", quantity: 40 }, { pallet: "P-2", sku: "coffee", batch: "K-12", best: "2098-09-30", quantity: 40 },
    { pallet: "P-3", sku: "mug", batch: "M-1", quantity: 20 }].filter(({ sku }) => flags.goods.split(",").includes(sku));
  const fill = async () => {
    await well(as("planning", "POST", "/deliveries", { id: "T-1", from: "Alder Trading", pallets }));
    if (flags.empty) return;
    for (const { pallet } of pallets) await well(as("rosa", "POST", "/pallets/received", { code: pallet }));
    await everything((...asked) => as("rosa", ...asked));
  };
  // (The servers take as long to start as Rosa takes for that.)
  const [, first] = await Promise.all([fill(), flags.servers ? servers.up(app, "reno") : flags.building ? [`${EDGE}/_mesh/${node("building")}`] : []]);
  const people = flags.handhelds.split(",").filter(Boolean);
  if (flags.building) await enrol("building");
  flags.handheld = true;
  await Promise.all(people.map(async (person) => {
    await enrol(person, first);
    await well(as(person, "GET", "/account"));
    await sync(person);
  }));
  // A handheld asks the building's machine from the moment the origin has told both of each other.
  if (first.length) { await sync("building"); await Promise.all(people.map(sync)); }
  if (first.length) for (const person of people) {
    await until(async () => (await well(api("GET", `/_edge/nodes/${node(person)}`, undefined, EDGE))).first.some((one) => one.asked), `${person}'s handheld asks the building's machine`);
    await well(as(person, "GET", "/work/mine"));
  }
  console.log(JSON.stringify({ open: app }));
} else if (what === "work") {
  const did = [];
  for (let n = 0; n < Number(flags.times); n++) did.push(await work((...asked) => as(rest[0], ...asked), { at: flags.at, quantity: flags.quantity === undefined ? undefined : Number(flags.quantity) }));
  console.log(JSON.stringify(did.length === 1 ? did[0] : { did: did.map((d) => d.kind).join(", "), last: did.at(-1) }, null, 2));
} else if (what === "ship") {
  const [id, goods] = rest;
  console.log(JSON.stringify(await well(as("planning", "POST", "/shipments", { id, to: "Mission Street", due: Date.now() + Number(flags.in) * 60_000, lines: goods.split(",").map((one) => one.split("=")).map(([sku, n]) => ({ sku, quantity: Number(n) })) })), null, 2));
} else if (what === "hold" || what === "depart") {
  const [person, thing, batch] = rest;
  const { status, body } = await as(person, "POST", what === "hold" ? "/holds" : `/doors/${thing}/depart`, what === "hold" ? { sku: thing, batch, why: "Broken in the box" } : {});
  console.log(JSON.stringify(status < 300 ? { status, ...body } : { status, said: body.error?.message }, null, 2));
} else if (what === "issue") {
  const [person, does, ...words] = rest;
  let first;
  await until(async () => ([first] = (await well(as(person, "GET", "/issues"))).issues).length, "anything is open");
  const { status, body } = await as(person, "POST", `/issues/${first.id}/${does}`, words.length ? { did: words.join(" ") } : {});
  console.log(JSON.stringify(status < 300 ? { status, ...body } : { status, said: body.error?.message }, null, 2));
} else if (what === "signal") {
  // (The building first: they catch up through it.)
  if (flags.off && rest.includes("building")) { await sync("building"); await Promise.all(rest.filter((name) => name !== "building").map(sync)); }
  for (const name of rest) {
    // What there is to do now is with them before they walk out of reach.
    if (flags.off && !rest.includes("building")) await sync(name);
    if (name === "building" && await three()) { await servers.line(app, "reno", !!flags.on); continue; }
    await well(api("POST", `/_edge/nodes/${node(name)}/link`, { up: !flags.off, apart: !!flags.off && !rest.includes("building") }, EDGE));
    if (flags.on) await sync(name);
  }
  // Back, and nothing is left with anybody: first with the handhelds, which may have given it to the building.
  if (flags.on) for (const name of [...rest].sort((a, b) => (a === "building") - (b === "building"))) await until(async () => {
    const s = name === "building" && await three() ? await servers.status(app, "reno") : await well(api("GET", `/_edge/nodes/${node(name)}`, undefined, EDGE));
    return s.link === "up" && !s.problem && !s.outbox.pending;
  }, `${name} has told the origin everything`);
  console.log(JSON.stringify({ signal: flags.off ? "off" : "on" }));
} else if (what === "power") {
  console.log(JSON.stringify({ lost: await servers.lose(app, "reno") }));
} else if (what === "close") {
  await servers.down(app, "reno");
  console.log(JSON.stringify({ closed: app }));
} else throw new Error("open, work, ship, hold, depart, issue, signal, power or close");
