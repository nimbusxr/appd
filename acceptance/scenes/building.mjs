#!/usr/bin/env node
// A building with a machine of its own, and two handhelds in it that ask that machine before they
// ask the origin (features/appd/offline/first.feature). `turns` hands each who asks the next turn. Two of these
// are about what follows a change (features/appd/after/cut-off.feature), and have a row of `dominoes` in its place.
//
//   node acceptance/scenes/building.mjs <what> <app>
//
// Each machine and each handheld is a program of its own, at an address of its own and with its own
// storage, as it is in a building: a machine is an edge server (workerd, framework/cli/edge.mjs), a handheld is
// `appd-edge`. One that breaks is killed. Both are what was built last: a run has done that before (axx.yaml).
//
//     out      the way out of the building is gone; both handhelds take turns
//     dark     and one of them walks to where nothing is in reach, takes one there, and comes back
//     late     the same, and the one that comes back hands over what it did while the machine is still
//              telling the origin of the rest
//     gone     and the machine is out of reach for one of them, which goes on by itself, and then there again: what an app on it
//              shows of its connection
//     unheard  the machine does what a handheld asks, its answer is lost, and the handheld does it as
//              well: they hear of it when they reach each other again
//     parted   the same, and they never do: each tells the origin
//     stays    the machine answers a handheld, and is out of its reach before that has another copy: it goes on from what it was told
//     broken   and the building's machine breaks for good before the way out is back
//     spare    and another machine of the building goes on for it, which has heard of some of what it decided
//     copied   the machine does what a handheld asks and breaks before it can answer, when another one has heard of all it decided.
//              That one goes on and breaks as well, and a third goes on for it, which had it all from the second
//     apart    the same, but the machine is only out of everybody's reach, and they reach it again before the way out is back
//     outside  the same, but the handheld does not reach the other machine either: it asks the origin by itself, which hears of the
//              machines only later
//     hands    the machine is one of several, and changes hands while people work: they wait for it
//     still    the way out is back for the handhelds, and not yet for the machine, when the machine stops in the middle of
//              everything and goes on ten seconds later: whoever takes a turn meanwhile waits for it
//     direct   the machine breaks while the way out is there
//     stranger a machine that was enrolled for another scope is named instead
//     heard    somebody listens between the two, and somebody changes what goes by
//     again    somebody records what goes between the two, and sends it once more: what the machine
//              refused the first time as well, because it had not heard of that handheld yet
//     handed   the machine has two addresses. Both say that it changes hands, and before the second has
//              said so it is there again
//     returned the second address was away when the handhelds came, and is back, which nobody noticed as
//              long as the first one answered; and then the first one is gone
//     unmet    the first one is gone, and the second, which never answered anybody, says that the machine
//              changes hands. The way out is there again, and the origin has not been told anything yet
//     whose    turns are given on condition of the device that asks: only one of the two holds it
//     died     the way out is gone, a row falls at the machine, which is killed in the middle and started again;
//              then the way out is back
//     silent   the way out does not break: from the moment on that the machine asks the origin something for one of the
//              handhelds, the origin hears all of it and answers nothing. Both take turns all the while
//     busy     the origin carries out what the machine passed on, and does not answer; and asked again it says for a while that it is
//              still at it. The machine did the same by itself meanwhile, takes a copy, and then the way out is gone
//     brought  the same, and the other handheld has its copy from the origin itself, with that change in it. It is told of the machine after
//              that, and once the way out is gone it is what the machine hears from
//     walked   one handheld lets a row fall where nothing is in reach, comes back to the machine, and then the way
//              out is back
//
// And one is about a machine alone, which asks systems outside by itself (features/appd/connections/on-site.feature):
//
//     asked <app> <request.json> --outside <file> --once <address>:<name>=<value>
//              the file is what is set on that machine, and it is enrolled to ask all of it. The way out is gone, somebody asks the machine
//              what the request says, and it is killed once this can be seen where it asked: in the middle of the question. It is started again,
//              the same is asked of it once more, and then the way out is back. "seen" is what is there in the end.
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { createServer } from "node:http";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { DEFAULT_URL, ROOT, api, patiently } from "../host.mjs";

const [what, app, request, ...flags] = process.argv.slice(2), flag = (name) => { const at = flags.indexOf(`--${name}`); assert.ok(at >= 0, `--${name}`); return flags[at + 1]; };
/** What is set on the machine, if this is about that. Only the node that a server starts by itself is told of it, so this is that one. */
const set = what === "asked" ? readFileSync(resolve(flag("outside")), "utf8") : null, named = (node) => (set ? "default" : `${app}-${node}`);
const copied = ["copied", "apart", "outside"].includes(what), third = what === "copied" ? ["third"] : [];
const machines = copied || what === "spare" ? ["box", "spare"] : ["box"], handhelds = set ? [] : ["a", "b"];
/** The program each node runs in, and where it answers. */
const programs = {}, at = (node) => programs[node].url;
/** What it started goes with it: an edge server is workerd, and the command around it (framework/cli/edge.mjs). */
const kill = (child) => { try { process.kill(-child.pid, "SIGKILL"); } catch { /* it has gone */ } };
const started = new Set();
const kept = mkdtempSync(join(tmpdir(), "appd-building-"));
process.on("exit", () => { started.forEach(kill); rmSync(kept, { recursive: true, force: true }); });
// Whoever stops this in the middle is left with none of them either.
for (const signal of ["SIGINT", "SIGTERM", "SIGHUP"]) process.once(signal, () => process.exit(130));
const wayOut = () => `http://127.0.0.1:${way.server.address().port}`;
if (set) writeFileSync(join(kept, "outside.json"), set, { mode: 0o600 });
const program = (node, port = "0") => new Promise((on, off) => {
  const [command, ...more] = machines.includes(node) ? [join(ROOT, "framework/cli/edge.mjs"), "--built", ...(set ? ["--origin", wayOut(), "--app", app, "--scopes", "main", "--outside", join(kept, "outside.json")] : [])] : [join(ROOT, "target", "release", "appd-edge")];
  const child = spawn(command, ["serve", "--port", port, "--data", join(kept, node), ...more], { stdio: ["ignore", "ignore", "pipe"], detached: true });
  started.add(child); child.on("exit", () => started.delete(child));
  let said = "";
  child.stderr.on("data", (d) => { said += d; const url = /listening on (\S+)\n/.exec(said)?.[1]; if (url) { programs[node] = { child, url }; on(); } });
  child.on("exit", () => off(new Error(`the program of "${node}" ended: ${said}`)));
});
const breaks = (node) => new Promise((on) => { programs[node].child.on("exit", on); kill(programs[node].child); });
const well = async (asked) => { const r = await asked; assert.ok(r.status < 300, `${r.status} ${JSON.stringify(r.body)}`); return r.body; };
const wait = (s) => new Promise((on) => setTimeout(on, s * 1000));
const until = async (is, why, seconds = 20) => { for (let i = 0; i < seconds * 10; i++) { if (await is()) return; await wait(0.1); } throw new Error(`not in ${seconds} s: ${why}`); };
/** Both handhelds ask this machine now, which is the nth they were told of, and it has so many changes for the origin. */
const tells = (node, nth, many) => until(async () => (await status("a")).first[nth].asked && (await status("b")).first[nth].asked && (await status(node)).outbox.pending === many, "ask the other machine, and tell it what was decided before");
const mesh = (node) => `${at(node)}/_mesh/${app}-${node}`;
const begin = (node, first = [], scopes = ["main"], origin = DEFAULT_URL) => well(api("PUT", `/_edge/nodes/${named(node)}`, { origin, app, scopes, first }, at(node)));
const start = async (node, first, scopes = ["main"], origin) => {
  const { key } = await begin(node, first, scopes, origin);
  await well(api("PUT", `/_admin/apps/${app}/nodes/${named(node)}`, { key, scopes, ...(set && { asks: Object.keys(JSON.parse(set)) }) }));
};
const sync = (node) => well(api("POST", `/_edge/nodes/${named(node)}/sync`, {}, at(node)));
const link = (node, up, apart = false) => api("POST", `/_edge/nodes/${named(node)}/link`, { up, apart }, at(node));
const status = (node) => well(api("GET", `/_edge/nodes/${named(node)}`, undefined, at(node)));
const take = async (node) => { const r = await api("POST", `/@${app}-${node}/${app}/main/turns`, { for: node }, at(node), { authorization: "Bearer key-of-somebody" }); assert.equal(r.status, 201, JSON.stringify(r.body)); return r.body; };
const looks = (node) => well(api("GET", `/@${app}-${node}/${app}/main/turns`, undefined, at(node))), seen = async (node) => (await looks(node)).taken;
const origin = () => well(api("GET", `/${app}/main/turns`));
/** What an app that asks this node goes by: the node's link, how much will be sent once that is back, and whether the last answer said that
 *  the app is offline. */
const shows = async (node) => { const { headers } = await api("GET", `/@${app}-${node}/${app}/main/turns`, undefined, at(node)), { link, outbox } = await status(node); return `${link}, ${outbox.pending} to send, ${headers["x-appd-offline"] ? "offline" : "not offline"}`; };
/** None of these waits any more to hear what became of a change: its own, or its copy of one that another took. */
const heard = async (...nodes) => (await Promise.all(nodes.map((node) => well(api("GET", `/_edge/nodes/${named(node)}/outbox`, undefined, at(node)))))).every(({ requests }) => requests.every((it) => it.state !== "pending"));
/** Everything the origin has, once none of these has anything left to tell it. (A record that is settled by merge goes there
 *  after what waited, by itself: until then a node says that it is behind.) */
const settled = async (...nodes) => { await until(async () => await heard(...nodes) && (await Promise.all(nodes.map(status))).every((s) => !s.behind), "told the origin everything", 60); return origin(); };
const said = (turns) => turns.map((t) => `${t.turn} ${t.for}`).join(", ");
/** The turns people were told of are the origin's, to the ticket and the receipt. (`but`: not the
 *  number of the turn, where nobody is left who knows who of several was first.) */
const same = (told, taken, but = []) => told.every((t) => taken.some((o) => Object.keys(t).every((key) => but.includes(key) || o[key] === t[key])));
const show = (all) => console.log(JSON.stringify(all));

let listener = null, way = null;
if (!set) await Promise.all([...machines, ...third, ...handhelds].map((node) => program(node)));
let first = set ? [] : machines.map(mesh);
if (["gone", "heard", "again", "unheard", "parted", "hands", "handed", "returned", "unmet", "stays"].includes(what) || copied) {
  // Everything that goes between a handheld and the machine goes by here.
  const passed = [];
  listener = createServer((q, a) => { const parts = []; q.on("data", (d) => parts.push(d)); q.on("end", async () => {
    let body = Buffer.concat(parts).toString();
    passed.push(body);
    const message = { body };
    listener.messages.push(message);
    // One of the machine's two addresses says that it changes hands, once; the other as well, and later.
    const second = q.url.endsWith("?second"), spare = q.url.endsWith("?spare"), here = second ? "second" : "first";
    if (listener.gone.has(here)) return a.destroy();
    if (listener.hands && body && (second || !listener.said)) {
      listener.said = true;
      if (second) { listener.hands = false; await wait(4); }
      return a.writeHead(503, { "content-type": "application/json" }).end(JSON.stringify({ error: { code: "MOVING" } }));
    }
    if (listener.moves === true || listener.moves === here) return a.writeHead(503, { "content-type": "application/json" }).end(JSON.stringify({ error: { code: "MOVING" } }));
    if (listener.changes && body) { const m = JSON.parse(body); m.sealed = m.sealed.slice(0, 2000) + (m.sealed[2000] === "A" ? "B" : "A") + m.sealed.slice(2001); body = JSON.stringify(m); }
    const r = await fetch(mesh("box"), { method: q.method, headers: { "content-type": "application/json" }, body: body || undefined }).catch(() => null), text = await r?.text();
    if (!r || await listener.loses?.(spare)) return a.destroy();
    passed.push(text);
    if (body) message.became = JSON.parse(text).error?.code ?? "answered";
    a.writeHead(r.status, { "content-type": "application/json" }).end(text);
  }); });
  await new Promise((on) => listener.listen(0, "127.0.0.1", on));
  listener.passed = passed;
  listener.messages = [];
  listener.gone = new Set(["returned", "unmet"].includes(what) ? ["second"] : []);
  first = [`http://127.0.0.1:${listener.address().port}/_mesh/box`];
  if (["handed", "returned", "unmet"].includes(what)) first.push(`${first[0]}?second`);
  if (copied) first.push(...["spare", ...third].map(mesh));
}
if (["late", "died", "silent", "busy", "brought", "asked"].includes(what)) {
  // The machine's way to the origin goes by here, and what the origin says of a change that was done
  // in the building is held back until `way.on`. While `way.gone` nothing gets through, whichever program asks.
  // While `way.silent` nothing is answered, and before that one question, if it is the one that is waited for (`way.waits`).
  // While `way.busy` a turn is taken at the origin, and nobody hears of it.
  const held = new Promise((on) => { way = { on, unanswered: [], busy: ["busy", "brought"].includes(what) }; });
  way.server = createServer((q, a) => { const parts = []; q.on("data", (d) => parts.push(d)); q.on("end", async () => {
    const { host, connection, "content-length": _, "accept-encoding": __, ...headers } = q.headers, body = Buffer.concat(parts);
    if (way.gone) return a.destroy();
    const it = way.waits?.(q);
    if (it) way.waits = null;
    if (it) a.on("close", () => { way.over = true; });
    if (it || way.silent) return way.unanswered.push(a);
    const turn = way.busy && q.method === "POST" && q.url.endsWith("/turns");
    if (turn && headers["x-appd-replay"]) return a.writeHead(503, { "content-type": "application/json", "x-appd": "1", "retry-after": "1" }).end(JSON.stringify({ error: { code: "RUNNING" } }));
    const r = await fetch(DEFAULT_URL + q.url, { method: q.method, headers, body: body.length ? body : undefined }), said = Buffer.from(await r.arrayBuffer());
    if (turn) return way.unanswered.push(a);
    if (what === "late" && (headers["x-appd-replay"] || q.url.endsWith("/_edge/told"))) { way.told = true; await held; }
    a.writeHead(r.status, Object.fromEntries([...r.headers].filter(([name]) => !["content-length", "content-encoding", "transfer-encoding", "connection"].includes(name)))).end(said);
  }); });
  await new Promise((on) => way.server.listen(0, "127.0.0.1", on));
}
if (set) await program("box");
await start("box", [], what === "stranger" ? ["elsewhere"] : ["main"], way ? wayOut() : undefined);
if (machines.includes("spare")) await start("spare", [copied ? `${first[0]}?spare` : mesh("box")]);
if (what === "copied") await start("third", [mesh("spare")]);
for (const node of handhelds) {
  // The first of them asks a machine that cannot have heard of it: it has no way to the origin just then.
  const early = what === "again" && node === "a";
  if (early) await link("box", false);
  await start(node, first);
  if (!early) continue;
  await until(() => listener.messages.some((m) => m.became === "NOT_ENROLLED"), "ask a machine that has not heard of it");
  await link("box", true);
}
const all = [...machines, ...third, ...handhelds];
// Each hears from the origin which others were enrolled.
for (const node of [...all, ...all]) await sync(node);
if (!["stranger", "asked"].includes(what)) await until(async () => (await status("a")).first[0].asked && (await status("b")).first[0].asked, "ask the building's machine");
/** Has it heard, by now, of everything that the machine it asks first has decided by itself? */
const hears = async (node) => { await until(async () => (await status(node)).first[0].alone, "hear that the other machine decides by itself"); await sync(node); };
const cut = () => Promise.all(all.map((node) => link(node, false)));
let later = null;

if (what === "whose") {
  const ask = async (node) => (await api("POST", `/@${app}-${node}/${app}/main/turns`, { for: node }, at(node))).status;
  const out = { up: [await ask("a"), await ask("b")].join(", ") };
  for (const node of all) await sync(node);
  await cut();
  out.down = [await ask("a"), await ask("b")].join(", ");
  for (const node of all) await link(node, true);
  await until(() => heard(...all), "told the origin everything");
  // The origin decides again by the device that asked, not by the machine that sent it.
  out.held = (await Promise.all(all.map(status))).reduce((n, s) => n + s.outbox.held + s.outbox.refused, 0);
  out.origin = said((await api("GET", `/@${app}-a/${app}/main/turns`, undefined, at("a"))).body.taken);
  show(out);
} else if (what === "died" || what === "walked") {
  // How often each domino of the row was followed by a run, as this node has it, or the origin.
  const row = async (node) => { const { domino } = await well(node ? api("GET", `/@${app}-${node}/${app}/main/rows/a`, undefined, at(node)) : api("GET", `/${app}/main/rows/a`)); return domino.slice(1, 6).map((one) => one.runs ?? "-").join(" "); };
  const tips = (node, push) => well(api("POST", `/@${app}-${node}/${app}/main/rows/a/tip`, push, at(node)));
  const out = {};
  if (what === "died") {
    way.gone = true;
    await cut();
    await tips("a", { of: 5, ms: 800 });
    await until(async () => { out.before = await row("box"); return out.before.startsWith("1 1"); }, "let two of them fall");
    await breaks("box");
    await program("box", new URL(at("box")).port);
    await begin("box", [], ["main"], wayOut());
    await until(async () => { out.alone = await row("box"); return !out.alone.includes("-"); }, "let the others fall");
    out.told = await row();
    way.gone = false;
  } else {
    await cut();
    await link("a", false, true);
    await tips("a", { of: 3 });
    await until(async () => { out.alone = await row("a"); return out.alone.startsWith("1 1 1"); }, "let them fall with nothing in reach");
    await link("a", false);
    await until(async () => (await row("box")).startsWith("1 1 1"), "hear what was done where nothing was in reach");
    await wait(3);
    out.box = await row("box");
    out.other = await row("b");
  }
  for (const node of all) await link(node, true);
  await until(() => heard(...all), "told the origin everything");
  await wait(3);
  out.origin = await row();
  out.refused = (await Promise.all(all.map(status))).reduce((n, s) => n + s.outbox.held + s.outbox.refused, 0);
  show(out);
} else if (what === "asked") {
  const { method, path, headers, body } = JSON.parse(readFileSync(resolve(request), "utf8")), [, where, name, value] = /^(.*):([^:=]+)=(.*)$/.exec(flag("once"));
  const seen = async () => (await (await fetch(where)).json())[name], ask = () => api(method, path, body, at("box"), headers);
  way.gone = true;
  await cut();
  const first = ask().then((r) => r.status, () => "nobody answered");
  await until(async () => String(await seen()) === value, "ask the system outside");
  await breaks("box");
  const out = { first: await first };
  await program("box", new URL(at("box")).port);
  await begin("box", [], ["main"], wayOut());
  const again = await patiently(ask);
  Object.assign(out, { status: again.status, answer: again.body });
  way.gone = false;
  await link("box", true);
  await until(() => heard("box"), "told the origin everything", 60);
  show({ ...out, seen: await seen() });
} else if (what === "silent") {
  // Of its own accord a handheld asks, through the machine, for more numbers to hand out once it has few left.
  const { key } = await status("a");
  way.waits = (q) => q.headers["x-appd-node"] === key && q.url.includes("/_edge/lease");
  for (let i = 0; way.waits; i++) { assert.ok(i < 100, "it asks for numbers"); await take("a"); }
  // The machine hears of all that was decided until now, and then of nothing any more.
  for (const node of ["box", "b"]) await sync(node);
  way.silent = true;
  const before = (await seen("box")).length, told = [], out = { asked: true };
  // Both take turns for as long as the machine waits for these numbers, and once more when it has given up. (Not many: each is told to
  // the origin by itself afterwards.)
  for (let more = true; more;) {
    more = !way.over;
    told.push(await take("b"), await take("a"));
    out.asked &&= (await status("a")).first[0].asked;
    if (more) await wait(2);
  }
  out.twice = told.length - new Set(told.map((t) => t.turn)).size;
  way.silent = false;
  for (const a of way.unanswered) a.destroy();
  const { taken, rung } = await settled(...all);
  show({ ...out, all: taken.length - before === told.length && rung === taken.length, same: same(told, taken) });
} else if (what === "busy" || what === "brought") {
  const told = [await take("a")];
  await sync("box");
  if (what === "brought") {
    // (It asks the origin itself, as one does that was told of no machine, and is told of it then.)
    await begin("b", []);
    await sync("b");
    await begin("b", [mesh("box")]);
    await until(async () => (await status("b")).first[0]?.asked, "ask the machine");
  }
  await cut();
  told.push(await take("b"));
  const has = await looks("box"), out = { told: said(told), box: said(has.taken), rings: has.rung };
  way.busy = false;
  for (const a of way.unanswered) a.destroy();
  for (const node of all) await link(node, true);
  const { taken, rung } = await settled(...all);
  show({ ...out, settled: taken.length, rung, same: same(told, taken) });
} else if (what === "stranger") {
  const { first: [box] } = await status("a");
  const told = [await take("a")];
  show({ asked: box.asked, problem: box.problem.replace(/^\S+ /, ""), origin: said((await origin()).taken), same: same(told, (await origin()).taken) });
} else if (what === "direct") {
  const told = [await take("a")];
  await breaks("box");
  told.push(await take("b"));
  const { taken } = await origin();
  show({ origin: said(taken), same: same(told, taken) });
} else {
  const told = [await take("a")];
  // (Each has heard of it before anything is cut: they follow within seconds.)
  for (const node of all) await sync(node);
  await cut();
  const before = await status("a");
  told.push(await take("a"), await take("b"));
  if (machines.includes("spare")) await hears("spare");
  told.push(await take("a"));
  const out = { told: said(told), link: (await status("a")).link };
  assert.equal(before.first[0].asked, true);
  if (what === "out") {
    out.origin = said((await origin()).taken);
  } else if (what === "dark") {
    await until(async () => JSON.stringify((await status("b")).problem) === "null" && (await seen("b")).length === 4, "see what the building decided");
    await sync("b");
    await link("b", false, true);
    told.push(await take("b"));
    out.alone = said(told.slice(-1));
    // Back in the building, and the way out still gone.
    await link("b", false);
    await until(async () => (await seen("box")).length === 5, "hear what was done where nothing was in reach");
    told.push(await take("a"));
    out.after = said(told.slice(-1));
  } else if (what === "late") {
    await link("a", false, true);
    told.push(await take("a"));
    await link("box", true);
    await until(() => way.told, "tell the origin of the rest");
    await link("a", false);
    await until(async () => (await seen("box")).length === 5, "hear what was done where nothing was in reach");
    way.on();
  } else if (what === "gone") {
    // (It has a copy of what the machine decided, for whoever comes next.)
    await until(async () => (await seen("a")).length === 4, "see what the building decided");
    await sync("a");
    out.handheld = await shows("a"), out.machine = await shows("box");
    listener.gone = new Set(["first"]);
    told.push(await take("a"));
    out.alone = `${said(told.slice(-1))}: ${await shows("a")}`;
    listener.gone = new Set();
    await until(async () => (await status("a")).first[0].asked && (await seen("box")).length === 5, "hear what was done where the machine was not in reach");
    out.back = await shows("a");
  } else if (what === "unheard" || what === "parted") {
    await until(async () => JSON.stringify((await status("a")).problem) === "null" && (await seen("a")).length === 4, "see what the building decided");
    await sync("a");
    listener.loses = () => true;
    told.push(await take("a"));
    out.alone = said(told.slice(-1));
    out.both = [(await looks("box")).taken.length, (await looks("a")).taken.length].join(", ");
    if (what === "unheard") {
      // They reach each other again, and the way out is still gone.
      listener.loses = null;
      await until(async () => (await status("a")).first[0].asked && (await status("a")).problem === null, "ask the machine again");
      await until(async () => (await Promise.all(["box", "a", "b"].map(looks))).every((it) => it.taken.length === 5 && it.rung === 5), "count it once, all three").catch(() => {});
      out.counted = (await Promise.all(["box", "a", "b"].map(looks))).map((it) => it.rung).join(", ");
    }
  } else if (what === "hands") {
    // Another machine of the building answers for the one that decides, and has not taken it over yet. (Whoever waited for
    // that would wait for up to 40 s. A computer that is busy with much else may take some of its own.)
    const atOnce = 15_000;
    listener.moves = true;
    const began = Date.now(), waits = take("b");
    await wait(0.5);
    out.looks = (await seen("b")).length > 0 && Date.now() - began < atOnce;
    await wait(3);
    listener.moves = false;
    told.push(await waits);
    out.waited = Date.now() - began > 3000;
    out.after = said(told.slice(-1));
    // The origin can be asked again, and does not know yet what the machine decided: it is waited for.
    listener.moves = true;
    await link("b", true);
    const waits2 = take("b");
    await wait(2);
    listener.moves = false;
    told.push(await waits2);
    out.next = said(told.slice(-1));
    // Once the origin has been told everything, it is as good, and there at once.
    for (const node of all) await link(node, true);
    await settled(...all);
    await sync("b");
    told.push(await take("b"));
    listener.moves = true;
    const asked = Date.now();
    told.push(await take("b"));
    out.direct = Date.now() - asked < atOnce;
    listener.moves = false;
  } else if (what === "still") {
    // (Both know what the machine decided.)
    for (const node of ["a", "b"]) await sync(node);
    process.kill(-programs.box.child.pid, "SIGSTOP");
    // (Whoever is back asks the machine at once, and hears nothing until it goes on.)
    const links = ["a", "b"].map((node) => link(node, true)), began = Date.now();
    await until(async () => (await status("b")).behind, "the handheld turns to the origin again");
    let waits = true;
    const turn = take("b").finally(() => { waits = false; });
    out.looks = (await seen("a")).length;
    await wait(10 - (Date.now() - began) / 1000);
    out.waited = waits;
    out.origin = said((await origin()).taken);
    process.kill(-programs.box.child.pid, "SIGCONT");
    told.push(await turn);
    out.after = said(told.slice(-1));
    await Promise.all(links);
  } else if (what === "handed") {
    // By the time the second address has said so, the first has the machine again, and what the handheld
    // looks at meanwhile is answered there.
    listener.hands = true;
    told.push(await take("b"));
    out.after = said(told.slice(-1));
    told.push(await take("a"));
    out.next = said(told.slice(-1));
  } else if (what === "returned") {
    listener.gone = new Set(["first"]);
    told.push(await take("a"), await take("b"));
    out.after = said(told.slice(-2));
  } else if (what === "unmet") {
    listener.gone = new Set(["first"]);
    listener.moves = "second";
    await link("b", true);
    const waits = take("b");
    await wait(3);
    listener.moves = false;
    told.push(await waits, await take("a"));
    out.after = said(told.slice(-2));
  } else if (what === "stays") {
    // (What others did it knows as far as its last copy goes.)
    await sync("a");
    let gone = false;
    listener.loses = async () => {
      if (gone) return true;
      gone = (await seen("box")).length > 4;
      return false;
    };
    told.push(await take("a"));
    await until(async () => !(await status("a")).first[0].asked, "find out that the machine is not there");
    out.sees = said(await seen("a")), out.ring = (await looks("a")).rung;
    told.push(await take("a"));
    out.alone = said(told.slice(-1));
    listener.loses = null;
    await until(async () => (await status("a")).first[0].asked && (await seen("box")).length === 6, "tell the machine what was done without it");
  } else if (what === "broken") {
    await breaks("box");
  } else if (what === "spare") {
    await breaks("box");
    await tells("spare", 1, 3);
    out.heard = said(await seen("spare"));
    told.push(await take("b"));
    out.spare = said(told.slice(-1));
  } else if (copied) {
    // Two quick taps, in one request.
    const taps = { scope: "main", asks: ["one", "two"].map((key) => ({ key, method: "POST", path: "/turns", body: JSON.stringify({ for: "b" }) })) };
    told.push(...(await well(api("POST", `/@${app}-b/${app}/_together`, taps, at("b"), { authorization: "Bearer key-of-somebody" }))).answers.map(({ answer }) => answer));
    // The machine does this one. Its answer never comes, and by then the other one has a copy with that in it.
    let gone = false, going = null;
    const goes = async () => {
      await sync("spare");
      gone = true;
      if (what !== "apart") await breaks("box");
      if (what !== "outside") return;
      await link("spare", false, true);
      await link("a", true);
    };
    listener.loses = async (spare) => {
      if (gone) return true;
      if (spare || !going && (await seen("box")).length < 7) return false;
      await (going ??= goes());
      return true;
    };
    const unheard = await api("POST", `/@${app}-a/${app}/main/turns`, { for: "a" }, at("a"), { authorization: "Bearer key-of-somebody" });
    if (what === "outside") told.push(unheard.body);
    else {
      await tells("spare", 1, 6);
      out.second = said(await seen("spare")), out.rings = [(await looks("spare")).rung];
      told.push(await take("b"));
    }
    if (what === "copied") {
      await hears("third");
      await breaks("spare");
      await tells("third", 2, 7);
      out.third = said(await seen("third")), out.rings.push((await looks("third")).rung);
      told.push(await take("a"));
      out.after = said(told.slice(-1));
    } else if (what === "apart") {
      listener.loses = null;
      await tells("box", 0, 7);
      // (What the other machine counted comes with a handheld's next question.)
      await until(async () => (await looks("box")).rung === 8, "hear what the other machine counted").catch(() => {});
      out.first = said(await seen("box")), out.rings.push((await looks("box")).rung);
      told.push(await take("a"));
      out.after = said(told.slice(-1));
    }
    if (out.rings) out.rings = out.rings.join(", ");
    // What came of it, for whoever pressed once and does no more: they were told that it was done, or, had all of that taken longer
    // than they wait, what their own device did.
    const { id = unheard.headers["x-appd-pending"] } = unheard.body;
    out.unheard = unheard.status;
    later = async (taken) => {
      const { changes } = await well(api("GET", `/@${app}-a/${app}/main/_changes`, undefined, at("a"), { authorization: "Bearer key-of-somebody" }));
      const it = changes.find((one) => one.id === id);
      return it && [it.state, same([it.answer], taken, ["turn"])].join(", ");
    };
  } else if (what === "again") {
    // Everything that was recorded, sent to the same machine once more. (Not what is still on its way: that
    // would be the first time.)
    const asked = listener.messages.filter((m) => m.became);
    const codes = await Promise.all(asked.map(async ({ body }) => (await (await fetch(mesh("box"), { method: "POST", headers: { "content-type": "application/json" }, body })).json()).error?.code ?? "answered"));
    out.first = ["NOT_ENROLLED", "answered"].filter((became) => asked.some((m) => m.became === became)).join(", ");
    out.again = [...new Set(codes)].sort().join(", ");
    out.box = said(await seen("box"));
  } else if (what === "heard") {
    const bytes = listener.passed.join("\n");
    out.read = ["key-of-somebody", "/turns", "authorization", told[2].receipt].filter((one) => bytes.includes(one) || bytes.includes(Buffer.from(one).toString("base64").replace(/=+$/, "").slice(0, -1)));
    out.passed = listener.passed.length > 10;
    // Changed on the way it is nothing: the handheld goes on as if nobody were there.
    listener.changes = true;
    told.push(await take("a"));
    out.changed = (await status("a")).first[0].asked;
    listener.changes = false;
  }
  const broken = { broken: ["box"], spare: ["box"], copied: machines, outside: ["box"] }[what] ?? [], back = all.filter((node) => !broken.includes(node));
  for (const node of back) await link(node, true);
  const { taken, rung } = await settled(...back);
  Object.assign(out, { settled: taken.length, rung, same: same(told, taken, back.includes("box") && !["heard", "late"].includes(what) ? [] : ["turn"]) });
  if (copied) {
    if (what !== "outside") out.later = await later(taken);
    for (const node of back) await sync(node);
    out.everywhere = (await Promise.all(back.map(looks))).every((has) => JSON.stringify([has.taken, has.rung]) === JSON.stringify([taken, rung]));
  }
  show(out);
}
listener?.close();
way?.server.close();
process.exit(0);
