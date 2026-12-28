# ADR 36: Away from the origin a route may need the person there, and a refund is owed, not made

Status: accepted

**In the context of** a return taken at a store that is cut off,
**facing** that only the origin can refund a payment, that nobody in the store can know whether
the same item was taken back at another counter, and that a signed-in handheld could otherwise
take back anything for anyone,
**we decided for** a word in the manifest of the route (`presented: "offline"`): away from the
origin the host runs it only for someone who showed who they are and agreed to exactly this;
and for recording the refund as owed, up to a limit the store sets,
**and neglected** refusing every return until the link is back, letting staff alone decide, and
giving the money back on the spot,
**to achieve** that the shopper leaves without the item and with a signed receipt, and the money
moves once, where it can be checked,
**accepting** that an item taken back twice is refunded once and leaves the other for a person
to settle, and that some returns have to wait because they are over the limit,
**because** what cannot be undone (money) should happen where it can be checked, and what can be
put right (an item on a shelf) need not wait for it.

## Detail

The host enforces `presented`; the component cannot forget to. The component checks what only
it can: that the order is this person's, that the line has that many left, and the limit
(`offlineLimit`, 20000 cents if not given).

With the origin in reach the route works as it did, with or without someone showing who they
are: staff can look the order up, and the refund is made at once.
