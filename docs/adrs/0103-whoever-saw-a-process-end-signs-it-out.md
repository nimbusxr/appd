# ADR 103: Whoever saw a process end signs it out, and nobody waits for its lease

Status: accepted, changes in ADR 98 how soon another may decide

**In the context of** instances of appd that share the records of an application, where each record lives in one of them and
workerd gives it to another when that one is gone,
**facing** that a process which died says nothing, so that the others waited until its lease was over, for 20 seconds: with
one of four killed that was up to 189 of 200 people, for up to 27 seconds,
**we decided for** the program that started it, which knows at once that it ended, saying so in its place: it writes into the
bucket what workerd itself writes there when it leaves in order, that its lease is over; and for leaving a change that such a
process was carrying out alone for one second instead of five before it is run again,
**and neglected** a shorter lease (a slow moment of the network would look like a crash, and records would move back and forth
for nothing), our own change to how workerd finds out who is there (one more to carry from version to version), and one server that watches the
others (it cannot tell one that is gone from one it cannot reach),
**to achieve** that a crash is a pause of a second or two for a few people,
**accepting** that this helps only where somebody is left who saw it end: a machine that is gone with everything in it, and one that is
cut off, still have the others wait for 20 seconds,
**because** the lease is for those who cannot know, and here somebody does.

## Detail

- **`appd-relay gone <host:port> <bucket>`** (`framework/relay/src/gone.rs`) writes to each record a process at this address has in the bucket's list
  of processes: `expires_ms: 0`, `draining: true`, and its count of writes one higher, each only if the record is still as it was read. A renewal
  that was on its way when the process died changes it, and it is read and written again. First it asks at the address:
  only where the machine itself says that nobody listens there does it write anything. It takes some ten milliseconds, and gives up after three
  seconds: then the lease ends by itself.
- **The keeper** (`framework/server/keeper.sh`) waits for the process itself instead of looking each second whether it is there, signs it out, and
  starts the next. In that order: the next one has the same address. Where everything in a container was killed at once, as when its memory runs out, the
  one that starts there again finds on its disk where the last one ran, and signs it out first. The next one starts at once: only where the last one ended within ten seconds of its start is it given a second first, so that
  one which cannot run is not started over and over. (Every one waited that second until ADR 109: with both instances of a region killed, a page is there after 3.1 to 3.2 seconds since, and was after 4.1 to 4.2.)
- **The others** hear of it when they next ask it something (the connection is refused, and they read its record), or with the list they read
  every three seconds. They take over what it had, and what was to wake it.
- **Nothing confirmed can be lost by it**, not even where a process is signed out that still runs: what is saved needs the followers, or the
  bucket, and both know who has a record now (ADR 56). But that process would go on showing people what it remembers. That is why nobody but who
  saw it end may say so.
- **A change that it was carrying out** was left alone for five seconds before another run of it could begin, in case the first was still at it. Two at once do no harm (ADR 46), so that only
  saved work, and had somebody wait who asked again. Now it is a second, and whoever asks again is kept that long instead of being
  sent away. It is still five after a run asked a system outside, which may take its time over a card and should not be asked the same by two at once.
- **Which versions run** (ADR 98) can now be decided by another a second after the last who did died. It changes nothing before it has been there for two
  seconds, and by then every thread that went on alone has asked it.

One process of two killed ten times in 52 seconds, always the one with the supervisor, while 200 people shopped in the simulated cloud: 1,165 changes
were confirmed, none was missing or there twice, and nobody was shown the old after the new.

| | before | now |
|---|---|---|
| The longest anybody waited for a page | 26.5 s | 2.1 s |
| The longest anybody waited for a change | 27.3 s | 2.2 s |

(Before: measured the same evening with four processes.) Everything in its container killed and started again: 2.4 seconds.

**How we know.** workerd's own simulation of failures (`node framework/cli/workerd.mjs test 1000`) signs out half of the processes that crash, lets what they had sent arrive
at any time afterwards, and now and then signs out one that still runs: what was confirmed is always there. `framework/relay/tests/follower.rs`: only who was at
the address is signed out, and a renewal that was on its way does not bring it back. `framework/host/promised.test.mjs` has whoever decides something
replaced after 0.3 to 3 seconds as well as after 14 to 20. `acceptance/features/appd/cloud/production.feature` kills a process, and all of a container, while people shop.
`edge-servers.mjs try crash` does it to the servers of a building.
