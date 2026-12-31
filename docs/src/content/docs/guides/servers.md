---
title: Running it on your own servers
description: One server with a disk, then three in two places, and a new version of appd while people use the application.
video:
  name: a-server-is-lost
  title: A server is lost
  shows: The library runs on two servers. Ada keeps a book a week longer, and then one of the servers loses its power. She keeps the book another week. For a moment nobody answers, and her browser keeps what she did. Then the other server has taken over, with all that was there before. The lost server comes back with a new version of appd, and the other gets it too. Her page was open all the time.
needs: [command, image]
---

While you write, `appd dev` is all there is. For other people the application has to run on a machine that stays on. This guide puts the library of the [tutorial](/tutorials/first-app/) on one server, then on three in two places, and gives them a new version of appd while people borrow books.

You need Docker with Compose. Everything here runs on your own machine, where a container stands for a server. What is different on real ones is said each time.

## What you get for it

appd keeps nothing on its own server that you could lose. All that your components store is in a **bucket**: a place for files that is asked in the language of S3. So what you can lose depends on where the bucket is.

| | One server | Three, in two places |
|---|---|---|
| The bucket | on the server's own disk | with a provider who keeps it in several places |
| appd crashes | nobody is answered for a second | nobody noticed |
| A server is lost | nobody is answered until it is back | some records cannot be reached for about 20 seconds |
| Its disk is lost | what is not in your last copy is gone | nothing is gone |
| A new version of appd | nobody is answered for about a second | fewer than one request in a hundred has to be made again |
| Good for | trying it with real people, an office, a club | what should be there day and night |
| Not for | what people cannot do without for a day | outliving the loss of a whole region |

These times were measured with what this guide builds, on one laptop.

## The image

Every server runs the same container image, `ghcr.io/nimbusxr/appd`. It has workerd and appd in it, and none of your components. It is there for arm64 and x86_64, and each [version of appd](https://github.com/nimbusxr/appd/releases) is a tag. We begin with `0.1.0`.

Where your servers may not fetch from there, [copy it into a registry of your own](/guides/install/#in-a-company).

## One server

What belongs to the server goes into a folder of its own. Three secrets are made there: a key to manage the server with, a password for the bucket, and a key by which several servers know each other.

```sh
mkdir servers
cd servers
appd keygen operator.json
echo "IMAGE=ghcr.io/nimbusxr/appd:0.1.0" > .env
echo "OPERATORS=me=$(sed -n 's/.*"key": *"\([^"]*\)".*/\1/p' operator.json)" >> .env
echo "STORE_SECRET=$(openssl rand -hex 16)" >> .env
echo "SERVERS_KEY=$(openssl rand -hex 32)" >> .env
```

Whoever has `operator.json` can change everything on the server. Keep it and `.env` out of Git.

```yaml title="library/servers/compose.yaml"
name: library

services:
  # The bucket. This one is on the server's own disk.
  store:
    image: rustfs/rustfs:1.1.0
    restart: unless-stopped
    environment:
      RUSTFS_VOLUMES: /data
      RUSTFS_ACCESS_KEY: appd
      RUSTFS_SECRET_KEY: ${STORE_SECRET}
      RUSTFS_CONSOLE_ENABLE: "false"
    volumes: ["store:/data"]
    healthcheck:
      test: [CMD, curl, -fsS, "http://127.0.0.1:9000/health/ready"]
      interval: 10s
      start_period: 60s
      start_interval: 1s
  # Makes the bucket, and ends.
  bucket:
    image: ${IMAGE}
    entrypoint: [curl, -fsS, --aws-sigv4, "aws:amz:us-east-1:s3", --user, "appd:${STORE_SECRET}", -X, PUT, "http://store:9000/appd"]
    depends_on: { store: { condition: service_healthy } }

  appd-1:
    image: ${IMAGE}
    restart: unless-stopped
    stop_grace_period: 30s
    environment:
      BUCKET: appd
      AWS_ENDPOINT_URL: http://store:9000
      AWS_REGION: us-east-1
      AWS_ACCESS_KEY_ID: appd
      AWS_SECRET_ACCESS_KEY: ${STORE_SECRET}
      # Who may manage it, and how several servers know each other.
      APPD_OPERATORS: ${OPERATORS}
      WORKERD_CLUSTER_KEY: ${SERVERS_KEY}
    ports: ["127.0.0.1:8787:8787", "127.0.0.1:8786:8786"]
    volumes: ["state:/state"]
    # It needs no rights, and writes nowhere but to /state.
    read_only: true
    tmpfs: [/tmp]
    cap_drop: [ALL]
    security_opt: ["no-new-privileges:true"]
    # Here it shares your machine. On a server it takes what there is: leave this out.
    mem_limit: 2g
    healthcheck:
      test: [CMD, curl, -fsS, "http://127.0.0.1:7000/ready"]
      interval: 5s
      start_period: 60s
      start_interval: 500ms
    depends_on: { bucket: { condition: service_completed_successfully } }

volumes: { store: {}, state: {} }
```

Stop `appd dev` in the first terminal with Ctrl+C, start the server there, and leave its log open:

```sh stays instead
cd servers
docker compose up --wait
docker compose logs --follow
```

```console
…
appd-1-1  | [keeper] … started …
```

The server is empty. In the second terminal, release the library on it, with the key you made:

```sh
export APPD_KEY=$PWD/operator.json
appd publish ../loans
appd apply ../library.yaml
```

```console
…
library is at http://127.0.0.1:8787/library
  main/loans   loans@1.0.0   active
```

If your application has [screens](/tutorials/screens/), publish the shell and the web app as well: `appd publish shell ../web`.

Somebody borrows a book, and the server is started again:

```sh
curl -X POST http://127.0.0.1:8787/library/main/loans -d '{"book": "utopia", "to": "Ada"}'
docker compose restart appd-1
docker compose up --wait
curl http://127.0.0.1:8787/library/main/loans/utopia
```

```console
…
{
  "book": "utopia",
  "to": "Ada"
}
```

### On a real server

- **Take out `mem_limit`.** appd then uses the whole machine: one thread for each core, as far as there are 500 MB for each.
- **8787 is for people.** appd speaks plain HTTP, so put whatever has your certificate in front of it: a web server, or your provider's load balancer. It has to hand on every header that begins with `x-appd`, to set `X-Forwarded-Proto` to `https`, and to tell browsers never to come without HTTPS (`Strict-Transport-Security`). It sets `X-Forwarded-Proto`, or adds to it: where there are several words, the first one counts, and appd answers 400 where that is neither `http` nor `https`. Without the header appd takes its own address for `http://…`, nobody can let an assistant in, and no preview has its picture.
- **Each application gets a name of its own there**, such as `library.example.org`, where only `/library/…` is handed on. A browser keeps names apart and nothing else: two applications at one name could read each other's sessions. appd answers for the address on a request's first line, whatever its headers say. So nobody gets past this rule with a strange `Host`: that is refused.
- **What that name is asked for under `/.well-known/` goes to `/library/.well-known/`.** There is what assistants look for, and what [opens a phone's app](/guides/titles/#have-links-open-your-app). In HAProxy that is `http-request replace-path ^/\.well-known/(.*) /library/.well-known/\1`.
- **8786 is for you.** It is where appd is managed. Every request there is signed, and still only your own network should reach it. From another machine, `APPD_URL` says where the application is and `APPD_ADMIN_URL` where it is managed.

### A copy of it

With one server, one broken disk takes everything with it. So make a copy of the bucket as often as you could bear to lose what came after it. Stop appd for that moment, so that the copy is of one moment:

```sh
docker compose stop appd-1
docker run --rm --user 0 --entrypoint tar -v library_store:/data:ro -v "$PWD":/copy ghcr.io/nimbusxr/appd:0.1.0 -czf /copy/library.tgz -C /data .
docker compose up --wait
```

Take the copy to another machine. Whether it is any good you know once you have used it. This throws everything away and brings it back:

```sh
docker compose down --volumes
docker run --rm --user 0 --entrypoint tar -v library_store:/data -v "$PWD":/copy ghcr.io/nimbusxr/appd:0.1.0 -xzf /copy/library.tgz -C /data
docker compose up --wait
curl http://127.0.0.1:8787/library/main/loans/utopia
```

```console
…
{
  "book": "utopia",
  "to": "Ada"
}
```

## Three servers, in two places

Servers that use the same bucket and have the same `SERVERS_KEY` are one appd. Each record is looked after by one of them at a time. A request can go to any: if the record is with another, it is handed on. If a server is lost, the others take over what it looked after.

So two more servers are the same thing twice more, and a balancer in front that sends each request to one that is ready:

```yaml title="library/servers/three.yaml"
services:
  # One place
  appd-1: { ports: !reset [] }
  appd-2: { extends: { file: compose.yaml, service: appd-1 }, volumes: ["state-2:/state"], ports: !reset [] }
  # Another place
  appd-3: { extends: { file: compose.yaml, service: appd-1 }, volumes: ["state-3:/state"], ports: !reset [] }

  balancer:
    image: haproxy:3.2-alpine
    restart: unless-stopped
    volumes: ["./balancer.cfg:/usr/local/etc/haproxy/haproxy.cfg:ro"]
    ports: ["127.0.0.1:8787:8787", "127.0.0.1:8786:8786"]
    depends_on: { appd-1: { condition: service_healthy } }

volumes: { state-2: {}, state-3: {} }
```

```txt title="library/servers/balancer.cfg"
defaults
  mode http
  timeout connect 1s
  timeout client 130s
  timeout server 130s
  timeout tunnel 1h
  # A machine that is gone is noticed within three seconds.
  option srvtcpka
  srvtcpka-idle 1s
  srvtcpka-intvl 1s
  srvtcpka-cnt 2
  # What reached no server goes to another. So does what only looks, if no answer came.
  retries 4
  option redispatch 1
  retry-on conn-failure empty-response
  # Each is asked twice a second whether it is ready. The one with the least to do is next,
  # and one that comes back gets its share little by little.
  option httpchk GET /ready
  balance leastconn
  default-server check port 7000 inter 500ms fall 2 rise 1 init-state down slowstart 10s resolvers docker init-addr last,none

# Docker knows the servers by name. Those with an address of their own do not need this.
resolvers docker
  nameserver docker 127.0.0.11:53
  hold valid 500ms

frontend people
  bind :8787
  http-request disable-l7-retry unless METH_GET
  # Pages that wait for news stay connected, and are counted apart.
  use_backend waiting if { req.hdr(upgrade) -i websocket }
  default_backend asking
frontend operators
  bind :8786
  http-request disable-l7-retry unless METH_GET
  default_backend asking

# For both: a server that is ready lets operators in as soon as everybody else. It is asked
# at the port that the request came in at, so none is named here.
backend asking
  server 1 appd-1
  server 2 appd-2
  server 3 appd-3
backend waiting
  server 1 appd-1:8787
  server 2 appd-2:8787
  server 3 appd-3:8787
```

Compose reads both files from now on:

```sh
echo "COMPOSE_FILE=compose.yaml:three.yaml" >> .env
docker compose up --wait
curl http://127.0.0.1:8787/library/main/loans/utopia
```

```console
…
{
  "book": "utopia",
  "to": "Ada"
}
```

Nothing had to be moved, because nothing was on the first server. Now the first place loses its power:

```sh
docker compose kill appd-1 appd-2
curl --fail --retry 60 http://127.0.0.1:8787/library/main/loans/utopia
```

```console
…
{
  "book": "utopia",
  "to": "Ada"
}
```

It may take 20 seconds until this is answered, and curl says each time that it asks again. A server that lost its power cannot tell anybody, so the one that is left waits that long before it takes over what the others looked after. Until then appd answers `503`, with a `retry-after` that says when to ask again. The SDKs for screens do so by themselves.

Bring the place back:

```sh
docker compose up --wait
```

### On real servers

- **The bucket is not on one of them.** Take one from a provider who keeps it in several places, or run a store of your own on machines of its own. `AWS_ENDPOINT_URL`, `AWS_REGION`, the two keys and `BUCKET` say where it is. `store` and `bucket` go from the file. Have the bucket delete uploads that were never finished after a day: appd sends large files in parts, and where that breaks off, the parts stay.
- **Each server has `appd-1` from the first file**, with `network_mode: host` in the place of `ports`, and `APPD_ADDRESS`: the address at which the other servers reach it.
- **Between the servers it is plain HTTP**, on port 7000. Only they and the balancer may reach it. Their clocks have to agree within two seconds.
- **The two places are near each other**: two buildings or zones of one region, a few milliseconds apart. Every change waits until the bucket has it.
- **There are two balancers as well**, one in each place, or your provider's. It only has to do what this one does: ask `/ready` on port 7000, and count the connections that stay open apart. A check that asks port 8787 instead has to send `Host`, which some do not by themselves; one on port 7000 needs none.
- **appd closes a connection that nobody has used for 15 seconds.** A balancer that keeps its own for longer may send a request on one just as it is closed. What only looks is sent again; whoever changes something sees the connection close, with no answer. Apps built with the SDKs ask again by themselves, and it is done once. If other programs change things at your application, let the balancer give up a connection sooner than that. The one above keeps a few until appd closes them; with `pool-max-conn 0` after `default-server` it keeps none, and makes a new one for each request.
- **On Kubernetes** it is the same image with the same settings. `/ready` is the readiness probe, `/state` a volume that user 10001 may write to, and `terminationGracePeriodSeconds` is 30. `APPD_ADDRESS` is not needed there.

## A server in a building

A branch of the library can have a server of its own. It goes on for whoever is there while the origin is out of reach, and it reaches what is only in that building, such as the printer at the desk. You release nothing to it: it fetches your components from the origin.

It runs the same image, with a bucket of its own beside it, and these settings:

```yaml
environment:
  APPD_SERVES: edge
  APPD_ORIGIN: https://library.example.org
  APPD_APP: library
  APPD_SCOPES: main           # what of the library it is for
```

[This Compose file](https://github.com/nimbusxr/appd/blob/main/framework/server/edge/compose.yaml) is such a server as a whole, and [this one](https://github.com/nimbusxr/appd/blob/main/framework/server/edge/compose.three.yaml) makes it three.

### Its own printer, and its own key

Every building has another printer. So the composition only [names it](/guides/providers/#a-printer-in-your-building), and its address is in a file on the server there. That is also the place for a key which this server is to ask a service with:

```json title="library/servers/outside/outside.json"
{
  "printer": { "url": "http://192.168.1.20:8080" },
  "payments": {
    "url": "https://api.payments.example/v1",
    "key": "key-of-this-building"
  }
}
```

The names are those in the composition, and `auth`, `headers` and `encoding` mean [the same as there](/guides/providers/#if-the-key-goes-somewhere-else). An address that is asked with a key begins with `https`. In place of one `key` there can be a list of up to four, `["the new one", "the one before"]`: if the service does not take the first, it is asked with [the next](/guides/providers/#more-than-one-key). So put a new key in front of the old one, and take the old one out once all is well.

The Compose file above takes it from the folder `outside` beside it, and the server finds it at `/outside/outside.json`. Let only appd read it, which runs as user 10001:

```sh unrun
sudo chown 10001 outside/outside.json
sudo chmod 600 outside/outside.json
```

Is there another printer one day, change the file. The server reads it again by itself, and goes by the new one a few seconds later. What is being printed at that moment ends where it began.

Then enroll the server at the origin, and say what it may ask. The first command shows the server's own `key`, by which the origin knows it:

```sh unrun
curl http://192.168.1.10:8787/_mesh/default
appd enrol library desk --key <its key> --scopes main \
  --asks printer,payments
```

Which server asks what is in the answer of `appd embeds library enrolled`.

- **The origin believes nobody else** who says that something was printed or paid.
- **Is it enrolled already?** Say all of it again, with `--asks`. What you leave out, it no longer has.
- **Does the building get another part of the application**, or lose one? Enroll the server again with other `--scopes`, while people work there. It follows within a few seconds, and sends what was done there before that first.
- **No key comes from the origin.** You put each one where it is used. With many buildings, whatever brings files to your servers does it, such as Kubernetes or Ansible.
- **Give each building a key of its own**, if your provider lets you. Is a server lost, you cancel that one, and the others go on.
- **Keep the file out of Git.** There is a key in it.
- **Three servers in one building** need the same file each. Put a new one on them in any order. They go on with the old one until the last of them has it, and then all go by the new one.
- **Is something wrong with it?** Then the server goes on with the last file that was in order. `appd embeds library enrolled` says what is wrong, and which server still lacks the new file.
- **While the server is off, nobody reaches its printer.** Your components [are told](/guides/providers/#when-nobody-knows).

## Another password for the bucket

If yours changes from time to time, give it to the servers in a file, which they read again when it changes. Put it into a folder that each of them has as `/login`:

```ini title="login/bucket"
AWS_ACCESS_KEY_ID=appd-2027
AWS_SECRET_ACCESS_KEY=…
```

Make the new password first, write it into the file on each server, and only then take the old one away. For a login that is good for an hour, add its `AWS_SESSION_TOKEN`.

## A new version of appd

Your components and appd are released apart from each other. A component is released with `appd publish` and `appd apply`, and no server is started again. A new appd is a new image. Say that it was `0.1.1`:

```sh
echo "IMAGE=ghcr.io/nimbusxr/appd:0.1.1" >> .env
```

It goes to one server at a time. Open one more terminal, in which somebody looks at a book ten times a second:

```sh stays
while sleep 0.1; do curl -o /dev/null -w "%{http_code} after %{time_total} s\n" http://127.0.0.1:8787/library/main/loans/utopia; done
```

```console
200 after … s
```

Then give each server the new image, and ten seconds to take over its share before the next one leaves:

```sh
docker compose up --wait --no-deps appd-1
sleep 10
docker compose up --wait --no-deps appd-2
sleep 10
docker compose up --wait --no-deps appd-3
```

The other terminal goes on with `200`. A server that is told to stop says at `/ready` that it is leaving, the balancer sends nobody there any more, and the others take over what it looked after. In the moment it goes, a few requests may get a `503` with `retry-after`, as above. A second later they are answered.

If a new server does not become ready, `--wait` ends with an error. Stop there: the others still have the old version.

With a single server the command is the same, and nobody is answered until it is back, which usually takes about a second.

## Let somebody else manage it

Whoever manages the servers has a key of their own, so that you can see who did what, and take away one alone. Robin makes one on their own machine, keeps the file, and gives you the `key` that the command prints. Here you do both:

```sh
appd keygen robin.json
appd operator add robin --key robin.json
appd operators
```

```console
…
  "operators": [
…
      "by": "me",
…
      "name": "robin"
…
```

`--key` takes the key itself as well. From now on Robin can do everything that you can, on each of the servers, and none was started again. `appd asked` says who did what.

When Robin leaves, or somebody else got hold of the key:

```sh
appd operator remove robin
```

The key is worth nothing from this answer on, not even if it is in `OPERATORS` when a server is next started. Under `theirs` the answer names whoever Robin had added: remove them too, if you do not know them. You cannot remove yourself, so somebody is always left. `appd operators --back` takes the last change back.

**Is every key lost?** Make a new one, add it to `OPERATORS`, and start the servers again one after the other, as for a new version. A key that was never there before counts.

## When something is wrong

Three commands say most of it. `docker compose ps` shows which server is not healthy, `docker compose logs appd-1` why, and `appd status library` whether the application itself is all there.

- **A server never becomes healthy**, and its log says `could not load deployments from s3://…` with `SignatureDoesNotMatch`: the password of the bucket is wrong.
- **All servers become unhealthy at once**, and their logs say the same with `client error (Connect)`: the bucket cannot be reached. Changes get a `503` first, and half a minute later everything does. appd tries again by itself, and needs nothing from you once the bucket is back.
- **All servers are healthy, and still about every second request gets a `503`.** If one of them logs `cluster CONNECT refused`, the servers do not have the same `SERVERS_KEY`.
- **`appd` says "this key is no operator's".** `APPD_KEY` names a key that is not in `OPERATORS`, and that nobody added since. If it says that somebody removed it, it was an operator's once.

Two more commands tell you about the application: `appd times library` how long its answers take, and `appd asked library` who changed what about it, and when.

## Take it away again

```sh
docker compose down --volumes
```
