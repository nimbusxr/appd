# ADR 158: A setting lives with whom it belongs to, and changes while appd runs

Status: accepted; how each of them does it: [160](0160-who-manages-what-a-component-is-given-and-what-a-server-holds-change-while-it-runs.md) for what is the whole instance's

**In the context of** an instance of appd that people use all day, on servers in a cloud, in buildings and on devices, whose components are released while they do,
**facing** that whoever wanted to change what stands around the components, a key, a certificate, an address, a password of the bucket, had to start every server again,
**we decided for** three homes, by whose a setting is: what is the whole instance's is kept by appd and changed with a signed command; what is one place's is a file there, which is read again when it changes; and what makes up the process itself, its version, its memory and its cores, comes with a new process that takes over from the old one,
**and neglected** servers that are started one after the other for each change, one place for all settings, and reading the environment again,
**to achieve** that nobody who uses an application notices that a setting was changed, and that whoever changes one has not to ask when they may,
**accepting** that each setting has to be able to change under what runs, with tests for the moment in which it does,
**because** a key that somebody saw has to be worth nothing a moment later, and not after the next quiet night.

## Detail

| Whose it is | Where it is | How it is changed |
|---|---|---|
| **The whole instance's**: who manages it, which secrets it has, what a node is for | With appd, once for all servers | With a command, on every server from the answer on |
| **One place's**, because it must not leave it, or because nobody gets at the rest without it | In a file on its servers | The file is written, and nothing else is done |
| **The process's own** | Its image and how it is started | Another process takes over |

What stands in the environment is what a server begins with. Whatever was changed since comes before it. Whoever comes from an earlier version changes nothing.

**What holds for each of them**

- **It is looked at before anybody goes by it.** A command is refused, and says what is wrong. Where a file is not in order the last good one stays in use, and appd says so.
- **Servers that are one go by a new file together**, once each of them has it. Until then all go by the old one, and appd says for whom it waits. A file is brought to one server after the other, and half of them going by another key than the rest is worse than either.
- **It can be taken back.** The value from before is kept until the next change, and `--back` on the same command brings it back. A wrong setting that reaches every server in a second is how large systems fail; so the way back takes no longer.
- **Nobody locks themselves out.** The last who can change something cannot be taken away.
- **No key is told**, in no answer, no log and no error. Where two have to be compared there is a fingerprint.
- **Nothing is added to the way of every request.** What changed is handed out as a release is ([98](0098-what-everybody-goes-by-is-promised-to-stay-so.md)).

A new setting gets one of the three homes, and a scenario that changes it while people go on, in which no request may fail (`during` in `acceptance/helper.mjs`).
