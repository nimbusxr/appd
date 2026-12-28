#!/usr/bin/env node
// Mission control (examples/mission) and a shop it watches, for the scenarios of
// features/examples/mission: {app} is mission control, {app}-shop the shop, each an application of its own.
//
//   node acceptance/scenes/mission.mjs open <app> [--trial 25] [--carrier 25] [--tablet [--dark]]
//        composes both and lets mission control in at the shop. --trial: so many of a hundred people
//        are offered no-rush delivery first. --carrier: for so many every parcel is booked with a slow
//        carrier when they order; nothing fails. --tablet: a tablet of the company's, enrolled, on
//        which amara signed in
//   node acceptance/scenes/mission.mjs center <app> [--idle]
//        composes mission control and a distribution center for it to watch, {app}-center: pallets are
//        put away there, one shipment leaves in time and one late. --idle: nobody works there
//   node acceptance/scenes/mission.mjs machines <app>
//        a machine of its own stands in Reno and one in Columbus, enrolled at {app}-center
//   node acceptance/scenes/mission.mjs line <app> <reno|columbus> --off | --on
//        that place's line is cut, and mission control has had the time to notice; or it is back
//   node acceptance/scenes/mission.mjs shop <app> [--people 80] [--hurry 10]
//        so many people shop there, and order or leave (examples/mission/shoppers.mjs)
//   node acceptance/scenes/mission.mjs see <app> <amara|noor|teo> <address> [--tablet]
//        what is on that screen, once it was asked how things are
//   node acceptance/scenes/mission.mjs press <app> <amara|noor|teo> <address> <how a button begins>
//   node acceptance/scenes/mission.mjs try <app> <amara|noor|teo> <address> <how a button begins> <whose it is>
//        the first asks for what the other's button does, without having it
//   node acceptance/scenes/mission.mjs decided <app> <words>
//        nobody has a screen open: waits until something with these words was decided
//   node acceptance/scenes/mission.mjs signal <app> --off
//        the tablet loses the origin
//   node acceptance/scenes/mission.mjs region <app> --trial 25 [--people 80]
//        `open`, and then people shop, the region both applications are at home in is lost, and noor
//        ends the trial just then. Says what the shoppers were told and what the shop counted.
//        Needs a cloud of its own (acceptance/cloud/own.mjs -- node acceptance/scenes/mission.mjs region …)
//   node acceptance/scenes/mission.mjs lose <app>
//        the shop cannot be reached any more: mission control asks where nobody answers
import assert from "node:assert/strict";
import { execFile, execFileSync } from "node:child_process";
import { randomUUID } from "node:crypto";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { parseArgs } from "node:util";
import { KEYS as FLOOR, everything } from "../../examples/distribution/people.mjs";
import { letIn } from "../../examples/mission/let-in.mjs";
import { line, stands } from "../../examples/mission/machines.mjs";
import { DEFAULT_URL, ROOT, api as once, patiently } from "../host.mjs";
import { cloudOf, meanwhile } from "../cloud/meanwhile.mjs";

const { values: flags, positionals: [what, app, who, at, button, whose] } = parseArgs({ allowPositionals: true, options: { dark: { type: "boolean" }, idle: { type: "boolean" }, trial: { type: "string" }, carrier: { type: "string" }, people: { type: "string", default: "80" }, hurry: { type: "string", default: "10" }, tablet: { type: "boolean" }, off: { type: "boolean" }, on: { type: "boolean" } } });
const EDGE = "http://127.0.0.1:8790", shop = `${app}-shop`, center = `${app}-center`, tablet = `${app}-tablet`;
const KEYS = { amara: "key-mission-1001", noor: "key-mission-2002", teo: "key-mission-3003" }, TRIAL = "product/trial/no-rush-first";
const read = (name) => JSON.parse(readFileSync(join(ROOT, `acceptance/compositions/${name}.json`), "utf8"));
/** A scenario reads what is printed: one line that says what went wrong is worth more than a trace. */
process.on("uncaughtException", (e) => { console.error(`mission: ${e.message}`); process.exit(1); });
/** What may be asked twice is asked again where the host says to: one of its processes hands over what it has. */
const api = (method, ...more) => (["GET", "PUT"].includes(method) ? patiently(() => once(method, ...more)) : once(method, ...more));
const nap = (ms) => new Promise((done) => setTimeout(done, ms));
const well = async (asked) => { const r = await asked; assert.ok(r.status < 300, `${r.status} ${JSON.stringify(r.body)}`); return r.body; };
const as = (person, method, path, body, onTablet = false) => api(method, `${onTablet ? `/@${tablet}` : ""}/${app}/main${path}`, body, onTablet ? EDGE : DEFAULT_URL, { authorization: `Bearer ${KEYS[person]}` });
const panels = async (person, address, onTablet) => (await well(as(person, "GET", `/office${address && address !== "home" ? `/${address}` : ""}`, undefined, onTablet))).panels;
const pieces = (all) => all.flatMap((p) => p.blocks ?? []);
const buttons = (all) => pieces(all).flatMap((b) => [b, ...(b.boxes ?? [])]).flatMap((b) => b.presses?.buttons ?? []);
const beginning = (all, words) => { const it = buttons(all).find((b) => b.label.startsWith(words)); assert.ok(it, `no button "${words}": ${JSON.stringify(buttons(all).map((b) => b.label))}`); return it; };

/** What the page does while it is shown (`renew`), until what is shown is of now: it asks each of the two
 *  every few seconds at most, and what they counted every fifteen. One that does not answer is asked three
 *  times: other scenarios keep this machine busy. On a tablet with no connection nothing comes of it.
 *  `machines`: only whether the machines are heard is wanted, which comes with every answer. */
async function looked(person, onTablet, machines) {
  const silent = machines ? { distribution: new Set() } : { hartwell: new Set(), distribution: new Set() };
  for (const began = Date.now(), until = began + 90_000; ; await nap(500)) {
    await as(person, "POST", "/outcomes/look", {}, onTablet);
    if (onTablet) return;
    const both = await Promise.all(Object.keys(silent).map(async (one) => ({ one, ...await well(as(person, "GET", `/${one}/heard`)) })));
    for (const it of both) if (it.place.state === "Does not answer" && it.asked >= began) silent[it.one].add(it.asked);
    if (both.every((it) => (it.place.state === "Does not answer" ? silent[it.one].size >= 3 : (machines || it.place.wrong ? it.asked : it.days) >= began))) return;
    assert.ok(Date.now() < until, `it was not asked again: ${JSON.stringify(both)}`);
  }
}

/** What a screen says, for a scenario to read: its numbers by what they are of, its words, its buttons. */
async function see(person, address, onTablet) {
  await looked(person, onTablet);
  const all = await panels(person, address, onTablet), of = (piece) => pieces(all).flatMap((b) => b[piece] ?? []);
  const told = (r) => r.marks?.[0]?.text ?? r.value;
  return {
    numbers: Object.fromEntries([...of("outcomes").flatMap((o) => [[o.title, o.value], ...(o.rows ?? []).map((r) => [r.title, `${r.value} ${r.unit}`])]), ...of("ledger").flatMap((l) => l.rows.map((r) => [r.title, r.cells.at(-2)])), ...of("boxes").flatMap((b) => (b.rows ?? []).map((r) => [r.title, told(r)]))]),
    marks: Object.fromEntries([...of("ledger").flatMap((l) => l.rows.map((r) => [r.title, r.marks[0]?.text ?? ""])), ...of("trials").map((t) => [t.title, t.mark?.text ?? ""]), ...of("needs").map((n) => [n.title, n.mark.text])]),
    says: [...of("head").flatMap((h) => [h.over?.text, h.text]), ...of("sides").map((s) => s.text), ...of("trials").map((t) => t.text), ...of("outcomes").map((o) => o.line), ...of("boxes").map((b) => b.text), ...[...pieces(all), ...of("boxes")].flatMap((b) => b.presses?.notes ?? []), ...pieces(all).map((b) => b.text)].filter((t) => typeof t === "string" && t),
    buttons: buttons(all).map((b) => b.label),
    kept: onTablet ? (await well(api("GET", `/_edge/nodes/${tablet}`, undefined, EDGE))).outbox.pending : 0,
  };
}

/** Mission control, told where the two are that it watches here. It says sooner than it would that a
 *  machine is offline, and still later than one that asks all the time is written down (once a minute). */
const mission = () => { const it = JSON.parse(JSON.stringify(read("mission")).replaceAll("http://appd.localhost:8787/", `http://appd.localhost:${new URL(DEFAULT_URL).port}/`).replaceAll("/hartwell/_steer", `/${shop}/_steer`).replaceAll("/distribution/_steer", `/${center}/_steer`)); it.scopes.main.components.distribution.config.quiet = 1.25;
  // With the slow carrier, the promise is three seconds and that one takes four: other scenarios keep this machine
  // busy meanwhile, and what is late for that is late for everybody.
  if (flags.carrier) Object.assign(it.scopes.main.components["checkout-in-time"].config, { title: "Checkout answers within three seconds", within: 3000 });
  return it;
};
const offer = (name, percent, config) => well(api("PUT", `/_admin/apps/${shop}/scopes/ecommerce/components/shipping/variants/${name}`, { artifact: "shipping@1.0.0", config, audience: { percent: Number(percent) } }));

if (what === "open" || what === "region") {
  await Promise.all([well(api("PUT", `/_admin/apps/${shop}/composition`, read("retail"))), well(api("PUT", `/_admin/apps/${app}/composition`, mission()))]);
  letIn({ mission: app, shop });
  if (flags.trial) await offer("next", flags.trial, { cost: 0, days: 7, label: "No-rush delivery, within a week" });
  if (flags.carrier) await offer("carrier", flags.carrier, { cost: 500, outside: { carrier: { url: "http://provider.localhost:8789/slow/4/v1", key: { $secret: "shipping/carrier-key" } } } });
  if (flags.tablet) {
    const { key } = await well(api("PUT", `/_edge/nodes/${tablet}`, { origin: DEFAULT_URL, app, scopes: ["main"] }, EDGE));
    await well(api("PUT", `/_admin/apps/${app}/nodes/${tablet}`, { key, scopes: ["main"] }));
    await well(api("POST", `/_edge/nodes/${tablet}/sync`, {}, EDGE));
    // --dark: they open it the first time while it has no connection, which then comes back.
    const line = (up) => well(api("POST", `/_edge/nodes/${tablet}/link`, { up }, EDGE));
    if (flags.dark) await line(false);
    await well(as("amara", "GET", "/office", undefined, true));
    if (flags.dark) await line(true);
  }
  if (what === "open") console.log(JSON.stringify({ watching: shop }));
}
if (what === "center") {
  await Promise.all([well(api("PUT", `/_admin/apps/${center}/composition`, read("distribution"))), well(api("PUT", `/_admin/apps/${app}/composition`, mission()))]);
  letIn({ mission: app, center });
  const there = (person) => (method, path, body) => api(method, `/${center}/reno${path}`, body, DEFAULT_URL, { authorization: `Bearer ${FLOOR[person]}` });
  if (!flags.idle) {
    await well(there("planning")("POST", "/deliveries", { id: "T-1", from: "Alder Trading", pallets: ["P-1", "P-2"].map((pallet) => ({ pallet, sku: "mug", batch: "M-1", quantity: 20 })) }));
    for (const code of ["P-1", "P-2"]) await well(there("rosa")("POST", "/pallets/received", { code }));
    await everything(there("rosa"));
    for (const [id, minutes] of [["S-1", 240], ["S-2", -5]]) await well(there("planning")("POST", "/shipments", { id, to: "Mission Street", due: Date.now() + minutes * 60_000, lines: [{ sku: "mug", quantity: 2 }] }));
    await everything(there("rosa"));
    await well(there("rosa")("POST", "/doors/D-1/depart", {}));
  }
  console.log(JSON.stringify({ watching: center }));
} else if (what === "machines") {
  await Promise.all(["reno", "columbus"].map((place) => stands(center, place)));
  console.log(JSON.stringify({ machines: 2 }));
} else if (what === "line") {
  await line(center, who, !!flags.on);
  // One that asks all the time is written down once a minute: that nothing was heard takes longer to be sure of.
  for (const until = Date.now() + 120_000; ; await nap(1000)) {
    await looked("teo", false, true);
    const { places } = await well(as("teo", "GET", "/distribution/heard")), it = places.find((p) => p.title.toLowerCase() === who);
    if (it.wrong === !flags.on) { console.log(JSON.stringify(it)); break; }
    assert.ok(Date.now() < until, `it is still said to be: ${JSON.stringify(it)}`);
  }
} else if (what === "shop") {
  console.log(execFileSync("node", ["examples/mission/shoppers.mjs", shop, "--people", flags.people, "--hurry", flags.hurry, "--at-once", "8"], { cwd: ROOT, encoding: "utf8" }));
} else if (what === "see") {
  console.log(JSON.stringify(await see(who, at, flags.tablet), null, 2));
} else if (what === "press") {
  // They have the screen before them.
  await see(who, at);
  const action = beginning(await panels(who, at), button);
  await well(as(who, action.method, action.path, action.body));
  console.log(JSON.stringify(await see(who, at), null, 2));
} else if (what === "try") {
  await see(whose, at);
  const action = beginning(await panels(whose, at), button), r = await as(who, action.method, action.path, action.body);
  console.log(JSON.stringify({ status: r.status, theirs: (await see(who, at)).buttons, still: buttons(await panels(whose, at)).map((b) => b.label) }, null, 2));
} else if (what === "decided") {
  const words = process.argv.slice(4).join(" ");
  for (const until = Date.now() + 150_000; ; await nap(1000)) {
    const { decided } = await well(as("amara", "GET", "/outcomes/decided")), it = decided.find((d) => d.what.includes(words));
    if (it) { console.log(JSON.stringify({ what: it.what, by: it.by }, null, 2)); break; }
    assert.ok(Date.now() < until, `nobody decided "${words}": ${JSON.stringify(decided)}`);
  }
} else if (what === "lose") {
  const gone = JSON.parse(JSON.stringify(mission().scopes.main.components.hartwell).replace(/http:\/\/appd\.localhost:\d+\//, "http://127.0.0.1:9/"));
  await well(api("PUT", `/_admin/apps/${app}/scopes/main/components/hartwell`, gone));
  console.log(JSON.stringify({ lost: shop }));
} else if (what === "region") {
  const until = async (ask, good, ms = 90_000) => { for (const end = Date.now() + ms; ; await nap(500)) { const said = await ask().catch(() => null); if ((said && good(said)) || Date.now() > end) return said; } };
  // It is the shop's cloud that is broken here, and nobody else's.
  if (["cloud", undefined, ""].includes(await cloudOf(shop))) throw new Error(`${shop} has no cloud of its own`);
  const isAt = async () => (await api("GET", `/${shop}/_health`)).headers["x-appd-region"], home = await isAt();
  await see("noor", TRIAL);
  const press = buttons(await panels("noor", TRIAL)).find((b) => b.label.startsWith("End")), key = randomUUID();
  const counted = async () => (await api("GET", `/_admin/apps/${shop}/counts`)).body.counts;
  const shopping = new Promise((done, failed) => execFile("node", ["examples/mission/shoppers.mjs", shop, "--people", flags.people, "--at-once", "6"], { cwd: ROOT, encoding: "utf8" }, (e, out) => (e ? failed(e) : done(out))));
  // Should a shopper be told something wrong, that is heard below.
  shopping.catch(() => {});
  await until(counted, (c) => c["ecommerce/online-checkout"]?.placed?.total > 5);
  const lost = meanwhile(`lose ${home}`);
  // As the page does: asked again under one name until somebody answers.
  const pressed = await until(() => api("POST", `/${app}/main${press.path}`, press.body, DEFAULT_URL, { authorization: `Bearer ${KEYS.noor}`, "idempotency-key": key }), (r) => !r.headers["retry-after"]);
  await lost;
  const told = Object.values(JSON.parse(await shopping)).reduce((all, one) => ({ people: all.people + one.people, ordered: all.ordered + one.ordered }), { people: 0, ordered: 0 });
  const total = (c, of, name) => c[of]?.[name]?.total ?? 0;
  const books = await until(counted, (c) => total(c, "ecommerce/online-checkout", "placed") >= told.ordered && total(c, "ecommerce/cart", "started") >= told.people);
  const now = await isAt();
  const { journal } = (await api("GET", `/_admin/apps/${shop}`)).body, { structure } = (await api("GET", `/_admin/apps/${shop}/structure`)).body;
  console.log(JSON.stringify({ from: home, to: now, pressed: pressed.status, pulled: journal.filter((e) => e.type === "steer").length, offered: structure.components["ecommerce/shipping~next"] ? "somebody" : "nobody",
    missing: { orders: told.ordered - total(books, "ecommerce/online-checkout", "placed"), bags: told.people - total(books, "ecommerce/cart", "started") } }, null, 2));
} else if (what === "signal") {
  // It caught up lately (it does every few seconds), as a tablet that lies in the office has.
  await well(api("POST", `/_edge/nodes/${tablet}/sync`, {}, EDGE));
  await well(api("POST", `/_edge/nodes/${tablet}/link`, { up: false }, EDGE));
  console.log(JSON.stringify({ up: false }));
}
