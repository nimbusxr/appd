# ADR 115: A component may be connected to a system that does not speak HTTP

Status: accepted

**In the context of** components that work with a system which has a language of its own (a database, a mail server, a log),
**facing** that a component could reach nothing but what answers a question over HTTP, so that somebody had to put a program between the two, and look after it,
**we decided for** a connection that a component asks its host for: it names a system, is connected to where its composition says that is, sends bytes and reads bytes. The language is the component's own business. A connection lasts for
as long as the component handles one request,
**and neglected** a host that knows such languages itself (each would be ours to look after, and a team could add none), giving components the network as a whole, and connections that stay open between two requests,
**to achieve** that a team can work with whatever there is, with nothing beside its component, and that whoever installs it still says where it may go,
**accepting** that appd knows nothing of what is said on a connection: it cannot see to it that something is done once, and a component that may write there has to do so itself,
**because** the bytes are the one thing all such systems have in common, and where a component may connect to is what an operator has to be able to say.

## Detail

### What a composition says

```yaml
outside:
  log:
    tcp: [log-1.example:9092, log-2.example:9092]   # one address or several: the first that takes the connection
    hosts: ["*.example:9092"]                        # where else it may be connected to
    tls: true                                        # `own`: with a certificate of the operator's own authority (ADR 121)
```

A cluster names its members itself, and a client is connected to each: that is what `hosts` is for. A `*` stands at the beginning only, before a dot. Everything else is refused (403), and the component is told what was refused, not
what is allowed. As with `outside` over HTTP, a component is given the names of its systems, not where they are.

### What a component does

```rust
let line = connect("log", "")?;              // or an address the system named: connect("log", "log-3.example:9092")
line.send(&question)?;
let answer = line.read(1024)?;               // so many bytes, no fewer
```

### What holds

- **Where one may go is decided in the core** (`line` in `framework/core/src/outside.rs`); `framework/host/src/lines.ts` opens it, with workerd's own `connect`.
- **8 seconds** to be connected, to send and to read, counted from when the system was last sent something or last said something: a component that asks five systems one after the other and then reads waits for all of them together. Who
  said nothing at all for so long is not waited for again for five seconds, by nobody on that thread: a component with three questions would wait three times, and so would everybody else who asks. If the composition names several addresses, the
  next is taken. One that did say something is slow and not away, and is asked again right away. As many bytes at once as anything that comes in may have (ADR 92). When the component has answered, or was ended, its connections are closed.
- **A record connects to nobody** (as it asks nothing of the outside): it would hold up all who wait for it.
- **What was heard on one is never said again to somebody else** (ADR 106): a component that connects is run each time.
- **With no connection to the origin** it is refused as every question to the outside is (`offline`), on an enrolled device, in an app and in a browser. The addresses are the origin's to know, and never leave it.
- **What is done once.** A question over HTTP has a name that follows from the request (ADR 53), so asked twice it is done once. Here there is no such place for a name. If a host dies in the middle of a change, the change is run again, and
  so is what it said. A component that writes has to ask first whether it is done, or use what the other system has for this. After a run that was connected and broke down, there is no other to go on with it ([ADR 134](0134-a-change-is-tried-anew-only-once-its-last-try-is-undone.md)).

Where the system wants to know who is there, the component signs in without being told the password: [ADR 121](0121-a-component-signs-in-without-being-told-the-password.md).

`acceptance/features/appd/connections/` holds it.

### Not there yet

- Go and Kotlin have no `connect`.
- Nothing limits how many connections a component opens for one request, but the time it has.
