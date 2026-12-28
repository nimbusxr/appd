# ADR 35: Who someone is can be shown by a code, for one request they agree to

Status: accepted

**In the context of** a shopper and a member of staff standing in a store whose devices can
reach neither the origin, nor the store's machine, nor each other,
**facing** that the handheld knows nothing of the shopper, and that anything it is shown could
have been copied, altered or made up,
**we decided for** one code on the shopper's screen that the handheld's camera reads, made of
three things each signed: the origin's word that this account is signed in on this device (a
*pass*), the origin's copies of that person's own records, and the device's own signature on
one exact request (a *consent*), good once and for ten minutes,
**and neglected** handing over the session (whoever reads it becomes the person), a pass alone
(a photograph of it is as good as the phone), and a radio link between the two devices (more to
build, to permit and to attack, and it proves nothing more),
**to achieve** that something can be done for the person there and then with nobody to ask, and
that a copied code can at most do what its owner was asking for,
**accepting** that a withdrawal made after the handheld was last in reach is found out only
when the request arrives at the origin, and that the code shows its reader the order,
**because** the only thing the two devices share is the origin's public key, and this needs
nothing else.

## Detail

`framework/core/src/present.rs` makes and checks all of it; `framework/edge/src/present.rs` is what the two devices
do with it. One code holds it, compressed, in the characters a QR code holds best: about 1,600
characters for an order of one line.

Checked on the handheld, with no one to ask: the pass is the origin's and for this application;
the consent is signed by the key the pass names; it covers this pass, exactly these records, and
this scope, method, path and whole body; it has not run out and was not used here before; the
records were given to this person on this device; the origin has not said the pass was withdrawn,
as far as this machine was told; the account is one this component has to do with (ADR 37). Only
a machine the operator enrolled for the store is shown anyone, and only with staff signed in.

Checked again by the origin when the request arrives, with the two things only it knows for
certain: whether the pass was withdrawn since, and whether the consent was used anywhere else.
What fails then is a claim (ADR 26).

A pass is given only to the device that signed the request for it, and only in a scope with an
identity component. Elsewhere a subject is whatever the request claims, and the origin must not
sign a claim. Records of a person's own are signed for that person on that device, and sent to
nobody else's device (`copy: owner`: whose a record is, is read from the record).

The way back is the same: the handheld gives a *slip*, its signed word on what it did, with the
origin's word that the operator enrolled it. The shopper's phone checks both and keeps it.

The phone can also carry the handheld's request to the origin, sealed (ADR 33), if it gets a
connection first.
