# ADR 16: A variant is a sibling fiber; which one a request reaches is decided per request

Status: accepted

**In the context of** running two versions of one component side by side, each for some of the
people,
**facing** a calculus that gives a route or entity kind one owner and knows nothing of requests,
**we decided for** a variant that is a sibling fiber, `scope/name~variant`, with its own
lifecycle and registrations, where siblings may hold the same route or entity kind, and one pure
function in the engine that picks an arm for each request where it enters
**and neglected** making the audience part of a fiber's identity, splitting a capability's
provider per request, and renaming the running fiber on promotion,
**to achieve** waiting, failure, reversal, recovery and history independence applying to a
variant as to any component, and a ramp from 10 to 50 percent being a publication and no
lifecycle step,
**accepting** that a capability's provider cannot be split, and that promotion activates the
variant's artifact again,
**because** anything else would put the request into the calculus.

## Detail

A variant of `scope/name` is an entry of its own, `scope/name~variant`, with its own fiber,
lifecycle and registrations. The calculus is changed in one place: siblings may hold the same
route or entity kind. Everything else (waiting for requirements, failure, reversal, recovery,
history independence) applies to a variant as to any component, and the property tests generate
them. Who gets which is not in the calculus at all: it is one pure function in the engine
(`audience.rs`) from a request's subject and the published arms to an arm per split component,
called by the host where a request enters. The assignment travels with the request in the host's
own code; a component cannot see or change it. Consequences that were chosen, not found:

- *An audience is not part of a fiber's identity.* Ramping from 10 to 50 percent is a new
  publication and no lifecycle step.
- *A capability's provider cannot be split.* Consumers commit to one provider when they
  activate. Letting that differ per request would put the request into the calculus.
- *An audience limits offers, not service.* A request outside every audience of a component is
  offered nothing by it and still reaches its service-phase registrations and routes. Otherwise
  a flow that passes between people (a shopper orders, staff hand over) would strand paid work
  whenever only the shopper is in the audience.
- *Obligations belong to the component, not the variant.* A variant that leaves while the
  component stays does not drain; whichever variant is there discharges what another took on.
- *Promotion is a revision.* The variant's artifact is activated again under the component's
  name and the variant is retired. Renaming the running fiber would have been faster and would
  have been a rule the calculus does not have.
