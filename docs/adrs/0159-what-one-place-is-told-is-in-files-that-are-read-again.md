# ADR 159: What one place is told is in files that are read again when they change

Status: accepted, changes [ADR 131](0131-one-with-another-key-does-not-start-beside-the-others.md) and [ADR 157](0157-whoever-has-the-address-and-the-key-asks.md)

**In the context of** what only one place knows, the address of a building's printer, the key for a provider, the login for its bucket,
**facing** that these were read when a server started, and that the servers of a building, which are one node, had to have the same: another printer meant that all three were stopped at once,
**we decided for** files that are read again when they change, a file with systems outside that counts once every server that is signed in has it, and the last one that was in order until then
**and neglected** a command to the origin that sends such settings to a building, each server going by its own file as soon as it has it, and a process that takes the place of the one that runs,
**to achieve** that whoever brings files to a server changes them while people work, with nothing refused and nothing printed twice,
**accepting** a question to the bucket every five seconds from each edge server, that one server which lacks the file holds up the others, and a node that says so,
**because** the node may be in any of these servers a moment later, and must not go back to a key or an address that was given up.

## Detail

### When another file with systems outside counts

- **Each server says in the bucket which file it has**, by a fingerprint: in `key.json`, under `has`, beside the fingerprint of the key. The fingerprint is an HMAC with `WORKERD_CLUSTER_KEY`.
- **Whoever sees that all have the same writes that this one counts now**, under `outside`, only if nobody wrote to that file meanwhile. All are those that are signed in, and those that said within the last twenty seconds that they
  start. A server that is gone is waited for until its lease is over.
- **An earlier appd says nothing under `has`,** so it is waited for, and named. It goes by `outside` when it starts, as it did.
- **Until then a server has both**: the one that counts, and the new one under `next`. It may hear a moment later than another that the new one counts, and the node may come to it in that moment. So the node keeps
  the fingerprint of the file it went by last, and goes by that one wherever it is, if the server has it. It never goes back.
- **A server that starts** goes by the one that counts, if it has it: in its file, or in memory still from before its program ended. If it has only another, it is not started beside the others, and its log says so. Alone,
  it starts with what it has.
- **A file that is not in order** is as if it were not there yet: the last one that was goes on. That server says what is wrong, and the others that it is there. A server that starts with such a file and has no other does not start, as before.
- **A question that was begun** ends with the address and the key it began with. If its server dies meanwhile, it is asked again only where that does no harm (`idempotent`) and the address is still the same:
  another machine knows nothing of the first question. Otherwise nobody knows, and a person has to look.

### How it gets there

`appd-relay outside` does all this, asked by `framework/server/keeper.sh` every second: at each change, and otherwise every five seconds, it asks the bucket. What a server goes by it writes to a file in memory, which only appd can read.
workerd offers the folder to the node's object as a service (`disk`), and the object reads it once a second beside its other rounds. We chose that over a setting of workerd's, which is fixed when it starts, and over a request
from outside, which would have to be kept from everybody else. No request of a person waits for any of it.

`appd-edge`, the program on a device, has no such file, and gets none: no key is on a device ([ADR 156](0156-no-key-is-in-a-composition-and-none-reaches-a-device.md)). `node framework/cli/edge.mjs serve --outside` reads its own again too.

### The login for the bucket

workerd reads the file that `AWS_CREDENTIALS_FILE` names again when it changes. `framework/relay` does the same now, in the commands and in the followers (`src/login.rs`). Where nothing names one, a server looks for `bucket` in the folder
`/login`, as it does in `/outside` and `/authorities`. So `compose.yaml` need not name it, and an older image, which would not start with a name and no file, starts with it as ever. The keeper checks what the operator wrote and hands on a copy in
memory: workerd's rights end at a few folders ([ADR 90](0090-a-servers-process-has-only-what-it-needs.md)), and a file with nothing in it would keep it from starting. The variables go on working, and are what counts until there is a file.

### Where it is said

A server that is waited for, or whose file is not in order, is named in the node's `problem`, in the servers' logs, and by `appd embeds`, since the node tells the origin with its next question. No key and no address is said anywhere,
only names of systems and of servers.

The rules are `framework/relay/src/outside.rs` and `Set::by` in `framework/core/src/outside.rs`. `SEEDS=20000 cargo test -p appd-relay --test outside` runs three servers through random histories: files in any order, some not in order, servers that die or
start, and a bucket that is late or does not answer.
