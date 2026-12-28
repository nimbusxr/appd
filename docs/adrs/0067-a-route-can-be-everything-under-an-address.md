# ADR 67: A route can be everything under an address

Status: accepted

**In the context of** a component that serves a tree of addresses it does not know in advance:
a frontend of its own, a shell whose screens other teams name, files,
**facing** that a route's path had a fixed length, so the shell listed `/shop`,
`/shop/:screen` and `/shop/:screen/:id` and could go no deeper,
**we decided for** a path whose last part is `*`: the address before it and everything under
it. What is under it is the parameter `*`. It is one claim, as any route is, and a request
goes to the route that fixes most of its address, an exact one before one that ends in `*`
**and neglected** patterns in the middle of a path, and leaving depth to each component's own
list of routes,
**to achieve** a team that serves any frontend it likes from plain routes, and addresses as
deep as an application needs,
**accepting** that a component that claims everything under an address answers for addresses
nobody meant,
**because** a prefix is the one pattern every router agrees on, and it adds nothing to how
claims conflict.

## Detail

Rules: `route_key`, `wild` (`framework/engine/src/calculus.rs`), `specificity` (`framework/engine/src/views.rs`),
`params` and `told` (`framework/core/src/data.rs`), and the manifest check in `validate`. Scenarios:
`acceptance/features/appd/wiring/`, `acceptance/features/appd/addresses/`.

- *More specific routes still win.* Beside `/board/*`, another component can hold
  `/board/about`, and is asked for it.
- *A `*` anywhere else is a bad manifest*, as is one that is only part of a name.
- *What is under it is told part by part too* (`under`, a list), since 2026-12-26. A name may have a "/" in it. In one text it looks like two parts then, and a shell that took the text apart
  again had no screen for it. The core takes an address apart once, and that is what a component gets. The parameter `*` is the same in one piece, for whoever has no use for the parts.
