# Omnichannel commerce

The reference application. Simplified business logic, and a stand-in for the payment provider and the carrier: it is
here to exercise the framework, not to be a commerce platform.

Run it: `mise run provider` (the payment provider and the carrier, a program of its own: `provider.mjs`) and
`mise run serve`, then `mise run demo` (the story on the command line, each step
checked) or `mise run media` and `mise run shop` (Hartwell, the retail store, to open in a
browser or in the iOS app).

Hartwell's customers sign in at a provider of their own, on its page: Dex, a small one, which `mise run shop` starts in a
container (`sign-in.yaml` says who is known there, and with which password). The shop has no password of any customer's.
`docker compose -f examples/omnichannel/compose.yaml down -v` takes it away again, with the photos' bucket.

## Compositions

- `compositions/ecommerce.yaml`: the online store, nine components in one scope.
- `compositions/omnichannel.yaml`: the same, plus a `standard-store` template and two stores
  that extend it. Store 001 adds pickup; store 002 runs point of sale 2.0.0.
- `compositions/online-store.json` and `omnichannel.json` are these two in the management API's
  form, `online-and-one-store.json` is the online store and one store. The acceptance tests
  send them.
- `compositions/retail.yaml`: **Hartwell**, a retailer with a shop online and a store on
  Mission Street. The whole application, 46 installed components in two scopes, grouped by
  the team that owns each. `shop.mjs` composes it on a running host, stocks the shelves and
  opens the POS.

A store does not get a copy of the application. It runs seven components of its own and
imports eight capabilities from the online scope by name, so both channels use the same
catalog, prices, orders, payments ledger and stock counts.

## Components

| Component | Provides | Requires | Extension contract |
|---|---|---|---|
| catalog | `catalog` | | |
| pricing | `pricing` | catalog | `adjustment` (offer phase, validated by a hook) |
| promotion | | pricing | registers one adjustment from its configuration; in no composition, `demo.mjs` installs it |
| campaign | | | installs one `promotion` per configured entry as its child; they come and go with it; in no composition either |
| inventory | `inventory`, `inventory.reservations`; entity `inventory/{location}/{sku}` | | |
| cart (1.0.0, 2.0.0) | `cart`; entity `cart/{id}` | catalog, pricing | |
| orders | `orders`; entities `order/{id}`, `customer-orders/{subject}`; the sequence `orders` | | `workflow` (validated by a hook). Gives an order its number (`HW-21490`), from the host's counter, of which a store's machine is leased blocks |
| payments (1.0.0, 2.0.0) | `payments`; entity `payment/{id}` | | |
| notifications | `notifications`; entity `outbox/{recipient}` | | |
| online-checkout | `checkout` | cart, orders, payments | `fulfillment-method` (offer phase, hook) |
| shipping | | checkout, orders, inventory.reservations | registers a fulfillment method and a workflow |
| store-inventory | `store.inventory` | inventory | |
| store-fulfillment | `store.fulfillment`; entities `fulfillment/{orderId}`, `fulfillment-board/open` | | `listener` |
| pos (1.0.0, 2.0.0) | `pos`; entity `register/{id}` | pricing, orders, store.inventory | `tender`, `after-sale` |
| cash-payments | | pos, payments | registers the tender `cash` |
| payment-terminals | | pos, payments | registers the tender `card` |
| receipts | `receipts`; entities `receipt/{orderId}`, `register-receipt/{register}` | pos | registers an `after-sale` follower |
| returns | `returns` | orders, payments, store.inventory | takes an item back; cut off from the origin only for a customer who shows who they are, and then the refund is owed (`offlineLimit`) |
| **store-pickup** | | checkout, orders, inventory.reservations, store.fulfillment, notifications | registers a fulfillment method, a workflow and a listener; drains |
| wishlist (1.0.0, 1.1.0, 2.0.0) | entity `wishlist/{id}` | catalog | in no composition; 1.1.0 adds a share route marked as an offer and runs beside 1.0.0 on the same wishlists; 2.0.0 stores a schema 1.x cannot read, so it cannot |
| accounts | `identity`; entities `account/{id}`, `login/{whom the provider knows}`, `session/{token}`, `try/{state}`, `keys/provider` | | `on-sign-in`. Sessions, accounts, and visitors, for whom nothing is kept: their token says who they are; configured for shoppers in the shop, who sign in at a provider outside over OpenID Connect (`src/provider.rs`, ADR 154), and for staff (badge and PIN, a closed scope) in the store |
| look | `look.ui` | | how the shop looks: a component says what is on its panel, with the names of `look/` in it, and gets it back drawn, in building blocks. It only hands the panel to the `drawing` that registered here, and has to be there for that: what others depend on cannot run in two versions at once, and this way they depend on this one. So a tenth of the shoppers can have another drawing first, and where a drawing is missing or breaks, the teams' panels stay |
| drawing | | `look.ui` | registers a `drawing`: every price, button and line of the bag. Another look is a release of this component and of nothing else, and can be given to some shoppers first (`variants`), since nobody depends on it. Without it panels are drawn plainly |
| shop, handheld, register (appd's own shell, `framework/defaults/shell`, installed under three names) | `shop.ui`, `handheld.ui`, `register.ui` | identity | shells: screens as a capability, with `screen` (one owner each), `panel` and `nav`. Each serves `/<name>` and everything under it: a screen's address is its page for a browser and what it is made of for anything else (ADR 72). `handheld` and `register` are told `signIn`, so nobody sees another screen first |
| accounts-ui, staff-sign-in-handheld, staff-sign-in-register (one source) | | a shell, identity | the login team's face: the button that leads to where customers sign in, the badge sign-in on the store's devices, and in the account the assistants somebody let in, each with a button that ends it |
| catalog-ui, deals-ui, inventory-ui, cart-ui, checkout-ui, payments-ui, orders-ui | | `shop.ui` and its own team's capability | frontend components: each team's part of the shop's screens |
| store-pickup-ui | | `handheld.ui`, `shop.ui`, orders, store.fulfillment, catalog | the pickup team's face, on two screens: the orders to pick on the staff's handheld, and the pickup code on the customer's order |
| pos-ui | | `register.ui`, pos | the POS, on the register |
| returns-ui | | `register.ui`, `handheld.ui`, orders, returns | returns, on the register and the handheld, where a customer's code is read |
| returns-shop | | `shop.ui`, orders | "Return" on the customer's own order: the code to show in the store, and the receipt they are given |
| store-guide | `store.floor` | `shop.ui`, catalog, store.inventory | the store experience team's: the store's floor and beacons, and panels on the shop's screens that answer only for a device inside the store (aisle, shelf count, a map with the way) |
| receipts-ui | | `register.ui`, receipts | a sale's receipt as a code on the register, for the customer's phone to keep |
| stock-ui | | `handheld.ui`, `register.ui`, catalog, inventory | scan anything, and see how many this store has |
| assistance | `assistance`; entities `assistance/{id}`, `assistance-board/{store}` | `shop.ui`, catalog, identity | a shopper calls for help, and talks with the store's staff |
| assistance-desk | | `shop.ui`, `handheld.ui`, assistance, identity, store.floor | the store's side of it: the button on a product, for whoever is inside, and the open calls on the handhelds |
| assistant | entity `conversation/{subject}` | `shop.ui` | Ask Hartwell: the shop's own assistant, which has the tools the other components registered with the shell |
| loyalty (`extensions/`) | | pricing | built and installed while the application runs |

## Buy online, pick up in store

Checkout knows about *fulfillment methods* and nothing about pickup. Orders knows about
*workflows*. Store fulfillment knows about *tasks* and *listeners*. `store-pickup` registers
one entry with each. Install it in a store that has the other four things and
"Pick up at store-001" appears at checkout; remove store fulfillment from that store and it
disappears again, with nobody telling it to.

Paid pickup orders are held as obligations. Withdraw the feature while one is waiting and it
is no longer offered, but the store can still mark the order ready and hand it over; the
component leaves when the last one has been collected.

## What is kept, and for how long

Each kind of record says it in its component's manifest (`keep`), and counts from the record's last change.

| What | How long | Why |
|---|---|---|
| A bag | 90 days | Shopify does the same: abandoned checkouts "that are older than three months are automatically deleted" ([its help pages](https://help.shopify.com/en/manual/orders/abandoned-checkouts)). One with nothing in it goes a day later |
| A session | 30 days after signing in, however much it is used | NIST asks for an end, and says it "SHOULD be no more than 30 days" where one factor is enough ([SP 800-63B-4](https://pages.nist.gov/800-63-4/sp800-63b.html), AAL1). Whoever signs out ends it at once. Staff have the same end, on devices they share; a real store would sign them out after some quiet minutes |
| What somebody asked the assistant, and a call for help in a store | 30 days | Our own decision |
| What somebody was told about their orders | 90 days | Our own decision |
| Accounts, orders, payments, receipts, wishlists | For good | How long a shop has to keep these is the law's to say, where it trades. Nothing here deletes them |
| Stock | For good | It is counted by machines that may be cut off (settled by merge), and those records have no end |

## Whose is what

In `retail.yaml` every entry is under the team that owns it. A team owns a part of the
business, the durable objects that part keeps, and its part of each screen:

| Team | Components | On a screen |
|---|---|---|
| Design system | look, drawing, shop, handheld, register | how a price, a button, a line of the bag looks; the three shells, one artifact: layout, pictures |
| Login | accounts, accounts-ui, staff-sign-in-* | sign in, badge and PIN, whom you let in |
| Catalog | catalog, catalog-ui | departments, product lists, a product's page |
| Pricing / Deals | pricing, promotion, campaign, deals-ui | the sale banners, the announcement strip |
| Inventory | inventory, store-inventory, inventory-ui, stock-ui | "In stock", "3 left", a stock check on the staff's devices |
| Cart | cart, cart-ui | add to bag, the bag, its count |
| Checkout | online-checkout, checkout-ui | the checkout screen |
| Payments | payments, payments-ui | how to pay, the paid line on an order |
| Orders | orders, orders-ui | your orders, an order and where it is |
| Shipping | shipping | (one way to get an order; no panel of its own) |
| Pickup | store-fulfillment, store-pickup, store-pickup-ui | pickup orders on the handheld, the code on the customer's order |
| Register | pos, pos-ui, cash-payments, payment-terminals | the POS |
| Receipts | receipts, receipts-ui | a sale's receipt as a code, on the register |
| Returns | returns, returns-ui, returns-shop | returns, on the register and the handheld; the code to show, on the customer's order |
| Service | assistance | a call for help, and what was said |
| AI | assistant | Ask Hartwell |
| Store experience | store-guide, assistance-desk | store mode on a shopper's phone; the open calls on the handheld |

"Show what this is made of", at the foot of every screen, draws this on the running
application: each panel with its team and its component.

## Photos

Components hold no pictures, only keys (`products/mug`). `mise run media` makes each
original in `media/originals` in three widths (`media.mjs`) and puts them in an S3 bucket on this
machine, a floci container (`compose.yaml`); the shells serve from it. Where each picture
came from, and its license, is in `media/credits.json`. Without the bucket the shop works
and shows each picture's main color instead.
