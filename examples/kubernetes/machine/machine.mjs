#!/usr/bin/env node
// What stands on each machine of the cluster where a kubelet and a kube-proxy stand: it runs the pods that are this
// machine's as containers of Docker, and lets people in to them. Several of them can be on one computer, each a machine of
// its own.
//
//   node machine.mjs --name mac-1 --server http://127.0.0.1:8787/kubernetes/cluster [--data <folder>]
//   node machine.mjs --name mac-1 --server ... --clean     its containers go, and what it had noted
//
// It decides nothing about how many pods there are or on which machine: that is the cluster's. What it does by itself is
// what has to go on when the cluster cannot be reached: containers that end are started again, and who is ready is asked.
// When it is stopped, the containers stay, and it finds them again.
//
// To see what it does when it is cut off: SIGUSR1 cuts its line to the cluster, SIGUSR2 joins it again.
import { rmSync } from "node:fs";
import { arch } from "node:os";
import { join } from "node:path";
import { parseArgs } from "node:util";
import { containers, docker, maybe, NETWORK } from "./docker.mjs";
import { labels, Pods } from "./pods.mjs";
import { Kept, log, Refused, Server, time } from "./server.mjs";
import { Services } from "./services.mjs";

const { name, server: said, data, clean } = parseArgs({ options: { name: { type: "string", default: "mac-1" }, server: { type: "string", default: "http://127.0.0.1:8787/kubernetes/cluster" }, data: { type: "string" }, clean: { type: "boolean", default: false } } }).values;
log.machine = name;
const url = said.replace(/\/$/, ""), folder = data ?? join(import.meta.dirname, "../../../.data/machines", name);
/** How often it says that it is there, and for how long that holds. */
const EVERY_S = 10, HOLDS_S = 40;

if (clean) {
  const all = await containers(labels(name, url));
  for (const { Id } of all) await maybe("DELETE", `/containers/${Id}?force=1`);
  rmSync(folder, { recursive: true, force: true });
  await maybe("DELETE", `/networks/${NETWORK}`).catch(() => {}); // (others may still be in it)
  console.log(`${all.length} containers of ${name} are gone`);
  process.exit(0);
}
const kept = new Kept(folder), server = new Server(url, kept), pods = new Pods(name, server, kept);
for (const signal of ["SIGINT", "SIGTERM"]) process.on(signal, () => { kept.all(); log("is stopped. Its containers go on: --clean removes them"); process.exit(0); });

process.on("SIGUSR1", () => server.cut());
process.on("SIGUSR2", () => server.join());

const [has, version] = await Promise.all([docker("GET", "/info"), docker("GET", "/version")]).catch((e) => { console.error(`Docker does not answer: ${e.message}`); process.exit(1); });
const size = { cpu: String(has.NCPU), memory: `${Math.floor(has.MemTotal / 1024)}Ki`, pods: "110" }, since = time();
const well = (type, status, reason, message) => ({ type, status, reason, message, lastHeartbeatTime: time(), lastTransitionTime: since });
const status = (runs) => ({
  capacity: size, allocatable: size, addresses: [{ type: "InternalIP", address: "127.0.0.1" }, { type: "Hostname", address: name }],
  conditions: [
    well("MemoryPressure", "False", "KubeletHasSufficientMemory", "kubelet has sufficient memory available"),
    well("DiskPressure", "False", "KubeletHasNoDiskPressure", "kubelet has no disk pressure"),
    well("PIDPressure", "False", "KubeletHasSufficientPID", "kubelet has sufficient PID available"),
    runs ? well("Ready", "True", "KubeletReady", "kubelet is posting ready status") : well("Ready", "False", "KubeletNotReady", "container runtime is down"),
  ],
  nodeInfo: { machineID: has.ID, systemUUID: has.ID, bootID: has.ID, kernelVersion: has.KernelVersion, osImage: has.OperatingSystem, containerRuntimeVersion: `docker://${version.Version}`, kubeletVersion: "v1.36-appd", kubeProxyVersion: "", operatingSystem: has.OSType, architecture: { aarch64: "arm64", x86_64: "amd64" }[has.Architecture] ?? arch() },
});
const node = `/api/v1/nodes/${name}`, leases = "/apis/coordination.k8s.io/v1/namespaces/kube-node-lease/leases", patch = { type: "application/merge-patch+json" };
const none = (e) => { if (e instanceof Refused && e.status === 404) return null; throw e; };

/** Says that it is there, and how it is where the cluster has it otherwise. */
async function here() {
  const known = await server.ask("GET", node).catch(none), runs = await docker("GET", "/_ping").then(() => true, () => false), is = status(runs);
  if (!known) {
    const labels = { "kubernetes.io/hostname": name, "kubernetes.io/os": has.OSType, "kubernetes.io/arch": is.nodeInfo.architecture };
    await server.ask("POST", "/api/v1/nodes", { apiVersion: "v1", kind: "Node", metadata: { name, labels }, spec: {}, status: is });
    log(`is a node of ${url}`);
  }
  if (known?.status?.conditions?.find((one) => one.type === "Ready")?.status !== (runs ? "True" : "False")) await server.ask("PATCH", `${node}/status`, { status: is }, patch);
  const spec = { holderIdentity: name, leaseDurationSeconds: HOLDS_S, renewTime: new Date().toISOString().replace("Z", "000Z") };
  if (!(await server.ask("PATCH", `${leases}/${name}`, { spec }, patch).catch(none))) await server.ask("POST", leases, { apiVersion: "coordination.k8s.io/v1", kind: "Lease", metadata: { name, namespace: "kube-node-lease" }, spec });
}
pods.begin();
new Services(server, pods, kept).begin();
log(`runs what ${url} says`);
for (;;) { await here().catch((e) => { if (e instanceof Refused) log(e.message); }); await server.wait(EVERY_S * 1000); }
