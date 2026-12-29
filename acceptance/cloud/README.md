# A cloud to break

appd as it runs in production, in containers on this machine: two regions with two zones each, a third place, and the
distances between them. The servers are the image that is installed (`framework/server/`), as it is. Everything else a
cloud has is made here, and exists for the tests and for showing it.

It is one Docker Compose file, [`compose.yaml`](compose.yaml), and `docker compose` is what does things to it:

```sh
mise run cloud                                            # builds what changed, and starts it: http://127.0.0.1:8787
cd acceptance/cloud
docker compose ps                                         # what there is; a thing's name says where it is
docker compose kill appd-east-b balancer-east-b           # zone b of the east loses its power (`start` gives it back)
docker compose exec lines down east                       # the east loses its lines, and runs on alone (`lines up`)
docker compose run --rm setup prefers west                # it is to be at home in the west from now on
curl -sD- -o /dev/null 127.0.0.1:8787/<app>/_health       # x-appd-region says where it is at home now
docker compose down -v                                    # and it is gone
```

Before `start` starts a server it runs `setup` again, which waits for the buckets and the followers of both regions: while one region is
lost, a server of the other gets its power back with `docker compose up -d --no-deps appd-west-a`.

| What it is made of | |
|---|---|
| `compose.yaml` | All of it, each with its place: servers, followers, buckets, balancers, and what an operator does once |
| `balancer.cfg`, `entry.cfg` | HAProxy: a zone's load balancer, and the one address for all of it, which leads to the region that is at home |
| `lines.sh`, `Dockerfile` | The distances, how much a line carries, and lines that are lost. One container does it to the networks of all the others, so that no server has a tool for it |
| `setup.sh` | What an operator does when a cloud is new: its buckets, and who its followers are |

What Compose has no word for is a program:

| | |
|---|---|
| `own.mjs` | Lends a cloud of its own, from the same file, to an application or a command that would disturb the others, and afterwards undoes what was done to it, for the next; or one process to an application (`--process`) |
| `meanwhile.mjs` | The words in which a scenario says what happens to a cloud: "wait 3; lose east" |
| `trade.mjs` | A store trades while something happens to the cloud, and its books are compared afterwards |
| `crowd.mjs` | Many people at once: how much they are given in a second, who had to wait, and whether what they were told is so. Also while versions are released, or a server is lost |
| `publish.mjs` | What a new cloud has from the start: the examples and the test components, as they were built last, and the operator's secrets. `compose.yaml` runs it |
| `holds.mjs` | Where a word is still written: in either region's bucket, with a follower, or on a server's disk |
| `edge-servers.mjs` | The other end: a building with three servers or one (`framework/server/edge/`), handhelds and a screen that depend on them, and ways to break those |
| `building.yaml`, `building.three.yaml` | What is different about a building that is broken: what its stores keep is in memory, so that the disk of the machine this runs on has no part in it |

What it is not: it has no name servers (the entry asks each region whether it is at home, as a DNS service's health
checks would), and one cell, not several. More than one stands side by side with a number and a name of its own
(`CLOUD=91 docker compose -p other up --wait`).

To see what one request did, start it with [Jaeger](https://www.jaegertracing.io) beside it: each thing that was asked
for the request is a step of its own at http://127.0.0.1:16686. A change is found by its idempotency key
(the tag `appd.key`).

```sh
TRACES=http://10.87.31.7:4318 docker compose --profile traces up --wait
```
