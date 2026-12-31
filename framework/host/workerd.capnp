# The application host for standalone workerd. Run with:
#   appd-tls <socket>, and beside it workerd serve --experimental --external-addr tls=unix:<socket> framework/host/workerd.capnp -d state=<data dir>
using Workerd = import "/workerd/workerd.capnp";

const config :Workerd.Config = (
  services = [
    (name = "host", worker = .host),
    (name = "state", disk = (writable = true)),
    .outside,
    .tls,
    .clients,
    .r2,
    .files,
  ],
  sockets = [
    (name = "http", address = "127.0.0.1:8787", http = (), service = "host"),
    # The management API (framework/host/src/manage.ts) is here and nowhere else: what lets people in to the
    # applications does not lead here.
    (name = "management", address = "127.0.0.1:8786", http = (), service = (name = "host", entrypoint = "Management")),
  ],
);

# The way out, for what a composition has its components ask outside (framework/host/src/outside.ts). Only
# the host has it: a component's isolate has no network. "private" and "local" are here because
# what stands in for such a system on this machine is local; in production it is "public".
const outside :Workerd.Service = (name = "outside", network = (allow = ["public", "private", "local"], tlsOptions = (trustBrowserCas = true)));
# The way to systems that are shown a certificate, or that show one from an authority of the operator's own (`tls: own`): the helper beside this
# process makes these connections (framework/tls, src/tls.ts). It is here on a server; elsewhere `--external-addr tls=unix:<socket>` says where.
const tls :Workerd.Service = (name = "tls", external = (address = "unix:/dev/shm/appd-tls/socket", http = ()));

# Where the host reads what an assistant says it is (its Client ID Metadata Document, ADR 62):
# the public internet only, so that an address an assistant gives cannot reach in. A host started
# for development (APPD_DEV_CLIENTS=1) reads a client's document on this machine through `outside`.
const clients :Workerd.Service = (name = "clients", network = (allow = ["public"], tlsOptions = (trustBrowserCas = true)));

# What was released is kept through workerd's file interface (framework/host/src/builds.ts). It is called R2 there; the files are
# in our own bucket, the one that a cluster has anyway (cluster.capnp), and on one machine on that machine's disk.
const r2 :Workerd.Service = (name = "r2", worker = (
  modules = [(name = "r2.js", bundled = "/workerd/r2.js")],
  compatibilityDate = "2026-12-01",
  bindings = [(name = "BLOBS", service = "files")],
));
const files :Workerd.Service = (name = "files", bucket = (path = "r2", localDisk = "state"));

const host :Workerd.Worker = (
  modules = [
    (name = "host.js", esModule = embed "../../dist/host.js"),
    # The composition engine: Rust, compiled to WebAssembly, with no imports.
    (name = "core.wasm", wasm = embed "../../dist/core.wasm"),
  ],
  compatibilityDate = "2026-12-01",
  bindings = [
    # A component is held to its memory by its own code (framework/core/src/limits.rs, 64 MB for each request it is
    # in the middle of). This is for what that does not see: all of them at once, and what V8 keeps for them.
    (name = "LOADER", workerLoader = (id = "components", limits = (memoryMb = 1024))),
    (name = "SUPERVISOR", durableObjectNamespace = "Supervisor"),
    (name = "REGISTRY", durableObjectNamespace = "Registry"),
    (name = "ASSISTANTS", durableObjectNamespace = "Assistants"),
    (name = "ENTITY", durableObjectNamespace = "EntityHost"),
    (name = "WATCH", durableObjectNamespace = "Watch"),
    (name = "LEDGER", durableObjectNamespace = "Ledger"),
    (name = "CHANGES", durableObjectNamespace = "Changes"),
    (name = "CLOCK", durableObjectNamespace = "Clock"),
    (name = "TIMES", durableObjectNamespace = "Times"),
    (name = "QUESTIONS", durableObjectNamespace = "Questions"),
    (name = "BUILDS", r2Bucket = (name = "r2", props = (json = "{\"bucket\": \"builds\"}"))),
    (name = "OUTSIDE", service = "outside"),
    (name = "TLS", service = "tls"),
    (name = "CLIENTS", service = "clients"),
    (name = "DEV_CLIENTS", fromEnvironment = "APPD_DEV_CLIENTS"),
    # "1": this host is for development. A version that is published here again, with other contents, is the newest of them (`appd dev`).
    (name = "DEV_BUILDS", fromEnvironment = "APPD_DEV_BUILDS"),
    # How many megabytes each thread may keep of what components said, to say it again to whoever only looks and
    # is told the same (framework/host/src/remembered.ts): 32, unless said. "0": none.
    (name = "REMEMBER_MB", fromEnvironment = "APPD_REMEMBER_MB"),
    # The public keys of whoever may manage this host: "<name>=<key>,<name>=<key>". Without one, nobody.
    (name = "OPERATORS", fromEnvironment = "APPD_OPERATORS"),
    # Where there are two regions: in which of them this is at home, and who can reach the buckets of both
    # (framework/host/src/regions.ts). The same as what our workerd is told.
    (name = "REGION", fromEnvironment = "WORKERD_CLUSTER_HOME"),
    (name = "FOLLOWERS", fromEnvironment = "WORKERD_CLUSTER_FOLLOWERS"),
    (name = "FOLLOWERS_KEY", fromEnvironment = "WORKERD_CLUSTER_FOLLOWERS_KEY"),
    # Which process this is, for traces, and which region its answers are counted in: "east-a-1".
    (name = "PLACE", fromEnvironment = "APPD_PLACE"),
  ],
  durableObjectNamespaces = [
    (className = "Supervisor", uniqueKey = "appd-supervisor", enableSql = true),
    # What was released, by name and version: a list. What is on it is in the bucket (`BUILDS`), under its fingerprint.
    (className = "Registry", uniqueKey = "appd-registry", enableSql = true),
    (className = "Assistants", uniqueKey = "appd-assistants", enableSql = true),
    (className = "EntityHost", uniqueKey = "appd-entity", enableSql = true),
    # Who is watching what. It keeps nothing: a watch lasts as long as its connection.
    (className = "Watch", uniqueKey = "appd-watch", enableSql = true),
    # Numbers handed out in order, passes that were withdrawn, and which nodes asked.
    (className = "Ledger", uniqueKey = "appd-ledger", enableSql = true),
    # What became of each request that changes something.
    (className = "Changes", uniqueKey = "appd-changes", enableSql = true),
    # What components asked to have run every so often.
    (className = "Clock", uniqueKey = "appd-clock", enableSql = true),
    # How long answers took.
    (className = "Times", uniqueKey = "appd-times", enableSql = true),
    # What an enrolled machine is to ask a system outside for this host. It keeps nothing: the machine asks what there is, again and again.
    (className = "Questions", uniqueKey = "appd-questions", enableSql = true),
  ],
  durableObjectStorage = (localDisk = "state"),
);
