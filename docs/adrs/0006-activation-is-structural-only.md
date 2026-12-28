# ADR 6: Activation is structural only

Status: accepted

**In the context of** a component activating,
**facing** a crash in the middle of activation, after which activation is run again,
**we decided for** activation that is structural only: a component may register and install
children, and may not call a capability or touch an entity
**and neglected** letting a component call others or write state while it activates,
**to achieve** activation that can be repeated without any external effect being repeated,
**accepting** that a component cannot prepare its data while activating and has to do so when it
is first used,
**because** registrations are rows that can be deleted, and calls and writes are not.

## Detail

While activating, a component may register and install children. It may not call a capability or
touch an entity. Activation can then be run again after a crash without any external effect
being repeated.
