#!/usr/bin/env node
// The edge servers of one building (framework/server/edge/) under a cloud, with handhelds that ask them, and a
// screen in the building that is opened there: started, worked at while the way out of the building is gone, broken
// meanwhile, and what the cloud has in the end compared with what people were told. A building has three servers,
// or one (--servers 1).
//
//   node acceptance/cloud/edge-servers.mjs try <case>... [--servers 1] [--seconds 50] [--abrupt] [--from <image>] [--built]    each case in a building of its own, at once
//   node acceptance/cloud/edge-servers.mjs down [<app> <scope>]             remove every building this started, or one
//
// Or servers that stay, for a scope of an application that runs (examples/mission/machines.mjs):
//
//   node acceptance/cloud/edge-servers.mjs up <app> <scope>                 enrolled as {app}-{scope}; says their addresses
//   node acceptance/cloud/edge-servers.mjs line <app> <scope> --off | --on  what they send to the cloud is lost, or not any more
//   node acceptance/cloud/edge-servers.mjs lose <app> <scope>               the one that has the node loses its power
//   node acceptance/cloud/edge-servers.mjs back <app> <scope>               and whichever has none has it again
//
//   steady   nothing happens but that the way out goes, and comes back
//   silent   the same, but nobody is refused: what is sent out of the building is never answered
//   kill     the server that has the node loses its power, and comes back; and once the way out is back,
//            the one that has it then
//   crash    the program that has the node dies, three times over; its server and its store stay
//   anew     the container of the server that has the node is gone, with all that was on its own disk, and there is
//            another in its place; its store stays
//   cut      the server that has the node cannot reach the other two, and then can
//   half     what that server sends the others is lost, and what they send it arrives
//   power    all lose their power at once, and come back
//   file     an operator puts another file with the systems outside on one server after another while people print: another printer, and another key. In
//            between one of them has a file that is not in order, and the program that has the node dies. And their login for the store changes, which
//            they have from a file as well: the one before is taken away
//   update   each is given another image, one after another (with --from an older one: that is what they begin with)
//   (`cut-2` is `cut` once more, in another building.)
//
// It needs a cloud (`mise run cloud`, or `mise run serve`) and Docker, and at most three cases at a time. The handhelds' program is
// built first, unless it is said (`--built`) that this was done already.
//
// Handhelds (`appd-edge`) take turns (acceptance/test-components/turns): a turn is one person's, which only
// somebody who knows of all of them can see to. Asked of the building afterwards: whatever somebody was
// told is with the cloud, once, and as they were told it. A handheld keeps what it was told as well. Where nobody answered it for as
// long as it waits, a handheld gives a turn alone, which may be another in the end (ADR 79): those are counted by themselves (`alone`).
// But one that goes on alone while the servers answer everybody else is wrong. What is done at
// the screen only the servers have until the cloud does: that it arrives there says that they lost nothing.
// Asked of the store all along: whoever says "only if it is as I saw it" is told the truth. Several writers add
// their mark to the same few objects that way, through all the machines.
import { execFile, spawn } from "node:child_process";
import { createHash, createHmac, randomBytes, randomUUID } from "node:crypto";
import { createServer as answers } from "node:http";
import { createConnection, createServer } from "node:net";
import { join } from "node:path";
import { parseArgs, promisify } from "node:util";
import { again, docker, dockerWith } from "../../framework/cli/docker.mjs";
import { IMAGE, image } from "../../framework/cli/image.mjs";
import { DEFAULT_URL, ROOT, api, placeAmong } from "../host.mjs";

const { values: flags, positionals: [command, ...cases] } = parseArgs({ args: import.meta.main ? process.argv.slice(2) : [], allowPositionals: true, options: { servers: { type: "string", default: "3" }, seconds: { type: "string", default: "50" }, abrupt: { type: "boolean" }, built: { type: "boolean" }, from: { type: "string" }, on: { type: "boolean" }, off: { type: "boolean" } } });
const run = promisify(execFile), SECONDS = Number(flags.seconds), HANDHELDS = 6, MACHINES = [1, 2, 3].slice(0, Number(flags.servers)), ONE = MACHINES.length === 1, PREFIX = "appd-edge-";
/** The image the servers are given while people work. (The name of the first may say a version itself.) */
const NEXT = `${IMAGE}${/:[^/]*$/.test(IMAGE) ? "-" : ":"}next`;
/** What a building is started from: one server, and what makes it three. One to be broken has its stores in memory, or a slow disk of the
 *  machine this runs on would say more than what happens to the servers. (building.yaml) */
const FILES = ["compose.yaml", ...(ONE ? [] : ["compose.three.yaml"])].flatMap((file) => ["-f", join(ROOT, "framework/server/edge", file)]);
const IN_MEMORY = ["building.yaml", ...(ONE ? [] : ["building.three.yaml"])].flatMap((file) => ["-f", join(import.meta.dirname, file)]);
const wait = (ms) => new Promise((on) => setTimeout(on, ms));
/** The shells that stay in the containers and have nothing to do now, by the container's name. Having Docker start a program
 *  costs far more than what is asked with it, and the servers here are asked something several times a second. */
const shells = new Map(), quoted = (word) => `'${String(word).replaceAll("'", `'\\''`)}'`;
class Shell {
  said = ""; wrong = "";
  constructor(name) {
    this.name = name; this.child = spawn("docker", ["exec", "-i", name, "sh"], { stdio: ["pipe", "pipe", "pipe"] });
    this.child.stdin.on("error", () => {});
    this.child.stderr.on("data", (d) => { this.wrong += d; });
    this.child.stdout.setEncoding("utf8").on("data", (d) => { this.said += d; const end = /\x1e(\d+)\n$/.exec(this.said); if (end) this.#answers(Number(end[1]), this.said.slice(0, end.index)); });
    this.child.on("error", (e) => this.#ends(e.message)).on("close", () => this.#ends(this.wrong.trim() || `${name} is gone`));
  }
  /** Nothing is waited for because of one that has nothing to do. */
  #stays(on) { for (const it of [this.child, this.child.stdin, this.child.stdout, this.child.stderr]) it[on ? "ref" : "unref"](); }
  #answers(code, said) {
    const { on, off } = this.waits; this.waits = null; this.said = ""; this.#stays(false); shells.set(this.name, [...(shells.get(this.name) ?? []), this]);
    if (code) off(new Error(said.trim() || `it ended with ${code}`)); else on(said.trim());
  }
  #ends(why) { shells.set(this.name, (shells.get(this.name) ?? []).filter((one) => one !== this)); this.waits?.off(Object.assign(new Error(why), { stderr: why })); this.waits = null; }
  ask(command) { this.#stays(true); return new Promise((on, off) => { this.waits = { on, off }; this.child.stdin.write(`${command.map(quoted).join(" ")} 2>&1 </dev/null; printf '\\036%d\\n' $?\n`); }); }
}
/** Run a command in a container: what it says. (Many may wait for one that is cut off, and nobody else waits for them.) */
const within = (name, ...command) => again(() => (shells.get(name)?.pop() ?? new Shell(name)).ask(command));
/** Run a script in the networks of these containers, `[name, script]`: all at once, from the machine they run on, as a
 *  cloud's distances are made (Dockerfile). One that does not run has no network, and is left out. */
async function inNetworks(each) {
  const at = (await docker("inspect", "--format", "{{.State.Pid}}", ...each.map(([name]) => name))).split("\n");
  const told = each.flatMap(([, script], i) => (at[i] === "0" ? [] : [at[i], script]));
  await docker("build", "-q", "-t", "appd-lines", import.meta.dirname);
  if (told.length) await docker("run", "--rm", "--network", "none", "--pid", "host", "--privileged", "appd-lines",
    "sh", "-c", 'while [ $# -gt 0 ]; do nsenter -t "$1" -n sh -c "$2" & all="$all $!"; shift 2; done; for one in $all; do wait $one || exit 1; done', "lines", ...told);
}
async function until(what, ok, seconds = 90) {
  let last; for (const end = Date.now() + seconds * 1000; Date.now() < end; await wait(250)) { try { const v = await ok(); if (v) return v; } catch (e) { last = e; } }
  throw new Error(`${what}: not after ${seconds} s${last ? ` (${last.message})` : ""}`);
}
const well = async (asked) => { const r = await asked; if (r.status >= 300) throw new Error(`${r.status} ${JSON.stringify(r.body).slice(0, 300)}`); return r.body; };

/** The way out of a building: everything in it reaches the cloud through here, until it is cut. */
class Way {
  #open = new Set(); down = false;
  constructor(silent) {
    const cloud = new URL(DEFAULT_URL); this.silent = silent;
    this.server = createServer((from) => {
      if (this.down && this.silent) { this.#open.add(from); from.on("error", () => {}).on("close", () => this.#open.delete(from)); return; }
      if (this.down) return from.destroy();
      const to = createConnection({ host: cloud.hostname, port: Number(cloud.port || 80) });
      for (const [a, b] of [[from, to], [to, from]]) { this.#open.add(a); a.pipe(b); a.on("error", () => b.destroy()).on("close", () => { this.#open.delete(a); b.destroy(); }); }
    });
  }
  async open() { await new Promise((on) => this.server.listen(0, "127.0.0.1", on)); return (this.port = this.server.address().port); }
  cut() { this.down = true; for (const one of this.#open) if (this.silent) one.unpipe().pause(); else one.destroy(); }
  // What was said into the silence is lost: whoever still waits for an answer hears that it ended.
  mend() { for (const one of this.#open) one.destroy(); this.down = false; }
  close() { this.down = true; for (const one of this.#open) one.destroy(); this.server.close(); }
}

/** Two printers that stand in a building, each with a key. A slip takes a second and a half, and whoever asks again under the same name hears the same. */
class Printers {
  /** Every slip by its name: at which printer, for whom, and since when. */
  slips = new Map(); wrong = [];
  constructor() {
    this.server = answers(async (asked, said) => {
      const [, at] = asked.url.split("/"), name = asked.headers["idempotency-key"], since = Date.now(); let body = ""; for await (const piece of asked) body += piece;
      const slip = { at, who: JSON.parse(body).who, since }, had = this.slips.get(name);
      if (asked.headers.authorization !== `Bearer key-of-${at}`) this.wrong.push(`the ${at} printer was asked with another key than its own`);
      if (had && (had.at !== at || had.who !== slip.who)) this.wrong.push(`${had.who}'s slip came out at the ${had.at} printer, and was asked for at the ${at} one as well`);
      if (!had) this.slips.set(name, slip);
      await wait(1500);
      said.writeHead(201, { "content-type": "application/json" }).end(JSON.stringify({ printed: slip.who }));
    });
  }
  async open() { await new Promise((on) => this.server.listen(0, on)); return (this.port = this.server.address().port); }
  close() { this.server.closeAllConnections(); this.server.close(); }
  /** What an operator writes into the file on a server of the building, so that it prints there. */
  file = (at) => JSON.stringify({ printer: { url: `http://host.docker.internal:${this.port}/${at}`, key: `key-of-${at}` } });
}

const CALM = "tc qdisc del dev eth0 root 2>/dev/null; true";
class Building {
  /** One to be broken, with an application and a way out of its own; or one that stays, for a scope of `app`. */
  constructor(name, app, scope = "main") {
    this.breaks = !app; app ??= `building-${name}-${randomBytes(3).toString("hex")}`;
    this.name = name; this.app = app; this.scope = scope; this.project = PREFIX + name; this.at = {}; this.heard = []; this.renewed = []; this.replaced = []; this.way = new Way(/^(one-)?silent/.test(name)); this.printers = /^(one-)?file/.test(name) ? new Printers() : null;
    this.env = { ...process.env, ...Object.fromEntries(MACHINES.map((m) => [`IMAGE_${m}`, flags.from ?? IMAGE])), PLACE: name, APP: app, SCOPES: scope, ALLOW_PLAIN_HTTP: "1", STORE_ID: "edge", STORE_SECRET: randomBytes(20).toString("hex"), SERVERS_KEY: randomBytes(32).toString("hex"), ...(this.printers && { APPD_SECRET: "opens-nothing" }) };
  }
  compose = (...a) => dockerWith({ env: this.env }, "compose", "-p", this.project, ...FILES, ...(this.breaks ? IN_MEMORY : []), ...a);
  box = (what, m) => `${this.project}-${what}-${m}-1`;
  /** Where the stores answer: a container that starts again is given another port on this machine. */
  async find() {
    await Promise.all(MACHINES.map(async (m) => { const said = await docker("port", this.box("store", m), "9000").catch(() => ""); this.at[`store${m}`] = said ? `http://${said.split("\n")[0]}` : null; }));
  }
  server = (m) => `http://127.0.0.1:${this.env[`PORT_${m}`]}`;
  /** What a server's own machine may ask of the node. */
  inside = async (m, path, method = "GET", seconds = 8) => JSON.parse(await within(this.box("appd", m), "curl", "-sS", "-m", String(seconds), "-X", method, `http://127.0.0.1:8790${path}`));
  /** The node hears what the cloud decided, and tells it what it did itself. It answers when that is done: it
   *  asks the cloud several things one after another, and on a busy machine each of them takes a while. */
  sync = (m) => this.inside(m, "/_edge/nodes/default/sync", "POST", 60);
  /** Which server has the node. */
  has = (among = MACHINES) => until(`${this.name}: a server that has the node`, async () => Number(/\d+$/.exec((await Promise.any(among.map((m) => this.inside(m, "/_health")))).has)?.[0]), 60);

  async up() {
    await well(api("PUT", `/_admin/apps/${this.app}/composition`, { scopes: { main: { components: { turns: { artifact: "turns@1.0.0" }, ...(this.printers && { desk: { artifact: "roaming-lookout@1.0.0", config: { outside: { printer: { idempotent: true } } } } }) } } } }));
    await this.printers?.open();
    await this.servers(await this.way.open(), "servers"); await this.people();
  }
  /** They are started, and enrolled by the operator of the application. */
  async servers(port, node) {
    this.env.ORIGIN = `http://host.docker.internal:${port}`;
    // One of this name that was stopped halfway may have left its stores, and what is enrolled in them.
    await this.compose("down", "-v", "--remove-orphans", "-t", "1").catch(() => {});
    // The addresses the handhelds are given stay the servers' own.
    for (const m of MACHINES) { const s = createServer(); await new Promise((on) => s.listen(0, "127.0.0.1", on)); this.env[`PORT_${m}`] = String(s.address().port); await new Promise((on) => s.close(on)); }
    await this.compose("up", "-d"); await this.find();
    if (this.printers) await this.logins("first");
    // The operator enrols what the servers are, together, by the key it made for itself.
    const key = await until(`${this.name}: the servers' node`, async () => (await (await fetch(`${this.server(1)}/_mesh/default`)).json()).key);
    await well(api("PUT", `/_admin/apps/${this.app}/nodes/${node}`, { key, scopes: [this.scope], ...(this.printers && { asks: ["printer"] }) }));
    await until(`${this.name}: the servers have the application`, async () => (await this.sync(1)).components?.length);
    if (!this.printers) return;
    await Promise.all(MACHINES.map((m) => this.sets(m, this.printers.file("old"))));
    await until(`${this.name}: the servers know where the printer is`, async () => (await this.inside(await this.has(), "/_edge/nodes/default")).asks?.printer);
  }
  /** The handhelds, one program with several nodes in it, each told of all the servers. */
  async people() {
    this.hands = await new Promise((on, off) => {
      const child = spawn(join(ROOT, "target/release/appd-edge"), ["serve", "--port", "0"], { stdio: ["ignore", "ignore", "pipe"] }); let said = "";
      child.stderr.on("data", (d) => { said += d; const url = /listening on (\S+)\n/.exec(said)?.[1]; if (url) on({ child, url }); for (const line of String(d).split("\n").filter((l) => /any more/.test(l))) this.heard.push({ at: Date.now(), line: line.slice(0, 260) }); }); child.on("exit", () => off(new Error(said)));
    });
    this.handhelds = Array.from({ length: HANDHELDS }, (_, i) => `hand-${i + 1}`);
    await Promise.all(this.handhelds.map(async (node, i) => {
      const first = MACHINES.map((_, k) => `${this.server(MACHINES[(i + k) % MACHINES.length])}/_mesh/default`);
      const { key } = await well(api("PUT", `/_edge/nodes/${node}`, { origin: `http://127.0.0.1:${this.way.port}`, app: this.app, scopes: ["main"], first }, this.hands.url));
      await well(api("PUT", `/_admin/apps/${this.app}/nodes/${node}`, { key, scopes: ["main"] }));
    }));
    for (let i = 0; i < 2; i++) { await this.sync(1); await Promise.all(this.handhelds.map((node) => well(api("POST", `/_edge/nodes/${node}/sync`, {}, this.hands.url)))); }
    await until(`${this.name}: every handheld asks the servers`, async () => (await Promise.all(this.handhelds.map((node) => this.hand(node)))).every((s) => s.first.some((one) => one.asked) && s.components.length));
  }
  hand = (node, what = "") => well(api("GET", `/_edge/nodes/${node}${what}`, undefined, this.hands.url));
  /** What a handheld has yet to hear of: what it did itself, and its copies of what the servers took. */
  waits = async (node) => ({ ...await this.hand(node), left: (await this.hand(node, "/outbox")).requests.filter((it) => it.state === "pending").length });
  /** Somebody at the screen, which one of the servers answers. */
  async screen(m, path, body, key) {
    const said = (await within(this.box("appd", m), "curl", "-sS", "-m", "8", "-w", "\\n%{http_code}", "-H", "content-type: application/json", "-H", `idempotency-key: ${key}`, "-d", JSON.stringify(body), `http://127.0.0.1:8790${path}`)).split("\n");
    return { status: Number(said.pop()), headers: {}, body: JSON.parse(said.join("\n")) };
  }
  /** Everything is with the cloud once nobody in the building has anything left to tell it. What is about the
   *  same thing goes one after another, which takes as long as the machine this runs on is busy: so it is waited
   *  for while any of it arrives, and not a minute longer. It says how long at most nothing did, and what a node said of that. */
  async told() {
    const stood = { ms: 0, why: "" };
    for (let least = Infinity, since = Date.now(), why = "", all = []; ; await wait(250)) {
      // (The one that has it may be between two of them: then nobody answers, or it says that it is.)
      try { const server = await this.inside(await this.has(), "/_edge/nodes/default"); if (!server.outbox) why = server.error?.message ?? why; else all = [...await Promise.all(this.handhelds.map(this.waits)), { ...server, left: server.outbox.pending }]; } catch { /* asked again */ }
      const left = all.reduce((n, s) => n + s.left, 0);
      why = all.find((s) => s.problem)?.problem ?? why;
      if (Date.now() - since > stood.ms) Object.assign(stood, { ms: Date.now() - since, why });
      if (all.length && !left && all.every((s) => s.link === "up") && !all.at(-1).problem) return `${(stood.ms / 1000).toFixed(1)} s${stood.why && `: ${stood.why}`}`;
      if (all.length && left < least) { least = left; since = Date.now(); why = ""; }
      if (Date.now() - since > 60_000) throw new Error(`${this.name}: for a minute the cloud was told nothing more: ${all.map((s) => `${s.node} has ${s.left} left, its link is ${s.link}${s.problem ? ` (${s.problem})` : ""}`).join("; ") || "nobody says what is left"}`);
    }
  }
  async down() { this.hands?.child.removeAllListeners("exit"); this.hands?.child.kill("SIGKILL"); this.way.close(); this.printers?.close(); await this.compose("down", "-v", "--remove-orphans", "-t", "1").catch(() => {}); }

  async s3(m, method, path, { body = "", headers = {}, ms = 8000 } = {}) {
    // (Docker may not have known where it answers when all were asked for: one that starts gets its port a little later.)
    if (!this.at[`store${m}`]) await this.find();
    const url = new URL(path, this.at[`store${m}`]), now = new Date().toISOString().replace(/[-:]|\.\d+/g, ""), day = now.slice(0, 8);
    const hash = (v) => createHash("sha256").update(v).digest("hex"), mac = (k, v) => createHmac("sha256", k).update(v).digest();
    const all = { host: url.host, "x-amz-content-sha256": hash(body), "x-amz-date": now, ...headers }, names = Object.keys(all).sort(), scope = `${day}/us-east-1/s3/aws4_request`;
    const asked = [method, url.pathname, "", ...names.map((n) => `${n}:${all[n]}`), "", names.join(";"), all["x-amz-content-sha256"]].join("\n");
    const key = ["us-east-1", "s3", "aws4_request"].reduce(mac, mac(`AWS4${this.env.STORE_SECRET}`, day));
    const authorization = `AWS4-HMAC-SHA256 Credential=${this.env.STORE_ID}/${scope}, SignedHeaders=${names.join(";")}, Signature=${createHmac("sha256", key).update(["AWS4-HMAC-SHA256", now, scope, hash(asked)].join("\n")).digest("hex")}`;
    const { host, ...sent } = all;
    const r = await fetch(url, { method, headers: { ...sent, authorization }, body: method === "PUT" ? body : undefined, signal: AbortSignal.timeout(ms) });
    return { status: r.status, etag: r.headers.get("etag"), text: await r.text() };
  }

  // -------------------------------------------------------------- what happens to it
  lose = (m) => docker("kill", this.box("store", m), this.box("appd", m));
  crash = (m) => within(this.box("appd", m), "sh", "-c", "kill -KILL $(pidof workerd)");
  /** An operator puts this file on a server: the one with the systems outside, or another. */
  sets = (m, text, file = "/outside/outside.json") => within(this.box("appd", m), "sh", "-c", 'umask 077; printf %s "$1" > "$2.new" && mv "$2.new" "$2"', "sh", text, file);
  /** The store has one more login, which an operator puts on each server; and then this one no more, if there was one before. */
  async logins(name, before) {
    const secret = randomBytes(20).toString("hex"), asks = (m, who, ...more) => within(this.box("appd", m), "curl", "-fsS", "-m", "8", "--aws-sigv4", "aws:amz:us-east-1:s3", "--user", who, ...more), root = `${this.env.STORE_ID}:${this.env.STORE_SECRET}`;
    const admin = "http://store-1:9000/rustfs/admin/v3";
    await until(`${this.name}: the store gives out a login`, () => asks(1, root, "-X", "PUT", `${admin}/add-service-accounts`, "-H", "content-type: application/json", "-d", JSON.stringify({ accessKey: name, secretKey: secret, name, description: "", expiry: null })));
    await Promise.all(MACHINES.map(async (m) => {
      await until(`${this.name}: the store on ${m} knows ${name}`, async () => { await asks(m, `${name}:${secret}`, "-o", "/dev/null", `http://store-${m}:9000/appd?list-type=2&max-keys=1`); return true; });
      await this.sets(m, `AWS_ACCESS_KEY_ID=${name}\nAWS_SECRET_ACCESS_KEY=${secret}\n`, "/login/bucket");
    }));
    if (!before) return;
    await until(`${this.name}: every server says that it goes by the new login`, async () => (await Promise.all(MACHINES.map((m) => docker("logs", this.box("appd", m))))).every((log) => log.includes("it goes by the new login")));
    await wait(1000);
    await asks(1, root, "-X", "DELETE", `${admin}/delete-service-accounts?accessKey=${before}`);
  }
  /** Whoever looks after the servers sees this of that file. */
  sees = (what) => until(`${this.name}: the node says ${what}`, async () => what.test((await this.inside(await this.has(), "/_edge/nodes/default")).problem ?? ""), 30);
  /** It is gone without a word, with its own disk, and so is what it was: another starts, and has only the store. */
  async anew(m) { await docker("rm", "-f", this.box("appd", m)); await docker("volume", "rm", `${this.project}_state-${m}`); await this.compose("up", "-d", "--no-deps", `appd-${m}`); }
  async back(...all) { await docker("start", ...all.flatMap((m) => [this.box("store", m), this.box("appd", m)])); await this.find(); }
  /** What the containers of these send to those is lost on the way: several, `[from, to]`, at once. */
  async drop(...ways) {
    const boxes = (all) => all.flatMap((m) => [this.box("store", m), this.box("appd", m)]), all = boxes(MACHINES);
    const ips = (await docker("inspect", "-f", "{{range .NetworkSettings.Networks}}{{.IPAddress}}{{end}}", ...all)).split("\n"), ip = (c) => ips[all.indexOf(c)];
    await this.net(ways.flatMap(([from, to]) => boxes(from).map((c) => [c, boxes(to).map(ip)])));
  }
  /** What a container sends to these addresses is lost: `[container, addresses]`. */
  net = (each, only = "") => inNetworks(each.map(([c, far]) => [c, [CALM, "tc qdisc add dev eth0 root handle 1: prio bands 4 priomap 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0", "tc qdisc add dev eth0 parent 1:4 handle 40: netem loss 100%", ...far.map((a) => `tc filter add dev eth0 parent 1: protocol ip prio 1 u32 match ip dst ${a}/32${only} flowid 1:4`)].join(" && ")]));
  /** (One that has no power has no network either: it starts with a whole one.) */
  mend = () => inNetworks(MACHINES.flatMap((m) => ["store", "appd"].map((w) => [this.box(w, m), CALM])));
  /** Another image, for one of them: it is stopped, which hands over what it has, and one of the new kind
   *  takes its place. Its store is stopped and started as well, as it is for a new kernel, say. */
  async renew(m, tag) {
    const began = Date.now(), steps = [], took = (what) => steps.push(`${what} ${((Date.now() - began) / 1000).toFixed(1)}`);
    await docker("stop", "-t", "30", this.box("appd", m)); took("appd stopped"); await docker("stop", "-t", "30", this.box("store", m)); took("its store too");
    // (Docker may not know yet at which port one is that has just started.)
    await docker("start", this.box("store", m)); await until(`${this.name}: where the stores answer`, async () => { await this.find(); return MACHINES.every((o) => this.at[`store${o}`]); });
    // As RustFS says it is to be done: it is ready, and the others have it among theirs again.
    await until(`${this.name}: the store on ${m}`, async () => (await fetch(`${this.at[`store${m}`]}/health/ready`, { signal: AbortSignal.timeout(2000) })).ok);
    await until(`${this.name}: the others see ${m}`, async () => (await Promise.all(MACHINES.filter((o) => o !== m).map(async (o) => (await (await fetch(`${this.at[`store${o}`]}/health/ready`, { signal: AbortSignal.timeout(2000) })).json()).details?.storage?.unavailableDrives ?? []))).every((u) => !(Array.isArray(u) ? u.length : u)));
    took("the store ready"); this.env[`IMAGE_${m}`] = tag;
    const old = Date.now(); await this.compose("up", "-d", "--no-deps", `appd-${m}`); took("appd started"); this.replaced.push([old, Date.now()]);
    await until(`${this.name}: appd on ${m}`, async () => (await within(this.box("appd", m), "curl", "-sS", "-m", "2", "-o", "/dev/null", "-w", "%{http_code}", "http://127.0.0.1:7000/ready")) === "200"); took("ready");
    this.renewed.push(`server ${m} from ${new Date(began).toISOString().slice(11, 21)}, seconds until: ${steps.join(", ")}`);
  }
}

/** How long somebody may wait: for the lease of a server that is gone (twenty seconds) and then some, but not where only
 *  its program died, since whoever keeps one running there says so. Where none is lost, for one question that is not answered.
 *  Where there is one server and it is away, who is at the screen waits until it is back. Given another image it is back
 *  soon: it does not stay for the nine seconds in which others would notice, for there are none (framework/server/keeper.sh). What
 *  Docker takes to replace the container is not counted there: nothing of appd runs meanwhile, and it was one second in one run and eleven in another. */
const WAITS = { kill: 40, crash: 10, file: 3, anew: 40, cut: 40, half: 40, power: 40, steady: 2, silent: 5, update: ONE ? 8 : 3 };
/** What happens in each case, by what share of its time has passed. The way out is gone from 0.08 to 0.72. */
const HAPPENS = {
  steady: async () => {}, silent: async () => {},
  kill: async (b, at) => { await at(0.15); const m = await b.has(); await b.lose(m); await at(0.62); await b.back(m); await at(0.8); const next = await b.has(); await b.lose(next); await at(0.95); await b.back(next); },
  crash: async (b, at) => { for (const share of [0.15, 0.4, 0.8]) { await at(share); await b.crash(await b.has()); } },
  anew: async (b, at) => { await at(0.15); await b.anew(await b.has()); },
  cut: async (b, at) => { await at(0.15); const m = await b.has(), others = MACHINES.filter((o) => o !== m); await b.drop([[m], others], [others, [m]]); await at(0.68); await b.mend(); },
  half: async (b, at) => { await at(0.15); const m = await b.has(); await b.drop([[m], MACHINES.filter((o) => o !== m)]); await at(0.68); await b.mend(); },
  power: async (b, at) => { await at(0.25); await Promise.all(MACHINES.map(b.lose)); await at(0.4); await b.back(...MACHINES); },
  file: async (b, at) => {
    const { file } = b.printers, last = await b.has(), [first, second] = MACHINES.filter((m) => m !== last);
    await at(0.12); if (first) { await b.sets(first, file("new")); await b.sees(/and not on /); }
    await at(0.25); await b.crash(await b.has());
    await at(0.35); await b.sets(second ?? last, file("new").slice(0, -1)); await b.sees(/no JSON|not in order on /);
    await at(0.45); if (second) { await b.sets(second, file("new")); await b.sees(new RegExp(`and not on \\S+ yet`)); }
    // Now all of them have it.
    await at(0.5); b.printers.from = Date.now(); await b.sets(last, file("new"));
    await until(`${b.name}: something comes out at the new printer`, () => [...b.printers.slips.values()].some(({ at }) => at === "new"), 30);
    await b.logins("second", "first");
    // Whoever has the node next begins by both. (While the way out is still gone: one that dies when it is back, and the cloud has yet to hear most of what
    // was done here, is what `crash` is for.)
    await b.crash(await b.has());
  },
  update: async (b, at) => { await at(0.1); for (const m of MACHINES) await b.renew(m, flags.from ? IMAGE : NEXT); },
};

const standingNow = new Set();
async function attempt(as) {
  // As many as this machine holds at a time, whoever else tries one.
  const came = Date.now(), { free } = await placeAmong("buildings", 3), waited = Date.now() - came;
  const [name] = as.split("-"), b = new Building(ONE ? `one-${as}` : as), wrong = [], began = Date.now();
  standingNow.add(b);
  try {
    await b.up(); const upIn = Date.now() - began;
    let start = Date.now(); const at = (share) => wait(Math.max(0, start + share * SECONDS * 1000 - Date.now()));
    let over = false, still = false, asking = 0;
    // ---- the store
    const KEYS = ["a", "b", "c", "d"], marks = Object.fromEntries(KEYS.map((k) => [k, { told: new Map(), refused: new Set(), unknown: new Set(), least: 0 }]));
    const store = { ok: 0, lost: 0, unknown: 0 };
    const read = async (m, k) => {
      const need = marks[k].least, r = await b.s3(m, "GET", `/appd/marks/${k}`);
      if (r.status !== 200 && r.status !== 404) throw new Error(String(r.status));
      const all = r.status === 404 ? [] : r.text.split(" ").filter(Boolean);
      if (all.length < need) wrong.push(`${k} from store ${m}: ${need} marks were confirmed before this was asked, and it has ${all.length}`);
      return { all, etag: r.etag };
    };
    const writer = async (m, i) => {
      for (let n = 0; !over; n++) {
        const k = KEYS[(n + i) % KEYS.length], mark = `${m}${i}-${n}`;
        try {
          const { all, etag } = await read(m, k); let r;
          try { r = await b.s3(m, "PUT", `/appd/marks/${k}`, { body: [...all, mark].join(" "), headers: all.length ? { "if-match": etag } : { "if-none-match": "*" } }); } catch (e) { marks[k].unknown.add(mark); store.unknown++; throw e; }
          if (r.status === 200) { marks[k].told.set(mark, all.length + 1); marks[k].least = Math.max(marks[k].least, all.length + 1); store.ok++; }
          else if (r.status === 412 || r.status === 409) { marks[k].refused.add(mark); store.lost++; } else { marks[k].unknown.add(mark); store.unknown++; await wait(200); }
          await wait(300);
        } catch { await wait(200); }
      }
    };
    // ---- people
    const told = [], said = { waits: [], again: 0, gap: 0, last: Date.now(), pause: null };
    const person = async (node, i, ask) => {
      await wait(i * 1500 / HANDHELDS);
      for (let n = 0; !over; n++) {
        while (still) await wait(20);
        const key = randomUUID(), who = `${node}-${n}`, asked = Date.now(); asking++;
        // Asked again until it is answered, as the same change: what an app's SDK does.
        for (;; said.again++) {
          const r = await ask({ for: who }, key).catch(() => null);
          if (r?.status === 201) { told.push({ ...r.body, asked, took: Date.now() - asked, headers: r.headers }); break; }
          if (Date.now() - asked > 90_000) { wrong.push(`${who} was never answered: ${r?.status} ${JSON.stringify(r?.body)}`); return; }
          await wait(300);
        }
        const now = Date.now(); asking--; said.waits.push({ asked, ms: now - asked }); said.gap = Math.max(said.gap, now - said.last); said.last = now;
        await wait(1500);
      }
    };
    let next = 0;
    // Two who print, each at whichever server is next. (Whatever a node decides alone is promised a number of each sequence that it holds, and so is
    // each slip: the numbers that the servers were given for the tickets have to be enough for all of it.)
    const printed = [];
    const prints = async (who) => {
      for (let n = 0; !over; n++) {
        while (still) await wait(20);
        const key = randomUUID(), slip = `${who}-${n}`, asked = Date.now(); asking++;
        for (;;) {
          const r = await b.screen(MACHINES[next++ % MACHINES.length], `/${b.app}/main/ask`, { system: "printer", path: "/slips", body: { who: slip } }, key).catch(() => null);
          if (r?.status === 201) { printed.push({ slip, took: Date.now() - asked }); break; }
          if (r && r.status !== 503 || Date.now() - asked > 90_000) { wrong.push(`${slip} was not printed: ${r?.status} ${JSON.stringify(r?.body)}`); break; }
          await wait(300);
        }
        asking--; await wait(300);
      }
    };
    const working = [...(b.printers ? [prints("emma"), prints("jo")] : []), ...[...MACHINES.flatMap((m) => [0, 1].map((i) => writer(m, i))),
      ...b.handhelds.map((node, i) => person(node, i, (what, key) => api("POST", `/@${node}/${b.app}/main/turns`, what, b.hands.url, { "idempotency-key": key }))),
      person("screen", 0, (what, key) => b.screen(MACHINES[next++ % MACHINES.length], `/${b.app}/main/turns`, what, key))]];
    await at(0.08);
    // The building's copy of what the cloud decided is about a second behind it, and more on a busy machine.
    // Nobody takes a turn until it has everything, and then the way out goes, so that what is seen here is what
    // the servers do. (With --abrupt they go on, and what the copy lacks is seen too.)
    still = !flags.abrupt;
    if (still) {
      await until(`${name}: nobody is being answered`, () => !asking);
      await until(`${name}: the building has what the cloud decided`, async () => !(await b.sync(1)).error);
    }
    b.way.cut(); still = false; start = Date.now() - 0.08 * SECONDS * 1000;
    await Promise.all([HAPPENS[name](b, at), at(0.72).then(() => b.way.mend())]); await at(1); over = true; await Promise.all(working);

    // ---- what is there now
    await b.find();
    for (const k of KEYS) for (const m of MACHINES) {
      const { all } = await until(`${name}: ${k} from store ${m}`, () => read(m, k)), seen = new Map(all.map((x, i) => [x, i + 1])), t = marks[k];
      if (seen.size !== all.length) wrong.push(`${k}: a mark is there twice`);
      for (const [mark, place] of t.told) if (seen.get(mark) !== place) wrong.push(`${k} on store ${m}: ${mark} was confirmed as number ${place}, and is ${seen.get(mark) ?? "gone"}`);
      for (const mark of t.refused) if (seen.has(mark)) wrong.push(`${k} on store ${m}: ${mark} was refused, and is there`);
    }
    const telling = Date.now(), stood = await b.told();
    const toldIn = Date.now() - telling;
    const { taken, rung } = await well(api("GET", `/${b.app}/main/turns`)), there = new Map(taken.map((t) => [t.receipt, t]));
    // What a server gave, and what a handheld gave with nobody to ask.
    const alone = told.filter((t) => t.headers["x-appd-offline"]), given = told.filter((t) => !alone.includes(t));
    const renumbered = given.filter((t) => there.has(t.receipt) && there.get(t.receipt).turn !== t.turn).length;
    // A handheld that decides alone looks every one and a half seconds whether a server is there. So it does not go on alone where the
    // servers answered others for three seconds, each within one, and one after the other.
    const since = (at) => `${((at - start) / 1000).toFixed(1)} s`, answered = (t) => t.asked + t.took;
    const quick = given.filter((t) => t.took < 1000).sort((x, y) => x.asked - y.asked);
    for (const node of b.handhelds) {
      let first = null;
      for (const t of told.filter((t) => t.for.startsWith(`${node}-`))) {
        first = alone.includes(t) ? first ?? t : null;
        let from = 0, last = 0;
        const stays = first && quick.filter((q) => q.asked > answered(first) && answered(q) < t.asked).some((q) => { if (q.asked - last > 1000) from = q.asked; last = q.asked; return last - from > 3000; });
        if (stays) { wrong.push(`${node} still gave a turn alone at ${since(t.asked)}, as it had since ${since(first.asked)}, and the servers answered the others from ${since(from)} to ${since(last)}`); break; }
      }
    }
    const gone = told.filter((t) => !there.has(t.receipt)), twice = taken.length - there.size;
    for (const t of gone) wrong.push(`${t.for} was told of turn ${t.turn}, and the cloud has not heard of it`);
    if (there.size !== taken.length || taken.length !== told.length) wrong.push(`${told.length} turns were given, and the cloud has ${taken.length}, ${there.size} of them different`);
    if (rung !== told.length) wrong.push(`${told.length} turns were given, and the bell was rung ${rung} times`);
    // With a server left there is one who knows of all of them. With none, each handheld decides alone.
    if (renumbered && (ONE ? ["steady", "silent"].includes(name) : name !== "power")) {
      wrong.push(`${renumbered} people were given another turn than they were told`);
      const logs = (await b.compose("logs", "--no-color", ...MACHINES.map((m) => `appd-${m}`))).split("\n").filter((l) => l.includes("the store took"));
      wrong.push(...logs.map((l) => l.slice(0, 170)).slice(-8));
      wrong.push(...b.heard.filter((h) => h.at > start).slice(0, 12).map((h) => `at ${since(h.at)} ${h.line}`));
      for (const t of given.filter((t) => there.get(t.receipt)?.turn !== t.turn).slice(0, 4)) wrong.push(`${t.for} asked at ${since(t.asked)}, after ${(t.took / 1000).toFixed(1)} s was told ${t.turn} and is ${there.get(t.receipt)?.turn}: ${JSON.stringify(Object.fromEntries(Object.entries(t.headers).filter(([n]) => n.startsWith("x-appd"))))}`);
    }
    // Every slip came out once: at the old printer until all servers had the new file, and at the new one a few seconds later, and never at the old one again.
    if (b.printers) {
      const { slips, from, wrong: odd } = b.printers, out = [...slips.values()], first = Math.min(...out.filter(({ at }) => at === "new").map(({ since }) => since));
      wrong.push(...odd);
      for (const { slip, took } of printed) { const n = out.filter(({ who }) => who === slip).length; if (n !== 1) wrong.push(`${slip} was printed ${n} times`); if (took > 12_000) wrong.push(`${slip} was printed after ${took} ms`); }
      if (out.length !== printed.length) wrong.push(`${printed.length} heard that their slip was printed, and ${out.length} slips came out`);
      if (first < from) wrong.push("something came out at the new printer before all servers had the new file");
      for (const { at, who, since } of out) if (at === "old" && since > first + 500) wrong.push(`${who}'s slip came out at the old printer ${since - first} ms after the first at the new one`);
      b.printers.said = { printed: printed.length, atTheNew: out.filter(({ at }) => at === "new").length, changedAfter: `${((first - from) / 1000).toFixed(1)} s` };
    }
    const says = name === "update" ? { runs: await until(`${name}: what the first server is`, async () => (await b.inside(1, "/_edge/nodes/default")).says) } : {};
    // What of a wait was Docker's: the time in which it began before the new container was there, and was not over.
    const seconds = (ms) => `${(ms / 1000).toFixed(1)} s`, dockers = ({ asked, ms }) => (ONE ? b.replaced : []).reduce((n, [from, to]) => n + Math.max(0, Math.min(asked + ms, to) - Math.max(asked, from)), 0);
    const late = said.waits.filter((w) => w.ms - dockers(w) > WAITS[name] * 1000).sort((x, y) => (y.ms - dockers(y)) - (x.ms - dockers(x)))[0];
    if (late) wrong.push(`somebody waited ${seconds(late.ms)}, ${seconds(dockers(late))} of it for Docker: longer than ${WAITS[name]} s`, ...b.renewed);
    said.waits.sort((x, y) => x.ms - y.ms); const q = (s) => said.waits[Math.floor(said.waits.length * s)].ms;
    return { case: as, servers: MACHINES.length, right: wrong.length === 0, waited: `${Math.round(waited / 1000)} s`, startedIn: `${Math.round(upIn / 1000)} s`, turns: told.length, gone: gone.length, twice, renumbered, alone: alone.length, ...b.printers?.said, half: `${q(0.5)} ms`, longest: seconds(said.waits.at(-1).ms), ...(ONE && b.replaced.length ? { dockers: seconds(dockers(said.waits.at(-1))) } : {}), none: `${(said.gap / 1000).toFixed(1)} s`, told: `${Math.round(toldIn / 1000)} s`, stood, ...says, store, ...(wrong.length ? { wrong: wrong.slice(0, 40) } : {}) };
  } catch (e) {
    return { case: as, servers: MACHINES.length, right: false, failed: e.message, wrong: wrong.slice(0, 6), logs: await b.compose("logs", "--tail", "12", "--no-color", ...MACHINES.map((m) => `appd-${m}`)).catch(() => "") };
  } finally { await b.down(); standingNow.delete(b); free(); }
}

// ------------------------------------------------------------------ one that stays
const named = (app, scope) => `${app}-${scope}`;
/** Servers for one scope of an application: the node `{app}-{scope}`, and where others of the building ask it. */
export async function up(app, scope) {
  const b = new Building(named(app, scope), app, scope);
  await image();
  await b.servers(new URL(DEFAULT_URL).port || 80, named(app, scope));
  return MACHINES.map((m) => `${b.server(m)}/_mesh/default`);
}
/** The way out of its building is gone: what the servers send to the cloud never arrives. */
export async function line(app, scope, on) {
  const b = new Building(named(app, scope), app, scope);
  if (on) { await b.mend(); return until(`${b.name}: the servers told the cloud everything`, async () => { const s = await b.inside(await b.has(), "/_edge/nodes/default"); return !s.problem && s.outbox.pending === 0; }, 60); }
  const cloud = new URL(DEFAULT_URL).port || 80;
  const [far] = (await within(b.box("appd", 1), "getent", "ahostsv4", "host.docker.internal")).split(/\s/);
  await b.net(MACHINES.map((m) => [b.box("appd", m), [far]]), ` match ip dport ${cloud} 0xffff`);
  // A line that is dead says nothing. The servers find out as soon as somebody wants something of them that they
  // ask the cloud about, and only after a minute if nobody does: so somebody does. (For whoever they answer nothing is offline. They
  // say what is wrong to whoever looks after them.)
  await until(`${b.name}: the servers know that they are alone`, async () => {
    const m = await b.has();
    const answered = await within(b.box("appd", m), "curl", "-s", "-m", "8", "-o", "/dev/null", `http://127.0.0.1:8790/${app}/${scope}/`).then(() => true, () => false);
    return answered && (await b.inside(m, "/_edge/nodes/default")).problem;
  }, 60);
}
export async function lose(app, scope) { const b = new Building(named(app, scope), app, scope), m = await b.has(); await b.lose(m); return m; }
export const back = (app, scope) => new Building(named(app, scope), app, scope).back(...MACHINES);
export const sync = async (app, scope) => { const b = new Building(named(app, scope), app, scope); return b.sync(await b.has()); };
/** What the servers say of themselves. */
export const status = async (app, scope) => { const b = new Building(named(app, scope), app, scope); return until(`${b.name}: what the servers say`, async () => b.inside(await b.has(), "/_edge/nodes/default")); };
/** The buildings that are there, by name. */
export const standing = async () => [...new Set((await docker("ps", "-a", "--filter", "label=com.docker.compose.project", "--format", '{{.Label "com.docker.compose.project"}}')).split("\n"))].filter((n) => n.startsWith(PREFIX)).map((n) => n.slice(PREFIX.length));
export async function down(app, scope) {
  await Promise.all((await standing()).filter((n) => !app || n === named(app, scope)).map((n) => docker("compose", "-p", PREFIX + n, "down", "-v", "-t", "1").catch(() => {})));
}

if (!import.meta.main) { /* somebody else's to use */ } else if (command === "try") {
  // One that is alone has nobody it could be cut off from.
  const can = Object.keys(HAPPENS).filter((c) => !ONE || !["cut", "half"].includes(c)), asked = cases.length ? cases : can;
  for (const c of asked) if (!can.includes(c.split("-")[0])) throw new Error(`no case "${c}" with so many servers: ${can.join(", ")}`);
  await image(); if (!flags.from && asked.some((c) => c.startsWith("update"))) await image({ tag: NEXT, version: "2" });
  if (!flags.built) await run("cargo", ["build", "--release", "-q", "-p", "appd-edge"], { cwd: ROOT });
  // Whoever stops this in the middle is left with no buildings.
  for (const signal of ["SIGINT", "SIGTERM", "SIGHUP"]) process.once(signal, () => Promise.all([...standingNow].map((b) => b.down())).finally(() => process.exit(130)));
  const results = await Promise.all(asked.map((c) => attempt(c).then((r) => { console.log(JSON.stringify(r)); return r; })));
  process.exit(results.every((r) => r.right) ? 0 : 1);
} else if (command === "down") await down(...cases);
else if (command === "up" && cases.length === 2) console.log(JSON.stringify({ first: await up(...cases) }));
else if (command === "line" && cases.length === 2 && (flags.on || flags.off)) { await line(...cases, !!flags.on); console.log(JSON.stringify({ line: flags.on ? "on" : "off" })); }
else if (command === "lose" && cases.length === 2) console.log(JSON.stringify({ lost: await lose(...cases) }));
else if (command === "back" && cases.length === 2) { await back(...cases); console.log(JSON.stringify({ back: true })); }
else { console.error("usage: node acceptance/cloud/edge-servers.mjs try [steady|silent|kill|crash|anew|cut|half|power|file|update]... [--servers 1] [--seconds 50] | up|line|lose|back <app> <scope> | down"); process.exit(2); }
