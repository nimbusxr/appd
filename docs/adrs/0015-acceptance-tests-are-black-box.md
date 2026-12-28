# ADR 15: Acceptance tests are black-box (axx)

Status: accepted

**In the context of** proving the acceptance criteria,
**facing** a runtime whose state is inside Durable Objects, out of a test's sight,
**we decided for** black-box scenarios run by axx, which see only HTTP and the CLI, and a
management API that exposes what is needed to verify a composition
**and neglected** tests that reach into the host,
**to achieve** scenarios that read as acceptance criteria and prove what an operator could see
for themselves,
**accepting** that whatever is to be proven first has to be made visible through the API:
per-component views, a history-free structure with a fingerprint, an equivalence check, and the
invariant checker's output,
**because** an operator verifying a composition has nothing else to go on either.

## Detail

They see only HTTP and the CLI. The management API therefore exposes what an operator needs to
verify a composition: per-component views, a history-free structure with a fingerprint, an
equivalence check, and the invariant checker's output.
