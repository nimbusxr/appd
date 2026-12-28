#!/usr/bin/env node
// What features/appd/limits asks of a host, and does not get: an application of its own with a component that takes more than
// its share when it is asked to (`greedy`), beside one that minds its own business (`turns`).
//
//   node acceptance/scenes/limits.mjs open <app> [--artifact greedy-kotlin@1.0.0] [--limits '{"steps":4000}'] [--node]
//   node acceptance/scenes/limits.mjs ask <app> forever|copies|memory|asks|count|keeps|says [--million 100] [--times 3] [--rounds 2] [--node]
//
// `ask` asks for that so many times at once, and that in so many rounds, and says what came of it: the
// status and reason of each (a list, where they were not told the same), whether the other component went
// on answering meanwhile, whether anybody who asked it waited longer than `--patience` seconds, and whether
// the component goes on afterwards, with what it had stored. `--node`: at a node that cannot reach the
// origin. Where a cloud is what runs, these applications have one to themselves, so that what they take is taken from
// nobody who is not looked at here; and there they are asked one after another.
//
// Then requests with more in them than anybody may send, or without an end; and others whom the origin asks and whose
// answer has none:
//
//   node acceptance/scenes/limits.mjs send <app> [--node]     to the application, or to its device that is cut off
//   node acceptance/scenes/limits.mjs manage <app>            to the management API, by somebody who may use it
//   node acceptance/scenes/limits.mjs page <app>              an assistant says where it says who it is
//   node acceptance/scenes/limits.mjs system <app>            a component asks a system outside
//
// `send` says what became of each: `fits` (1 MB), `said` (5 MB, as it says beforehand), `unsaid` (5 MB, and it does
// not say how much it is), `claimed` (a few bytes, and it says that there are ten million GB), `asks` (5 MB by
// somebody who only looks, with a QUERY) and `nodes` (40 MB,
// where only other nodes are heard); and whether others were answered meanwhile. `cut`: how soon somebody stopped
// listening to one that goes on for as long as anybody does. It may hear why; the connection may be gone first.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import http from "node:http";
import net from "node:net";
import { join } from "node:path";
import { parseArgs } from "node:util";
import { DEFAULT_URL, ROOT, api, placeAmong } from "../host.mjs";

const { values: flags, positionals: [what, app, how] } = parseArgs({ allowPositionals: true, options: { artifact: { type: "string", default: "greedy@1.0.0" }, limits: { type: "string" }, node: { type: "boolean" }, million: { type: "string", default: "1" }, times: { type: "string", default: "1" }, rounds: { type: "string", default: "1" }, patience: { type: "string", default: "5" } } });
const EDGE = "http://127.0.0.1:8790", node = `${app}-node`;
const well = async (asked) => { const r = await asked; assert.ok(r.status < 300, `${r.status} ${JSON.stringify(r.body)}`); return r.body; };
const nap = (ms) => new Promise((on) => setTimeout(on, ms));
const MB = 1 << 20, some = Buffer.alloc(64 * 1024, "x");
/** What goes on, goes on no further than this: then nobody stopped it. */
const FOR_EVER = 1500 * MB, soon = (sent) => (sent < 200 * MB ? "soon" : `after ${Math.round(sent / MB)} MB`);

/** Writes for as long as somebody listens. */
function on(to, over, most) {
  let sent = 0;
  const more = () => { while (!over() && sent < most) { sent += some.length; if (!to.write(some)) return void to.once("drain", more); } if (!over()) to.end(); };
  more();
  return () => sent;
}
const send = (url, size, says, method = "POST") => new Promise((done, lost) => {
  let over = false;
  const asks = http.request(url, { method, headers: { "content-type": "application/json", ...(says ? { "content-length": size } : {}) } }, (r) => {
    over = true;
    let text = "";
    r.setEncoding("utf8").on("data", (d) => (text += d)).on("end", () => { asks.destroy(); let body = null; try { body = JSON.parse(text); } catch { /* it says something else */ } done({ status: r.statusCode, why: body?.error?.message ?? null, sent: sent() }); }).on("error", lost);
  });
  asks.on("error", (e) => { if (!over) { over = true; done({ status: e.code, why: null, sent: sent() }); } });
  const sent = on(asks, () => over, size);
});
const claimed = (url) => new Promise((done, lost) => {
  const { hostname, port, pathname } = new URL(url), s = net.connect(Number(port), hostname);
  let text = "";
  s.on("data", (d) => { text += d; const status = /^HTTP\/1\.1 (\d+)/.exec(text); if (status) { s.destroy(); done(Number(status[1])); } }).on("error", lost).on("end", () => done("it hung up"));
  s.setTimeout(30_000, () => { s.destroy(); done("it waits for the rest"); });
  s.write(`POST ${pathname} HTTP/1.1\r\nhost: ${hostname}:${port}\r\ncontent-type: application/json\r\ncontent-length: 9999999999999999\r\n\r\n{"million":1}`);
});

if (what === "open") {
  execFileSync(process.execPath, [join(ROOT, "acceptance/cloud/own.mjs"), app, "--with", "limits"], { stdio: ["ignore", "ignore", "inherit"] });
  await well(api("PUT", `/_admin/apps/${app}/composition`, { scopes: { main: { components: { greedy: { artifact: flags.artifact, ...(flags.limits ? { limits: JSON.parse(flags.limits) } : {}) }, turns: { artifact: "turns@1.0.0" } } } } }));
  if (flags.node) {
    const { key } = await well(api("PUT", `/_edge/nodes/${node}`, { origin: DEFAULT_URL, app, scopes: ["main"] }, EDGE));
    await well(api("PUT", `/_admin/apps/${app}/nodes/${node}`, { key, scopes: ["main"] }));
    await well(api("POST", `/_edge/nodes/${node}/sync`, {}, EDGE));
    await well(api("POST", `/_edge/nodes/${node}/link`, { up: false }, EDGE));
  }
  console.log(JSON.stringify({ open: app }));
} else if (what === "ask") {
  // What only asks often, or asks a node, takes nothing from the others here.
  if (how !== "keeps" && !flags.node) await placeAmong("greedy", 1);
  const at = flags.node ? `${EDGE}/@${node}` : DEFAULT_URL;
  const ask = async (method, path, body) => { const r = await fetch(`${at}/${app}/main${path}`, { method, headers: { "content-type": "application/json" }, body: body && JSON.stringify(body) }); return { status: r.status, body: await r.json().catch(() => null) }; };
  assert.equal((await ask("GET", "/turns")).status, 200);
  const before = await ask("GET", "/greedy");
  assert.equal(before.status, 200);
  let over = false, longest = 0;
  const others = [], beside = (async () => { while (!over) { const from = performance.now(); others.push((await ask("GET", "/turns")).status); longest = Math.max(longest, performance.now() - from); await nap(50); } })();
  await nap(100);
  const from = performance.now(), told = [];
  for (let round = 0; round < Number(flags.rounds); round++) told.push(...await Promise.all(Array.from({ length: Number(flags.times) }, () => ask("POST", `/greedy/${how}`, { million: Number(flags.million) }))));
  const took = Math.round(performance.now() - from);
  over = true; await beside;
  const after = await ask("GET", "/greedy"), each = (what) => { const all = [...new Set(told.map(what))].sort(); return all.length > 1 ? all : all[0]; };
  console.error(JSON.stringify({ took, longest: Math.round(longest), asked: others.length }));
  console.log(JSON.stringify({ status: each((r) => r.status), error: each((r) => r.body?.error?.message ?? null), others: others.every((s) => s === 200) ? "answered" : others, waited: longest > Number(flags.patience) * 1000 ? `${Math.round(longest)} ms` : "not long", after: after.status, stored: after.body?.looks === undefined ? null : after.body.looks > before.body.looks ? "is there" : "is lost" }));
} else if (what === "send") {
  const device = flags.node, base = device ? `${EDGE}/@${app}-node/${app}/main` : `${DEFAULT_URL}/${app}/main`, to = `${base}/greedy/count`;
  let over = false;
  const others = new Set(), beside = (async () => { while (!over) { others.add(await fetch(`${base}/turns`).then((r) => r.status, (e) => e.cause?.code ?? e.message)); await nap(50); } })();
  const fits = await fetch(to, { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify({ million: 1, more: "x".repeat(MB) }) });
  const said = await send(to, 5 * MB, true), unsaid = await send(to, 5 * MB, false), claims = await claimed(to), asks = await send(to, 5 * MB, true, "QUERY");
  const theirs = device ? `${EDGE}/_mesh/${app}-node` : `${DEFAULT_URL}/${app}/_edge/bundle`, nodes = await send(theirs, 40 * MB, false);
  const endless = [await send(to, FOR_EVER, false), await send(theirs, FOR_EVER, false)];
  for (const { status } of endless) assert.ok([413, "EPIPE", "ECONNRESET"].includes(status), `what goes on: ${status}`);
  over = true; await beside;
  console.log(JSON.stringify({ fits: fits.status, said: said.status, why: said.why, unsaid: unsaid.status, claimed: claims, asks: asks.status, nodes: nodes.status, whyNodes: nodes.why, cut: soon(Math.max(...endless.map((one) => one.sent))), others: [...others].join(" "), after: (await fetch(`${base}/greedy`)).status }));
} else if (what === "manage") {
  const { status, body } = await api("PUT", `/_admin/apps/${app}/composition`, { scopes: {}, more: "x".repeat(33 * MB) });
  console.log(JSON.stringify({ status, why: body?.error?.message ?? null }));
} else {
  // Somebody the origin asks, who does not stop answering.
  let sent = () => 0;
  const system = http.createServer((q, r) => { let gone = false; r.on("close", () => (gone = true)); q.resume(); r.writeHead(200, { "content-type": "application/json" }); r.write('{"client_name":"'); sent = on(r, () => gone, FOR_EVER); });
  await new Promise((up) => system.listen(0, "127.0.0.1", up));
  const { port } = system.address();
  try {
    if (what === "page") {
      const r = await fetch(`${DEFAULT_URL}/${app}/_oauth/authorize?client_id=${encodeURIComponent(`http://assistant.localhost:${port}/page.json`)}`), text = await r.text();
      console.log(JSON.stringify({ status: r.status, says: /this assistant(?:&#39;|')s document could not be read/.test(text) ? "its page could not be read" : text.replace(/<[^>]*>/g, " ").replace(/\s+/g, " ").slice(-200), cut: soon(sent()) }));
    } else {
      assert.equal(what, "system");
      const made = await api("PUT", `/_admin/apps/${app}/composition`, { scopes: { main: { components: { lookout: { artifact: "lookout@1.0.0", config: { outside: { away: { url: `http://provider.localhost:${port}` } } } } } } } });
      assert.equal(made.status, 200, JSON.stringify(made.body));
      // As an app does it: the change has a name, and is asked for again for as long as it is not done. While others
      // keep the origin busy, even what it does take of such an answer may not have come in time.
      const ask = () => fetch(`${DEFAULT_URL}/${app}/main/ask`, { method: "POST", headers: { "content-type": "application/json", "idempotency-key": `${app}-ask` }, body: JSON.stringify({ system: "away", path: "/x", body: {}, ms: 0 }) });
      let r = await ask();
      for (const began = Date.now(); r.status === 503 && Date.now() - began < 90_000; r = await ask()) await r.arrayBuffer(), await nap(1000);
      console.log(JSON.stringify({ status: r.status, why: (await r.json()).error?.message ?? null, cut: soon(sent()) }));
    }
  } finally { system.closeAllConnections(); system.close(); }
}
