# ADR 17: A screen is a capability, and a panel is a registration

Status: accepted; the fixed vocabulary, and who draws it, are changed by ADR 84, and the one object for who is watching by ADR 99

**In the context of** a screen made of parts that belong to different teams, drawn in a browser
and in a native app,
**facing** the wasm-only rule, and parts that need ownership and reversal like everything else,
**we decided for** a screen that is a capability a shell provides, and a panel that is a
registration: a frontend component registers it and answers with a description from a small
vocabulary, which the shell's client draws
**and neglected** components shipping markup or script, a concept of screens in the engine, and
a business component that requires a screen itself,
**to achieve** panels that get ownership, reversal, phases, scopes, variants and audiences for
nothing, and one description a native app can draw too,
**accepting** that a panel can only look like what the vocabulary can describe, and that a
team's feature is two components, the business one and its face,
**because** it is the extension mechanism checkout and pricing already use, so nothing was added
to the engine.

## Detail

A shell provides a screen (`shop.ui`, `handheld.ui`, `register.ui`) with operations such as
`panel` and `nav`; a frontend component registers a panel and is asked to render it for the
person at the screen. Nothing was added to the engine for this: it is the extension mechanism
checkout and pricing already use, so panels get ownership, reversal, phases, scopes, variants
and audiences for nothing.

- *A panel is described, not shipped.* A component answers with a description from a small
  vocabulary (`appd::ui`) and the shell's client draws it. Markup or script from a component
  would be author-supplied code on the shopper's device, which is what the wasm-only rule exists
  to keep out of the server; and a description can be drawn by a native app. The one script
  there is, the shop's page, is the shell's, runs in the browser, and knows no component.
- *The frontend is a component of its own.* A requirement is hard: a component that required a
  screen could not run without one. So the business component stays as it was and its face is a
  second component of the same team, which waits for the shell.
- *A registration names its team.* A panel and a way in the navigation say whose they are, and
  every screen can show it ("Show what this is made of"). Ownership of a part of a screen is
  then a fact of the running application, not of an organisation chart.
- *The shell owns the look, and only the look.* It lays out slots, draws each kind of block, and
  serves pictures from a bucket by key. It holds no product, no price and no order: the
  example's three shells are one source, built three times.
- *A button carries what it will send.* The route, the body and what to do afterwards (say
  something, go to a screen, keep the session it was given) are in the description. The client
  sends it as the person at the screen and draws what comes back.
- *The client is told, it does not ask again and again.* One WebSocket for each open client
  (`_watch`, a Durable Object for each application, eight of them since ADR 99). The host notes which stored things each
  read of a screen touched, anywhere along the calls it caused; a write to one of them tells the
  clients showing it which of their views are stale, and a change of composition tells everyone.
  A panel the client already has is answered as `same`. For this to be right, a write had to
  mean a change: a component that stores again what was already stored has written nothing.
- *A panel may be for a place.* A component in a store's scope registers with the shop's shell,
  which the store imports, and is asked each time with where the device says it is. It shows
  nothing unless that is inside the store. So "store mode" is no mode: it is what the
  composition is, at that place ([ADR 19](0019-place-is-part-of-the-request.md)).
