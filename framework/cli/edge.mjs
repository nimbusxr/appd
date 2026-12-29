#!/usr/bin/env node
// An edge server on this machine (ADR 87): the node others depend on, in workerd. This one is for whoever develops:
// what it has is in a folder. One that is installed has a store (framework/server/edge/compose.yaml).
//
//   node framework/cli/edge.mjs serve [--port 8790] [--data <dir>] [--nodes <address:port>]
//                             [--origin <url> --app <name> [--scopes a,b] [--says <what it calls itself>] [--operator <key>] [--peers <url,url>] [--first <url,url>]
//                              [--allow-plain-http]] [--authority <file.pem>] [--built]
//
// It answers what `appd-edge serve` answers, and says where it listens as that does. With --origin and --app it starts
// the node "default" at once. With --nodes it also listens at that address, for other nodes and for nothing else: what they say
// to each other (--peers), and what one asks before it asks the origin (--first). Plain HTTP goes no further than this machine;
// --allow-plain-http lets it. Without --data it keeps what it has in a folder that goes with it.
// With --built it is what was built last, as it is.
import { spawn } from "node:child_process";
import { copyFileSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { createInterface } from "node:readline";
import { ROOT, buildServer, workerd } from "./build.mjs";

const [what, ...args] = process.argv.slice(2);
if (what !== "serve") { console.error("usage: node framework/cli/edge.mjs serve [--port 8790] [--data <dir>] [--nodes <address:port>] [--origin <url> --app <name> ...]"); process.exit(2); }
const flag = (name) => { const i = args.indexOf(`--${name}`); return i < 0 ? undefined : args[i + 1]; };
if (!args.includes("--built")) await buildServer();
const own = flag("data") ? null : mkdtempSync(join(tmpdir(), "appd-edge-")), data = own ?? resolve(flag("data"));
mkdirSync(join(data, "state"), { recursive: true });
const told = { ORIGIN: flag("origin"), APP: flag("app"), SCOPES: flag("scopes"), SAYS: flag("says"), OPERATOR: flag("operator"), PEERS: flag("peers"), FIRST: flag("first"), ALLOW_PLAIN_HTTP: args.includes("--allow-plain-http") ? "1" : undefined, AUTHORITY: flag("authority") };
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
    (name = "outside", network = (allow = ["public", "private", "local"], tlsOptions = (trustBrowserCas = false, trustedCertificates = [embed "authority.pem"]))),
  ],
  sockets = Server.sockets,
);
`);
  config = join(data, "server.capnp");
}
const child = spawn(workerd(), ["serve", "--experimental", "--control-fd=3", "-I", ROOT, config, "-d", `do-storage=${join(data, "state")}`, "-s", `http=127.0.0.1:${flag("port") ?? 8790}`, "-s", `building=${flag("nodes") ?? "127.0.0.1:0"}`], {
  stdio: ["ignore", "inherit", "inherit", "pipe"], env: { ...process.env, ...Object.fromEntries(Object.entries(told).filter(([, v]) => v !== undefined).map(([k, v]) => [`APPD_${k}`, v])) },
});
const ends = (code) => { if (own) rmSync(own, { recursive: true, force: true }); process.exit(code); };
child.on("exit", (code) => ends(code ?? 1));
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
