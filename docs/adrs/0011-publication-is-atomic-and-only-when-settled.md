# ADR 11: Publication is atomic and only when settled

Status: accepted; that every request asks the supervisor is superseded by ADR 98

**In the context of** requests arriving while the composition is changing,
**facing** a data path that could see a change half applied,
**we decided for** publishing atomically and only when the change has settled: each publication
is a new generation, isolates validate their copy against the supervisor, and episodes that left
keep a grace period of 10 s
**and neglected** publishing each step as it is made,
**to achieve** requests that each see one whole composition, and running requests that can
finish,
**accepting** a check with the supervisor on every request unless a lease is configured, and
departed episodes kept alive for the grace period,
**because** a request has to run against one composition from its start to its end.

## Detail

The data path never sees a half-applied change. Each publication is a new generation; isolates
validated their copy against the supervisor each time, until that was what held an application up (ADR 98).
Episodes that left keep a grace period (10 s) so requests already running can finish. What
they had registered with others stays callable as long, by whoever found it before they left
(`Published::callable`): a checkout had read the ways of sending an order, the trial that offered
one of them was ended, and the customer was told of an error.
