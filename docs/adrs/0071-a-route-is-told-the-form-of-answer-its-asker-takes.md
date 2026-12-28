# ADR 71: A route is told the form of answer its asker takes

Status: accepted

**In the context of** an address a person opens in a browser and a program reads,
**facing** that a route was told the method, the path, the query and the body and nothing
else, so a screen had two addresses: `/shop/product/tee` for the page, and
`/ui/shop?screen=product&id=tee` for what the page is made of, which every client had to know
how to build,
**we decided for** passing a request's `accept` header on to the route that serves it, at the
origin and on a store's machine or a device alike, and one question in the SDK:
`Http::wants_page()`, true when a browser asks for a page
**and neglected** a second address by convention, a suffix (`.json`), and handing components
every header,
**to achieve** one address for one thing: a link, a bookmark, what a native app asks and what
a test asks are the same,
**accepting** that an answer now depends on a header, so whoever caches answers has to keep
that header with the address,
**because** this is what the header is for, and every client already sends it.

## Detail

`Asked.accept` (`framework/core/src/data.rs`). Still not passed on: any other header. Who asks is said
by the host, never by a header a component reads.

- *It is not part of who is asking.* A store's machine keeps the headers that say who someone
  is, to ask the origin for their records later. This one is carried beside them: kept among
  them, a request with no credentials looked like a session of its own, and the store's
  records were asked for as nobody (`framework/edge/src/node.rs`, `here`).
- *A change a store's machine sends later* is sent without it: nobody is waiting for a page.
