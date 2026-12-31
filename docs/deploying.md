# Deploying

How appd runs on servers, in the cloud and at the edge (ADRs 80, 81, 87 and 111). It is in beta: what was
tried and what was not is said at the end.

## Two things are shipped, and they never mix

| | The image | The components |
|---|---|---|
| What it is | workerd and our host | What the teams wrote, as WebAssembly |
| Goes to | Every server, in the cloud and at the edge | The cloud only. The rest fetch what they may hold |
| How often | Seldom: security, or a new appd | As often as a team likes |
| Who | The operator | The teams |

`node framework/cli/image.mjs` builds the image. A release of components never touches it:

```sh
appd publish components/picking
appd replace distribution reno picking 2.1.0      # one scope first
appd replace distribution columbus picking 2.1.0  # then the other
```

A place that is cut off goes on with the version it has, and takes the new one when it is back. What was
done there is then run again by the new version. So a new version has to accept what the old one did, for
as long as a place may be cut off (seven days, unless the operator says otherwise).

## What runs where

| Place | Containers | Survives |
|---|---|---|
| Cloud | appd on several servers, followers, load balancers. The bucket is the provider's | A region |
| Edge | On each server: appd, and an S3-compatible store. The stores of three servers are one | With three servers, any one of them. With one, a restart |
| Device | None. The app carries our Rust host | A restart |

## What a platform has to provide

Kubernetes has all of it. So do Docker with Compose, Podman and systemd.

1. **Run a container, and start it again** whenever it ends. workerd ends itself when it is no longer sure
   of its place.
2. **A disk that stays** with the server.
3. **A private network** between the servers of one place. What workerd's servers say to each other is not
   encrypted.
4. **Clocks that agree** to within two seconds.
5. **A stop that waits**: SIGTERM, and fifteen seconds to leave in (more where `LEAVE_MS` says so).
6. **A question before the next one**: `GET /ready` answers 200 once a server may be counted on.
7. **A way out** to the cloud, over HTTPS. Nothing has to reach in.
8. **A place for a secret**: the server's key, and the store's.

## A new image, while people work

One server at a time: SIGTERM, start the new image, wait for `/ready`, and for the store to say that this
server is back. In the cloud give the new one ten seconds more, with its share of the requests: it loads what your applications run now, on each of
its threads, and is to take over what the next one has. Then the next. [workerd describes the same](https://github.com/cloudflare/workerd/blob/main/site/docs-site/content/docs/cluster.md#roll-out-a-new-version).

- For as long as it takes, old and new have to understand each other's calls and records. Where a new appd asks an older one several things in
  one message, it puts them to it one by one if need be ([ADR 147](adrs/0147-what-is-asked-together-is-made-of-questions-an-older-appd-knows.md)). A question that is new in itself has no answer until the older one
  is gone: so do not leave both side by side for longer than it takes.
- Meanwhile no other server may be lost. If one does not come back well, the update stops there.
- A single server has nobody who takes over: [what to know before it is started again](#starting-the-only-server-of-a-place-again).

**In the cloud an instance that is told to stop ends like one that crashed** ([ADR 107](adrs/0107-an-instance-that-leaves-ends-like-one-that-crashed.md)). For
three seconds it says at `/ready` that nobody is to be sent to it any more. Then it is over at once, and the others have what it had a
moment later. Whoever asks just then waits for one or two seconds, and nothing that was confirmed is lost. Where your load
balancers take longer than three seconds to notice, set `LEAVE_MS`. A single instance has no others: from the end of the three seconds
until the next one is ready, about a second, nobody is answered.

**A program that crashes** is a pause of a second or two for what it was in charge of: `keeper.sh` tells the others at once, and starts
another ([ADR 103](adrs/0103-whoever-saw-a-process-end-signs-it-out.md)). So it matters that `/state` stays when a container is started again:
that is how it knows who ran there before.

**A server that is gone is another matter.** Nobody is left to say so, and what it was in charge of waits until its lease has run out:
[about 20 seconds](https://github.com/cloudflare/workerd/blob/main/site/docs-site/content/docs/cluster.md#when-an-instance-fails).

## The cloud

| Setting | |
|---|---|
| `APPD_OPERATORS` | The public keys of whoever may manage it when it is first started: `<name>=<key>`, with commas between them (`appd keygen` makes one), the same on each server. Without it, nobody can. From then on [`appd operator`](#who-may-manage-it) says who else may, and who no longer |
| `BUCKET`, `AWS_...`, `WORKERD_CLUSTER_KEY` | As for an edge server, below. The [login for the bucket](#the-login-for-the-bucket) may be in a file |
| `APPD_ADDRESS` | Where the others reach this one, on port 7000: the container's own address, unless it is set. It has to be set where containers on two machines cannot reach each other. The same for an edge server |
| `LIMIT_MB` | From which size a process is replaced by an empty one. Three quarters of the machine's memory, or of the container's, unless it is set. Where neither the container nor this sets a limit, one that has grown to twice what it began with is also replaced once less than a tenth of the machine's memory is left: one at a time, a minute apart at least, among those that share a bucket (two clouds on one machine know nothing of each other) |
| `APPD_THREADS` | How many threads it has. One for each core, as far as `LIMIT_MB` has 500 MB for each, unless it is set |
| `LEAVE_MS` | For how long an instance that is told to stop goes on, so that the load balancers have stopped sending to it: 3000 milliseconds, unless it is set |
| `APPD_REMEMBER_MB` | How much memory each thread has for what components said, so that they need not say the same again ([ADR 106](adrs/0106-what-was-said-is-said-again-once-everything-behind-it-was-asked-again.md)). 32, unless it is set; `0`: nothing is remembered |

**Systems with a certificate of your own authority**, which a composition says `tls: own` of ([ADR 161](adrs/0161-a-helper-makes-the-connections-that-take-a-certificate.md)):
`appd authority add company.pem --name company` adds the authority on every server at once, and nothing starts again. `appd authorities` lists those that are believed, with
the day on which each runs out. Whoever would rather have it in a file puts its certificate (PEM; several, if there are) into the folder `/authorities` of each container, where
user 10001 can read it. What is changed there counts a few seconds later. A file that is not in order leaves the authorities that were there before in use, and the log and `appd authorities`
say what is wrong with it. A server in a building has only those in its own folder.

**Systems that want to see a certificate** are asked with the one that `appd secret <name> --file <file>` keeps, and the composition names it: `certificate: { $secret: <name> }`. The same
command changes it while people work. If a system does not take the new one, it is shown the one before ([ADR 162](adrs/0162-a-key-that-is-not-taken-is-followed-by-the-one-before.md)), as it is with a key, and the log says so. The connections to both kinds of system are made by a helper that runs beside workerd in the container.

**The bucket** has all there is: what the applications keep, and what was released (under `v1/services/r2/`, as workerd calls it,
[ADR 112](adrs/0112-what-was-released-is-a-file-in-the-bucket.md)). It is a bucket of your own: appd uses no service of Cloudflare's. Give it a rule that aborts incomplete multipart uploads after a day: what is
larger than 8 MB is sent in parts, and where that is cut off the parts stay.

**How many, and how big.** One instance of appd uses its whole machine, so take a bigger machine first
([ADR 100](adrs/0100-an-instance-uses-every-core.md)). It wants 500 MB of memory for each core, and as much again for
itself. Take two or three, in two zones, so that one may be lost; more only once a machine cannot be any bigger.

**What stands in front** gives each request to the instance with the fewest open ones, and not each application or person always
to the same. It counts the connections that stay open (`Upgrade: websocket`, `Accept: text/event-stream`) apart from the rest, asks `/ready` before
it sends anybody, and gives a new instance its share little by little, over ten seconds. `acceptance/cloud/balancer.cfg`
is one for HAProxy.

It asks a second instance only where the first gave no answer at all, and nothing was to be changed. An answer is never asked for
again there, not even a 503: what has too much to do would be asked several times over, and every such answer says in how
long to come again. GET, HEAD and QUERY change nothing.

It has to let the method `QUERY` through, a GET with a body that has been a standard since June 2026
([ADR 130](adrs/0130-what-only-looks-may-have-a-body.md)). HAProxy does. A firewall or a CDN with a list of methods needs it in there: without it, buttons
that only check something say that nobody could be reached.

It hands on an answer piece by piece, as it comes, and does not wait until it is whole (nginx: `proxy_buffering off`). One may go on
for half an hour ([ADR 124](adrs/0124-an-answer-goes-on-by-being-asked-for-the-rest.md)). Where there is nothing to say, appd sends an empty line every 15 seconds, but not in plain
text: that is cut off after as long as the balancer lets a connection be silent, and whoever reads it asks again.

It hands on every header whose name begins with `x-appd`, in both directions. A device takes an answer that does not say
`x-appd: 1` for somebody else's, and goes on by itself ([ADR 118](adrs/0118-only-what-appd-answered-is-the-origins-word.md)).
So the origin gets a new version of appd before the devices and edge servers do.

It has the certificate, sets `X-Forwarded-Proto` to `https`, and tells browsers never to come without it
(`Strict-Transport-Security`): appd says neither. It sets that header, or adds to it: where there are several words, the first one counts.
appd answers 400 where that is neither `http` nor `https`. Without the header, what appd says of its own address begins with `http://`:
nobody can let an assistant in, and no preview has its picture. It also adds the address that somebody asks from to `X-Forwarded-For`, as the
last one: by that appd counts how many answers that go on somebody has open who is not signed in, and it keeps none of them. Give each application a name of its own there, and hand on only
that application's addresses, `/<app>/…` (and `/.well-known/…`, which assistants and phones ask for, as `/<app>/.well-known/…`). A browser keeps
apart what belongs to different names, and nothing else: two applications at one name could read each other's
sessions there.

**Two ports, for two kinds of people.** 8787 is where the applications are: it goes to the world. 8786 is the
management API: let only your own network reach it. It wants a signature on every request all the same.

### Who may manage it

Give each deployment a key of its own. Who else has one, and who no longer, is said while it runs
([ADR 160](adrs/0160-who-manages-what-a-component-is-given-and-what-a-server-holds-change-while-it-runs.md)), and counts on every server from the answer on:

```sh
appd operator add robin --key <public key>
appd operator remove robin
appd operators --back                      # the last change is taken back
```

A key that was removed stays removed, though `APPD_OPERATORS` still names it. Take it out there as well: a server that has an older version of appd, while they are given a new one, goes by that alone. If
nobody has a key any more, put a new one there, and start one server after the other: a key that was never there before counts.

`appd asked` says who asked for what. The record is kept with the applications; what a server writes on its
output (refusals of people without a key, say) is yours to collect. What appd says there is a line of JSON each time, with
`at`, `level`, `message`, and the application and the component it is about; what a component logs is one too. workerd's own
lines, and those of the program that starts it, are plain text.

## An edge server

The image says nothing about where it runs. These settings do:

| Setting | |
|---|---|
| `APPD_SERVES` | `edge`. (`cloud` otherwise) |
| `APPD_ORIGIN`, `APPD_APP`, `APPD_SCOPES` | The cloud, the application, and what of it this place asks for when it is first started. From then on it holds [what it is enrolled for](#an-edge-server) |
| `BUCKET`, `AWS_ENDPOINT_URL`, `AWS_REGION`, `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY` | The store of this place, which has all that is confirmed there. One server has a store too ([ADR 111](adrs/0111-one-server-in-a-building-has-a-store-too.md)) |
| `WORKERD_CLUSTER_KEY` | How the servers of one place know each other: 32 random bytes or more, for a single one as well. One with another key than those that run does not start, and its log says so ([ADR 131](adrs/0131-one-with-another-key-does-not-start-beside-the-others.md)). To change it, stop all of them first |
| `LIMIT_MB` | From which size a process is replaced by an empty one. An edge server has one thread: it is one node |
| `APPD_OPERATOR` | The operator's key. With it, only components that the operator's teams signed run here |
| `/login/bucket` | A file, and no setting: the [login for the bucket](#the-login-for-the-bucket), if it is to change while it runs. For the cloud too. `AWS_CREDENTIALS_FILE` names another place for it |
| `/outside/outside.json` | A file, and no setting: the [systems outside](#systems-outside-that-it-asks-by-itself) that it asks by itself. Left out: none. It may change while it runs |

It runs as user 10001, not as root, and writes nowhere but to `/state`, which has to be that user's
(`fsGroup: 10001` on Kubernetes). It needs no capabilities, and its own files may be read-only. [What keeps
it in](#what-keeps-a-server-in) is the same as in the cloud.

`framework/server/edge/compose.yaml` is one whole place with one server: appd, its store, and the bucket in it. With
`compose.three.yaml` it is three, whose stores are one.

```sh
docker compose up --wait                                          # one server
docker compose -f compose.yaml -f compose.three.yaml up --wait    # three
```

1. Start it. The servers of a place make one key for themselves: `GET /_mesh/default` on any of them says it.
2. Let it in: `appd enrol <app> <name> --key <key> --scopes <scopes>`. It fetches what it may hold. With `--asks printer,payments` it may ask
   [these systems](#systems-outside-that-it-asks-by-itself) by itself. Say it again with other `--scopes` when the place gets another part of the application, or loses one: the servers
   follow within some seconds, with nothing started again, and what was done there before that is sent first.
3. Tell each device of the place the addresses of all its servers (`first`).

**From one server to three, or back,** take it for a new place: whether a store on one disk can be made one on three was not tried. Set the
new one up beside the old one, enrol it, and tell the devices its addresses. Take the old one away once the cloud has everything it did
(`appd embeds <app> <name>`).

Port 8787 is for the building: other nodes, sealed, and `GET /_health`. Port 7000 is for the servers
between themselves. What looks after the node is on 8790, inside the container only.

### Systems outside that it asks by itself

What a component asks of a system outside goes by way of the cloud, unless this place was let ask it. That takes two things:

1. **It is enrolled for it**, by the name the composition has for the system: `appd enrol <app> <name> --key <key> --scopes <scopes> --asks printer,payments`.
   Enrolling it again replaces that, and without `--asks` takes it away. `appd embeds <app> enrolled` says who asks what.
2. **It has the address, and the key if there is one**, in a file on each server of the place:

```json
{
  "printer": { "url": "http://10.0.0.7:9100" },
  "payments": { "url": "https://api.payments.example", "key": "sk_…", "auth": "bearer" }
}
```

A system has a `url`, and may have a `key`, `auth` (`bearer`, or the name of the header that the key goes in), `headers` and `encoding` (`form` or `json`), as in a
composition. With a key the address has to be https, unless it is on the same machine or its name ends in `.internal`. The cloud sends no key here, and is sent none.

The file is `/outside/outside.json` in the container. Compose takes it from the folder `outside` beside `compose.yaml`, or from the one that `OUTSIDE` names. On Kubernetes
mount a Secret there, with `defaultMode: 0440` and the pod's `fsGroup: 10001`.

- **Only appd may read it.** Give it to the user it runs as: `chown 10001 outside.json && chmod 600 outside.json`. With a file that everybody on the machine may read, or one that is not
  in order, no server starts, and its log says why. One that runs goes on with the last file that was in order, and says so. It is a file and no variable because `docker inspect` shows variables.
- **It is the same on all servers of a place.** They are one node, which is in one of them at a time. The bucket has a fingerprint of each server's file, made with
  `WORKERD_CLUSTER_KEY`, and nothing else of it.
- **To change it,** put the new file on each server, in any order, while they run ([ADR 159](adrs/0159-what-one-place-is-told-is-in-files-that-are-read-again.md)). All of them go by the old one until the last that runs
  has the new one, and a second or two later by the new one. What was being asked by then ends as it began. Until then the node's `problem`, the log of each server and
  `appd embeds <app> enrolled` say which server lacks it.
- **A server that starts** goes by the file that the others go by. One that has only another does not start beside them, and its log says so: put the same file on each, and it
  starts then.
- **Is `/outside` not mounted yet?** Mount it first, one server after another, and put the file there afterwards.

On a machine for development it is `node framework/cli/edge.mjs serve --origin <url> --app <app> --outside <file>`.

### The login for the bucket

`AWS_ACCESS_KEY_ID` and `AWS_SECRET_ACCESS_KEY` stay as they are for as long as a container runs. For a login that changes, put it into the file
`/login/bucket`, in the cloud as in a building, or into another that `AWS_CREDENTIALS_FILE` names. For a follower, name it in any case:

```sh
AWS_ACCESS_KEY_ID=…
AWS_SECRET_ACCESS_KEY=…
AWS_SESSION_TOKEN=…     # if there is one
```

It counts before the two variables as soon as it is there, and is read again when it changes. `compose.yaml` takes it from the file `bucket` in the folder `login`, or in the one that
`LOGIN` names. Let only user 10001 read it. To change the login, make the new one in the store, put it into the file on every server, and take the old one away afterwards. A file
without a login in it changes nothing, and the log says so.

### Starting the only server of a place again

Three servers leave one at a time, and nobody waits longer than a second (on a machine that is busy with other things, up to 3.5). A single one is missed: for less than a second where only appd is
started again or given another image, and for as long as it takes where the whole machine is.

- **Nothing that was confirmed is lost.** The store had it before anybody was told. That holds where the server gets no time to leave, too.
- **Meanwhile** each device asks the cloud. A screen that the server itself answers waits.
- **Do it while the cloud can be reached**, or when nobody is at work. With the way out gone as well, each device decides for itself, and two may
  give out the same number: one of the two gets another afterwards.
- **appd stops before its store.** Compose does it that way. Where both are told at once, as when a machine is shut down, appd cannot hand over what
  it has, and tries for fifteen seconds. Nothing is lost by that either, nor by killing it meanwhile.
- **The disk of the store stays.** What the cloud has not heard of yet is only there. `docker compose down` leaves it, `down -v` takes it away.
- **`/state` stays**, if the server was killed: it says who ran there. Without it the next one waits until the lease of that one is over, up to
  twenty seconds.

## What keeps a server in

The image starts workerd with only the files and system calls it needs, on every platform (ADR 90). There is
nothing to switch on. What it tried and was refused is in the machine's kernel log, as `type=1326`.

To put a kernel of gVisor's between it and the machine's own, run the same image in it: `runtimeClassName: gvisor`
on Kubernetes, `--runtime=runsc` with Docker. A request that only looks then takes a quarter to two thirds more
processor time, and one that changes something three times as much. `node framework/cli/gvisor.mjs serve` tries it on this machine.

## What was tried

`node acceptance/cloud/edge-servers.mjs try` starts such places under a cloud, lets six people take turns on
handhelds, cuts the way out for two thirds of the time, breaks the servers meanwhile, and compares what
people were told with what the cloud has in the end (23 December 2026, RustFS 1.1.0, 50 seconds each. The stores were on a disk then; they
are in memory now, and the turns that a handheld gave alone, because nobody answered it, are counted by themselves):

| What happened, with the way out gone | Turns told | Gone or twice | Another turn | Longest wait |
|---|---|---|---|---|
| Nothing else | 196 | 0 | 0 | 0.1 s |
| The way out swallows what is sent, and says nothing | 178 | 0 | 0 | 4.0 s |
| The server in charge killed, and later the next one | 88 | 0 | 0 | 20.3 s |
| Only appd on the server in charge killed, three times (25 December) | 198 | 0 | 0 | 0.7 s |
| The server in charge cut off from the other two (twelve times) | 1,373 | 0 | 0 | 20.1 s |
| Only what it sends the others is lost | 104 | 0 | 0 | 20.1 s |
| All three killed at once | 196 | 0 | 78 | 0.1 s |
| Each given another image, one after another (26 December) | 226 | 0 | 0 | 0.8 s |
| Each brought from the workerd of 17 December to that of 23 December, one after another (25 December) | 197 | 0 | 0 | 1.0 s |

"Gone or twice" is what somebody was told and the cloud does not have, or has more than once. "Another
turn" is somebody who was told a number and got a different one, because two had been given the same.
The twenty seconds are workerd's lease, which nobody has to wait for where only the program died. When all three are gone each handheld decides for itself, which
is why turns were given twice then: nobody was left who knew of everybody.

A place with a single server, tried in the same way (`--servers 1`, 26 December 2026, 50 seconds each). Here somebody takes turns at a
screen of the place as well, which keeps nothing: what was done there only the server had until the way out was back.

| What happened, with the way out gone | Turns told | Gone or twice | Another turn | Longest wait |
|---|---|---|---|---|
| Nothing else | 228 | 0 | 0 | 0.6 s |
| The way out swallows what is sent, and says nothing | 212 | 0 | 0 | 4.0 s |
| Only appd killed, three times | 232 | 0 | 2 | 0.1 s |
| The server without power, for 23.5 seconds and later for 7.5 | 212 | 0 | 100 | 23.7 s |
| The container of appd gone with its `/state`, and another in its place | 180 | 0 | 41 | 19.8 s |
| Given another image | 231 | 0 | 8 | 0.8 s |

While the only server is away each handheld decides for itself, so wherever it was away there are other turns afterwards.

With three servers, six writers changed the same four objects of the store at the same time, each only if it was as they had seen
it: 33,260 were told they had, and every one of them had.

**What this does not show.** The containers were killed, the machine under them was not: whether the store
has everything on its disk when the power really goes is not known. (It asks the disk to write through before it confirms.) There was one clock. The way out was given a second of quiet before it went (`--abrupt`
leaves that out, and shows the limit in `docs/limitations.md`).

## What one application carries

Measured on 25 December 2026 with Hartwell (44 components) on an Apple M4 Max with 16 cores. 96 people who already had a
bag each asked again as soon as they had an answer (`acceptance/cloud/crowd.mjs`). The people ran on the same machine and took their share of it.

- **The same page**: one page, again and again, which has six parts made by three teams.
- **Mixed**: the same, but one request in ten puts something in a bag, which is stored.
- **From page to page**: any page of the shop, and one request in ten puts any product in a bag.
- **Changes**: every request puts something in a bag.

**One instance, nothing between it and the people**, answers a second:

| Threads | The same page | Mixed | From page to page | Changes | Memory |
|---|---|---|---|---|---|
| 1 | 1,883 | 1,187 | 582 | 897 to 1,056 | 1.0 GB |
| 4 | 3,215 | 2,608 | 1,810 | 2,089 | 1.6 to 2.4 GB |
| 8 | 5,300 | 4,571 | 3,101 | 3,140 | 2.8 to 5.0 GB |
| 12 | 5,794 to 5,815 | 3,290 to 5,192 | 2,635 to 2,932 | 1,857 to 4,268 | 4 to 11 GB |

With twelve threads the numbers differ from run to run: the people need cores too, and so does macOS.

Before answers were remembered (ADR 106), measured in turns with the above, the same page came to 305, 689, 1,179 and 1,173 to 1,368 a second, and going from page to page
to 299, 710, 1,333 and 1,064 to 1,266. Changes were as fast as now. Before ADRs 98 to 100 it was 130 with one thread and 219 with twelve, and more instances added nothing.

**The simulated cloud, two instances at work** (`THREADS=<n> docker compose up --wait` in `acceptance/cloud`), with its balancers, its distances and its
stores on the same 16 cores, each measured twice:

| Threads for each | Mixed, a second | Half were answered within | Changes only | Half were stored within | Memory for each |
|---|---|---|---|---|---|
| 1 | 1,115 and 1,135 | 80 ms | 633 and 713 | 128 ms | 0.8 to 1.0 GB |
| 4 | 1,574 and 1,732 | 55 ms | 806 and 973 | 97 ms | 1.5 to 1.7 GB |
| 8 | 1,651 and 1,722 | 52 ms | 900 and 996 | 94 ms | 2.3 to 2.5 GB |

A change waits there until places far apart have it, some 90 ms, so 96 people cannot ask for more than about a thousand a second. 384 people stored 1,870.
A disk of its own for every instance and follower (in memory) made no difference. It did before workerd 1.20261223.1, which no
longer waits for its own disk with every change: with the version before, the same instances stored about 325, 600 and 735 a second.

- **An answer takes** 0.6 ms of a core for the same page and 2 ms from page to page where one thread is at work, and up to 1.4 and 3.4 where all of them are. A change takes 1 to 4.
- **A release while all of that goes on** took 0.9 to 1.5 seconds, some 260 times. Nobody was shown the old version after
  somebody had seen the new one.

## What has to be found out

- What a real loss of power leaves, and what happens when the clocks drift apart.
- An update to an appd that keeps its records in another form, with both at work. (To another workerd was tried, in a building and in the cloud.)
- How a browser near an edge server gets an encrypted connection to it.
- How many people one place carries: what is above is one application in a cloud, not a building's servers.
- workerd's clusters are experimental, by its own word, and may change between versions.
