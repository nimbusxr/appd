// The pods of one machine: starts their containers, starts them again, asks them how they are, ends them, and says so. Which
// pods there are and on which machine each is, others decide; this goes by what the cluster's API says, and by what it said
// last where it cannot be reached.
import { connect } from "node:net";
import { containers, docker, happens, lines, maybe, network, NETWORK, run } from "./docker.mjs";
import { log, Refused, sleep, time } from "./server.mjs";

const MERGE = { type: "application/merge-patch+json" };
/** What is written on a container: whose it is, how often it was started again, and which machine of which cluster it is on. (Not in
 *  a kubelet's words: Docker Desktop does not list a container that has ended and has the label `io.kubernetes.pod.name`.) */
const OF = Object.fromEntries(["pod", "namespace", "uid", "container", "restart", "machine", "server"].map((one) => [one, `appd.example/${one}`]));
/** The labels of all containers of a machine. */
export const labels = (machine, url) => ({ [OF.machine]: machine, [OF.server]: url });
/** On a pod: at which port of this computer each port of its containers is. (A container's own address cannot be reached from a Mac.) */
export const PORTS = "appd/host-ports";
/** One that ended is started again at once, the next time after so many seconds, then after twice as many, up to the most; and
 *  at once again when it ran for so long. After how many it is looked again whether one can be made that could not be. */
const FIRST_S = 10, MOST_S = 300, WELL_S = 600, LOOKED_S = 5;

/** "250m", "64Mi", "2" as a number. */
function quantity(text) {
  const [, n, unit] = /^([\d.]+)([a-zA-Z]*)$/.exec(String(text)) ?? [0, 0, ""];
  const by = { m: 1e-3, k: 1e3, M: 1e6, G: 1e9, T: 1e12, Ki: 2 ** 10, Mi: 2 ** 20, Gi: 2 ** 30, Ti: 2 ** 40 }[unit] ?? 1;
  return Number(n) * by;
}
const key = (pod) => `${pod.metadata.namespace}/${pod.metadata.name}`;
const at = (pod, more = "") => `/api/v1/namespaces/${pod.metadata.namespace}/pods/${pod.metadata.name}${more}`;

export class Pods {
  constructor(machine, server, kept) {
    Object.assign(this, { machine, server, kept, all: new Map(), heard: false });
    this.labels = labels(machine, server.url);
    /** The last line of each container that the cluster has. */
    this.told = new Map(Object.entries(kept.read("lines", {})));
    for (const pod of kept.read("pods", [])) this.has(pod);
  }
  begin() {
    void this.listens();
    void this.server.follow("/api/v1/pods", {
      fields: `spec.nodeName=${this.machine}`,
      all: async (items) => {
        this.heard = true;
        const uids = new Set(items.map((pod) => pod.metadata.uid));
        for (const pod of items) this.has(pod);
        for (const [uid, pod] of this.all) if (!uids.has(uid)) pod.gone();
        // Containers of pods that nobody knows any more.
        for (const { Id, Labels } of await containers(this.labels)) if (!this.all.has(Labels[OF.uid])) { log(`${Labels[OF.namespace]}/${Labels[OF.pod]} is no pod any more: its container goes`); await maybe("DELETE", `/containers/${Id}?force=1`); }
      },
      one: async (type, pod) => { if (type === "DELETED") this.all.get(pod.metadata.uid)?.gone(); else this.has(pod); },
    });
  }
  /** What the API says of one. */
  has(object) {
    const pod = this.all.get(object.metadata.uid) ?? new Pod(this, object);
    this.all.set(object.metadata.uid, pod);
    pod.is(object);
    this.keep();
  }
  forget(pod) {
    this.all.delete(pod.uid);
    for (const name of this.told.keys()) if (name.startsWith(`${pod.uid}/`)) this.told.delete(name);
    this.keep();
  }
  keep() { this.kept.write("pods", () => [...this.all.values()].map((pod) => pod.object)); }
  /** Docker says at once when something ends. */
  async listens() {
    for (;;) {
      try {
        const heard = happens(this.labels), first = heard.next();
        for (const pod of this.all.values()) pod.look();
        for (let next = await first; !next.done; next = await heard.next()) if (["die", "start", "destroy", "oom"].includes(next.value.Action)) this.all.get(next.value.Actor.Attributes[OF.uid])?.look();
      } catch (e) { log(`Docker does not answer: ${e.message}`); }
      await sleep(1000);
    }
  }
}

/** One pod: what the API says of it, and its containers as Docker has them. */
class Pod {
  constructor(pods, object) {
    Object.assign(this, { pods, server: pods.server, object, uid: object.metadata.uid, over: false, crashes: new Map(), cares: new Map(), read: new Set(), events: new Map() });
    this.began = object.status?.startTime ?? time();
    this.address = object.status?.podIP;
    this.ports = JSON.parse(object.metadata.annotations?.[PORTS] ?? "{}");
    this.conditions = new Map([["PodScheduled", { type: "PodScheduled", status: "True", lastTransitionTime: this.began }], ...(object.status?.conditions ?? []).map((one) => [one.type, one])]);
    /** What the cluster was told last. */
    this.said = "";
    log(`${key(object)}  ${object.spec.containers.map((one) => one.image).join(", ")}`);
  }
  is(object) {
    // How it is, this knows itself: what is wanted of it is what counts here.
    const wants = ({ spec, metadata }) => JSON.stringify([spec, metadata.deletionTimestamp]), other = wants(object) !== wants(this.object);
    for (const one of object.status?.conditions ?? []) if (one.type === "PodScheduled") this.conditions.set(one.type, one);
    if (this.said) {
      // While this machine was not heard of, somebody may have taken its pods for not ready: it is said again how they are.
      const how = ({ phase, conditions = [] } = {}) => JSON.stringify([phase, conditions.map((one) => `${one.type} ${one.status}`).sort()]), status = JSON.parse(this.said);
      if (how(object.status) !== how(status) && !this.server.waits(this.uid, "status")) this.says(status);
      object = { ...object, status };
    }
    this.object = object;
    if (other || !this.seen) this.look();
  }
  gone() { this.over = true; this.look(); }

  /** Sees how things are, and to what is to be done about it. What is heard meanwhile is seen to right after. */
  look() {
    if (this.looking) { this.more = true; return; }
    this.looking = (async () => {
      do {
        this.more = false;
        this.seen = true;
        try { await this.see(); } catch (e) { log(`${key(this.object)}  ${e.message}`); this.later("see", 2000); }
      } while (this.more);
      this.looking = null;
    })();
  }
  later(what, ms) { clearTimeout(this[`${what}Timer`]); this[`${what}Timer`] = setTimeout(() => this.look(), ms); }

  /** Its containers, by name, the newest first. */
  async found() {
    const by = new Map();
    for (const { Id } of await containers({ ...this.pods.labels, [OF.uid]: this.uid })) {
      const one = await maybe("GET", `/containers/${Id}/json`);
      if (!one) continue;
      const { State: state, Config: { Labels: written, Image: image }, NetworkSettings: { Networks: nets, Ports: ports } } = one, name = written[OF.container];
      const real = (date) => (date?.startsWith("0001") ? null : date), all = by.get(name) ?? [];
      all.push({
        id: Id, name, image, imageId: one.Image, restart: Number(written[OF.restart]), running: state.Running, started: real(state.StartedAt), exit: state.ExitCode, killed: state.OOMKilled,
        // One that could not be started never ran, and has ended all the same.
        ended: state.Running ? null : real(state.FinishedAt) ?? (state.Error ? one.Created : null), why: state.Error || null, inside: one.HostConfig.NetworkMode,
        address: Object.values(nets ?? {})[0]?.IPAddress || null, ports: Object.fromEntries(Object.entries(ports ?? {}).filter(([, on]) => on?.length).map(([port, on]) => [port.split("/")[0], Number(on[0].HostPort)])),
      });
      by.set(name, all.sort((a, b) => b.restart - a.restart));
    }
    return by;
  }

  async see() {
    let found = await this.found();
    if (this.over || this.object.metadata.deletionTimestamp) return this.end(found);
    for (const all of found.values()) for (const one of all.slice(0, 2)) this.reads(one);
    // One that has done what it was there for is not run again, whatever becomes of its containers.
    if (["Succeeded", "Failed"].includes(this.object.status?.phase)) return;
    const { spec } = this.object, shown = [];
    const still = (want) => { const [now, before] = found.get(want.name) ?? []; return { want, now, before, waits: now ? null : { reason: "ContainerCreating" } }; };
    for (const [i, want] of spec.containers.entries()) {
      let [now, before] = found.get(want.name) ?? [], waits = null;
      // The others are in the first one's network: they go with it.
      if (i > 0 && now?.running && now.inside !== `container:${shown[0].now?.id}`) { await maybe("POST", `/containers/${now.id}/stop?t=1`); this.more = true; }
      const ends = now && !now.running && now.ended, again = !now || (ends && (spec.restartPolicy ?? "Always") !== "Never" && (spec.restartPolicy !== "OnFailure" || now.exit !== 0));
      if (ends) this.cares.get(want.name)?.stop();
      if (now && !now.running && !now.ended) { await this.starts(want, now.id); this.more = true; }
      else if (again && !(i > 0 && !shown[0].now?.running)) {
        const wait = ends ? this.crashed(want, now) : 0;
        if (wait > 0) {
          this.later("again", wait);
          waits = { reason: "CrashLoopBackOff", message: `back-off ${this.crashes.get(want.name).wait}s restarting failed container=${want.name} pod=${this.object.metadata.name}_${this.object.metadata.namespace}(${this.uid})` };
        } else {
          this.say([...shown, ...spec.containers.slice(i).map(still)]);
          waits = await this.make(want, now ? now.restart + 1 : 0, shown[0]?.now?.id);
          if (before) await maybe("DELETE", `/containers/${before.id}?force=1`);
          if (!waits) [now, before] = (found = await this.found()).get(want.name) ?? [];
          else this.later("again", LOOKED_S * 1000);
        }
      } else if (again) waits = { reason: "ContainerCreating" };
      if (now?.running) this.care(want, now);
      if (now) this.reads(now);
      shown.push({ want, now, before, waits });
    }
    const first = shown[0].now;
    if (first?.running) { this.address = first.address; this.ports = first.ports; }
    this.say(shown);
  }

  /** How many milliseconds one that has ended waits before it is started again. */
  crashed(want, now) {
    let crash = this.crashes.get(want.name);
    if (crash?.id !== now.id) {
      const ran = now.started ? (Date.parse(now.ended) - Date.parse(now.started)) / 1000 : 0;
      // (As far as this program does not remember, how often it was started again says how often it had ended.)
      const last = crash ? crash.wait : now.restart ? Math.min(MOST_S, FIRST_S * 2 ** (now.restart - 2)) : null;
      this.crashes.set(want.name, crash = { id: now.id, wait: ran > WELL_S || last === null ? 0 : last < FIRST_S ? FIRST_S : Math.min(MOST_S, last * 2) });
      log(`${key(this.object)}  ${want.name} ended with ${now.exit}${now.why ? ` (${now.why})` : ""}${crash.wait ? `: again in ${crash.wait} s` : ""}`);
      if (crash.wait) this.event("Warning", "BackOff", `Back-off restarting failed container ${want.name} in pod ${this.object.metadata.name}_${this.object.metadata.namespace}(${this.uid})`, want);
    }
    return Date.parse(now.ended) + crash.wait * 1000 - Date.now();
  }

  /** Makes a container and starts it. What keeps it from that, or null. */
  async make(want, restart, beside) {
    const { metadata, spec } = this.object, image = await maybe("GET", `/images/${want.image}/json`);
    if (!image) {
      const [reason, message] = want.imagePullPolicy === "Never" ? ["ErrImageNeverPull", `Container image "${want.image}" is not present with pull policy of Never`] : ["ImagePullBackOff", `Back-off pulling image "${want.image}": this machine pulls none, and it is not here`];
      if (this.missed !== want.image) {
        log(`${key(this.object)}  there is no image ${want.image} on this machine`);
        this.event("Warning", reason === "ErrImageNeverPull" ? reason : "Failed", message, want);
        this.event("Warning", "Failed", `Error: ${reason}`, want);
      }
      this.missed = want.image;
      return { reason, message };
    }
    this.missed = undefined;
    const cannot = spec.volumes?.length ? "volumes" : spec.initContainers?.length ? "containers that run before the others (initContainers)" : null, env = cannot ? null : this.env(want);
    if (cannot || typeof env === "string") {
      const message = cannot ? `this machine knows no ${cannot}` : env;
      this.event("Warning", "Failed", `Error: ${message}`, want);
      return { reason: "CreateContainerConfigError", message };
    }
    this.event("Normal", "Pulled", `Container image "${want.image}" already present on machine`, want);
    const read = (text) => text.replace(/\$\((\w+)\)/g, (all, name) => env.find(([is]) => is === name)?.[1] ?? all), limits = want.resources?.limits ?? {};
    // All ports of the pod are the first container's: the others are in its network.
    const probes = (one) => ["readinessProbe", "livenessProbe", "startupProbe"].map((what) => port(one, (one[what]?.httpGet ?? one[what]?.tcpSocket)?.port));
    const ports = beside ? [] : [...new Set(spec.containers.flatMap((one) => [...(one.ports ?? []).map((is) => is.containerPort), ...probes(one)]))].filter(Boolean);
    const make = (same) => docker("POST", `/containers/create?name=${encodeURIComponent(`k8s_${want.name}_${metadata.name}_${metadata.namespace}_${this.uid}_${restart}`)}`, {
      Image: want.image, ...(want.command && { Entrypoint: want.command.map(read) }), ...(want.args && { Cmd: want.args.map(read) }), Env: env.map(([name, is]) => `${name}=${is}`), WorkingDir: want.workingDir,
      User: want.securityContext?.runAsUser === undefined ? undefined : String(want.securityContext.runAsUser),
      Labels: { ...this.pods.labels, [OF.pod]: metadata.name, [OF.namespace]: metadata.namespace, [OF.uid]: this.uid, [OF.container]: want.name, [OF.restart]: String(restart) },
      ...(!beside && { Hostname: metadata.name.slice(0, 63), ExposedPorts: Object.fromEntries(ports.map((port) => [`${port}/tcp`, {}])) }),
      HostConfig: {
        NetworkMode: beside ? `container:${beside}` : NETWORK, RestartPolicy: { Name: "no" }, Memory: limits.memory ? quantity(limits.memory) : 0, NanoCpus: limits.cpu ? Math.round(quantity(limits.cpu) * 1e9) : 0, ReadonlyRootfs: !!want.securityContext?.readOnlyRootFilesystem,
        // Only this computer reaches it. A container that is started again has the port it had, so that whoever forwards to it need not be told.
        PortBindings: Object.fromEntries(ports.map((port) => [`${port}/tcp`, [{ HostIp: "127.0.0.1", HostPort: same && this.ports[port] ? String(this.ports[port]) : "" }]])),
      },
      ...(!beside && same && this.address && { NetworkingConfig: { EndpointsConfig: { [NETWORK]: { IPAMConfig: { IPv4Address: this.address } } } } }),
    });
    let Id;
    try { await network(); ({ Id } = await make(true)); } catch (e) {
      this.event("Warning", "Failed", `Error: ${e.message}`, want);
      return { reason: "CreateContainerError", message: e.message };
    }
    this.event("Normal", "Created", `Created container: ${want.name}`, want);
    const why = await this.starts(want, Id, async () => { await maybe("DELETE", `/containers/${Id}?force=1`); return (await make(false)).Id; });
    // One that cannot be started has ended, and is started again as any that has.
    if (why) this.more = true;
    return why ? { reason: "RunContainerError", message: why } : null;
  }
  /** `anew`: makes it once more, with another address and other ports, should somebody have the ones it had. */
  async starts(want, id, anew) {
    try { await docker("POST", `/containers/${id}/start`); } catch (e) {
      if (anew && /already in use|already allocated|not available/i.test(e.message)) return this.starts(want, await anew());
      this.event("Warning", "Failed", `Error: failed to start container "${want.name}": ${e.message}`, want);
      return e.message;
    }
    log(`${key(this.object)}  started ${want.name}`);
    this.event("Normal", "Started", `Started container ${want.name}`, want);
    return null;
  }
  /** What it finds in its environment, as pairs; or why that cannot be said. */
  env(want) {
    const { metadata, spec } = this.object, all = [];
    const fields = { "metadata.name": metadata.name, "metadata.namespace": metadata.namespace, "metadata.uid": this.uid, "spec.nodeName": spec.nodeName, "status.hostIP": "127.0.0.1", "status.podIP": this.address };
    for (const { name, value, valueFrom } of want.env ?? []) {
      const field = valueFrom?.fieldRef?.fieldPath, label = /^metadata\.(labels|annotations)\['(.+)'\]$/.exec(field ?? "");
      const is = valueFrom ? (label ? metadata[label[1]]?.[label[2]] ?? "" : fields[field]) : (value ?? "").replace(/\$\((\w+)\)/g, (as, of) => all.find(([is]) => is === of)?.[1] ?? as);
      if (is === undefined) return `this machine cannot say what ${name} is to be: ${JSON.stringify(valueFrom)}`;
      all.push([name, is]);
    }
    return all;
  }

  /** Ends it: each container is told, and has its time to finish. Then the pod is deleted for good. */
  async end(found) {
    const { metadata, spec } = this.object, grace = this.over && !metadata.deletionTimestamp ? 1 : metadata.deletionGracePeriodSeconds ?? spec.terminationGracePeriodSeconds ?? 30, all = [...found.values()].flat();
    for (const care of this.cares.values()) care.stop();
    clearTimeout(this.againTimer);
    await Promise.all(all.filter((one) => one.running).map(async (one) => {
      this.event("Normal", "Killing", `Stopping container ${one.name}`, one);
      await maybe("POST", `/containers/${one.id}/stop?t=${grace}`);
    }));
    for (const one of all) await maybe("DELETE", `/containers/${one.id}?force=1`);
    log(`${key(this.object)}  ended`);
    if (!this.over) this.server.say(this.uid, "DELETE", at(this.object), { apiVersion: "v1", kind: "DeleteOptions", gracePeriodSeconds: 0, preconditions: { uid: this.uid } });
    this.more = false;
    this.pods.forget(this);
  }

  // ---- how its containers are

  /** Asks a container how it is, as its probes say, until it ends. */
  care(want, now) {
    const had = this.cares.get(want.name);
    if (had?.id === now.id) return;
    had?.stop();
    // One that was running before this program was, is as it was said to be.
    const was = this.object.status?.containerStatuses?.find((one) => one.containerID === `docker://${now.id}`);
    const is = { id: now.id, on: true, started: !want.startupProbe || !!was?.started, ready: (!want.readinessProbe && !want.startupProbe) || !!was?.ready, stop: () => { is.on = is.ready = false; } };
    this.cares.set(want.name, is);
    const every = async (what, probe, well, ill) => {
      let good = 0, bad = 0;
      // (No program listens in the moment it is started: asked then, each would begin with a warning.)
      await sleep(Math.max(0, Date.parse(now.started) + Math.max(300, (probe.initialDelaySeconds ?? 0) * 1000) - Date.now()));
      for (; is.on; await sleep((probe.periodSeconds ?? 10) * 1000)) {
        if (what === "Startup" ? is.started : !is.started) continue;
        const why = await probed(probe, want, now, this.address);
        if (!is.on) return;
        if (why === null) { bad = 0; if (++good >= (probe.successThreshold ?? 1)) well?.(); continue; }
        good = 0;
        this.event("Warning", "Unhealthy", `${what} probe failed: ${why}`, want);
        if (++bad >= (probe.failureThreshold ?? 3)) { bad = 0; await ill(); }
      }
    };
    const turns = (what, to) => { if (is[what] !== to) { is[what] = to; this.look(); } };
    const ends = (what) => async () => {
      this.event("Normal", "Killing", `Container ${want.name} failed ${what} probe, will be restarted`, want);
      is.stop();
      await maybe("POST", `/containers/${now.id}/stop?t=${this.object.spec.terminationGracePeriodSeconds ?? 30}`);
    };
    if (want.startupProbe) void every("Startup", want.startupProbe, () => { is.started = true; if (!want.readinessProbe) is.ready = true; this.look(); }, ends("startup"));
    if (want.readinessProbe) void every("Readiness", want.readinessProbe, () => turns("ready", true), () => turns("ready", false));
    if (want.livenessProbe) void every("Liveness", want.livenessProbe, null, ends("liveness"));
  }
  /** Whether it takes requests now, and where: for whoever forwards them on this machine. */
  get takes() { return !this.over && !this.object.metadata.deletionTimestamp && this.object.spec.containers.every((one) => this.cares.get(one.name)?.ready) ? this.ports : null; }

  // ---- what is said of it

  /** `shown`: each container that is wanted, as it is `now`, the one `before` it, and what it `waits` for. */
  say(shown) {
    const { metadata, spec } = this.object;
    const ended = (one) => ({ exitCode: one.exit, reason: one.why ? "StartError" : one.killed ? "OOMKilled" : one.exit === 0 ? "Completed" : "Error", ...(one.why && { message: one.why }), startedAt: time(Date.parse(one.started ?? one.ended)), finishedAt: time(Date.parse(one.ended)), containerID: `docker://${one.id}` });
    const containerStatuses = shown.map(({ want, now, before, waits }) => {
      const care = this.cares.get(want.name), last = now?.ended && waits ? now : before, here = now?.running && care?.id === now.id;
      return {
        name: want.name, image: want.image, imageID: now ? `docker://${now.imageId}` : "", ...(now && { containerID: `docker://${now.id}` }), restartCount: now?.restart ?? 0, ready: !!(here && care.ready), started: !!(here && care.started),
        state: waits ? { waiting: { reason: waits.reason, ...(waits.message && { message: waits.message }) } } : now?.running ? { running: { startedAt: time(Date.parse(now.started)) } } : now?.ended ? { terminated: ended(now) } : { waiting: { reason: "ContainerCreating" } },
        lastState: last?.ended ? { terminated: ended(last) } : {},
      };
    });
    const well = containerStatuses.every((one) => one.state.terminated?.exitCode === 0), waiting = containerStatuses.some((one) => one.state.waiting && !one.lastState.terminated);
    // (With any other policy than these two, one that ended is about to be started again.)
    const over = (spec.restartPolicy === "Never" && containerStatuses.every((one) => one.state.terminated)) || (spec.restartPolicy === "OnFailure" && well);
    const phase = over ? (well ? "Succeeded" : "Failed") : waiting ? "Pending" : "Running";
    const unready = containerStatuses.filter((one) => !one.ready).map((one) => one.name);
    const condition = (type, well, reason, message) => {
      const had = this.conditions.get(type), status = well ? "True" : "False";
      this.conditions.set(type, { type, status, lastTransitionTime: had?.status === status ? had.lastTransitionTime : time(), ...(!well && { reason, message }) });
    };
    condition("Initialized", true);
    for (const type of ["ContainersReady", "Ready"]) condition(type, !unready.length, over && phase === "Succeeded" ? "PodCompleted" : "ContainersNotReady", `containers with unready status: [${unready.join(" ")}]`);
    const status = {
      ...(metadata.generation && { observedGeneration: metadata.generation }), phase, conditions: [...this.conditions.values()], hostIP: "127.0.0.1", hostIPs: [{ ip: "127.0.0.1" }], startTime: this.began, containerStatuses, qosClass: qos(spec),
      ...(this.address && phase !== "Pending" && { podIP: this.address, podIPs: [{ ip: this.address }] }),
    };
    const ports = JSON.stringify(this.ports);
    if (this.address && ports !== "{}" && metadata.annotations?.[PORTS] !== ports && this.saidPorts !== ports) this.server.say(this.uid, "PATCH", at(this.object), { metadata: { uid: this.uid, annotations: { [PORTS]: this.saidPorts = ports } } }, { ...MERGE, instead: "ports" });
    const text = JSON.stringify(status);
    if (text === this.said) return;
    this.said = text;
    this.object.status = status;
    this.pods.keep();
    this.says(status);
  }
  says(status) { this.server.say(this.uid, "PATCH", at(this.object, "/status"), { metadata: { uid: this.uid }, status }, { ...MERGE, instead: "status" }); }
  /** Something happened to it. The same again only counts up. */
  event(type, reason, message, want) {
    const { metadata } = this.object, had = this.events.get(`${reason} ${message}`), now = time();
    if (had) {
      had.count++;
      return this.server.say(this.uid, "PATCH", `/api/v1/namespaces/${metadata.namespace}/events/${had.name}`, { count: had.count, lastTimestamp: now }, { ...MERGE, instead: had.name });
    }
    const name = `${metadata.name}.${(BigInt(Date.now()) * 1_000_000n + BigInt(Math.floor(Math.random() * 1_000_000))).toString(16)}`;
    this.events.set(`${reason} ${message}`, { name, count: 1 });
    this.server.say(this.uid, "POST", `/api/v1/namespaces/${metadata.namespace}/events`, {
      apiVersion: "v1", kind: "Event", metadata: { name, namespace: metadata.namespace }, type, reason, message, count: 1, firstTimestamp: now, lastTimestamp: now, source: { component: "kubelet", host: this.pods.machine }, reportingComponent: "kubelet", reportingInstance: this.pods.machine,
      involvedObject: { apiVersion: "v1", kind: "Pod", namespace: metadata.namespace, name: metadata.name, uid: this.uid, fieldPath: `spec.containers{${want.name}}` },
    });
  }

  /** What a container writes is sent on, a second's worth at a time; the first of it at once. Docker keeps it as well: while the
   *  API cannot be reached nothing is read, and then it goes on after the last line that arrived. */
  reads(now) {
    if (this.read.has(now.id)) return;
    this.read.add(now.id);
    const { told, server } = this.pods, path = `/logs/${this.object.metadata.namespace}/${this.object.metadata.name}/${now.name}`, name = `${this.uid}/${now.name}/${now.restart}`;
    void (async () => {
      for (let going = true; going && !this.over; ) {
        while (server.away !== null) await sleep(1000);
        try {
          let some = [], sending = null, lost = null;
          const send = async () => {
            while (some.length) {
              const these = some.splice(0, 500), last = these.at(-1)[0];
              await server.ask("POST", path, { uid: this.uid, restart: now.restart, lines: these.map(([at, text]) => ({ at: Date.parse(at), text })) }, { key: `${name}/${last}` });
              told.set(name, last);
              this.pods.kept.write("lines", () => Object.fromEntries(told));
              await sleep(1000);
            }
          };
          for await (const line of lines(now.id, told.get(name), 1000)) {
            if (lost) throw lost;
            if (some.push(line) > 1000) some.shift(); // (no more are kept there either)
            sending ??= send().catch((e) => { lost = e; }).finally(() => { sending = null; });
          }
          while (sending) await sending;
          if (lost) throw lost;
          going = !!(await maybe("GET", `/containers/${now.id}/json`))?.State.Running;
        } catch (e) {
          if (e instanceof Refused || e.status === 404) return; // (the pod is gone, or the container)
          await sleep(1000);
        }
      }
    })();
  }
}

const port = (want, is) => (typeof is === "string" && !/^\d+$/.test(is) ? want.ports?.find((one) => one.name === is)?.containerPort : is && Number(is));
/** How a pod is treated when a machine is short of something, by what it asks for. */
function qos({ containers }) {
  const all = containers.map(({ resources: { requests, limits } = {} }) => [requests ?? limits, limits]);
  if (all.every(([requests, limits]) => !requests && !limits)) return "BestEffort";
  return all.every(([requests, limits]) => ["cpu", "memory"].every((what) => limits?.[what] && (requests?.[what] ?? limits[what]) === limits[what])) ? "Guaranteed" : "Burstable";
}
/** Asks a container once. Null: it is well. Otherwise, why not. */
async function probed({ httpGet, tcpSocket, exec, timeoutSeconds = 1 }, want, now, address) {
  const inside = port(want, (httpGet ?? tcpSocket)?.port), outside = now.ports[inside], late = "context deadline exceeded";
  if (exec) {
    const said = await Promise.race([run(now.id, exec.command).catch((e) => ({ exit: 1, wrote: e.message })), sleep(timeoutSeconds * 1000)]);
    return !said ? `command timed out: "${exec.command.join(" ")}" timed out after ${timeoutSeconds}s` : said.exit === 0 ? null : said.wrote || `exit status ${said.exit}`;
  }
  const dial = `dial tcp ${address}:${inside}: `, refused = "connect: connection refused";
  if (!httpGet) return new Promise((on) => {
    // (Something on the way takes the connection even where nobody listens in the container, and lets go of it at once.)
    const it = connect(outside, "127.0.0.1"), says = (why) => { it.destroy(); on(why); };
    it.on("connect", () => setTimeout(() => says(null), 150)).on("error", () => says(dial + refused)).on("close", () => says(dial + refused));
    setTimeout(() => says(`${dial}i/o timeout`), timeoutSeconds * 1000);
  });
  const { scheme = "HTTP", path = "/", httpHeaders = [] } = httpGet;
  try {
    const answer = await fetch(`${scheme.toLowerCase()}://127.0.0.1:${outside}${path}`, { signal: AbortSignal.timeout(timeoutSeconds * 1000), redirect: "manual", headers: { "user-agent": "kube-probe/1.36", connection: "close", ...Object.fromEntries(httpHeaders.map(({ name, value }) => [name, value])) } });
    await answer.body?.cancel();
    return answer.status >= 200 && answer.status < 400 ? null : `HTTP probe failed with statuscode: ${answer.status}`;
  } catch (e) {
    return `Get "${scheme.toLowerCase()}://${address}:${inside}${path}": ${e.name === "TimeoutError" ? late : /ECONN|EPIPE|SOCKET/.test(e.cause?.code) ? dial + refused : e.cause?.message ?? e.message}`;
  }
}
