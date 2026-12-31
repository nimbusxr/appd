# ADR 160: Who manages a host, which secret a component is given and what a building's server is for change while it runs

Status: accepted, changes ADRs [22](0022-secrets-are-named-and-stay-at-the-origin.md) and [88](0088-a-host-is-managed-with-keys-at-a-port-of-its-own.md), adds to [98](0098-what-everybody-goes-by-is-promised-to-stay-so.md)

**In the context of** an instance of appd whose servers never all stop,
**facing** that three things were read once, when something started: the operators' keys (`APPD_OPERATORS`), a secret in a component's own `config`, and the scopes of a building's server (`APPD_SCOPES`),
**we decided for** keeping each in the registry, changed with a signed command that counts everywhere from its answer on: `appd operator add` and `remove`, `appd secret`, `appd enrol`; what a server was started with is what it begins with, and what was changed since wins; the first two take their last change back with `--back`,
**and neglected** reading the environment again (it is each server's own, and two may differ), a file on each server (somebody has to bring it to all of them at once), giving a component a new life for a new secret (its registrations would go and come back while people use it), and an end after which a changed key is good again,
**to achieve** that a key which somebody saw is worth nothing a moment later, and that nobody who works meanwhile notices,
**accepting** one more question to the registry for each request of the management API, that what a component worked out of a secret when it was activated stays as it was, and that a server with an older appd does not know who was added or removed since,
**because** the registry is there once for all servers, and already hands out the teams' keys and the enrolled devices in the same way.

## Detail

### Who manages a host

`Operators` in `framework/core/src/manage.rs` is what was changed: who was added, by name, and which keys were removed. An operator is whoever was added, and whoever the server was started with, unless that key was removed. So a removed key stays removed, on a server that still names it too, and a key in the environment that nobody has seen before counts: that is how somebody gets in again who has lost every key.

The door (`framework/host/src/manage.ts`) asks the registry for it with every request, and not a copy that holds for a second. The management API is asked by a few people, and a key that was taken away has to be worth nothing at once. It asks only for what is signed as it should be, so nobody without a key can keep the registry busy. What had been let in when the key was removed is done.

**Who could misuse it, and what holds**

| | |
|---|---|
| **Somebody has a stolen operator's key.** They could do everything before, and can now also make a key of their own an operator, which stays when the stolen one is removed | `appd operator remove` says under `theirs` whom the removed one had added, `appd operators` who added each and when, and `appd asked` which key was let in. They can remove the others, as they could have broken anything else. A new key in the environment lets the owner in again, for which nobody has to stop appd: servers are replaced one after the other. That takes the servers, which the thief does not have |
| **Somebody has a token**, which is good for an hour | It changes no operator. That needs a signature, and a nonce that is good once |
| **A team's key** | It neither changes this nor is told who the operators are |
| **Two operators remove each other at once** | The registry does one change after the other, and looks at each whether whoever asks still is an operator. The first one stays, the second hears `FORBIDDEN`. So one is always left, and that is one whose key somebody just used: nobody removes themselves (`OWN_KEY`) or the only one (`LAST_OPERATOR`), and no `--back` does either |
| **Somebody sends an earlier request again** | Its nonce was taken (ADR 88) |
| **Somebody names a key of appd's own as a secret**, to read or to change the list | Names that begin with `appd:` are refused by `appd secret`, and a component that names one is given nothing |

**While servers are given this version one after the other** (ADR 147), a server with the older one goes by its environment alone: it lets in a key that was removed since and is still named there, and does not know one that was added. So take a key that somebody else has out of the environment too, and do not count on the command before the last server has this version. Where the registry itself still runs in an older one, a change is answered with `503`, and nothing was changed. The list is kept where a secret is, under a name of its own, because that is a question an older registry answers.

Give all servers of an instance the same `APPD_OPERATORS`. Where they differ, a key counts at those that name it.

### A secret in a component's configuration

A secret is asked for when a component is first used in a thread, and kept there with its configuration. What is said of the component again (ADR 106), the instances of it that wait for the next request, and each of its records went by that.

- The registry notes which applications were given which secret. When one is changed it notes, in the same write, whom it has to tell, and tells their supervisors. A supervisor publishes what it runs anew: nothing is released, and what is given that secret has the number of this change (`renewed`).
- Every thread hears of that as it hears of a release (ADR 98), before the command is answered. From then on it works out the configuration again, says nothing again that was said by the one before, and takes other instances. **Nothing is added to the way of a request.**
- A request that is under way goes on with the secret it began with. A record begins anew with the new one, between two requests.
- An application that cannot be reached within twenty seconds is named in the answer (`later`), and told as soon as it can be: the registry wakes itself for it.
- What a component does while it is activated is done once. If it registered something that it made out of a secret, that stays until the component is replaced.
- The value from before is kept beside the new one until the next change, for `--back`. A key that somebody else has ends only where it is good for something: cancel it there.

A server in a building is not told that a secret was changed, as it is told of none (ADR 156).

### What a building's server is for

It said which scopes it holds only when it was started, and the origin held it to its enrolment besides. Now the origin's word is what counts, and `APPD_SCOPES` is what it asks for until it has heard from it once.

- A server says which scopes it holds whenever it asks for what it runs, every few seconds. If its enrolment says others, it is given the bundle for those, and takes it as it takes a new release: at once, or not at all.
- What was taken from it, it lets go of once the origin has everything that was done there. The enrolment keeps when a scope was taken away (`left`), for as long as a device may be without a connection. What a server did there before it can have heard of that is taken as from anybody who is enrolled, and so is its share of a record that is settled by merge.
- It is given nothing more of that scope, from the answer on.

This is for a building that gets another department. A machine in the wrong hands is removed with `appd unenrol`: then nothing it did counts without a person looking at it.

### What was not done

- A server that is told whose components it may run (`APPD_OPERATOR`, ADR 28) goes by the key it was started with. That is a setting of its own place.
- `appd serve` signs what it publishes at its start with the key in `.appd`. If that is no operator any more, it does not start.

`framework/host/settings.test.mjs` runs histories of both with threads, servers and lines that fail, `framework/host/entity.test.mjs` those of a record, and `acceptance/features/appd/management/operators.feature`, `connections/secrets.feature` and `embeds/enrolment.feature` change each while people go on.
