# ADR 33: Any node may carry another's requests to the origin, sealed, and is trusted with nothing

Status: accepted

**In the context of** a phone with no reception in a store whose machine can reach the origin,
or two store machines of which one still has a link,
**facing** requests that wait on a node that cannot send them, beside a node that could,
**we decided for** letting a node hand its waiting requests to any node it can reach, each
sealed for the origin's key, to be passed on by whoever can; the origin opens them, runs each
exactly as if its node had sent it, and seals what became of it for that node, signed,
**and neglected** a carrier that reads and forwards requests (it would hold people's sessions),
and limiting carrying to enrolled nodes (the phone is the case that matters, and is not enrolled),
**to achieve** that being cut off from the origin stops nothing that some reachable node can
get through,
**accepting** that a carrier can drop what it carries or hold it back (the request then waits,
as it would have), that it learns who it carried for and how much, and that anyone can fill up
what a carrier has room for, so that it carries for nobody else until it has reached the origin,
**because** each request was already signed by the node that took it and applied once by id
(ADR 24): carrying needed secrecy from the carrier, and nothing else.

## Detail

Sealing is to a host's own signing key (`framework/core/src/seal.rs`): an X25519 exchange between a key
made for the one message and the recipient's Ed25519 key in its Montgomery form, HKDF-SHA-256,
ChaCha20-Poly1305. The same code seals at a node and opens at the origin.

What is sealed is the whole request as the node would have sent it: method, path, body, the
session it was made under, the node's signature, what it was given where it ran. The carrier
sees a tag (a hash of the request's random id, so the same request handed over twice is kept
once), the sender's key, and a length.

`POST /{app}/_edge/relay` takes sealed requests from anyone. One that does not open, or is not a
request of that application made at a node, is dropped, and keeps none of the others back that came
with it. What became of each is signed by the
origin and then sealed for the node that signed the request: anyone can seal for a public key,
so the node believes an outcome only with the origin's signature on it.

A carrier keeps at most 200 requests for any one sender, of at most 256 KB each, and hands the
outcomes back the next time that sender turns to it. In all it keeps at most 1,000 and 32 MB, because
anybody can be as many senders as they like: beyond that it takes none, and lets go first of outcomes
nobody came for. It hands the origin at most 2 MB at once, so that some gets there also over a slow line. If an outcome is lost on the way the
request is still waiting at its node, is handed over again, and the origin answers what it
answered before.

Nodes talk to each other over plain HTTP in the prototype. What one says to another is signed
and timestamped; it is not encrypted in transit, so copies of merge-settled records between
store machines can be read on the store's network.
