# ADR 68: A capability says which contracts it implements

Status: accepted

**In the context of** appd, its tools and its clients needing to find something by what it
is: what people can open, what offers tools to assistants,
**facing** that a capability's name says which one it is (`shop.ui`, `handheld.ui`) and not
what kind of thing it is, so the host found a shell's tools at a path only our shell serves,
and an application could not say what its ways in are,
**we decided for** `implements` on a provided capability: contract name to what that contract
asks a provider to say about itself. The engine gives it no meaning and passes it on, in the
structure, the wiring and what the data path sees
**and neglected** finding things by a naming convention, by a fixed path, and a registry of
contracts inside the engine,
**to achieve** contracts that are written down and tested outside the engine, that any
component can implement, and that appd can look for without knowing a name,
**accepting** that the engine does not check a component keeps the contract it names,
**because** the engine stays free of screens, tools and every other contract, and a contract
it does not know costs it nothing.

## Detail

Types: `Provided::implements`, and the same on `Provision`, `Providing` and `CapabilityView`.
Scenarios: `acceptance/features/appd/wiring/`.
