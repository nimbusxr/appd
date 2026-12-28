# ADR 8: Scopes are realms

Status: accepted

**In the context of** one business running in many places, such as the online shop and each
store,
**facing** places that share most of their components and differ in some, and changes that span
them,
**we decided for** one application with many scopes: a scope may extend another, override single
components and import named capabilities, everything else is private to it, and one supervisor
runs them all
**and neglected** an application for each place, and one namespace shared by all of them,
**to achieve** the same route or capability name meaning two different things in two scopes, and
a change across scopes being one atomic publication,
**accepting** that every change to an application passes through its one supervisor,
**because** where a component applies is part of the composition, not of how it is deployed.

## Detail

One application, many scopes. A scope may `extend` another (a template may be `abstract`),
override single components, and `import` named capabilities from another scope. Everything else
is private to the scope: the same route or capability name in two scopes is two different
things. One supervisor runs all scopes of an application, so a change across scopes is one
atomic publication.
