# ADR 13: Every step is persisted before the next

Status: accepted; that the next step waits for it is superseded by ADR 95

**In the context of** the supervisor working through a change one step at a time,
**facing** a crash at any step,
**we decided for** writing the whole engine state and a journal line at every step, with an
alarm armed while it works
**and neglected** persisting only when a change is finished,
**to achieve** a restart that knows exactly where it was: any fiber recorded as activating is
routed out through unloading and the loop resumes,
**accepting** that the whole state is written at every step,
**because** the engine is stateless, so what is stored is all there is.

## Detail

The supervisor writes the whole engine state and a journal line per step, with an alarm armed
while it works. On restart, any fiber recorded as activating is routed out through unloading and
the loop resumes.
