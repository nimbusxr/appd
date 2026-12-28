# ADR 4: Effects are owned data rows

Status: accepted

**In the context of** what a component adds to an application when it activates,
**facing** removal, failed activation and crashes, each of which must leave nothing behind,
**we decided for** effects that are data rows owned by a fiber and an episode, reversed by
deleting the rows
**and neglected** a disposal stack, and teardown written by the component,
**to achieve** reversal that cannot fail, cannot be forgotten and does not need the component to
run,
**accepting** that an effect which cannot be written as a row cannot be registered,
**because** a component that crashed or is broken cannot be relied on to clean up after itself.

## Detail

A registration is `(fiber, episode, capability key, operation, id, data, handler)`. There is no
disposal stack and no component-written teardown. Removing a component deletes its rows; a
failed activation deletes the rows it had made so far; crash recovery deletes the rows of
whichever episode was in flight.
