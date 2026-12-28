# ADR 14: A failed activation is not retried against the same environment

Status: accepted; one that is late, or whose code cannot be reached, is begun again for half a minute since ADR 95

**In the context of** a component whose activation failed,
**facing** retrying it against an environment that has not changed,
**we decided for** retrying only when a provider it depends on changes, when it is revised, or
on request
**and neglected** automatic retries,
**to achieve** an application that settles and stays settled,
**accepting** that a failure which would have passed on a second try stays failed until one of
those happens,
**because** nothing the activation depends on has changed, so there is no reason to expect
another outcome.

## Detail

It is retried when a provider it depends on changes, when it is revised, or on request.
