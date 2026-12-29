# ADR 152: The composition says how a system is told a password

Status: accepted, supersedes a part of [ADR 121](0121-a-component-signs-in-without-being-told-the-password.md)

**In the context of** systems outside that want to be told the password itself, where no component may have it,
**facing** that appd knew one message of one such system's language for that, and would have had to learn one more for each other system,
**we decided for** a form in the composition, beside the user and the password: the messages which that system hears until it was told the password, made of text, bytes, lengths and base64, and written by the host,
**and neglected** the messages of well-known systems in appd, a form in the component's manifest, a component that hands the form over while it runs, and a small language with conditions and variables,
**to achieve** that appd knows no system's language, and that whoever may read the password anyway is the only one who says what stands around it,
**accepting** that somebody has to write these lines once for each kind of system, and that the host cannot tell whether a message ends where that system thinks it does,
**because** what differs between such systems until then is only bytes and lengths.

## Detail

### What it looks like

```yaml
outside:
  mail:
    tcp: mail.example:465
    tls: true
    user: library
    password: { $secret: mail/library }
    says:                                  # one entry for each message. The component reads the answer to each
      - "EHLO library.example\r\n"
      - ["AUTH PLAIN ", { base64: "\0{user}\0{password}" }, "\r\n"]
```

An entry is one part or a list of them. There are four kinds of parts, and no more:

| | |
|---|---|
| text | as it is, with `{user}` and `{password}` in their places |
| `{ hex: 0011 ff }` | bytes |
| `{ size: 4, of: … }` | how long that is, in 1 to 8 bytes with the highest first, and then that. With `itself: true` these bytes count too |
| `{ base64: … }` | that, in base64 |

It was tried on three systems that have little in common, each with a test in the core: a broker with two lengths in one message, PostgreSQL's (whose length counts itself), and a mail server's (RFC 4954).

### What holds

- **A component says none of it.** It asks for the next message (`line.password()`) and reads the answer. Before the first and between them it can send nothing, and once it has sent something itself, no password is told on that connection. It is not
  told a message, nor how long one was: not in an error either, and what a socket says of what went wrong stays with the host.
- **Nor does a team, or a component that installs another.** What a composition says of a system outside is compared as a whole (`reaches` in `framework/core/src/manage.rs`): with other words in `says` it is another system.
- **What is wrong is said when the composition is applied** (`BAD_OUTSIDE`), not when somebody signs in: `says` without `tls`, a message that cannot be written, a `{word}` that is neither of the two, and a list in which `{password}` stands nowhere. A
  brace with no word in it is a brace.
- **Until 28 December 2026** appd's own code had the message of one system, and a component said which system's it was to be. A composition from before that signs in that way needs `says` now. Where it is missing, the error says so. Signing in by a proof
  (SCRAM) is as it was, and needs none.

### What the host cannot see

Whether a message is over for the system that hears it. If one is not, that system may take what the component says next for a part of it, and the password with it for something that is kept. A `{password}` with no size around it and nothing after it
is what that would look like, and is not refused: there are systems for which it is right. The guide says it in one sentence.
