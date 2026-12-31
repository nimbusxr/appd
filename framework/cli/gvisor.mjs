#!/usr/bin/env node
// The cloud's host in gVisor on this machine, as an operator may run it (ADR 90): the image every server
// runs, on gVisor's kernel. `axx run --profile gvisor` runs the scenarios against it.
//
//   node framework/cli/gvisor.mjs serve [<path>...]       as `appd serve`, with the same options
//
// It is `appd serve`, which is given this very file in the place of workerd (APPD_WORKERD) and starts it as that.
//
// Docker's own settings stay as they are: `runsc` runs in a container of its own, and the host in it. What
// it needs is in .data/gvisor/bin: `runsc`, and `gvisor-bin` beside it, from https://gvisor.dev/docs/user_guide/install.
import { execFileSync, spawn, spawnSync } from "node:child_process";
import { existsSync, mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { ROOT } from "./build.mjs";
import { IMAGE, image } from "./image.mjs";

const HERE = join(ROOT, ".data", "gvisor"), NAME = "appd-gvisor", PLACE = "appd-gvisor";
const docker = (args, options) => execFileSync("docker", args, { maxBuffer: 1 << 30, ...options });

/** Puts everything there that a host is started from. */
async function prepare() {
  if (!existsSync(join(HERE, "bin/runsc"))) throw new Error(`there is no gVisor in ${join(HERE, "bin")}: https://gvisor.dev/docs/user_guide/install`);
  await image();
  stopped();
  docker(["volume", "create", PLACE], { stdio: "ignore" });
  const from = docker(["create", IMAGE]).toString().trim();
  const inside = (command, input) => docker(["run", "--rm", "-i", "--user", "0", "--entrypoint", "sh", "-v", `${PLACE}:/place`, IMAGE, "-c", command], { input, stdio: [input ? "pipe" : "ignore", "ignore", "inherit"] });
  inside("rm -rf /place/* && mkdir -p /place/rootfs && install -d -o 10001 -g 10001 -m 0700 /place/state");
  inside("tar -x -C /place/rootfs", docker(["export", from]));
  docker(["rm", from], { stdio: "ignore" });
}
/** Is the host for as long as it runs. `more`: what else workerd is told. */
function host(more) {
  ended();
  // As the keeper starts it, but on its own disk: nobody in particular, without a right, its files read-only.
  // The helper for its encrypted connections (framework/tls) is beside it.
  const args = ["sh", "-c", 'appd-tls /tmp/appd-tls/socket & exec "$@"', "sh", "appd-confined", ...["/app", "/etc", "/usr/lib", "/proc", "/dev/urandom"].flatMap((path) => ["--read", path]), "--write", "/dev/null", "--write", "/state",
    "--", "/usr/local/bin/workerd", "serve", "--experimental", "--external-addr=tls=unix:/tmp/appd-tls/socket", ...more, "/app/framework/host/workerd.capnp", "-d", "state=/state", "-s", "http=0.0.0.0:8787", "-s", "management=0.0.0.0:8786"];
  const mount = (destination, type, source, options) => ({ destination, type, source, ...(options ? { options } : {}) });
  mkdirSync(HERE, { recursive: true });
  writeFileSync(join(HERE, "config.json"), JSON.stringify({
    ociVersion: "1.2.0", hostname: "appd", root: { path: "rootfs", readonly: true }, linux: { namespaces: ["pid", "mount", "ipc", "uts"].map((type) => ({ type })) },
    process: { user: { uid: 10001, gid: 10001 }, cwd: "/", args, noNewPrivileges: true, capabilities: { bounding: [], effective: [], permitted: [] },
      env: ["PATH=/usr/local/bin:/usr/bin:/bin", `APPD_OPERATORS=${process.env.APPD_OPERATORS}`, `APPD_DEV_CLIENTS=${process.env.APPD_DEV_CLIENTS ?? ""}`] },
    mounts: [mount("/proc", "proc", "proc"), mount("/dev", "tmpfs", "tmpfs"), mount("/tmp", "tmpfs", "tmpfs"), mount("/state", "bind", "/place/state", ["rbind", "rw"]),
      ...["hosts", "resolv.conf"].map((name) => mount(`/etc/${name}`, "bind", `/etc/${name}`, ["rbind", "ro"]))],
  }));
  // What stands in for the systems outside runs on this machine, beside the container.
  const names = ["provider", "models", "assistant", "appd"].flatMap((name) => ["--add-host", `${name}.localhost:host-gateway`]);
  return spawnSync("docker", ["run", "--rm", "--name", NAME, "--privileged", "--user", "0", "--entrypoint", "sh", ...names, "-p", "127.0.0.1:8787:8787", "-p", "127.0.0.1:8786:8786",
    "-v", `${join(HERE, "bin")}:/gvisor:ro`, "-v", `${join(HERE, "config.json")}:/config.json:ro`, "-v", `${PLACE}:/place`, IMAGE,
    "-c", "cp /config.json /place/ && exec /gvisor/runsc --root=/run/runsc --network=host --ignore-cgroups --platform=systrap run --bundle /place appd"], { stdio: "inherit" }).status ?? 1;
}
const gone = (what) => { try { docker(what, { stdio: "ignore" }); return true; } catch { return false; } };
/** Ends it at once, if it still runs: what was started is Docker's own program, and the host does not die
 *  with that. What it kept stays. */
const ended = () => gone(["rm", "-f", NAME]);
/** Takes it away, and what it kept: Docker lets go of that a moment after the host has ended. */
function stopped() {
  ended();
  for (let i = 0; i < 100 && !gone(["volume", "rm", "-f", PLACE]); i++) Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, 100);
}

const [what, ...args] = process.argv.slice(2);
if (what !== "serve") { console.error("usage: node framework/cli/gvisor.mjs serve [<path>...]"); process.exit(2); }
if (process.env.APPD_WORKERD === import.meta.filename) {
  // As `appd` starts workerd. Of what that is told only how many threads it has is said here too: the rest is where it is in the image.
  const loops = args.indexOf("--loops");
  process.exit(host(loops < 0 ? [] : ["--multithreaded", "--loops", args[loops + 1]]));
}
await prepare();
const it = spawn(join(ROOT, "framework/cli/appd"), ["serve", ...args], { stdio: "inherit", env: { ...process.env, APPD_WORKERD: import.meta.filename } });
for (const signal of ["SIGINT", "SIGTERM", "SIGHUP"]) process.on(signal, () => it.kill("SIGTERM"));
it.on("error", (e) => { console.error(e.message); stopped(); process.exit(1); }).on("exit", (code) => { stopped(); process.exit(code ?? 1); });
