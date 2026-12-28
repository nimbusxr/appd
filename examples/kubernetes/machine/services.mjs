// The way in from this computer: a port for each Service that has one, and each connection there goes to another of the pods
// behind it that are ready. Several machines on one computer share that: whoever has the port has it, and the next takes over.
import { connect, createServer } from "node:net";
import { PORTS } from "./pods.mjs";
import { log } from "./server.mjs";

const HOSTS = ["127.0.0.1", "::1"]; // (no other computer gets in)
const key = ({ metadata: { namespace, name } }) => `${namespace}/${name}`;

export class Services {
  constructor(server, pods, kept) {
    Object.assign(this, { server, pods, kept, open: new Map(), taken: new Set(), said: new Set() });
    /** What the API said last, by namespace and name. */
    this.known = Object.fromEntries(Object.entries(kept.read("services", { services: [], slices: [], pods: [] })).map(([what, all]) => [what, new Map(all.map((one) => [key(one), one]))]));
  }
  begin() {
    const follow = (what, path, short = (one) => one) => void this.server.follow(path, {
      all: async (items) => { this.known[what] = new Map(items.map((one) => [key(one), short(one)])); this.changed(); },
      one: async (type, one) => { if (type === "DELETED") this.known[what].delete(key(one)); else this.known[what].set(key(one), short(one)); this.changed(); },
    });
    follow("services", "/api/v1/services");
    follow("slices", "/apis/discovery.k8s.io/v1/endpointslices");
    // (Of a pod of another machine only this: at which ports of this computer it is, and whether it ends.)
    follow("pods", "/api/v1/pods", ({ metadata: { namespace, name, uid, annotations, deletionTimestamp } }) => ({ metadata: { namespace, name, uid, deletionTimestamp, annotations: { [PORTS]: annotations?.[PORTS] ?? "{}" } } }));
    this.listens();
    setInterval(() => this.listens(), 300);
  }
  changed() {
    this.kept.write("services", () => Object.fromEntries(Object.entries(this.known).map(([what, all]) => [what, [...all.values()]])));
    this.listens();
  }

  /** A port is open for each that a Service has, and no other. */
  listens() {
    const wanted = new Map();
    for (const service of this.known.services.values()) if (["NodePort", "LoadBalancer"].includes(service.spec.type)) for (const one of service.spec.ports ?? [])
      for (const port of [one.nodePort, service.spec.type === "LoadBalancer" && one.port]) if (port) wanted.set(port, { service: key(service), port: one });
    for (const [port, { servers }] of this.open) if (!wanted.has(port)) { for (const one of servers) one.close(); this.open.delete(port); }
    for (const [port, to] of wanted) {
      if (this.open.has(port)) { Object.assign(this.open.get(port), to); continue; }
      const is = { ...to, servers: [], well: false, round: [] };
      this.open.set(port, is);
      for (const host of HOSTS) {
        const one = createServer({ pauseOnConnect: true, allowHalfOpen: true }, (from) => this.forward(is, from));
        one.on("error", (e) => {
          if (e.code === "EADDRNOTAVAIL") return; // (a computer without IPv6)
          if (!this.taken.has(port)) log(`port ${port} of ${to.service} is taken already, by another machine on this computer or by somebody else`);
          this.taken.add(port);
          for (const other of is.servers) other.close();
          if (this.open.get(port) === is) this.open.delete(port);
        });
        one.listen(port, host, () => { if (host === HOSTS[0]) { is.well = true; this.taken.delete(port); log(`${to.service} is at http://localhost:${port}`); this.says(); } });
        is.servers.push(one);
      }
    }
    this.says();
  }
  /** Where its port is open, a Service of type LoadBalancer has an address. */
  says() {
    for (const { metadata, spec, status } of this.known.services.values()) {
      if (spec.type !== "LoadBalancer" || status?.loadBalancer?.ingress?.length || this.said.has(metadata.uid) || !spec.ports.every((one) => this.open.get(one.port)?.well)) continue;
      this.said.add(metadata.uid);
      this.server.say(metadata.uid, "PATCH", `/api/v1/namespaces/${metadata.namespace}/services/${metadata.name}/status`, { status: { loadBalancer: { ingress: [{ hostname: "localhost" }] } } }, { type: "application/merge-patch+json" });
    }
  }

  /** The ports of this computer where the pods behind a Service are, of those that are ready. */
  behind({ service, port: { name, targetPort, port } }) {
    const [namespace, of] = service.split("/"), all = [];
    for (const slice of this.known.slices.values()) {
      if (slice.metadata.namespace !== namespace || slice.metadata.labels?.["kubernetes.io/service-name"] !== of) continue;
      const inside = (slice.ports?.find((one) => (one.name ?? "") === (name ?? "")) ?? slice.ports?.[0])?.port ?? targetPort ?? port;
      for (const { conditions, targetRef } of slice.endpoints ?? []) {
        const { uid, annotations, deletionTimestamp } = this.known.pods.get(`${namespace}/${targetRef?.name}`)?.metadata ?? {}, mine = this.pods.all.get(uid);
        // How a pod of this machine is, is known here first; and at all, where the API cannot be reached.
        const ports = mine ? mine.takes : conditions?.ready === false || deletionTimestamp ? null : JSON.parse(annotations?.[PORTS] ?? "{}");
        if (ports?.[inside]) all.push(ports[inside]);
      }
    }
    return all;
  }
  /** Each of them once in a round, in another order every round: always in the same, somebody who asks in step with others would
   *  meet the same pod each time. */
  forward(is, from) {
    const tried = [];
    from.on("error", () => {});
    const next = () => {
      const all = this.behind(is).filter((one) => !tried.includes(one));
      is.round = is.round.filter((one) => all.includes(one));
      if (!is.round.length) is.round = all.map((one) => [Math.random(), one]).sort(([a], [b]) => a - b).map(([, one]) => one);
      if (!is.round.length) return from.destroy();
      tried.push(is.round.shift());
      const to = connect({ port: tried.at(-1), host: "127.0.0.1", allowHalfOpen: true });
      to.once("error", next);
      to.once("connect", () => {
        if (from.destroyed) return to.destroy();
        to.removeAllListeners("error");
        to.on("error", () => from.destroy());
        from.on("close", () => to.destroy());
        to.on("close", () => from.destroySoon());
        from.pipe(to).pipe(from);
      });
    };
    next();
  }
}
