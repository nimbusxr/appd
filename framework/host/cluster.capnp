# The same host (workerd.capnp) as one process of a cluster: what the containers of a cloud
# run (framework/server). Every process of a region runs this, with the region's bucket
# and key in its environment (WORKERD_CLUSTER_BUCKET, WORKERD_CLUSTER_KEY, AWS_*). A durable
# object lives in one process at a time, and any process sends a request on to where it lives.
using Workerd = import "/workerd/workerd.capnp";
using Host = import "workerd.capnp";

const config :Workerd.Config = (
  services = [
    (name = "host", worker = Host.host),
    (name = "state", disk = (writable = true)),
    Host.outside,
    Host.own,
    Host.clients,
    Host.r2,
    Host.files,
  ],
  # Port 7000 is the processes' own, on the region's private network. GET /ready on it is what
  # the region's load balancers ask.
  cluster = (address = "0.0.0.0:7000"),
  # 8787 is where the applications are. 8786 is the management API: for the operator's own network.
  sockets = [
    (name = "http", address = "0.0.0.0:8787", http = (), service = "host"),
    (name = "management", address = "0.0.0.0:8786", http = (), service = (name = "host", entrypoint = "Management")),
  ],
);
