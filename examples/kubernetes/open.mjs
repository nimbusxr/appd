#!/usr/bin/env node
// A small Kubernetes, all of it with one command: starts an instance of appd, composes the cluster on it, runs two machines on this
// computer (machine/), has `kubectl` apply hello/hello.yaml, and says where to look and what to try. It stays until it is
// ended with Ctrl-C, and takes away everything it started.
//
//   node examples/kubernetes/open.mjs [--building]
//
// With --building the machines and kubectl are in a building whose own server is between them and that instance of appd, and
// that server's line can be cut.
//
// appd is at port 8777 (managed at 8776) and the page at 8080; where somebody has one of these, at the next that is free. So several of
// this can run beside each other. With APPD_URL set it is there: in the instance that answers there, or in one that it starts.
import { execFile, execFileSync, spawn } from "node:child_process";
import { createWriteStream, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { connect } from "node:net";
import { join, relative } from "node:path";
import { docker } from "../../framework/cli/docker.mjs";
import { ROOT, api, appd, open } from "../host.mjs";

process.chdir(ROOT);
const here = (path) => relative(ROOT, join(import.meta.dirname, path)), nap = (ms) => new Promise((on) => setTimeout(on, ms));
const until = async (what, seconds, ok) => { for (const end = Date.now() + seconds * 1000; !(await ok()); await nap(100)) if (Date.now() > end) throw new Error(`${what} took longer than ${seconds} seconds`); };
/** Whether nobody answers at a port. (Listening there would not tell: a Mac lets two have one, where the other listens for every address.) */
const free = async (port) => !(await Promise.all(["127.0.0.1", "::1"].map((host) => new Promise((on) => { const to = connect({ port, host }, () => { to.destroy(); on(true); }).on("error", () => on(false)); })))).includes(true);
const first = async (port, by, ok) => { while (!(await ok(port))) port += by; return port; };

const AT = process.env.APPD_URL ?? `http://127.0.0.1:${await first(8777, 2, async (port) => (await free(port)) && free(port - 1))}`;
const BUILDING = process.argv.includes("--building") ? `http://127.0.0.1:${await first(8977, 1, free)}` : null;
const CLOUD = `${AT}/kubernetes/cluster`, CLUSTER = BUILDING ? `${BUILDING}/@building/kubernetes/cluster` : CLOUD, OWN = join(ROOT, `.data/kubernetes-${new URL(AT).port}`), CONFIG = join(OWN, "kubeconfig"), LOG = join(OWN, "appd.log");
const env = { ...process.env, APPD_URL: AT, KUBECONFIG: CONFIG };

// (Once the terminal is gone nothing can be written there any more, and there is still something to take away.)
for (const out of [process.stdout, process.stderr]) out.on("error", () => {});
const say = (what) => console.log(what);
/** What is going on, in one line that the next one takes the place of; where nobody watches, nothing. */
const now = (what = "") => { if (process.stdout.isTTY) process.stdout.write(`\r\x1b[K${what}`); };
/** Runs something to its end and answers what it said; or stops all of this, with why. */
const has = (why, program, ...args) => { try { return execFileSync(program, args, { env, encoding: "utf8", stdio: ["ignore", "pipe", "pipe"] }).trim(); } catch (e) { throw new Error(`${why}: ${(e.stderr || e.message).trim()}`); } };
const ended = (one) => new Promise((on) => { if (one.exitCode !== null || one.signalCode) on(); else one.once("exit", on); });

const machines = new Map(), names = ["machine-1", "machine-2"];
const program = (name) => [here("machine/machine.mjs"), "--name", name, "--server", CLUSTER, "--data", join(OWN, name)];
const machine = (name) => spawn(process.execPath, program(name), { stdio: ["ignore", "inherit", "inherit"] });
/** Its containers go. (A program that is given a terminal which is gone does not even start.) */
const cleans = (name) => new Promise((on) => execFile(process.execPath, [...program(name), "--clean"], (e, said, wrong) => { say((e ? `the containers of ${name} are still there: ${wrong || e.message}` : said).trim()); on(); }));
let host, server, ending;
/** Everything goes that was started here: the machines, their containers, and what runs appd. */
const end = () => (ending ??= (async () => {
  if (process.stdin.isTTY) process.stdin.setRawMode(false).pause();
  if (machines.size) say("\nending, and taking away the containers ...");
  await Promise.all([...machines.values()].map((one) => { one.kill("SIGTERM"); return ended(one); }));
  await Promise.all([...machines.keys()].map(cleans));
  for (const one of [server, host]) if (one) { one.kill("SIGTERM"); await ended(one); }
})());
for (const signal of ["SIGINT", "SIGTERM", "SIGHUP"]) process.on(signal, () => void end().then(() => process.exit()));

try {
  has("this needs kubectl", "kubectl", "version", "--client");
  await docker("info").catch((e) => { throw new Error(`this needs Docker, and it does not answer: ${e.stderr || e.message}`); });
  await Promise.all(["1", "2", "3"].map((version) => docker("build", "--quiet", "--build-arg", `VERSION=${version}`, "-t", `hello:${version}`, here("hello"))));

  mkdirSync(OWN, { recursive: true });
  const components = here("components");
  if (await api("GET", "/_health", undefined, AT).then(({ status }) => status === 200, () => false)) {
    say(`publishing the cluster's components at ${AT} ...`);
    appd(["publish", components], { url: AT });
  } else {
    say("starting appd (the first time everything is built, which takes some minutes) ...");
    host = spawn(join(ROOT, "framework/cli/appd"), ["serve", components, "--fresh", "--data", join(OWN, "data")], { env, stdio: ["ignore", "pipe", "pipe"] });
    const log = createWriteStream(LOG);
    let said = "", ready = false;
    for (const from of [host.stdout, host.stderr]) from.on("data", (text) => {
      log.write(text);
      said = `${said}${text}`.slice(-4000);
      if (!ready) for (const [, part] of String(text).matchAll(/Compiling (\S+)/g)) now(`  building ${part}`);
      ready ||= /host ready/.test(said);
      if (ready && /restarting/.test(text)) say("appd died, and is started again");
    });
    await until("starting appd", 1800, () => { if (host.exitCode !== null) throw new Error(`appd did not start: ${said}`); return ready; });
    now();
  }
  const are = open(here("compositions/cluster.yaml"), "kubernetes", { url: AT });

  if (BUILDING) {
    say("starting the building's server ...");
    rmSync(join(OWN, "building"), { recursive: true, force: true });
    server = spawn(process.execPath, [join(ROOT, "framework/cli/edge.mjs"), "serve", "--port", new URL(BUILDING).port, "--data", join(OWN, "building")], { stdio: ["ignore", "ignore", "pipe"] });
    server.stderr.pipe(createWriteStream(join(OWN, "building.log")));
    await until("starting the building's server", 600, async () => { if (server.exitCode !== null) throw new Error("the building's server did not start"); return (await api("GET", "/_health", undefined, BUILDING).catch(() => ({}))).status === 200; });
    const { body: { key } } = await api("PUT", "/_edge/nodes/building", { origin: AT, app: "kubernetes", scopes: ["cluster"], plainHttp: true }, BUILDING);
    appd(["enrol", "kubernetes", "building", "--key", key, "--scopes", "cluster"], { url: AT });
    await until("the building's server", 60, async () => (await api("POST", "/_edge/nodes/building/sync", {}, BUILDING)).body.components?.length === Object.keys(are).length);
  }

  for (const [file, address] of [[CONFIG, CLUSTER], ...(BUILDING ? [[`${CONFIG}-cloud`, CLOUD]] : [])]) writeFileSync(file, `apiVersion: v1
kind: Config
clusters: [{ name: appd, cluster: { server: "${address}" } }]
contexts: [{ name: appd, context: { cluster: appd } }]
current-context: appd
`);
  for (const name of names) machines.set(name, machine(name));
  await until("the machines", 30, async () => (await api("GET", "/kubernetes/cluster/api/v1/nodes", undefined, AT)).body.items?.length === names.length);

  // The page is at a port that nobody has: where that is another than the file says, in a copy of it. And in a building its pods stay
  // with their machines however long nobody outside hears of these.
  let hello = here("hello/hello.yaml");
  const port = await first(8080, 1, free), inside = await first(30080, 1, free);
  if (port !== 8080 || inside !== 30080 || BUILDING) {
    const text = readFileSync(hello, "utf8").replace("localhost:8080", `localhost:${port}`).replace("port: 8080, targetPort", `port: ${port}, targetPort`).replace("nodePort: 30080", `nodePort: ${inside}`)
      .replace(/^( *)containers:/m, (line, by) => (BUILDING ? `${by}tolerations: [{ key: node.kubernetes.io/unreachable, operator: Exists, effect: NoExecute }]\n${line}` : line));
    writeFileSync(hello = relative(ROOT, join(OWN, "hello.yaml")), text);
  }
  say(`\nkubectl apply -f ${hello}`);
  say(has("kubectl did not apply it", "kubectl", "apply", "-f", hello));
  has("the three pods did not come up", "kubectl", "rollout", "status", "deployment/hello", "--timeout=120s");
  const page = `http://localhost:${has("there is no service", "kubectl", "get", "service/hello", "-o", "jsonpath={.spec.ports[0].port}")}`;
  const answers = () => fetch(page, { headers: { accept: "application/json" } }).then((is) => is.json()).then((is) => `pod/${is.pod}`, () => "nobody");
  await until(`for one of these pods to answer at ${page}`, 20, async () => has("there are no pods", "kubectl", "get", "pods", "-o", "name").split("\n").includes(await answers()));

  say(`
Three pods are up, and answer at  ${page}  (the page shows which of them did)

In another terminal, watch them:

  export KUBECONFIG=${CONFIG} APPD_URL=${AT}
  kubectl get pods -o wide -w

And in a third one, after the same first line:

  A container dies, and is back:
    docker kill $(docker ps -qf name=$(kubectl get pods -o name | head -1 | cut -d/ -f2))
  More of them, or fewer:
    kubectl scale deployment/hello --replicas=6
  A new version, pod by pod, and appd itself dies in the middle of it:
    kubectl set image deployment/hello hello=hello:2; sleep 1; kill -9 $(lsof -ti tcp:${new URL(AT).port} -sTCP:LISTEN)
  And back:
    kubectl rollout undo deployment/hello

In this terminal, 1 cuts machine-1 off, and 1 again puts its line back; 2 does it to machine-2. Ctrl-C ends everything.
${BUILDING ? `
All of this asks the building's own server. 0 cuts its line to appd, and 0 again puts it back. Do any of the above while it is cut. What
appd itself knows of the cluster meanwhile, and what it has once the line is back:

  kubectl --kubeconfig ${CONFIG}-cloud get pods
` : ""}What else there is to try, and how it is made: ${here("README.md")}${host ? `. What appd writes: ${relative(ROOT, LOG)}` : ""}
`);
  // Who watches wants to cut one of them off: its number does, and again puts the line back.
  const cut = new Set();
  if (process.stdin.isTTY) {
    process.stdin.setRawMode(true).on("data", (keys) => {
      for (const key of keys.toString()) {
        const one = names[Number(key) - 1];
        if (key === "\u0003" || key === "q") void end().then(() => process.exit());
        else if (key === "0" && BUILDING) {
          const up = cut.delete("building") || !cut.add("building");
          void api("POST", "/_edge/nodes/building/link", { up }, BUILDING).then(() => say(up ? "the building's line is back" : "the building's line is cut"));
        }
        else if (one) machines.get(one).kill(cut.delete(one) ? "SIGUSR2" : (cut.add(one), "SIGUSR1"));
      }
    });
  }
  await Promise.race([...machines.values(), ...[server, host].filter(Boolean)].map(ended));
  if (!ending) throw new Error("one of the machines, or appd, has ended");
} catch (e) {
  if (!ending) { console.error(e.message); process.exitCode = 1; }
}
await end();
