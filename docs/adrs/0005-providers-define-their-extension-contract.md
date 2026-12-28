# ADR 5: Providers define their extension contract

Status: accepted

**In the context of** one component extending another, such as a fulfilment method at checkout
or an adjustment in pricing,
**facing** extensions the provider has never seen, arriving and leaving while it runs,
**we decided for** a contract the provider defines: its manifest lists the operations others may
perform on a capability, each with an optional hook that validates the registration and a phase
that says how long it lasts
**and neglected** registrations of any shape that the provider interprets as it finds them,
**to achieve** registrations that are checked by the provider as they are made, offers that
vanish the moment the registrant starts leaving, and service that stays until it has left,
**accepting** that a provider has to name its extension points in advance,
**because** the provider owns the capability, so it owns what may be done to it.

## Detail

A capability's manifest lists the *operations* others may perform on it (`fulfillment-method`,
`workflow`, `adjustment`, `tender`). An operation may have a hook, a pure provider method that
validates and normalises each registration, and a phase: `offer` entries vanish the moment the
registrant starts leaving, `service` entries stay until it has left. A route has a phase too,
declared in its component's manifest; it is `service` unless said otherwise.
