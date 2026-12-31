#!/usr/bin/env node
// An edge server on this machine (ADR 87): the node others depend on, in workerd. This one is for whoever develops:
// what it has is in a folder. One that is installed has a store (framework/server/edge/compose.yaml).
//
//   node framework/cli/edge.mjs serve [--port 8790] [--data <dir>] [--nodes <address:port>]
//                             [--origin <url> --app <name> [--scopes a,b] [--says <what it calls itself>] [--operator <key>] [--peers <url,url>] [--first <url,url>]
//                              [--allow-plain-http] [--outside <file.json>]] [--authority <file.pem>] [--built]
//
// It answers what `appd-edge serve` answers, and says where it listens as that does. With --origin and --app it starts
// the node "default" at once. With --nodes it also listens at that address, for other nodes and for nothing else: what they say
// to each other (--peers), and what one asks before it asks the origin (--first). Plain HTTP goes no further than this machine;
// --allow-plain-http lets it. Without --data it keeps what it has in a folder that goes with it.
// --outside names a file with the systems outside that this node asks by itself, by the names that compositions have for them, with their addresses and
// keys: { "printer": { "url": "http://10.0.0.7:9100" }, "payments": { "url": "https://…", "key": "…" } } (framework/core/src/outside.rs, `own`). Nobody
// else on this machine may be able to read it. It is read again when it changes: with one that is in order the node goes on by that, and with one that is not by
// the last one that was. What the node was enrolled for (appd enrol --asks) it asks, and no more.
// One with a "certificate", or with "tls": "own", is asked by the helper that a server has beside workerd (framework/tls), which this starts then; the
// authorities of your own are those in the file behind --authority.
// With --built it is what was built last, as it is.
import { spawn } from "node:child_process";
import { createHash } from "node:crypto";
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, renameSync, rmSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { createInterface } from "node:readline";
import { ROOT, buildServer, core, helper, workerd } from "./build.mjs";

const [what, ...args] = process.argv.slice(2);
if (what !== "serve") { console.error("usage: node framework/cli/edge.mjs serve [--port 8790] [--data <dir>] [--nodes <address:port>] [--origin <url> --app <name> ...]"); process.exit(2); }
const flag = (name) => { const i = args.indexOf(`--${name}`); return i < 0 ? undefined : args[i + 1]; };
const no = (why) => { console.error(`[appd-edge] ${why}`); process.exit(2); };
const outside = flag("outside") && resolve(flag("outside"));
if (args.includes("--outside") && (!flag("origin") || !flag("app"))) no("--outside is for the node that this server starts by itself: say with --origin and --app which that is");
if (args.includes("--outside") && !flag("outside")) no("something is missing behind --outside: --outside <file.json>");
let rules = null, read = outside && await looked(outside);
if (read?.wrong) no(read.wrong);
if (!args.includes("--built")) await buildServer();
const own = flag("data") ? null : mkdtempSync(join(tmpdir(), "appd-edge-")), data = own ?? resolve(flag("data"));
mkdirSync(join(data, "state"), { recursive: true });
const told = { ORIGIN: flag("origin"), APP: flag("app"), SCOPES: flag("scopes"), SAYS: flag("says"), OPERATOR: flag("operator"), PEERS: flag("peers"), FIRST: flag("first"), ALLOW_PLAIN_HTTP: args.includes("--allow-plain-http") ? "1" : undefined, AUTHORITY: flag("authority") };
// Where workerd finds what that file says, as `asks.json` (`Set` in framework/core/src/outside.rs): a folder of its own, which nobody else can read and
// which goes with it. Without one there is nothing of that name.
const asks = join(data, "own");
const put = (set) => { writeFileSync(join(asks, ".asks.json"), JSON.stringify(set), { mode: 0o600 }); renameSync(join(asks, ".asks.json"), join(asks, "asks.json")); };
rmSync(asks, { recursive: true, force: true }); mkdirSync(asks, { mode: 0o700 });
if (outside) put(read);
let config = join(ROOT, "framework/host/server.capnp");
if (flag("authority")) {
  // The same server, that believes this authority and no other.
  copyFileSync(flag("authority"), join(data, "authority.pem"));
  writeFileSync(join(data, "server.capnp"), `using Workerd = import "/workerd/workerd.capnp";
using Server = import "/framework/host/server.capnp";
const config :Workerd.Config = (
  services = [
    (name = "server", worker = Server.server),
    (name = "do-storage", disk = (writable = true)),
    (name = "asks", disk = (writable = false)),
    Server.tls,
    (name = "outside", network = (allow = ["public", "private", "local"], tlsOptions = (trustBrowserCas = false, trustedCertificates = [embed "authority.pem"]))),
  ],
  sockets = Server.sockets,
);
`);
  config = join(data, "server.capnp");
}
// The helper listens in a folder of its own: what is in it, nobody else on this machine can open, and the address of a socket has room for a hundred letters.
const beside = outside && mkdtempSync(join(tmpdir(), "appd-")), socket = beside && join(beside, "tls");
const helps = beside && spawn(await helper(args.includes("--built")), [socket, ...(flag("authority") ? [resolve(flag("authority"))] : [])], { stdio: ["ignore", "inherit", "inherit"] });
const child = spawn(workerd(), ["serve", "--experimental", "--control-fd=3", ...(socket ? [`--external-addr=tls=unix:${socket}`] : []), "-I", ROOT, config, "-d", `do-storage=${join(data, "state")}`, "-d", `asks=${asks}`, "-s", `http=127.0.0.1:${flag("port") ?? 8790}`, "-s", `building=${flag("nodes") ?? "127.0.0.1:0"}`], {
  stdio: ["ignore", "inherit", "inherit", "pipe"], env: { ...process.env, ...Object.fromEntries(Object.entries(told).filter(([, v]) => v !== undefined).map(([k, v]) => [`APPD_${k}`, v])) },
});
if (outside) setInterval(async () => {
  const { wrong, ...set } = await looked(outside), next = wrong ? { ...read, problem: `${wrong}. Until it is in order, the server goes by the last one that was` } : set;
  if (next.now.print === read.now.print && next.problem === read.problem) return;
  if (next.problem) console.error(`[appd-edge] ${next.problem}`);
  put(read = next);
}, 1000).unref();
const ends = (code) => { helps?.kill("SIGKILL"); for (const folder of [beside, asks].filter(Boolean)) rmSync(folder, { recursive: true, force: true }); if (own) rmSync(own, { recursive: true, force: true }); process.exit(code); };
child.on("exit", (code) => ends(code ?? 1));
helps?.on("exit", () => ends(1));
for (const signal of ["SIGINT", "SIGTERM"]) process.on(signal, () => child.kill("SIGTERM"));
createInterface({ input: child.stdio[3] }).on("line", async (line) => {
  const { event, socket, port } = JSON.parse(line);
  if (event !== "listen") return;
  if (socket === "building" && flag("nodes")) console.error(`[appd-edge] answering other nodes at ${flag("nodes")} (port ${port})`);
  if (socket !== "http") return;
  // Asked once, it starts the node it was told to be.
  await fetch(`http://127.0.0.1:${port}/_health`).catch(() => {});
  console.error(`[appd-edge] listening on http://127.0.0.1:${port}`);
});

/** What this file of the systems outside says, or what is wrong with it, without anything that is in it. */
async function looked(file) {
  const no = (wrong) => ({ wrong });
  let text, asked;
  // (Windows has no such rights, and says that everybody has them.)
  try { if (process.platform !== "win32" && statSync(file).mode & 0o077) return no(`others on this machine may read ${file} or write to it, and it is for keys: chmod 600 takes that away`); text = readFileSync(file, "utf8"); } catch (e) { return no(`${file} cannot be read: ${e.code}`); }
  // (What JavaScript says of a text that is none has a part of it in it.)
  try { asked = JSON.parse(text); } catch { return no(`${file} is no JSON`); }
  const it = rules ??= new WebAssembly.Instance(new WebAssembly.Module(args.includes("--built") && existsSync(join(ROOT, "dist/core.wasm")) ? readFileSync(join(ROOT, "dist/core.wasm")) : await core()), {}).exports;
  // As framework/host/src/core.ts asks it.
  const said = new TextEncoder().encode(JSON.stringify({ op: "outsideOwn", file: asked })), at = it.core_alloc(said.length);
  new Uint8Array(it.memory.buffer).set(said, at);
  const long = it.core_call(at, said.length), { error } = JSON.parse(new TextDecoder().decode(new Uint8Array(it.memory.buffer, it.core_result(), long)));
  return error ? no(`${file}: ${error.message}`) : { now: { print: createHash("sha256").update(text).digest("hex"), systems: asked ?? {} }, next: [], problem: null };
}
