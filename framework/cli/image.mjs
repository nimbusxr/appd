#!/usr/bin/env node
// The one container image every server runs (ADR 81, framework/server/Dockerfile), for this machine's kind of
// processor. APPD_SERVES says which of the two hosts in it a container runs: "cloud", or "edge".
//
//   node framework/cli/image.mjs [--tag appd] [--version <what it calls itself>] [--built]    --built: with the programs as they were built last
//   node framework/cli/image.mjs programs                                                     only what is in it besides the hosts
import { createHash } from "node:crypto";
import { copyFileSync, cpSync, mkdirSync, readFileSync, readdirSync, rmSync, statSync } from "node:fs";
import { join } from "node:path";
import { parseArgs } from "node:util";
import { docker } from "./docker.mjs";
import { ROOT, alone, buildHost, buildServer } from "./build.mjs";
import { workerd } from "./workerd.mjs";

export const IMAGE = process.env.APPD_IMAGE ?? "appd";
/** Where what goes into it is put together. */
const BUILD = join(ROOT, ".data", "image");

/** The follower, and what starts workerd with only what it needs (framework/server/confined), built in a container:
 *  what a follower speaks to a bucket with has C in it. Each checkout has a folder of its own there: cargo goes by when a file
 *  was changed, and would take what another checkout built later for this one's. */
const programs = (to, mine = `/build/target-${createHash("sha256").update(ROOT).digest("hex").slice(0, 12)}`) => docker("run", "--rm", "-v", `${ROOT}:/src:ro`, "-v", "appd-relay-build:/build", "-v", `${to}:/out`, "-e", "CARGO_HOME=/build/cargo", "-e", `CARGO_TARGET_DIR=${mine}`, "-w", "/src", "rust:1-trixie", "sh", "-c", `cargo build --release --locked -q -p appd-relay -p appd-confined && cp ${mine}/release/appd-relay ${mine}/release/appd-confined /out/`);

/** Everything an image is made of, in one word: what has not changed since is not built again, and what another machine built of the same is taken for it. */
function madeFrom(...more) {
  const all = [], look = (path) => { const it = statSync(join(ROOT, path), { throwIfNoEntry: false }); if (it?.isDirectory()) readdirSync(join(ROOT, path)).sort().forEach((name) => look(`${path}/${name}`)); else if (it) all.push(`${path} ${createHash("sha256").update(readFileSync(join(ROOT, path))).digest("hex")}`); };
  for (const part of ["Cargo.lock", "package.json", "framework/cli/image.mjs", "framework/cli/build.mjs", "framework/host", ...["core", "engine", "edge", "relay", "server/confined"].flatMap((crate) => [`framework/${crate}/Cargo.toml`, `framework/${crate}/src`]), "framework/relay/workerd", "framework/server/Dockerfile", "framework/server/keeper.sh"]) look(part);
  return createHash("sha256").update([...all, ...more].join("\n")).digest("hex").slice(0, 16);
}

/** Several may ask for one at once: it is built once, and whoever comes later has it as it is. */
export async function image({ tag = IMAGE, version = "dev", built = false } = {}) {
  return alone(BUILD, async () => {
    const from = madeFrom(version);
    if (await docker("image", "inspect", tag, "--format", '{{index .Config.Labels "appd.from"}}').catch(() => "") !== from) await made(tag, version, from, built);
    return tag;
  });
}
async function made(tag, version, from, built) {
  // As they lie here: what starts workerd names the two by where they are from it.
  rmSync(join(BUILD, "app"), { recursive: true, force: true });
  for (const dir of ["app/dist", "app/framework/host"]) mkdirSync(join(BUILD, dir), { recursive: true });
  if (!built) { await buildHost(); await buildServer(); await programs(BUILD); }
  copyFileSync(workerd(), join(BUILD, "workerd"));
  for (const f of ["Dockerfile", "keeper.sh"]) copyFileSync(join(ROOT, "framework/server", f), join(BUILD, f));
  for (const f of ["host.js", "core.wasm", "server.js", "node.wasm"]) copyFileSync(join(ROOT, "dist", f), join(BUILD, "app/dist", f));
  for (const f of readdirSync(join(ROOT, "framework/host")).filter((f) => f.endsWith(".capnp"))) copyFileSync(join(ROOT, "framework/host", f), join(BUILD, "app/framework/host", f));
  cpSync(join(ROOT, "framework/host/own"), join(BUILD, "app/framework/host/own"), { recursive: true });
  await docker("build", "-q", "-t", tag, "--build-arg", `VERSION=${version}`, "--label", `appd.from=${from}`, BUILD);
}

if (process.argv[1] === import.meta.filename) {
  const { values, positionals: [what] } = parseArgs({ allowPositionals: true, options: { tag: { type: "string" }, version: { type: "string" }, built: { type: "boolean" } } });
  if (what === "programs") { mkdirSync(BUILD, { recursive: true }); await programs(BUILD); } else console.log(await image(values));
}
