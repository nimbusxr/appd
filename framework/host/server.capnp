# An edge server for standalone workerd (ADR 87, src/server.ts), in a building and on a developer's machine.
#
# In a building (framework/server/keeper.sh) it is told --cluster-addr on its command line, whether it is the only one there or
# one of several. What it has is then in a bucket of the building's own (WORKERD_CLUSTER_BUCKET,
# WORKERD_CLUSTER_KEY, AWS_*). The node lives in one of the servers at a time, any of them sends what it is asked
# on to where it lives, and another goes on for one that dies. Port 7000 is the servers' own, on a network between
# them. GET /ready on it says whether this one may be counted on.
#
# On a developer's machine (framework/cli/edge.mjs) it has no bucket, and keeps what it has in a folder:
#   workerd serve --experimental framework/host/server.capnp -d do-storage=<folder> -d asks=<folder>
#
# Which systems outside it asks by itself is in `asks.json` in the folder `asks`, if it has one, and may change while this runs: whoever starts this puts there
# what the operator says (framework/relay/src/outside.rs, framework/cli/edge.mjs), and is asked for that folder.
using Workerd = import "/workerd/workerd.capnp";

const config :Workerd.Config = (
  services = [
    (name = "server", worker = .server),
    # workerd's own name for it: whoever joins others by the command line has to have a disk called this.
    (name = "do-storage", disk = (writable = true)),
    (name = "asks", disk = (writable = false)),
    (name = "outside", network = .outside),
    .tls,
  ],
  sockets = .sockets,
);

const sockets :List(Workerd.Socket) = [
  # Whoever is in the building: what nodes say to each other, sealed, and nothing else.
  (name = "building", address = "0.0.0.0:8787", http = (), service = (name = "server", entrypoint = "Building")),
  # This machine or container only: who uses its node, and who looks after it.
  (name = "http", address = "127.0.0.1:8790", http = (), service = "server"),
];

# The way out: to the origin, and to other nodes of the building. A component's isolate has none.
# Whose certificates are believed is said here: every public authority, or, in a configuration that
# has this one's worker, a company's own and no other (framework/cli/edge.mjs --authority).
const outside :Workerd.Network = (allow = ["public", "private", "local"], tlsOptions = (trustBrowserCas = true));

# The way to systems that are shown a certificate, or that show one from an authority of the operator's own: as in workerd.capnp.
const tls :Workerd.Service = (name = "tls", external = (address = "unix:/dev/shm/appd-tls/socket", http = ()));

const server :Workerd.Worker = (
  modules = [
    (name = "server.js", esModule = embed "../../dist/server.js"),
    # The node a phone runs (framework/edge/, Rust), compiled to WebAssembly.
    (name = "node.wasm", wasm = embed "../../dist/node.wasm"),
  ],
  compatibilityDate = "2026-12-01",
  bindings = [
    # A component is held to its memory by its own code (framework/core/src/limits.rs, 64 MB for each request it is
    # in the middle of). This is for what that does not see: all of them at once, and what V8 keeps for them.
    (name = "LOADER", workerLoader = (id = "components", limits = (memoryMb = 1024))),
    (name = "NODES", durableObjectNamespace = "EdgeNode"),
    (name = "OUTSIDE", service = "outside"),
    (name = "TLS", service = "tls"),
    # What this server's own node is. On a developer's machine flags of the same names say it.
    (name = "ORIGIN", fromEnvironment = "APPD_ORIGIN"),
    (name = "APP", fromEnvironment = "APPD_APP"),
    (name = "SCOPES", fromEnvironment = "APPD_SCOPES"),
    (name = "SAYS", fromEnvironment = "APPD_SAYS"),
    (name = "OPERATOR", fromEnvironment = "APPD_OPERATOR"),
    (name = "PEERS", fromEnvironment = "APPD_PEERS"),
    (name = "FIRST", fromEnvironment = "APPD_FIRST"),
    (name = "ALLOW_PLAIN_HTTP", fromEnvironment = "APPD_ALLOW_PLAIN_HTTP"),
    # The file of the authority this server was started with, if it believes no other.
    (name = "AUTHORITY", fromEnvironment = "APPD_AUTHORITY"),
    # The addresses and keys of the systems outside that its own node asks by itself (framework/core/src/outside.rs, `Set`): from a file, so that
    # they are in nobody's environment, and that is read again every second.
    (name = "ASKS", service = "asks"),
    (name = "VERSION", fromEnvironment = "APPD_VERSION"),
    # The name of the machine or container this runs in.
    (name = "SERVER", fromEnvironment = "HOSTNAME"),
    (name = "READY", fromEnvironment = "APPD_READY"),
  ],
  durableObjectNamespaces = [
    # A node works also when nobody asks it anything: it stays.
    (className = "EdgeNode", uniqueKey = "appd-edge-node", enableSql = true, preventEviction = true),
  ],
  durableObjectStorage = (localDisk = "do-storage"),
);
