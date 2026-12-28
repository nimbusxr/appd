# ADR 130: What only looks may have a body, and is then a QUERY

Status: accepted

**In the context of** a form that tells somebody while they type whether what they typed will do,
**facing** that what only looks was a GET, whose question is in its address: too long for that where somebody pastes a schema, and nobody's business where it is a password, since addresses are written down in logs and in a browser's history; and that a POST is a change, which
waits its turn, has a key, and after which every screen is asked for again,
**we decided for** the HTTP method `QUERY` ([RFC 10008](https://www.rfc-editor.org/rfc/rfc10008), June 2026), which only looks, as GET does, and has a body,
**and neglected** a word of our own at a POST (`"looks": true`), longer addresses, and to leave it to each component,
**to achieve** that whatever stands between a person and a component knows by the method alone that nothing changes: it may ask again, and has nothing to keep,
**accepting** that something in front of appd which knows the old methods only turns it away,
**because** the standard says exactly what is wanted here, and workerd, browsers and the libraries of the phones already send it.

## Detail

```json
{ "method": "QUERY", "path": "/would", "entrypoint": "Would" }
```
```rust
action("Will it do?", "QUERY", "/would", json!({ "text": chosen("text") }))
```

The route's code reads `http.body`, as for a POST. For whoever presses the button it is as with a GET (ADR 117): the answer is in the outcome, nobody waits for it, it waits for nobody, no screen is asked for again, and it is given up when the person leaves.

- **One place says which methods only look**: `framework/core/src/method.rs`. Both hosts ask it, and so do an edge server and the worker in a browser. The SDKs for apps have no core to ask, and one function each that says the same.
- **It goes by the body wherever it went by the address.** What is remembered for those who only look (ADR 106) is remembered by all that a component is asked, and so is what it said.
- **A node does not note it.** Of a GET a node keeps the address, to read it again when it catches up, so that what it needs is there when the connection goes. It would have to keep the body of a QUERY, and what is not to be written down on its way is not to be on a
  device's disk either. So what only a QUERY reads is not fetched ahead. With no connection it is answered from what the device has, or it says that it needs one; it is never kept to be sent later.
- **It says what its body is.** The standard has a host refuse one that does not, or whose body is something else, and not guess: `400`. JSON is what it says is JSON (`application/json`, `...+json`); anything else reaches the component as text, also where it looks like
  JSON. The SDKs send JSON. The component reads which it was, as of anything it is sent (`content_type`, ADR 124).
- **It carries as much as a change does** (4 MB, ADR 92). A key that comes with it is not looked at.
- **What is counted, measured and logged** is the address, as before. The body is in none of it. It is in the memory of the instance for up to five minutes, with what was said to it (ADR 106).
- **What was typed stays.** A page empties an input once what it was typed for is done. An action says whether it only looks (`looks`), and such a one uses nothing up: whoever tries a text sends it afterwards.
- **A tool of a shell's** (ADR 61) may be a QUERY. Its input is then the body, and an application's own assistant may use it by itself, as it may one that is a GET.

### Somebody in between

- **A browser asks first** whether a page of one address may send a QUERY to another (CORS), as it does for PUT. appd lets no page of another address in (ADR 93, 94), so nothing is different: a web app is served from the address it asks. An app on a phone is not a browser, and is not asked.
- **Load balancers.** HAProxy passes it on. What was not answered at all may be sent to another instance, as with a GET: say so where you name the methods (`acceptance/cloud/balancer.cfg`). A firewall or a CDN with a list of methods needs `QUERY` in it.
- **Libraries.** OkHttp and `URLSession` send any method. The device's own program has to tell its library that it means it (`allow_non_standard_methods` in `framework/edge/src/wire.rs`). Java's `HttpURLConnection` refuses it; appd does not use that.
- **A system outside** may want a POST or a PUT for a question. The component says at that request that it only looks, and is believed (`outside_http_look`, ADR 126).

### What was neglected

- **A word of our own at a POST.** A POST that only looks looks like any other to whatever is between a person and appd, and in every log.
- **Longer addresses.** appd refuses one of 120 KB, and many balancers one of 8 or 16.

**How we know.** `acceptance/features/appd/looking` at the origin and on a device that is cut off, `presses.feature` with a button in a browser with and without a connection, `limits/requests.feature` with 5 MB. Each SDK for apps has a test of it.
