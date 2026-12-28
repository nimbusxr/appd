# ADR 63: Two people find each other by their devices' word, only while one is on the way

Status: accepted

**In the context of** a shopper who called for assistance and the member of staff on the way,
who should each see where the other is on the store's floor, and the way between them,
**facing** that where a person is says a lot about them, that a store's floor is the store
guide's to draw, and that the call is the service team's,
**we decided for** a `follow` block: while a screen that has one is shown, the device posts
where it is to the panel's address when it moves, and the screen says so in plain words. The
call keeps the two positions, each said by its own person only (the shopper, and the member of
staff on the way), and drops them when that one says they are with the shopper or the call is
withdrawn. The store's component draws them on the store guide's floor (`store.floor`),
**and neglected** sending positions with every screen, tracking staff all day, a map
of everyone in the store, and a component of its own for the meeting,
**to achieve** that the two find each other quickly, that nobody else sees either position,
and that nothing about where someone was outlives the call,
**accepting** that a position is the device's own word (no beacons yet: docs/limitations.md),
and that the map moves as fast as the devices say they have moved, about every metre and a half,
**because** the call is already the one thing only those two can read, so it is the
right place for what only they should see.

## Detail

`appd::screens::follow`; what follows is in the SDKs of the page (`sdk/web`) and the app
(`examples/omnichannel/ios`). The call: `assistance` (`here`, `with`). The floor: `store-guide`
(`between`). Screens: `assistance-desk` (`Meet` on the shopper's phone, `Find` on the
handheld). Scenarios: `acceptance/features/examples/omnichannel/assistance/find-each-other.feature`.
