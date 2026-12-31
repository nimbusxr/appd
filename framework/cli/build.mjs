#!/usr/bin/env node
// Builds what a host runs, and the command `appd` with that in it: for whoever works on appd, and for a release.
//
//   node framework/cli/build.mjs               the program, for this machine: target/release/appd
//   node framework/cli/build.mjs carried       only what goes into it, below dist/
//   node framework/cli/build.mjs lay <folder>  the program, and beside it all that comes with it: what somebody downloads (release.mjs)
//
// `framework/cli/appd` does the first by itself whenever something is newer than the program.
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { chmodSync, copyFileSync, cpSync, existsSync, mkdirSync, readdirSync, readFileSync, realpathSync, renameSync, rmSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { join, resolve } from "node:path";
import { DatabaseSync } from "node:sqlite";
import { setTimeout as wait } from "node:timers/promises";

export const ROOT = resolve(import.meta.dirname, "../..");
const dist = join(ROOT, "dist"), TARGET = join(ROOT, "target"), WASM = "wasm32-unknown-unknown";

/** Put a file there in one go, if it is another: somebody may be reading what is there. */
function replace(at, bytes) {
  if (existsSync(at) && readFileSync(at).equals(Buffer.from(bytes))) return;
  mkdirSync(join(at, ".."), { recursive: true });
  const own = `${at}.${process.pid}`;
  writeFileSync(own, bytes); renameSync(own, at);
}
/** What is made in a folder, with nobody else making anything there until it has been read. (The lock is SQLite's: it goes with whoever held it.) */
export async function alone(folder, make) {
  mkdirSync(folder, { recursive: true });
  const lock = new DatabaseSync(join(folder, "making.lock"));
  try {
    for (;; await wait(50)) try { lock.exec("BEGIN EXCLUSIVE"); break; } catch (e) { if (e.errcode !== 5) throw e; /* somebody has it */ }
    return await make();
  } finally { lock.close(); }
}
const cargo = (args, env = {}) => execFileSync("cargo", args, { cwd: ROOT, stdio: ["ignore", "ignore", "inherit"], env: { ...process.env, CARGO_TARGET_DIR: TARGET, ...env } });
/** What cargo runs in the place of the compiler, the same that `appd build` has it run (`around` in src/make.rs): so what an application starts with is,
 *  byte for byte, what that makes of the same folder. */
function around() {
  const quoted = (it) => `'${it.replaceAll("'", "'\\''")}'`, theirs = process.env.RUSTC_WORKSPACE_WRAPPER;
  const script = readFileSync(join(import.meta.dirname, "src/around.sh"), "utf8")
    .replace("exec THEIRS ", () => (theirs ? `exec ${quoted(theirs.includes("/") ? resolve(ROOT, theirs) : theirs)} ` : "exec ")).replace("root=ROOT", () => `root=${quoted(ROOT)}`);
  const file = join(TARGET, "workspaces", createHash("sha256").update(script).digest("hex").slice(0, 16)), own = `${file}.${process.pid}`;
  if (!existsSync(file)) { mkdirSync(join(file, ".."), { recursive: true }); writeFileSync(own, script); chmodSync(own, 0o755); renameSync(own, file); }
  return { RUSTC_WORKSPACE_WRAPPER: file, __CARGO_DEFAULT_LIB_METADATA: "appd" };
}
/** A module of appd's own, as cargo makes it. Every build of a crate ends in the same place, whatever its features, and on a Mac is
 *  put there anew even if nothing changed: so nobody builds between this build and its being read. */
const wasm32 = (crate, more = [], rustc = null) => alone(TARGET, () => {
  cargo([rustc ? "rustc" : "build", "--release", "--quiet", "--target", WASM, "-p", crate, ...more, ...(rustc ?? [])], around());
  return readFileSync(join(TARGET, WASM, "release", `${crate.replaceAll("-", "_")}.wasm`));
});
/** What decides, as the host around it is given it: the core, with the engine in it. */
export const core = () => wasm32("appd-core", ["--features", "module"]);
/** The edge host as a module inside another program (framework/edge/src/inside). */
export const nodeInside = () => wasm32("appd-edge", ["--no-default-features", "--lib"], ["--crate-type", "cdylib", "--", "-C", "link-arg=--export=__stack_pointer"]);

const bundled = (from, ...how) => execFileSync(join(ROOT, "node_modules/.bin/esbuild"), [join(ROOT, from), "--bundle", "--target=es2022", "--log-level=warning", ...how], { stdio: ["ignore", "pipe", "inherit"], maxBuffer: 1 << 28 });
const HOST = ["--format=esm", "--external:cloudflare:workers", "--loader:.txt=text"];
/** What workerd loads: the core (Rust to one WebAssembly module), and the host around it (one bundled module). */
export async function buildHost() {
  replace(join(dist, "core.wasm"), await core());
  replace(join(dist, "host.js"), bundled("framework/host/src/index.ts", ...HOST, "--external:./core.wasm"));
}
/** What it loads on an edge server (ADR 87): the same as a node runs, and the host around that. */
export async function buildServer() {
  replace(join(dist, "node.wasm"), await nodeInside());
  replace(join(dist, "server.js"), bundled("framework/host/src/server.ts", ...HOST, "--external:./node.wasm"));
}
/** All that the program carries (build.rs). */
export async function buildCarried() {
  await buildHost(); await buildServer();
  // What an application starts with, each as it is published.
  const from = join(ROOT, "framework/defaults"), to = join(dist, "defaults"), made = new Set();
  for (const name of readdirSync(from)) for (const file of existsSync(join(from, name, "Cargo.toml")) ? readdirSync(join(from, name)).filter((file) => /^component(\.[\w-]+)?\.json$/.test(file)) : []) {
    const { build = {}, ...manifest } = JSON.parse(readFileSync(join(from, name, file), "utf8")), crate = /^name\s*=\s*"([^"]+)"/m.exec(readFileSync(join(from, name, "Cargo.toml"), "utf8"))[1], as = `${manifest.name}-${manifest.version}`;
    replace(join(to, `${as}.wasm`), await wasm32(crate, build.features ? ["--features", build.features.join(",")] : []));
    replace(join(to, `${as}.json`), JSON.stringify(manifest));
    made.add(`${as}.wasm`).add(`${as}.json`);
  }
  for (const old of readdirSync(to)) if (!made.has(old)) rmSync(join(to, old));
  // What gives a component in a language that expects a system what it may have of one, and what makes a web app go on with no connection. (Which files that
  // app has is said to the worker when the app is built.)
  replace(join(dist, "adapter.wasm"), await wasm32("appd-wasi-adapter", [], ["--", "-C", "link-arg=-zstack-size=16384"]));
  replace(join(dist, "worker.js"), bundled("sdk/web/worker/worker.ts", "--minify"));
}
/** The command itself. */
export async function buildProgram() {
  await alone(TARGET, () => cargo(["build", "--release", "--quiet", "-p", "appd-cli", "-p", "appd-tls"]));
  return join(TARGET, "release/appd");
}

/** The program itself. What npm puts at `node_modules/.bin/workerd` is a script around it wherever packages may run nothing while they are installed,
 *  which is npm's default by now: whoever ends that script leaves workerd running, and its port taken. */
const its = createRequire(import.meta.url);
export const workerd = () => its("workerd").default;
/** The helper that makes encrypted connections for an edge server (framework/tls). */
export async function helper(built = false) {
  const it = join(TARGET, "release", "appd-tls");
  if (!built || !existsSync(it)) await alone(TARGET, () => cargo(["build", "--release", "--quiet", "-p", "appd-tls"]));
  return it;
}

/** The packages that whoever builds a web app has from us, in this `node_modules`. What is in one is built there as it is, by an esbuild that goes by no
 *  tsconfig.json in such a folder: a file of theirs says itself what it needs. */
export function packages(modules) {
  // (Nothing that only their own tests and development need.)
  const NOT = /(^|\/)(node_modules|test|dist|worker|README\.md|tsconfig\.json|[^/]+\.test\.mjs)$/;
  for (const name of ["@nimbusxr/appd-web", "@nimbusxr/appd-pieces", "@nimbusxr/appd-react"]) { const from = realpathSync(join(ROOT, "node_modules", name)); cpSync(from, join(modules, name), { recursive: true, filter: (path) => !NOT.test(path.slice(from.length)) }); }
  for (const name of ["react", "react-dom", "scheduler"]) cpSync(join(ROOT, "node_modules", name), join(modules, name), { recursive: true });
}

/** What somebody downloads: the program, and in `lib` what it uses that is a program of others (workerd, and esbuild for whoever builds a web app), and the SDK
 *  for web apps with what draws in React. */
export async function lay(to) {
  const lib = join(to, "lib"), modules = join(lib, "node_modules");
  rmSync(to, { recursive: true, force: true });
  mkdirSync(join(lib, "bin"), { recursive: true });
  const put = (from, at) => { copyFileSync(from, at); chmodSync(at, 0o755); };
  put(join(TARGET, "release/appd"), join(to, "appd"));
  put(workerd(), join(lib, "workerd"));
  put(createRequire(its.resolve("esbuild/package.json")).resolve(`@esbuild/${process.platform}-${process.arch}/bin/esbuild`), join(lib, "bin/esbuild"));
  for (const file of ["LICENSE", "NOTICE", "README.md"]) copyFileSync(join(ROOT, file), join(to, file));
  packages(modules);
}

if (process.argv[1] === import.meta.filename) {
  const [what, folder] = process.argv.slice(2);
  // Where `node_modules` is a link to that of another checkout, what is built would have the SDK as it is there, and nobody would see it.
  const web = join(ROOT, "node_modules/@nimbusxr/appd-web");
  if (!existsSync(web)) throw new Error(`the packages are not there: npm ci in ${ROOT}`);
  if (realpathSync(web) !== realpathSync(join(ROOT, "sdk/web"))) throw new Error(`node_modules/@nimbusxr/appd-web is ${realpathSync(web)}, of another checkout: run npm ci in ${ROOT}`);
  if (what !== "lay" || !process.env.APPD_CARRIED) await buildCarried();
  if (what !== "carried") await buildProgram();
  if (what === "lay") await lay(resolve(folder));
}
