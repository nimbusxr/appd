# ADR 121: A component signs in without being told the password

Status: accepted; who says what stands around a password that is told as it is: superseded by [ADR 152](0152-the-composition-says-how-a-system-is-told-a-password.md)

**In the context of** components that are connected to a system which wants to know who is there (a broker, a database),
**facing** that a component speaks that system's language, and so would have to be given the password too,
**we decided for** a component that leads the conversation, and a host that does the one step which takes the password: it works out the proof where both sides prove that they know it, and writes the whole message where the system wants to be told it,
**and neglected** handing the password to the component, a host that signs in by itself before the component is connected, and a component that says which bytes stand around the password,
**to achieve** that whoever sets it up says a user and a password and nothing else, and that no component, answer or log ever has the password,
**accepting** that for each system that wants the password itself appd has to know one message of its language,
**because** the proof is the same for all systems that ask for one, and a password that a component can place where it likes is a password it can read.

## Detail

### What a composition says

```yaml
outside:
  log:
    tcp: log-1.example:9093
    tls: true                              # or `own`: see below
    user: reader
    password: { $secret: log/reader }      # never the password itself (ADR 156)
    mechanism: SCRAM-SHA-256               # only where the password is good for one of several ways
```

### What a component does

`connect` tells it whom to sign in as (`line.user`), and not with what.

```rust
// Both sides prove that they know the password (SCRAM). It hands on what the host says, in that system's own form.
line.prove("SCRAM-SHA-512", |said| { send(&line, said)?; hear(&line) })?;
// The system wants to be told the password (PLAIN). The host writes all that is said until then, as the composition says it (ADR 152), one message each time, and the component reads the answers.
line.password()?;
```

### What holds

- **The rules are in the core** (`framework/core/src/passwords.rs`): SCRAM-SHA-256 and SCRAM-SHA-512 as RFC 5802 and RFC 7677 have them, tested with the numbers in the second, and PLAIN (RFC 4616).
- **PLAIN goes over an encrypted connection only.**
- **Why the host writes that message whole.** Had the component said what stands before and after the password, it could have stored it somewhere and read it there: many a system keeps notes for whoever is signed in.
- **And why all that comes before it.** Until 28 December 2026 the host did not look at what a component had said on the connection before it asked for the password. So a component could have the password kept in something of its own after all, and read it there. Now a
  system is told the password before a component says anything on that connection, and once; until then the component only reads. What signs in by a proof is not told the password on the same connection.
- **Fewer than 4,096 rounds are refused**, as RFC 7677 has it: from a proof with few rounds a password can be guessed quickly. So are more than 100,000, which would keep everybody else waiting.
- **A secret that changes is used from the next request on.** The host asks for it once in each request that signs in, however many connections that opens, and does not keep it when the request is over. So a password is changed in the system and
  in the secret (`appd secret log/reader <new>`), and nothing is started again.

### What somebody sees who has the wrong password

What the component says of it, in its own words. The refusal comes in that system's language, which only the component speaks, and appd adds nothing to it. The console among the examples does not hand on its cluster's words either. It says whose password was refused by whom, and what
may be wrong: *The password for "console" was refused by kafka-1.example:9093, by SCRAM-SHA-512. If it was made for PLAIN or SCRAM-SHA-256, say so in the composition: "mechanism"*. That is the answer to every question about this
cluster (502), and in the list of clusters the reason why this one is not there.

appd speaks for itself where there is no password, where one is not told, and where the system is not who it should be (the second of these is the SDK's sentence, the others are the host's), and names neither the password nor the secret:

- There is none: *there is no password for "reader" to sign in to "log" with: the composition says it, or names a secret that is not kept here*.
- The system took the proof and did not prove in turn that it knows the password: *log-1.example:9093 does not know the password itself: it is not who it should be*.
- It wants the password over a connection that is not encrypted: *"log" wants the password itself, and the connection is not encrypted, so it is not told: say "tls" in the composition*.

### What it does not protect from

A component that has signed in may do what that user may. From a proof somebody can try to guess the password, a word at a time: a long one is safe from that, a word from a dictionary is not. And a password that stands in the
composition itself is read by whoever may read the composition: a secret that it names is not.

### Whose certificate is believed

`tls: true` is for certificates of the authorities that browsers trust. Whoever runs such a system themselves often has an authority of their own: `tls: own`, and the host is started with its certificate, `appd serve --authority ca.pem`, or on a server
in the folder `/authorities`. Only a system that says `own` may show one of these, so that whoever has the key of a test cluster's authority cannot pass for the bank.

It is said when the host starts because workerd (1.20261223.1) takes this from its configuration file, for each way out, and not for one connection: a connection can only say whether it is encrypted. A new authority is a new start.

### Not there yet

- **A certificate of the client** (mTLS). The same holds of it: workerd can show one, of the host's, for each way out. So it would be one for the whole host, given to it as the authority is, or one way out for each system that needs its own.
- **A token** (OAUTHBEARER): who fetches it, and when, is open.
- Go and Kotlin have no `connect`, and so nothing of this.
