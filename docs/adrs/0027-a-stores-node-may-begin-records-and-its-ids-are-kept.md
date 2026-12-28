# ADR 27: A store's node may begin records, and the origin makes them with the same ids

Status: accepted; `begin` takes conditions since ADR 75

**In the context of** a store that must create things while cut off: a session for someone
starting their shift, a receipt, a message to a customer,
**facing** a node that cannot tell a record that was never made from one it was not given, and
an origin that would make a different id when it runs the request again,
**we decided for** a manifest policy for kinds that may begin away from the origin (`begin:
store | device`), and, for a node the operator enrolled, sending with each request the clock
readings and ids its components were given, which the origin hands back in the same order when
it runs the request,
**and neglected** treating every missing record as empty, and making people sign in again after
every outage,
**to achieve** that a session begun at the store while cut off is the same session at the origin
afterwards, if the origin's own check of the badge and PIN passes,
**accepting** that an enrolled store's machine chooses ids and timestamps for what it begins,
**because** the alternative is a store whose staff cannot start work when the link is down.

## Detail

Only an enrolled node's inputs are used, and only for the scopes it is enrolled for. A device's
are ignored: its requests are run with the origin's own clock and ids, so a session begun on a
phone offline is not one the origin knows.

The recorded inputs are covered by the node's signature on the request. The node uses them
itself when it runs a waiting request again on a fresh copy, so the token a handheld already
holds stays valid across a catch-up.

The sign-in is itself a request sent later, so the origin checks the badge and PIN against its
own configuration at that time. Someone taken off the staff during the outage is refused there,
and everything they did while it lasted is held as claims (ADR 26).

This is for kinds whose ids are made where the record begins. A kind people look up by a known
id should be marked only if the node can make the id: an order may begin at a store since a
store's node is leased order numbers (ADR 32). What a request was given is kept by who was
given it (ADR 34).
