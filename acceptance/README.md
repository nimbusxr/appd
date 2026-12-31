# Acceptance tests

Black-box scenarios in Gherkin, run by [axx](https://github.com/nimbusxr/axx) against a host it
starts itself. Run every `axx` command from this directory, or `mise run accept` from the root. Nothing here ships.

| | |
|---|---|
| `features/appd/` | What appd promises, whichever application uses it. Many show it with a component of an example |
| `features/examples/` | What each of the applications does: `omnichannel/` (Hartwell), `distribution/`, `mission/`, `kafka/` (Level), `kubernetes/`, `library/` |
| `test-components/`, `test-web/`, `test-ios/`, `test-android/`, `test-flutter/` | Components, web apps, two iPhone apps, one for Android and one made with Flutter for both, that exist for the tests alone, and that no application uses. Some misbehave on purpose (`greedy` never stops computing), others are as plain as can be (`noticeboard`). The real ones are in `examples/`, and one of those is opened as it is: the library's app in React Native |
| `scenes/` | The situations that several scenarios start from, as scripts. One that a single scenario needs is written in its steps |
| `cloud/` | [A cloud in containers](cloud/README.md), to run them in and to break |
| `kafka/` | A small Kafka that is there to be broken: two brokers, reached through Toxiproxy (`compose.yaml`), and Level set up for it (`level.yaml`). Each way in is for one scenario. A run starts it for those tagged `@kafka` |
| `helper.mjs` | What scenarios do to a host and nobody else does: send what a device would, ask at the wrong moment, kill it halfway |
| `host.mjs` | How the scripts here ask a host: signed as `appd` signs, said a second time, so that a change to either shows |
| `compose.yaml` | What stands around the host, which a run starts and takes away: an operator who signs (`operator.mjs`), HTTPS, and the host as if it were an older one (`https.cfg`), lines that fail (`wire.json`), a model that is not one, a library's catalogue that somebody else runs and the printer of a building (`models/`), a payment provider, and the bucket with Hartwell's photos |
| `payloads/`, `keys/` | What is sent as a file, and keys that are good for nothing else |
| `compositions/` | Written by `prepare.sh` before each run, from the ones in `examples/`. Not kept in git, and nothing to edit |
| `android-phone.sh` | Makes the phone that the scenarios on Android run on, once |
| `demos/` | The film, and the website's videos. They are for showing, and never run with the tests |

```sh
axx fmt && axx validate && axx lint
axx run --profile cloud --compact          # every scenario, on the origin as it runs in production
axx run --compact features/appd/offline    # some of them, on one host process
```

With the profile (`axx.cloud.yaml`, what `mise run accept` uses) the host is a cloud: six workerd
processes, three in each of two zones, behind load balancers, with an S3 (floci) that has what they
write, and a second region ([`cloud/compose.yaml`](cloud/README.md); it needs Docker). Without it the host is one process,
which starts in a moment: enough for a feature, not for all of them. (On a Mac it waits for
the disk with every save, and does nothing else meanwhile: composing 16 stores at once takes it 20 seconds.) The
scenarios tagged `@cloud` take regions and zones away, and run only with the profile.

GitHub runs all that need no iPhone, for every pull request and every push to main (`.github/workflows/acceptance.yml`, and `android.yml` beside it). A few machines build what a run
needs, side by side, and each of some sixty others takes that as it is and runs its share. So nothing is built on those (`axx.github.yaml`) but the apps for phones, and what is
waited for longest decides how long all of it takes. For that the scenarios are in kinds, by their tags:

| | Which | Why |
|---|---|---|
| `compilers` | `@compilers`: they build a component while they run | Their machine has the compilers. The others have Node and nothing else, so a new scenario that builds something needs this tag |
| `waits` | `@waits`: half a minute and more goes by in them in which nobody does anything, until a line that says nothing is taken for lost, say | They all begin at once, whatever else there is |
| `alone` | `@isolated`: they kill the process that everybody shares | One after another, and nobody waits for them |
| `cloud` | `@cloud`: they take a region, a zone, a server or a building's line away | Each has a machine and a cloud to itself, which stands after half a minute (`axx.github-cloud.yaml`, over `axx.cloud.yaml`) |
| `others` | All the rest | |
| `server` | What nodes and devices do (`features/appd/offline`, `embeds`, `follows`, `after` and `limits`, and of the examples what is done with no connection), once more | An edge server is in the place of the edge host there (`axx.github-server.yaml`). Only for a change that can have to do with it (`.github/ci/needed.sh`) |
| `android`, `flutter`, `react-native` | `@android`, and of these the ones that are tagged `@flutter` and `@react-native` on machines of their own | Each has one phone, which it makes itself (`.github/actions/android`), and builds the apps that its scenarios open meanwhile. Two phones take all that such a machine has, and are slower together than one after the other. Only for a change to what these apps are made of. They take longest, and nothing waits for them (`.github/workflows/android.yml`): the check `android-ok` says how it went |

Within a kind axx gives every machine the same number of them (`axx run --shard 3/16`). Of a part that fails GitHub keeps for a week what axx reported, what
the services logged, what the browsers did, and what the phone said and showed. Those that need an iPhone run on our own machines only: also on a
Mac of the project's (`.github/workflows/mac-mini.yml`), whenever what these apps are made of changed on main or in a pull request from a branch of this repository, and
for any other branch when somebody asks for it (`gh workflow run mac-mini.yml -f branch=<name>`). The status `mac-mini` on the commit says how it went. Not there: the app with
Flutter, and two that need what that Mac has not: `@duo` a phone that folds, which came with Xcode 27.1, and `@ios-18` the simulators of iOS 18.1.

On Linux a container does not reach what listens on 127.0.0.1 of the machine. The scenarios in which a container asks appd need a way there,
which GitHub's machines are given (`.github/actions/scenarios`: `what containers ask of this machine is led to 127.0.0.1`); on a Mac there is one.

Hartwell's apps for iOS and Android are built, and the Android phone is made, only for a run with a scenario on such a phone: they
are services in `axx.yaml` (`ios-app`, `android-app`, `android-phone`) that end once they are done, and axx starts them for the steps
of the `mobile-ios` and `mobile-android` packs. In a new checkout they take minutes, afterwards seconds. No run uses the app of an earlier one:
`prepare.sh` removes it. While `axx up` keeps services, a run starts none, so `prepare.sh` builds both apps for every run. `axx up` starts
every service, these too: name the ones you want to look at (`axx up appd around edge`).

Two more apps are for everybody who has what they are made with, and take the most to begin with: the one with Flutter (`@flutter`), and the
library's in React Native (`@react-native`). On a machine that has none of it:

| | What it needs | What it takes of the disk | The first build | Each one after that |
|---|---|---|---|---|
| React Native | Xcode for the iPhone; for Android its SDK and NDK. Node and Java come from mise | About 2 GB for Android, and as much again for the iPhone. A run fetches it | Under three minutes for each phone, once all of that is there | Half a minute to two minutes |
| Flutter | Flutter itself, which a run never installs: without it these scenarios fail and say so. CocoaPods for the iPhone | Flutter is 3.7 GB with what it fetches for itself, and 0.2 GB of libraries for Android come with the first build | About a minute for both phones, once all of that is there. How long it takes to fetch was not measured | About 20 seconds where nothing changed |

A run says so before it begins where React Native is not there yet. Without both: `axx run --tags "not @react-native and not @flutter"`.

Two more profiles put something else in a service's place, and the scenarios stay as they are:

```sh
axx run --compact --profile server features/appd/offline features/examples/omnichannel/offline   # an edge server, in workerd, for the edge host on 8790 (ADR 87)
axx run --compact --profile gvisor                         # the host in its image, on gVisor's kernel (ADR 90): Docker, and gVisor in .data/gvisor/bin
```

Each scenario composes an application of its own (its name is the scenario's data), so they
run in parallel, all of them. One that does something to what applications run in, or takes all of it, has a cloud
to itself (`node acceptance/cloud/own.mjs <application>`: five of them at a time, each lent to one scenario after the other), or, where all that matters is
that what runs it dies and comes back, one process (`--process <path>`: two seconds). Its application is asked
at the same address as all the others, and what it was lent is given back by itself once nobody asks it anything. They run
shuffled, always in the same way (`order` in `axx.cloud.yaml`), so that those that need a phone or a cloud do not all
come at once. Without the profile there is one process, and those that kill it (`@isolated`) run one after another
when the others are done.

All 896 took fourteen minutes and ten seconds on 2026-12-27, on a Mac with 16 processors (an M4 Max) that did little else. The same ones took almost twenty-two two hours before, and 21 failed that passed by themselves: that Mac had other things to do.
The processors are busy all the while, so what makes the tests quicker is less work, and not more of them at once. appd itself was
a fifth of what Docker's machine did in that run, and Docker's own work for what is started, asked and ended in it another sixth:
191 containers, most of them for the clouds that tests have to themselves (there were 879 before those were mended and lent
again), and some 5,500 programs in them. So a cloud of one's own is for a test that breaks one, and what is asked
in a container again and again is asked through one program that stays there. A list of all containers costs Docker a second
of processor time while there are a hundred: nothing should ask for one every so often. They are up to 115 containers. The machine that runs these knows
1,024 network addresses for all of them together, of which that is 650, and drops what is sent to any other: then
scenarios fail for no reason of their own, most of them because something did not answer in time. How many it knows is the
first number (in hexadecimal) of `docker compose exec lines cat /proc/1/net/stat/arp_cache`, and the last says how
often it had no room. So nothing should ask, again and again, for an address where nobody is.

One that kills a host in the middle of a request does so once it can be seen that the request is being
handled, and not after a while (`node acceptance/helper.mjs interrupt <request> --once <address>:<name>=<value>`), and checks that
something was killed and came back. Without that check it passes on a busy machine although nothing died.

What goes by itself, as the message does that says what became of a press, is looked at first, and what stays after it: reading
a phone's screen takes a second or more, and the message is there for a few.

What stands around the host is one service of `axx.yaml` (`around`), and `compose.yaml` says what is in it. Whatever else a
scenario needs beside the host goes in there, and not into a script.

What a scenario asks of the origin it asks as its operator does (`${sys:operator.url}`): `operator.mjs`, on
8785, signs what is for the management API (ADR 88) and hands the rest on as it came. Devices, pages and apps
are at `${sys:host.url}`, as anybody's are. `scenes/managing.mjs` signs in every way that is wrong, or not at all.

| Acceptance criterion | Feature |
|---|---|
| 1. Independent component loading | `features/appd/independent-loading` |
| 2. Reactive dependencies | `features/appd/reactive-dependencies` |
| 3. Temporal composability | `features/appd/temporal-composability` |
| 4. History-independent composition | `features/appd/history-independence` |
| 5. Independent replacement | `features/appd/independent-replacement` |
| 6. Failed activation | `features/appd/failed-activation` |
| 7. Conflicting effects | `features/appd/conflicting-effects` |
| 8. Scoped composition | `features/appd/scoped-composition` |
| 9. Durable state | `features/appd/durable-state` |
| 10. Recovery | `features/appd/recovery` |
| A change that is asked for again, interrupted, or left half done happens once | `features/appd/recovery/once.feature` |
| What a component has run after a record was changed: at least once after every change, however many change in one moment and whatever dies meanwhile | `features/appd/after` |
| An answer that goes on: whoever asked once is told the rest as it happens, at the origin and at a device, cut off or not | `features/appd/follows` |
| A component is told what it was sent: JSON, a form, or lines of text | `features/appd/bodies` |
| Whoever only looks can ask what is too long, or too private, for an address | `features/appd/looking` |
| Whoever is refused hears which part was wrong, however many components are in between | `features/appd/refusals` |
| An answer is no longer on the way than it has to be | `features/appd/answers` |
| A component asks a system outside, or is connected to one that does not speak HTTP, and is told no password | `features/appd/connections` |
| A server in a building asks by itself what only it reaches, and what it was given a key for, cut off or for the cloud, and nothing is done twice (`@building`) | `features/appd/connections/on-site.feature` |
| A device looks something up by itself where the composition says so, and no key is on one | `features/appd/connections/on-a-device.feature`, `features/appd/connections/keys.feature` |
| What a component says happened is something others can go by, in Kafka too (`@cloud`, `@kafka`) | `features/appd/events` |
| A release stops nothing that runs | `features/appd/keeps-running` |
| In production: processes, a zone and a region are lost, cut off and moved while a store trades, and its books are compared afterwards (`@cloud`) | `features/appd/cloud` |
| Pickup lifecycle policy | `features/examples/omnichannel/store-pickup` |
| Nested components (a component installing children) | `features/appd/nested-components` |
| How the components of a running application hook into each other can be asked | `features/appd/wiring` |
| A component in any language that compiles to WebAssembly | `features/appd/languages` |
| A component that is run every so often with nobody asking | `features/appd/clock` |
| What an application counts, and how long people waited | `features/appd/counts`, `features/appd/times` |
| One application watches another and steers its releases, as far as it was let | `features/appd/steering` |
| An address is read once, by the same rule at the origin and on a device | `features/appd/addresses` |
| Somebody who cannot be told apart is told to ask again, and is not taken for nobody | `features/appd/identity` |
| What a component said is said again to somebody who only looks, while it would say the same | `features/appd/remembered` |
| Who may manage a host: signed requests, an operator's key and a team's, tokens, what was asked and by whom | `features/appd/management` |
| A component that computes for ever, or takes ever more memory, is ended, and nobody else is: at the origin, on a device, in a browser | `features/appd/limits` |
| A server's process has only what it needs of its system (`@cloud`) | `features/appd/buildings/confined.feature` |
| Variants and audiences (a second version for part of the traffic; feature flags) | `features/appd/variants` |
| Screens as a contract any shell keeps; the web files a browser is given | `features/appd/screens`, `features/appd/web` |
| What somebody hears of what they pressed: done, refused and at which field, kept until there is a connection; and in which order it is done | `features/appd/screens/presses.feature` |
| What comes late, a panel or a row at the top of a list, and does not move what somebody looks at | `features/appd/screens/late.feature` |
| What is pressed before an answer is there goes out in one request: in its order, each once, also where one is refused, the host dies, the host is an older one, or there is no connection | `features/appd/together` |
| Somebody agrees to a request on their own device, and another device does it | `features/appd/signed` |
| The retail store in a real browser: a shop made of each team's panels, changed while it is open | `features/examples/omnichannel/shop/shop.feature` |
| Who is asking: sessions, opaque ids, a visitor's bag, a closed scope, the assistants somebody let in | `features/examples/omnichannel/shop/identity.feature` |
| The store's devices: picking by scan on the handheld, the POS and returns on the register | `features/examples/omnichannel/shop/store.feature` |
| Store mode: the shop on a phone inside the store, and outside it | `features/examples/omnichannel/shop/store-mode.feature` |
| The same screens in the iOS app, on simulators (`@ios`), and in the Android app, on an emulator (`@android`) | `features/examples/omnichannel/shop/native.feature`, `features/examples/omnichannel/shop/android.feature` |
| A receipt from the POS that is on the customer's phone from then on | `features/examples/omnichannel/shop/receipts.feature` |
| Calling for assistance, and the two finding each other in the store | `features/examples/omnichannel/assistance` |
| Assistants: one a person let in, the shop's own, and the one in their browser or phone, each with the shop's tools and as that person; seeing them, and cutting one off | `features/appd/assistants` |
| Distribution, two distribution centers: goods in, goods out, batches on hold, who makes sure it happened, and all of it with no signal | `features/examples/distribution` |
| Mission control, which watches the other two applications | `features/examples/mission` |
| A reader hands a book back at the desk, with a phone of either kind | `features/examples/library` |
| Level, the console for Kafka: topics, messages, groups, messages that failed, and a Kafka that is slow, says nothing or is gone (`@kafka`) | `features/examples/kafka` |
| A small Kubernetes: as many pods as were asked for, a new version pod by pod and back again, the last place on a machine, a machine that falls silent, what is refused | `features/examples/kubernetes` |
| A component is embedded where its team says, unless the composition holds it back; a secret stays at the origin | `features/appd/offline/embedding.feature` |
| A component names what must hold, and another component of the application answers it | `features/appd/embeds/conditions.feature` |
| What a device is given, whom it lets in with no connection, what no longer counts afterwards; a device removed or gone; HTTPS (`@asvs` tags: [Security](../docs/src/content/docs/explanations/security.md)) | `features/appd/embeds/devices.feature` |
| What is embedded where can be asked: where each component is embedded and why some nowhere, the nodes that are known, what a node holds and goes without while cut off | `features/appd/embeds/embeds.feature` |
| A person's device with no connection: it answers, keeps what was done, sends it later; refusals are kept | `features/appd/offline/device.feature` |
| A store's own machine: enrolment, staff signing in and handing orders over while cut off, what is held afterwards | `features/examples/omnichannel/offline/store.feature` |
| The origin's side: a request applied once, a node's word on who made it, settling a claim | `features/appd/offline/replay.feature` |
| Signing: a team's artifacts, the operator's trust document, a node that checks for itself | `features/appd/offline/trust.feature` |
| A node answers the app that carries it and whoever is at its machine, and no web page or app besides | `features/appd/offline/strangers.feature` |
| What somebody did with no connection is theirs, also where several people use one device | `features/appd/offline/whose.feature` |
| What could not be done when it arrived is carried out again, as whoever made it | `features/appd/offline/again.feature` |
| What answers in the origin's place, a page to sign in at or a balancer, is not taken for the origin | `features/appd/offline/in-its-place.feature` |
| An app runs what it kept of its components only as it was, and nobody is signed in on another phone because of a backup | `features/appd/offline/kept.feature`, `features/appd/offline/backup.feature` |
| The iOS app with no connection (`@ios`), and the Android app | `features/examples/omnichannel/offline/native.feature`, `features/examples/omnichannel/offline/android.feature` |
| A browser that cannot reach the origin | `features/appd/offline/browser.feature` |
| An origin that is slow for every answer is told all the same what was decided without it | `features/appd/offline/late.feature` |
| A node that asks another before the origin: the machine in a building decides for whoever is in it | `features/appd/offline/first.feature` |
| Three edge servers that are one node, and outlive any of them | `features/appd/buildings/servers.feature` |
| A single edge server, which loses nothing it confirmed | `features/appd/buildings/one-server.feature` |
| A store with no power and no connection | `features/examples/omnichannel/offline/blackout.feature` |
| A return in person with no connection at all: what the customer's phone shows, what the handheld believes and does not, the receipt, the refund afterwards; forged, copied, reused, withdrawn and misdirected codes | `features/examples/omnichannel/offline/presence.feature` (on the phones' own cameras: `native.feature`) |
| A register that sells while the store is cut off: leased order numbers, cash, the same order at the origin afterwards, a number nobody leased | `features/examples/omnichannel/offline/register.feature` |
| Nodes that reach each other and not the origin: two machines of one store agreeing on the count, one carrying the other's sealed requests, a phone getting through a store's machine, what a node does not take | `features/appd/offline/mesh.feature` |

## Watching it

The scenarios tagged `@ios` drive an iPhone app on a simulator, Hartwell's (`examples/omnichannel/ios`) or one of the plain ones
(the `mobile-ios` pack; they need a Mac with Xcode, and `axx run` builds the apps first).
`axx run --tags "not @ios"` runs everything else. With an `axx host` serving the project, the host starts the simulator: one
that was started before the `mobile-ios` pack was added has to be restarted once, and asks
you to approve the app.

The scenarios in `features/examples/omnichannel/shop` open the shop and the store's devices in a browser (the
`web-core` pack). Their photos come from the bucket that a run starts
(`compose.yaml`). To watch the browser itself while it runs:

```sh
axx run features/examples/omnichannel/shop --watch --slowdown 700ms
```

No run keeps a video: filming every page and phone takes a good part of the machine the scenarios
run on. For one run it is turned on like this (`failed` keeps only those of scenarios that fail), and
the videos are in `.axx/web/videos` and `.axx/mobile/videos`:

```sh
axx run features/examples/omnichannel/shop --set packs.web-core.videos=always --set packs.mobile-core.videos=always
```

## The film

`demos/appd.demo.feature` is one long scenario that tells the whole story on the real
system, as a film: "appd: spatiotemporal composability and durable objects". It is for showing, and
no test: it is not among the features, no run of them includes it, and what it shows has scenarios of
its own there. One shopper, Ada,
and one sales associate, Maya, over three visits to the store, on the web shop, Ada's folding
iPhone, Maya's handheld and the POS on an iPad.

- **Open.** One file composes Hartwell (`compositions/hartwell.yaml`, which is `retail.yaml`
  with Ada's card): 46 components, each some team's, driving all four apps.
- **1. Pickup, and a region lost.** Ada orders a backpack on the web to collect. While the
  provider charges her card, every machine in the east is killed (`helper.mjs happens hartwell "lose east"`);
  her page asks again, the west finishes the order, and the provider's dashboard shows one
  payment. Maya's handheld picks it by the backpack's barcode, Ada's folded phone says it is
  ready, and the handheld reads the code on her phone at the desk.
- **2. Ask Hartwell.** In the store, Ada asks the shop's own assistant, the AI team's
  component, about a pair of boots. It asks a model (axx's model mock, `models/mappings/`,
  never a real one), which finds the boots and the store's stock with the other teams' tools,
  as Ada, and offers her the button that calls for assistance: only she can press it (ADR 64).
  Maya says she is coming, the iPad reads the boots' barcode, Ada pays by card, and her phone
  reads the receipt's code on the POS and keeps it.
- **3. Blackout.** Both store devices lose the cloud and reach each other directly. The iPad
  sells sunglasses by card (stored) and a tee for cash; the iPad and the handheld count the same
  stock. The link comes back: the cloud runs every sale once, and the card is charged once.
- **4. The return.** The iPad reads the receipt on Ada's phone; the refund goes back to her card
  through the provider, and the boots are back on the shelf.

Its `# demo:` comments are the subtitles. axx's `demo` pack (experimental) films it: the
page in a browser, the three devices, the requests, the map (`demos/system.mmd`), and the
pictures below.

The cameras see pictures `demos/codes.mjs` draws: the products' barcodes and Ada's pickup code
ahead of the run (`prepare.sh`), and the receipt during it, from the register's last sale. A
new picture starts the app again, so the scenario opens the screen it wants with a link after
it. The store's devices are named in their links (`&node=`, `&edge=`, `&peers=`), and enrolled
by the operator in the scenario (`appd enrol`).

The store's floor is a surface of this project's own (`[show floor]`; `demos/floor.js` and
`floor.css`, named in `axx.yaml`). It draws the plan the scenario got from the store's
component (`GET .../store-001/floor` and `.../beacons`), the shopper where the scenario's
travel steps have carried the phone, the beacon nearest to her, and whether the store's
scope is part of her screen yet. The points she walks through are written twice, in the
feature's travel tables and at the top of `floor.js`: a scene is not given a step's table.

Three more surfaces are this project's own. `[show source]` (`demos/source.js`) shows a file a
step read, and of it only the paragraph the text the step looked for is in, with that line
lit: a line of the film about one entry of the composition shows that entry. It stays on a
file until the next file's step, or shows the next one where that is nearer: steps that are
cut (`[0s]`) and stand between two file steps count toward the later one, so they go before
the earlier. `[show where]`
(`demos/where.js`) shows what runs where: the cloud and the store's two devices, each with
the components its node said it runs, the lines to the cloud as the scenario cuts them and
gives them back, and what the two devices merged when they met. `[show cloud]`
(`demos/cloud.js`) shows the two regions and the third place that only keeps a copy: which machines
run, as `docker compose ps` printed them when the scenario ran it, the region that answered as the
one the application is at home in, and the region the scenario killed.

The provider's dashboard is opened once in the film's silent set-up, before it is talked
about: the recording of a page that is drawn once and then stands still has gone without a
picture of it the first time the page was opened, in three takes of four.

```sh
axx demo --profile cloud demos/appd.demo.feature                          # runs it and makes .axx/demo/appd/appd.mp4
axx demo --profile cloud demos/appd.demo.feature --guide --out .axx/demo/appd/appd.pdf   # its guide, from the last take
axx demo --recut demos/appd.demo.feature                                  # the video again, without a run
axx demo --present --profile cloud demos/appd.demo.feature                # step through it live
```

The film is `packs.demo.size` in `axx.yaml`: `1280x720` while it is being worked on;
`3840x2160` for the finished one. It runs only in a cloud, because it kills a region: Hartwell has one of
its own there.

The video has a voice: once the picture is made, `demos/soundtrack.sh` sends the subtitles to
a voice service on your network, at `DEMO_VOICE_URL` (`http://<host>:<port>/voice`), and gets the narration back, timed to them. A line that takes
longer to say than its subtitle shows would be cut off by the next, so each cue carries the
time its words take, `[voice 7.3s]`: after changing a cue's words, run
`python3 demos/voice-timing.py demos/appd.demo.feature`, which measures every line
and writes those times. With `--heard <folder>` it listens to a finished video, and fails where less of a line is heard than the voice
needs for it: `mise run video` does that by itself. `say.txt` lists how
to say what the voice would get wrong. `DEMO_VOICE=movie axx demo ...` picks another voice
(`marketing` is the default here). Without such a service, `axx demo` fails at
that step: take `soundtrack` out of `axx.yaml` for a silent video.

### The website's videos

Each is short, and made in the same way. Most are about what one page of the website explains, with the library
(`examples/library`). The others are for the front page, where a card for each example says what else is built with appd:

| | |
|---|---|
| `demos/first-app.demo.feature` | The first tutorial: a component is changed while it runs, and a second one adds a rule to it. Its files are in `demos/first-app/`: `before/` what is there at first, `after/` what is saved while `appd dev` runs, and `live/`, `follows/` and `events/` the same for three of the guides below |
| `demos/every-screen.demo.feature` | The tutorial on screens: another look for the covers, in a browser and on a phone at once |
| `demos/a-look-of-its-own.demo.feature` | The guide to looks: other colors and letters, then other covers, with no component built again |
| `demos/nothing-restarts.demo.feature` | The guide to asking another service: a library gets a new key, mistyped at first, and another printer, while people borrow books. Its library, and who is around it, are in `demos/main-street/` |
| `demos/some-people-first.demo.feature` | The guide to releasing: a new version for a fifth of the readers, then for all |
| `demos/without-a-connection.demo.feature` | The guide to working without a connection: a book kept longer on a phone that is cut off |
| `demos/a-server-is-lost.demo.feature` | The guide to servers: one of two loses its power, and then both get a new version of appd |
| `demos/as-it-happens.demo.feature` | The guide to telling people as it happens: somebody hears of a book, also from the version that is released in between |
| `demos/not-forgotten.demo.feature` | The guide to what happens after a change: a letter cannot be sent yet, and is tried until it can |
| `demos/others-hear-of-it.demo.feature` | The guide to events: books are lent while Kafka is away, and the messages come later |
| `demos/a-phone-signs.demo.feature` | The guide to what needs the device: a camera reads a code, and a phone signs what somebody agreed to |
| `demos/five-apps.demo.feature` | The tutorial on screens: one page in a browser and in four apps for phones, each made with something else |
| `demos/change-while-it-runs.demo.feature` | How appd works: two teams release while somebody writes a note. `demos/library/` has the library as it is before the second of them |
| `demos/kubernetes.demo.feature` | The front page: a rollout gets stuck, and the controller that looks after rollouts is replaced meanwhile |
| `demos/level.demo.feature` | The front page: a team adds a part to the console for Kafka while somebody looks at it |
| `demos/calculator.demo.feature` | The front page: an app that works with no connection once it was opened with one, and gets a row of keys while it is open |
| `demos/distribution.demo.feature` | The front page: a building goes on when its line is cut |
| `demos/mission.demo.feature` | The front page: a trial ends by itself at the limit that was agreed |
| `demos/a-region-is-lost.demo.feature` | The front page: everything in one region of the shop is lost while a card is charged |

```sh
DEMO_VOICE_URL=http://<host>:<port>/voice mise run video every-screen     # .axx/demo/every-screen/every-screen.mp4
```

What they need and how they look is the profile `docs` (`axx.docs.yaml`): a tag says which application a video is of (`@library`, `@first-app`,
`@five-apps`, `@device`, `@servers`, `@events`, `@kubernetes`, `@level`, `@calculator`, `@distribution`, `@mission`, `@store`, `@main-street`), and only that one is started, with the
apps for phones that are in the picture. `@servers`, `@events` and `@store` need an image of appd that is called `appd:1`, and the first of them `appd:2` as well
(`node framework/cli/image.mjs --tag appd:1 --version 1`). The task puts `framework/cli` on the path, so that the terminal in the picture shows `appd replace …`
as somebody types it. A first cue with no words, `# demo: [card 1.7s solid]`, is the logo: its blue cube falls into its place, and the title comes after it
(`demos/docs.js` draws it). Every video begins with it. A phone stands closer than what is beside it, and its lower end fades out; `[whole]` in a cue has it stand there as a whole (`demos/docs.css`, `demos/docs.js`). A page beside a
terminal is 1.1 times as wide as it is high (`viewport`), which is as wide as `demos/docs.css` makes the terminal there; one beside a phone is 520x580, which the
phone's margin goes by: so there is as much room left of the two as right of them. A page of the library is 640 wide or less, as its column is. For the versions they release, `cards` and `circulation` of the library each have a 1.1.0. How a
video gets onto the website is in [`docs/README.md`](../docs/README.md).

`scenes/cut-off.mjs` sets up what the scenarios of `presence.feature` start from: a store, an order
that was collected, a shopper's phone and a handheld, both cut off.

`scenes/two-devices.mjs` sets up what `features/appd/signed` starts from: somebody with a locker and a device of their own, and one of the operator's, both cut off. With `--library` it is what `features/examples/library` starts from: the library, and the device at its desk.

`test-components/` holds components that exist only for the tests; its [README](test-components/README.md) says what each is for.
`prepare.sh` makes the compositions that scenarios start from out of those in `../examples`.
