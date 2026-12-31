---
title: Sign in to another system
description: Connect a component to a system that wants a password, without the component ever having it.
---

A component can be connected to a system that does not speak HTTP, such as a mail server, a database or a broker. Many of these want a user and a password. In appd the component never has the password: the composition says it, and appd does the step that takes it.

## Say where the system is

The composition of the library has a component `letters`, which sends mail:

```yaml
components:
  letters:
    artifact: letters@1.0.0
    config:
      outside:
        mail:
          tcp: mail.example:465
          tls: true
          user: library
          password: { $secret: mail/library }
```

`appd secret mail/library <password>` keeps the password beside the application, so that it stands in no file. In the component, :rust[`connect("mail", "")`]:go[`Connect("mail", "")`]:kotlin[`connect("mail")`] opens the connection. It tells you whom to sign in as (:rust[`line.user`]:go[`line.User`]:kotlin[`line.user`]), and not with what. Only the origin connects to such a system: on a device or a server in a building that is cut off, `connect` says that it is offline.

`tls: true` believes the authorities that browsers do. If the system's certificate is from an authority of your company's, say `tls: own`, and if it wants to see a certificate, name one with `certificate`. Both work as they do [for an API](/guides/providers/#if-it-wants-to-see-a-certificate), and both can change while everything runs:

```yaml
outside:
  log:
    tcp: log.library.internal:9093
    tls: own
    certificate: { $secret: log/certificate }
```

## If both sides prove that they know the password

That is SCRAM. The component calls :rust[`line.prove("SCRAM-SHA-256", …)`]:go[`line.Prove("SCRAM-SHA-256", …)`]:kotlin[`line.prove("SCRAM-SHA-256", …)`] and carries what is said from one side to the other. The composition above is all there is to say. If the system offers this, use it: the password never leaves appd.

## If the system wants to be told the password

Then the composition also says how, in `says`, beside `user` and `password`. It has one entry for each message that the system hears until it knows the password:

```yaml
says:
  - "EHLO library.example\r\n"
  - ["AUTH PLAIN ", { base64: "\0{user}\0{password}" }, "\r\n"]
```

The component calls :rust[`line.password()`]:go[`line.Password()`]:kotlin[`line.password()`] once for each entry and reads the answer to it. appd writes the message. Until the last one is sent, the component can send nothing itself.

An entry is one of these, or a list of them:

| | |
|---|---|
| `"PASS {password}\r\n"` | Text. `{user}` and `{password}` stand for the two. |
| `{ hex: 0011 ff }` | Bytes, two of `0` to `f` for each. |
| `{ size: 4, of: … }` | How long something is, in 4 bytes (1 to 8, the highest first), and then the thing itself. With `itself: true` the 4 bytes are counted too. |
| `{ base64: … }` | Something in base64. |

This is how PostgreSQL is told a password. First comes who it is, and then the password:

```yaml
says:
  - size: 4
    itself: true
    of: [{ hex: 0003 0000 }, "user\0{user}\0database\0books\0\0"]
  - ["p", { size: 4, itself: true, of: "{password}\0" }]
```

**End each message the way the system expects it**, with its length or with what closes a line: otherwise the system may take what the component says next for a part of the password's message, and keep both.

## What you can rely on

- **No component sees the password or these messages.** They are in no answer and in no log.
- **The password is only told over an encrypted connection.** `says` without `tls` is refused when you apply the composition.
- **Mistakes are found when you apply the composition**, such as a `{word}` that stands for nothing, or a list without `{password}`.
- **A new password needs no restart.** Change it in the system, and with `appd secret`. The next request uses it, on every server. So does the next request of a component that is given a secret itself, in its `config`. `appd secret mail/library --back` brings the password from before back.
- **A team that releases its own component cannot change any of this.** Only an operator can.
