# ADR 72: Screens are a contract a shell keeps

Status: accepted; that the shell draws its page is changed by ADR 84

**In the context of** an application whose screens are made of many teams' parts and drawn by
a web page and by native apps,
**facing** that what a screen is lived in the example: the shell was Hartwell's, built three
times; a screen existed because some panel named it, so nobody owned one and a typo made a
new one; its address was `/:screen/:id` and no deeper; and the host and the iOS app knew the
shells by name (`shop` is for shoppers, anything else for staff),
**we decided for** writing down what a shell is, and shipping one that keeps to it
(`framework/defaults/shell`), which an application may install, change or replace:

1. A shell provides a capability that says `"implements": { "screens": { "at": "/…" } }`,
   with the operations `screen`, `panel` and `nav`.
2. **A screen has one owner.** It is an entry of `screen`, which is exclusive (ADR 65): its
   owner's manifest claims it, and a second claimant is refused before anything runs. The
   shell owns none.
3. **A screen's owner says where it is, and that names it.** `product/:sku` is the screen
   `product`; `order/:id/return/:line` is the screen `order/return`: the address without its
   parameters. The name is what is claimed, so two components cannot hold addresses that
   differ only in where their parameters are or what they are called. Parameters at the end
   may be left off. Where an address fits two screens (`order/:id/:tab` and
   `order/:id/return`), the one that fixes most of it is asked.
4. **A panel is on a screen and a way in goes to one, by name** (`refers`, ADR 66). While
   nobody has declared that screen they wait, and the wiring says so.
5. **A link names a screen, and the shell makes its address** (`appd::screens::to`). Whoever links
   to a screen does not know where its owner put it. What leads to a screen nobody has
   declared is left out of what a client is sent: a link whole, a card or a banner without
   its way there. An address under the shell is still accepted where a name is, and is
   checked the same way.
6. **One address** (ADR 71): asked for as a page it is the shell's page, asked for as data it
   is what the screen is made of right now: the shell, the screen and its parameters, who is
   asking, the ways in, and each panel as a description (blocks). An address no screen is at
   is answered 404, as a screen that says so.
7. The shell says what a client needs to know about it instead of the client knowing its
   name: which screen is at its own address (`home`), and whether everyone signs in first
   and on which screen (`signIn`).

**and neglected** screens the shell or appd defines, a screen with a name chosen apart from
its address (two owners could then declare one address under two names, and only arrival
order would settle it), and a registry of screens beside the components,
**to achieve** teams that add screens with nobody's permission and cannot take each other's,
clients that draw any application's screens knowing none of them, and a second shell (a
kiosk, another brand, a different design) that every existing component works with,
**accepting** that a screen cannot be renamed without moving it, and that the shell is one
more thing appd ships and has to keep general,
**because** the engine already decides who owns an address and what waits for what, the same
way for everyone and in any order: screens need no rule of their own, only these two used.

## Detail

The shell: `framework/defaults/shell`. Declaring: `appd::screens::Face::screen`, and `claims` in the manifest.
Scenarios, against a help desk and not a shop: `acceptance/features/appd/screens/`.

- *This replaces* the three builds of ADR 17's shell and its `/ui/<shell>` address. ADR 17's
  descriptions (blocks) stand.
- *One shell, several names* (ADR 70): Hartwell installs it as `shop`, `handheld` and
  `register`.
- *A panel on every screen* (`"*"`) refers to none and waits for none.
- *Hartwell's components still link by address* ("product/tee"). They work as before and are
  left out when their screen is not there; they would break if a screen's owner moved it.
- *What a screen is of may be called anything* (since 2026-12-26). The shell writes the name into the address as addresses are written, so that it stays one part of it: `50% off/café?` is
  `50%25%20off%2Fcaf%C3%A9%3F`. So what a client is sent is an address already, and goes into a request or a link as it is. Until then the web took it for that and the phones did not: with a "%" in a name only the phones
  found the screen, with a "/" nobody did. Names with a space or an accent are
  written as addresses too, `caf%C3%A9` for `café`: a text that is half an address is read in two ways, one of them by the iPhone's own `URL`. Links and places that were stored or sent before, with the name as it is, still find their
  screen. An address that a component writes itself, the `path` of a button or of a system outside, it writes with `address("/loans/:id", …)` of its SDK, which does the same to a name and refuses the three that no address can hold (nothing, `.` and `..`). What is left open in one (`{id}`) is written the same way by whoever fills it in.
- *A button's `go` takes a screen's name too*, like a link.
- *Not in the contract yet:* the names of slots, which blocks exist, and tools
  (`/tools/<shell>`, ADR 61), which the host still finds by the shell's name. That a link
  opening the iOS app lands on the screen at that address has not been tried.
- *A visitor gets a session* from the component that provides `identity`, where an application
  installs one. Where it installs none, the shell does without (ADR 113).
