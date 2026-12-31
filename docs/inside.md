# appd from the inside

For those who work on appd: what is where in this repository, how to run it, and how each part does what it does. Whoever builds an
application with it begins at [appd.nimbusxr.us](https://appd.nimbusxr.us).

An application framework, in beta, built on *spatiotemporal composability*
("A Programming Paradigm for Spatiotemporal Composability", arXiv:2608.25512), with
[workerd](https://github.com/cloudflare/workerd) as the execution substrate.

**The component is the unit of deployment. The application is the unit of composition.**

An application is a set of independently built, independently versioned components. Each one
declares what it requires and what it provides. A runtime decides, from those declarations
alone, what runs: a component activates when its requirements are present, deactivates when
they leave, and everything it added to the application is removed with it. Components can be
installed, replaced and removed while the application serves requests, and a component the
host has never seen can be loaded without rebuilding or restarting anything. A new version
can also run beside the current one for part of the traffic, and be promoted or withdrawn,
without a deployment.

The framework is deterministic and domain-agnostic. There is no AI in it and no commerce in
it; commerce is the example.

## What is here

| Folder | What | |
|---|---|---|
| `framework/` | **What appd is**: what runs on a server, on a device and in a browser, and the `appd` command | [its parts](../framework/README.md) |
| `sdk/` | **What people build with**: components in Rust, Go or Kotlin, and apps for the web, iOS and Android, also in Flutter and in React Native | [which there are](../sdk/README.md) |
| `starters/` | **The starter packages**: UI libraries with ready-made tables, buttons and forms, in React, SwiftUI, Jetpack Compose, Flutter and React Native, for an app that wants them | [more](../starters/README.md) |
| `examples/` | **What was made with it**: seven applications, among them a library, a retailer, two distribution centers, a console for Kafka and a small Kubernetes | [what each shows](../examples/README.md) |
| `acceptance/` | **What is only there for testing**: scenarios, components that no application uses, and a cloud in containers to break | [how to run them](../acceptance/README.md) |
| `docs/` | **The website for people who build with appd** (`mise run docs`): a tutorial, guides, references, how it works, security. And our notes: what was [decided](adrs/README.md) and [found](findings.md), the [limits](limitations.md), [deploying](deploying.md) | [both](README.md) |

The first three are what ships. Nothing in them names a file of `examples/` or `acceptance/`, and `mise run test`
fails if something does ([ADR 96](adrs/0096-three-folders-ship-and-know-nothing-of-the-others.md)).

What else lies beside them is made on this machine and not kept in git: `.appd/` (what `appd` keeps where a host is
started: its data, its key, the components it built), `dist/` (the host, built), `target/` and `node_modules/` (what the tools
build and fetch), `.data/` (what the edge servers and the clouds here store), `.keys/` (keys of `appd keygen`) and `acceptance/.axx/` (what the scenarios and the videos
leave). What else begins with a dot and is not in git belongs to the tools of whoever works here.

## Run it

Toolchains come from [mise](https://mise.jdx.dev): Node, Rust, Go, Java, Gradle and Zig, as `mise.toml`
says. The acceptance tests also need `axx` on the PATH.

```sh
mise install          # toolchains
npm install           # workerd, esbuild, TypeScript, quicktype

mise run test         # everything that needs no server: what is in Rust, the command, the web, the SDKs, what is for phones as far as this machine has the tools, and the website
mise run media        # the shop's photos: an S3 bucket in a floci container (Docker), filled from examples/omnichannel/media
mise run accept       # acceptance: starts a cloud of its own (Docker) and an edge host, runs every scenario, twelve at a time (those for phones on simulators and emulators), and stops them (how many there are, and how long that takes: acceptance/README.md)
mise run cloud        # the origin as it runs in production, in containers: two regions, with an S3 in each; then `docker compose` in acceptance/cloud kills, cuts off, adds and gives back (acceptance/cloud/README.md)

mise run serve        # a host on http://127.0.0.1:8787, managed at 8786 (fresh data, starting artifacts published); it has four threads (`-- --threads 1`: one)
mise run demo         # in another terminal: the omnichannel story, step by step, each step checked
mise run shop         # or: Hartwell, the retail store, composed on that host; it prints where to open it
mise run distribution # or: two distribution centers, a morning's work done; it prints where to open them
mise run mission      # or, beside those two: one place that watches both; it prints where to open it and what to try
mise run calculator   # or: an iPhone app that fetches its component from that host once, and then works without it (Xcode)
mise run kubernetes   # by itself: a small Kubernetes, with a host of its own and machines on this computer (Docker and kubectl)
mise run server       # an edge server on http://127.0.0.1:8790: what the others in a building ask first, in workerd
mise run edge         # an edge host on http://127.0.0.1:8790, for nodes of that host's applications (see "Offline and the edge")
```

`PROPTEST_CASES=4000 mise run test:rust` raises the number of cases per property (default 256).

The host is TypeScript; the engine and the core are Rust, and the host talks to both in JSON.
The host's types for that JSON are generated from the Rust types (`framework/host/src/engine.gen.ts`,
`framework/host/src/core.gen.ts`): after changing one, `mise run bindings` regenerates the files.
`mise run test` fails if either is stale, or if the host no longer type-checks against them.

## Using it by hand

An application of your own is written with `appd dev`, in its folder: that runs it, and brings it up to date whenever you save a file. The
[tutorial](src/content/docs/tutorials/first-app.md) begins with it. This is the rest of the command, with a host running (`mise run serve`):

```sh
export PATH="$PWD/framework/cli:$PATH"      # the command `appd`, from any folder: paths are taken from where you stand

appd apply examples/omnichannel/compositions/ecommerce.yaml
curl localhost:8787/commerce/ecommerce/products

appd apply examples/omnichannel/compositions/omnichannel.yaml         # add two stores
appd replace commerce ecommerce payments 2.0.0                        # one component, in place
appd remove commerce store-001 store-pickup
appd publish examples/omnichannel/extensions/loyalty                  # build + publish something new
appd install commerce ecommerce loyalty@1.0.0

appd install commerce ecommerce promotion@1.0.0 --as sale --config '{"label":"Sale","percentOff":10}'
appd variant commerce ecommerce sale next promotion@1.0.0 --percent 10 --config '{"label":"Sale, bigger","percentOff":25}'
curl -X POST localhost:8787/commerce/ecommerce/quotes -H 'x-subject: shopper-1' -d '{"lines":[{"sku":"tee","quantity":4}]}'
appd assignment commerce --subject shopper-1                          # which side that shopper is on
appd promote commerce ecommerce sale next                             # or: appd unvariant commerce ecommerce sale next

appd status commerce                                                  # everything, including why something is not running
appd get commerce                                                     # what it is made of now, as a file for appd apply
appd edit commerce                                                    # the same in your editor, and applied when you close it
appd structure commerce                                               # the history-free structure and its fingerprint
appd wiring commerce                                                  # how the components hook into each other, and what waits for what
appd embeds commerce                                                  # what is embedded where, and what cannot work there cut off
```

The same over HTTP, at a port of its own (8786), where every request is signed ([Who may manage a host](#who-may-manage-a-host)):

| | |
|---|---|
| `PUT /_admin/artifacts/{name}/{version}` | publish `{ manifest, wasm (base64) }`; versions are immutable (but on a host that `appd dev` started, ADR 113) |
| `PUT /_admin/apps/{app}/composition` | reconcile to a whole composition |
| `POST /_admin/apps/{app}/scopes/{scope}/components` | install `{ artifact, name?, config?, audience? }` |
| `PUT` / `DELETE .../components/{name}/variants/{variant}` | run `{ artifact, config?, audience }` beside the component, or change its audience / take it away |
| `POST .../components/{name}/variants/{variant}/promote` | make the variant the component |
| `GET /_admin/apps/{app}/assignment?subject=...` | which side of each split component that subject gets |
| `PUT` / `DELETE /_admin/apps/{app}/scopes/{scope}/components/{name}` | replace / remove (`?force=true` abandons obligations) |
| `PATCH` the same | change what is named (`{ artifact }`, say), and leave the rest as it is |
| `GET /_admin/apps/{app}/scopes/{scope}/components/{name}` | one component: status, what it depends on, what it owns |
| `GET /_admin/apps/{app}` , `.../structure` | full status with journal and invariant check / history-free structure |
| `GET /_admin/equivalence?left=a&right=b` | are two applications the same composition |
| `GET /_admin/apps/{app}/entities/{scope}/{kind}/{id}` | one durable object: which component's it is, and which version holds it now |
| `GET /_admin/asked`, `/_admin/apps/{app}/asked` | who asked for what, and what came of it |

and where people use the applications (8787):

| | |
|---|---|
| `/{app}/{scope}/...` | business requests, routed to whichever component currently claims the route. Who it is from: see [Who is asking](#who-is-asking) |
| `GET /{app}/{scope}/_watch` (WebSocket) | what changed, as it changes: the screens a client has open are told which of their panels to ask for again |

### Who may manage a host

Whoever has a key the host was told of (ADR 88). There are no accounts and no passwords.

| Whose key | How the host knows it | What it may do |
|---|---|---|
| An operator's | `APPD_OPERATORS="<name>=<public key>,..."` when the host is started, and `appd operator add` from then on (ADR 160) | Everything |
| A team's | The application trusts it (`appd trust`) | Release the components that team signed, in the applications that trust it, and look at those |

On your own machine there is nothing to do: `appd serve` makes a key the first time (`.appd/operator.json`, where it was started), and `appd` signs with it there and in every folder below.
For another host, `appd keygen` makes a key; then `APPD_KEY=<file> APPD_ADMIN_URL=<address> appd ...`.

```sh
appd token --minutes 10 --look-only      # for what cannot sign: Authorization: Bearer <this>
appd asked shop                          # who asked for what, and what came of it
```

### What a component may take

2,000 million steps, about a tenth of a second, and 64 MB for one request (ADR 89). One that takes more is ended, and that request with
it; everybody else is answered as before. An operator gives one component more, or less, in the composition. One that was given more
computes in slices, and whoever else is served by the same thread goes first in between (ADR 148):

```yaml
components:
  reports: { artifact: reports@1.0.0, limits: { steps: 8000, memory: 128 } }   # millions, and megabytes
```

## A component

A manifest and a WebAssembly module. Nothing else is accepted: appd reads the binary's
import section and refuses anything that imports more than the five `appd` functions.

```json
{
  "name": "store-pickup",
  "version": "1.0.0",
  "requires": { "checkout": "^1.0.0", "orders": "^1.0.0", "inventory.reservations": "^1.1.0",
                "store.fulfillment": "^1.1.0", "notifications": "^1.0.0" },
  "activate": "Pickup",
  "drain": true,
  "routes": [ { "method": "POST", "path": "/pickup/confirm", "entrypoint": "ConfirmPickup" } ]
}
```

```rust
use appd::*;
component!(handle);

fn handle(r: &Request) -> Result {
    match r.target() {
        ("activate", _) => {
            register("checkout", "fulfillment-method", "pickup-store-001", json!({ "label": "Pick up", "kind": "pickup" }), Some("Pickup"))?;
            register("orders", "workflow", "pickup-store-001", json!({ "method": "pickup-store-001", "statuses": ["ready-for-pickup", "picked-up"] }), None)?;
            Ok(Value::Null)
        }
        ("Pickup", "prepare") => { /* checkout calls back here */ Ok(json!({ "cost": 0 })) }
        ("ConfirmPickup", _) => ok(call("orders", "transition", json!([r.http().body["orderId"], "picked-up", null]))?),
        _ => unknown(r),
    }
}
```

`register` is the only way a component changes the application, and each registration is
recorded as that component's. There is no `unregister`: the runtime removes what a component
registered when the component leaves, for whatever reason it leaves.

### What it goes by

What it is asked, and what appd tells it when it asks something itself. There is nothing else: a component has no clock, no dice and no
files. So where somebody only looks, a component need not run if it would be told what it was told before. appd asks again
what the component asked the last time, for whoever looks now, and if every answer is what it was, what the component said is said again. Nothing in
a component has to change for that, and people notice only that it is quicker (ADR 106). What a team should know:

- `now()` is another each time, so a component that asks for it when somebody looks always runs. Where a minute is near enough, ask for `minute()`.
- Let nothing of your own decide what you say: not a variable that stays from one request to the next, and not the order in which a `HashMap`, or
  a `map` in Go, happens to have things. Sort them. Every so often appd runs a component that it need not, and compares. One that says something else
  although it was told the same always runs from then on, and `appd status <app>` says which those are, and why (`alwaysRuns`).

### What it stores, and for how long

What a component stores belongs to a record, such as one bag or one order: a durable object of its own, which nobody but that
component reads or writes. [Choosing your records](src/content/docs/guides/records.md) says what belongs in one, and when it goes.

## Variants and audiences

Releasing a component and putting it in front of people are two separate acts. A new version, or the same version with another
configuration, is installed as a *variant* beside the component, for a share of all people, for some by name, or both:
[Releasing to some people first](src/content/docs/guides/rollout.md). A request is from someone ([Who is asking](#who-is-asking)); it is
given one side where it enters and keeps it through every component it passes, so a shopper on the new promotion sees the new
price in the quote, in the cart and at checkout.

## How long people wait

```
appd times shop --within 1000
```

says how many answers each component gave, and how many of them within a second. No team writes
anything for it: whoever answers measures, the origin or an enrolled device that is cut off, which
hands its times over when it is back. They are kept by version, address, region and by each side of
a rollout, so a new version that makes people wait shows before everybody has it. What was refused
and what failed have times of their own, and work that was done with no connection is kept by how
late it arrived.

Times are kept in fixed steps, the same everywhere, so any two can be added up and the answer is
exact. For a limit between two steps appd says that it does not know. What is promised to whom, and
how much of that is left, is an application's to say
([ADR 82](adrs/0082-how-long-an-answer-took-is-measured-by-whoever-gave-it.md)).

## Who is asking

Who a request is from is decided once, where it enters, and never by the component it reaches.
A scope that has a component providing `identity` believes only that component: the host hands
it the request's token (`Authorization: Bearer ...`) and is told the subject, an opaque id
such as `acct_7f3a9c2e41b8d605`. Every component the request then passes is told that id, and
cannot be told another. In the example that component is the login team's `accounts`: it
holds the accounts and the sessions, gives a visitor a token of their own before they sign
in (so a bag started as a visitor is still theirs afterwards; nothing is kept for one who only
looks). Customers sign in at a provider outside, and no component sees a password of theirs
([ADR 154](adrs/0154-hartwells-customers-sign-in-at-a-provider-outside.md)).

- A scope may be **closed**: the store's is, because everything in it is for staff. Nothing
  in a closed scope answers a request without a session (`401`, `SIGN_IN`), except a route its
  manifest marks `"open": true` (the sign-in itself, the store's floor plan).
- Where that component breaks down over the question, nobody is taken for nobody: the answer is
  `503`, `ASK_AGAIN`, and whoever was signed in still is. A device that is cut off, and was never told whose
  session it is, says that this takes a connection (`503`, `OFFLINE`), unless people can sign in on the device itself.
- Stored things are kept under the id: Ada's bag is the durable object `cart/acct_7f3a...`,
  not `cart/ada`. A name or an email is data in an account, and can change.
- A scope with no identity component takes the subject from the `x-subject` header. That is
  for applications without a login, and for tests.

## Screens

A component can have a face. A *shell* is a component other components put screens on: it says
where things go, and owns no screen, no business, and nothing of how things look (a UI library's
job, ADR 84). appd comes with one (`framework/defaults/shell`),
which an application may install, change or replace; what makes something a shell is a
contract (ADR 72), not this one. Installed as `shop` it provides `shop.ui` and serves `/shop`
and everything under it. The example installs it three times, all the design system team's:
the shop, the handheld a store's staff carry, and the register.

A component with a face declares screens, puts panels on them and adds ways in to them, and
each time a screen is drawn describes what each of its panels shows:

```json
"claims": { "shop.ui": { "screen": ["bag"] } }
```

```rust
const SHOP: screens::Face = screens::Face { shell: "shop.ui", team: "Cart" };

// On activation: the bag's screen (this component's, as its manifest claims), a way to it in
// the shop's navigation, a panel on it, and a panel on the Catalog team's product screen.
SHOP.screen("bag", "Your bag")?;
SHOP.nav(Way::new("bag").label("Bag").to("bag").icon("bag").order(90).entrypoint("Badge"))?;
SHOP.panel(Panel::new("bag").screen("bag").entrypoint("Bag").title("Your bag"))?;
SHOP.panel(Panel::new("add-to-bag").screen("product").entrypoint("Add").slot("side").order(20))?;

// Each time that screen is drawn:
("Bag", "render") => screens::show(vec![pieces::items(rows), pieces::link("Check out", "checkout")]),
```

- A screen has one owner: the component whose manifest claims it. A second claimant is
  refused before anything runs. Its owner says where it is, and that names it: the Catalog
  team's `product/:sku` is the screen `product`, at `/shop/product/tee`, and
  `order/:id/return/:line` would be the screen `order/return`.
- That address is the page for a browser and, for anything else that asks, what the screen is
  made of right now. A native app and a test ask the same address a person opens.
- A link names a screen (`screens::to("product", &[("sku", "tee")])`) and the shell makes the
  address, so nobody who links to a screen knows where its owner put it. What leads to a
  screen nobody has declared is left out.
- A panel or a way in for a screen nobody has declared waits: it is recorded, shown to
  nobody, and there when the screen is. `appd wiring <app> --waiting` says what waits for what,
  and `appd wiring <app> <scope> <component>` what one component hooks into.

So a team that owns part of the business owns its part of every screen: the pickup team ships
`store-pickup`, which does the work, and `store-pickup-ui`, which puts the pickup orders on
the staff's handheld and the pickup code on the customer's own order page. A component with
no face is still just a component.

- A panel is a registration like any other. It is on the screen while its component is
  installed, it leaves with it, and a variant's panel is shown to that variant's audience.
  "Show what this is made of", at the foot of every screen, labels each panel with its team
  and its component.
- A panel is a description (text, pictures, prices, choices, a map, buttons that call a
  route), never markup or script, so components stay WebAssembly-only and any app can draw it.
  Which pieces there are is between an application's components and its apps: appd has no list
  (ADR 84). The ones here are `starters/pieces`, and Hartwell's own `examples/omnichannel/pieces`.
- Or a component draws its panel itself, in building blocks (rows, text, pictures, and how they look), which every app's SDK
  draws, so that a new look needs no new app. This is a trial (ADRs 125 and 129), and `examples/library` is made of it.
- The application's apps own how a piece looks. A team that owns a panel decides what it shows
  and what its buttons do, and nothing of its styling.
- Screens stay current without reloading. A client keeps one WebSocket open (`_watch`) and
  says which screen it shows; when something a panel read has changed, it is told, and asks
  for those panels again. A panel it already has comes back as `same`. A deal installed
  while a shopper looks at the shop is on their page a moment later.
- Whoever goes on to another screen does not wait for the one they left, and an answer that comes
  late is not drawn where it was not asked for: also when it is a button's.
- What somebody presses before an answer is there goes out together in the next request, in its order, and each press has an answer
  of its own (ADR 141).
- A panel that fails to render says that it failed, and the app a line in its place; the others are
  unaffected.
- Pictures are not in components. A component names a picture by its key, and the shell
  serves it from a bucket (`mise run media`: a floci S3 in Docker), in three widths.

**Store mode.** A panel may be for a place. The store experience team's `store-guide` is
installed in the store's scope and registers panels with the shop's shell, which the store
imports. Each time the shop's screen is drawn for a phone that has said where it is, the
guide is asked, and answers only for a phone inside the store: the shop then says "In store",
shows where a product is on the shelves and how many are there, and draws the way to it on a
map of the floor. Outside the store, or with the component removed, none of that is there.

Three apps draw the same screens: a web app (`examples/omnichannel/web`, React), an iOS app
(`examples/omnichannel/ios`, SwiftUI, `mise run ios`) and an Android app (`examples/omnichannel/android`,
Jetpack Compose, `mise run android`). None has a screen or an address in it. Each is a
UI library with an SDK that draws nothing under it, and Hartwell's own price and floor plan. The web app
is files that are released next to the components and named in the composition (`web:
hartwell-web@1.0.0`); appd hands them out at every address of the shell. With `"offline": true` in its
`web.json` it goes on with no connection, as the other two do: the browser runs the components that
may be on any device itself (ADR 83).

`mise run media`, `mise run serve`, then `mise run shop`, which composes
`examples/omnichannel/compositions/retail.yaml` and prints the addresses: the shop at
`/hartwell/ecommerce/shop`, the handheld at `/hartwell/store-001/handheld`, the register at
`/hartwell/store-001/register`. What a client is sent is at the same addresses, asked for as
data (`curl /hartwell/ecommerce/shop/product/mug`: a whole screen; `?panel=<id>`: one panel).

## Offline and the edge

Every component runs at the origin. One whose team says so (`"embed": true` in its manifest) is **embedded** as well: it is
copied to devices, and goes on answering there when the origin cannot be reached.
[Working without a connection](src/content/docs/guides/offline.md) goes through it: what has to be allowed, what becomes
of what was done meanwhile, and what a device cannot know.

Where a component may be copied to, and who may use it, can depend on a condition:

```json
{ "name": "admin", "when": ["is-admin"], "embed": { "when": ["company-device"] } }
```

- `embed`: may it be copied to a device? `true`: any device. With `when`: only where that holds.
  Left out: it runs at the origin only.
- `when`: what must hold each time it is used, online or offline. Left out: nothing.

`is-admin` and `company-device` are names the application made up. **Another component answers
each one, yes or no**, by providing it:

```json
{ "name": "accounts", "provides": { "is-admin": { "version": "1.0.0", "entrypoint": "IsAdmin" } } }
```

```rust
("IsAdmin", "holds") => holds(r.condition().subject.is_some_and(|who| admins().contains(&who))),
```

It is handed the session, the subject and the device that ask, and may ask other components.
appd asks before `admin` runs, so `admin` checks nothing itself. Nobody answers, or the answer
fails: that is a no. With no connection the device asks, the same way; when it is back, the
origin asks again before anything done there counts. `framework/defaults/registered-device` answers the
commonest one, whether the operator registered the device.

An application's file says nothing to have a component embedded. It may hold one back, or add a
condition, and cannot take away one the team set:

```yaml
accounts: { artifact: accounts@1.0.0, embed: false }                       # stays at the origin
cart:     { artifact: cart@1.0.0, embed: { when: [company-device] } }      # on the company's devices only
```

appd has no word for a person, a role, a kind of device or a place: those are the application's
(ADR 75). What appd takes care of, and what it does not:
[Security](src/content/docs/explanations/security.md).

What is embedded runs on the **edge host** (`framework/edge/`), as a *node* of the application.
Staff can sign in on the store's devices while they
are cut off (the store's accounts component is embedded there), and the session begun there is
the same session at the origin afterwards, if the origin's own check of the badge and PIN
passes then. If it does not, nothing that person did persists: it is all held as claims.

A secret never leaves the origin: configuration names it (`{ $secret: payments/provider-key }`),
the origin keeps the value (`appd secret`), and a component whose configuration names one
is on no device. A key that is written out is refused (ADR 156). Of the systems outside a device is told the address of what it
may ask by itself, and of every other the name. A server in a building may have addresses and keys of its own, in a file there, and be given the
components that ask with them (ADR 157).

What runs is signed. A team signs its artifacts, the operator signs which teams an
application trusts, and the origin signs what it sends a node. A node given the operator's
key checks all of it for itself.

```sh
appd keygen .keys/operator.json; appd keygen .keys/cart-team.json
appd publish examples/omnichannel/components/cart --key .keys/cart-team.json
appd trust hartwell --key .keys/operator.json --team cart=.keys/cart-team.json   # from now on: only what they signed

mise run edge                                                                 # the edge host, on :8790
curl -X PUT :8790/_edge/nodes/phone -d '{"origin":"http://127.0.0.1:8787","app":"hartwell","says":"Hartwell for iOS 2.3"}'
curl -X POST :8790/_edge/nodes/phone/link -d '{"up":false}'                    # cut it off
curl -H 'authorization: Bearer key-ada-5d0c81f3' :8790/@phone/hartwell/ecommerce/carts/acct_7f3a9c2e41b8d605
curl -X POST :8790/_edge/nodes/phone/link -d '{"up":true}'                     # back: what was done is sent
curl :8790/_edge/nodes/phone/outbox                                           # and what became of each

curl -X PUT :8790/_edge/nodes/box -d '{"origin":"http://127.0.0.1:8787","app":"hartwell","scopes":["store-001","ecommerce"]}'
appd enrol hartwell box --node http://127.0.0.1:8790 --scopes store-001,ecommerce
```

What all of that comes to is asked in one place (ADR 73):

```sh
appd embeds hartwell               # where each component is embedded, and the nodes that are known
appd embeds hartwell components    # what must hold for each, and why some are embedded nowhere
appd embeds hartwell own           # every component on a person's own node: runs there or not, and why not
appd embeds hartwell box           # the same for one enrolled node, for the scopes it was enrolled for
```

```
embedded on any node: 16
  ecommerce   cart, cart-ui, catalog, catalog-ui, company-device, deals-ui, drawing, inventory, ...
  store-001   returns-shop, store-guide, store-inventory
embedded where "company-device" holds: 19
  ...
enrolled nodes   the operator enrolled them; each holds, of the scopes it was enrolled for, what the conditions ...
  box   store-001, ecommerce   appd-edge 0.1.0   asked 4 s ago   has composition 12
  box: enrolled for ecommerce, store-001
    runs      36 of 46 components: ecommerce 15 of 24, store-001 21 of 22
    cut off   answers 46 of 68 addresses by itself, keeps 1 to send later, refuses 21
              what runs there goes without 6 things
people's own nodes   nobody enrols them: a person's own, with the application's app on it; ...
  Hartwell for iOS 2.3   1,204 nodes asked in the last thirty days, 310 in the last hour ...
```

A component does not run on a node for one of a few reasons, and the view says which: its team
does not say it may be embedded; a condition does not hold there; the composition holds it
back; its configuration names a secret; or the node does not hold its scope
(`appd enrol --scopes`). "Goes without" is what will be refused as offline to something that
does run there: a capability whose provider is not there, a kind of record no copy of which is
given to such a node. `appd apply` warns of the same when a composition is applied, before
any device is cut off.

The iOS and Android apps carry the same edge host as a library and start a node for whichever
application they open: they show "Offline" and how many changes are waiting, and go on. That node
answers the app it is in, and no other app on the phone (ADR 93). The
shop's web page does the same when it is opened through a node (`/@phone/hartwell/ecommerce/shop`).

An app whose work is all done on the device can have a node that is alone: it fetches the application's components when it is opened
for the first time, and newer ones from time to time, and asks the origin nothing else. That is a trial (ADR 144), and
`examples/calculator` rests on it.

### A register that goes on selling

A sale needs the next order number, and that comes from one counter. A component names the
numbers it hands out and asks its host for the next (`sequence("orders")`); the origin keeps
the counter and leases each enrolled store's machine a block ahead of time:

```json
{ "name": "orders", "sequences": { "orders": { "lease": 4000 } } }
```

A sale rung up while the store is cut off gets a number from the block and is the same order,
under the same number, when the origin runs it again. A number nobody leased a machine is
refused. Cash is taken at the POS (the payment ledger, at the origin with the provider's key,
gets its entry when the sale is run again). A card is taken too, up to an amount the store agreed to risk: the
payment is stored, and charged when the sale is run again.

### A node that is asked before the origin

People in one building can reach each other when the way out is gone. Tell their devices which node
to ask first, and that one decides for all of them, so no two are given the same job:

```sh
curl -X PUT :8790/_edge/nodes/handheld-7 -d '{"origin":"http://127.0.0.1:8787","app":"hartwell","scopes":["store-001","ecommerce"],"first":["http://127.0.0.1:8790/_mesh/box"]}'
```

While the box reaches the origin it only passes on what it is asked. If it is gone, the next one in
the list is asked, then the origin, and where nobody answers the device decides by itself, from what
the box last knew. Only then does an app on it say that it is offline. Both have to be enrolled for the same scope, and what goes between them is sealed.
Other nodes are answered at an address of their own, and nobody else is (ADR 79).

What a whole building depends on is an **edge server**: the same node, in workerd, as the cloud runs
(ADR 87), with an S3-compatible store beside it that has all it confirms. One keeps that through a restart. Three, whose
stores are one, are one node that outlives any one of them, also while the way out is gone: a device is told all three
addresses, and where one is lost another goes on within twenty seconds (within two or three where only its program died). `docs/deploying.md` says how they
are run and what was tried; `node acceptance/cloud/edge-servers.mjs try kill` does it to three on this machine, and with `--servers 1` to one.

### Nodes that reach each other and not the origin

A node is under the origin: a tree. Tell it of other nodes it can reach (`peers`) and it is
part of a mesh as well; one application can have both. While cut off, a node turns to its
peers for two things.

Records a team declares to be **settled by merge**. The component is unchanged; its manifest
says how each key of the state comes together, and the host does the merging:

```json
{ "name": "inventory",
  "entities": { "inventory": { "copy": true, "merge": { "onHand": "counter", "reservations": "fields" } } } }
```

Two machines of one store, both cut off, sell and receive against the same shelf, and agree
as soon as they meet, in whatever order; the origin agrees when either reaches it. A merge
cannot refuse: both can sell the last one. That is the trade, and a kind is settled by merge
or by the origin's authority, never both.

And **carrying**: a node hands a peer the requests it is waiting to send, sealed for the
origin. The peer can neither read nor change them. If it can reach the origin it passes them
on, and brings back what became of each. A phone with no reception in a store whose machine
has a link gets through.

```sh
curl -X PUT :8790/_edge/nodes/back -d '{"origin":"http://127.0.0.1:8787","app":"hartwell","scopes":["store-001","ecommerce"],"peers":["http://127.0.0.1:8790/_mesh/box"]}'
appd enrol hartwell back --node http://127.0.0.1:8790 --scopes store-001,ecommerce
curl -X POST :8790/_edge/nodes/back/link -d '{"up":false}'   # cut off from the origin, not from "box"
curl -X POST :8790/_edge/nodes/back/mesh                      # turn to its peers now (it also does every 2 s while cut off)
curl :8790/_edge/nodes/box/carried                            # what "box" carries for others: who for and how much, not what
```

### Someone who is there, and no connection at all

A shopper and a member of staff stand in the store. Neither phone reaches the origin, the
store's machine, or the other phone. The shopper wants to bring something back, and can:

1. Her order on her phone has a "Return" button. It shows a code: the origin's word on who is
   signed in on that phone, the origin's copy of her order, and her phone's signature on this
   one return.
2. The handheld's camera reads it, checks every part of it against the origin's public key, and
   shows who is there and what for. Staff take the item back. The refund is *owed*.
3. The handheld shows a code in return: a signed receipt, which her phone checks and keeps.
4. When either phone is back, the origin checks it all again, and makes the refund once.

A component asks for this with one word on a route, and the host enforces it:

```json
{ "method": "POST", "path": "/returns", "entrypoint": "Return", "presented": "offline" }
```

A code is good for one request, to the letter, once, for ten minutes, or for as long as the component says, an hour at most
(ADR 140); a copy of it can do nothing but what its owner was asking for. Tried from the command line, with two nodes:

```sh
node acceptance/scenes/cut-off.mjs meeting     # a store, an order, a phone and a handheld, both cut off
P=http://127.0.0.1:8790/@meeting-phone/meeting/ecommerce; H=http://127.0.0.1:8790/@meeting-hand/meeting/store-001
node acceptance/helper.mjs show $P $H --as key-ada-5d0c81f3 --to key-maya-70c3e9d2 --for store-001/returns --body orderId=HW-21490,sku=mug,quantity=1 --records ecommerce/order/HW-21490
appd withdraw meeting --subject acct_7f3a9c2e41b8d605      # a lost phone: what it shows is refused from now on
```

The decisions behind all of this begin with ADRs 20 to 37 ([all of them](adrs/README.md)); what it does
not do yet is in the [limitations](limitations.md).

## How it works, in one paragraph

Each application has one **supervisor** (a Durable Object) holding the engine state and calling
the engine (a wasm module in the same isolate) for every decision. The state is the desired
composition, one *fiber* per installed component, and every registration as a row owned by a
fiber's *episode* (one activation). Edits change the desired composition; the engine then takes
whatever lifecycle steps its rules allow (insert, begin, finish, leave, unload, remove),
components beside each other where none waits for another, until none is left. The steps are
persisted as they are taken, and all of them before anybody is told. When it settles, the
supervisor publishes a snapshot: who serves which route, who provides which capability to whom,
what is registered where. Requests are routed by the snapshot to a component's isolate, which has
nothing to reach anything with: each call hands it the one way out there is, its **context**. Every
call a component makes goes through the context, which resolves capability names through that
episode's committed view and refuses an episode that has left. Durable business state lives in
**entities** (Durable Objects with the component's code attached as a replaceable facet), so state
outlives the code that manages it. What a component stores anywhere else is stored nowhere: it is
ended there, and says so (ADR 97).
