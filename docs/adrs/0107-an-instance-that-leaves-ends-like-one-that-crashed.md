# ADR 107: An instance that leaves ends like one that crashed

Status: accepted, has ADR 103 for the usual case too; what it did to keep the registry open is replaced by ADR 109

**In the context of** instances of appd that go while people work: because a new version takes their place, because they have grown too
big, or because fewer are wanted,
**facing** that leaving in order took longer than dying. workerd hands over one object after another, waits four seconds for those that hold somebody's
open connection, and with several threads the others went on asking the one that was leaving: people waited for up to 16 seconds, where a crash costs them two,
**we decided for** leaving as if it had crashed. It says that it is not ready, and goes on for three seconds: the load balancers hear of it, and who is
there already is answered. Then it is ended at once, and signed out by the program that started it (ADR 103),
**and neglected** mending how workerd hands over (one more change of ours to carry from version to version, for a second way beside the one that has
to be there for a crash), and more time for it (nobody waits less),
**to achieve** that there is one way for an object to get from one instance to another, the one that is tried most, and that a new version of appd is a pause of
a second or two,
**accepting** that a change which takes longer than those three seconds is cut off and run again by another instance (it happens once all the same, ADR 41), and that
whoever asks at that moment waits a little, where a perfect hand-over would have nobody wait,
**because** what was confirmed is with the followers or in the bucket (ADR 56): an instance has nothing that only it could hand over.

## Detail

- **`framework/server/keeper.sh`** does it, on SIGTERM and when a process has grown past `LIMIT_MB`: it passes the signal on, upon which workerd answers 503 at `/ready`, and
  `LEAVE_MS` later it kills the process and signs it out. A load balancer that takes longer than three seconds to notice needs a longer `LEAVE_MS`.
- **The container stays for four seconds more, where others are signed in.** As long as it is there, whoever still asks at its address hears at once that nobody is listening. Once the address
  is gone too, they hear nothing, and workerd waits five seconds for that: six of 200 people did. The others read every three seconds who is left.
- **Where nobody else is signed in, it goes at once.** Nobody is left to ask at its address, and the next one starts only when it is gone. `keeper.sh` asks the
  bucket who else is there, as it does in a building ([ADR 111](0111-one-server-in-a-building-has-a-store-too.md)), and stays where the bucket does not say. A
  single server that was given another image left people without an answer for 4.7 to 6.4 seconds before (16 restarts), and for 0.8 to 1.4 since, in 17 of 19. The
  two others took 3.1 and 8.9: in the longer one the bucket stood still for four seconds, from before the server ended, so the keeper waited for it for three and
  stayed for four more, as it always did. Of 11,482 saves made meanwhile none was missing.
- **The next one waits.** An instance that has just started has nothing loaded. If the other one leaves then, it has to load everything while everybody waits for it:
  that took five seconds. So whoever puts a new version in place gives each new instance ten seconds with its share of the requests before the next one leaves
  (in the simulated cloud: `docker compose up -d --no-deps --force-recreate --wait appd-east-a`, ten seconds, then `appd-east-b`).
- **What a new instance needs is there already.** `keeper.sh` asks each of its threads to load what runs here as soon as it has started it, so the first page there takes half a second. (Until ADR 109 the code of every
  component was in one object, the registry, 27 MB for our three applications, and whoever opened it had to fetch it all: the first people at a new instance waited for that, for 2.3 to 7.6 seconds, unless
  somebody kept it open.)
- **In a building it stays as it was** (ADR 87): its servers have one object between them, one thread each and no load balancers, and workerd hands that object over in a tenth of a second.
- **What we saw of workerd** (1.20261217.1 and 1.20261223.1). With four threads, the objects of the instance that was leaving were handed over within a second, but the other instance was still sent
  away by the old one for three to four seconds, up to 2,000 times for one object. With one thread it was sent away once for each, and then asked in the right place. Where
  in workerd that comes from we did not find out. Should a later version say something about it, take the `KILL` out of `leave` in `keeper.sh` and compare.

200 people in the simulated cloud, each of whom asks for something once a second; two instances with four threads, and a bucket that takes 45 ms for each answer; the longest that anybody waited:

| | Handing over: a page | a change | Ending at once: a page | a change |
|---|---|---|---|---|
| One of the two leaves | 3.3 to 5.9 s | 2.8 to 6.2 s | 1.5 and 1.6 s | 1.7 and 1.6 s |
| Each makes way for a new one | 15.3 and 15.4 s | 16.5 and 16.2 s | 1.8, 1.8 and 2.0 s | 1.7, 2.0 and 2.2 s |

(On the right the second row has all three: ended at once, ten seconds for each new one, and the registry kept open, as was needed then. On the left it has none of them.)

With 800 people, eight threads and some 930 objects in the one that left, it was 2.7 and 2.4 seconds. For comparison, a crash of the one that decides which versions run, ten times in a
minute: 3.9 seconds with that bucket, and 1.4 with one that answers at once. Nothing that somebody was told had been done was missing or there twice in any of these, nor
where the instances went from the old workerd to the new.

**How we know.** `acceptance/features/appd/cloud/production.feature` has every process make way for a new one while a store trades, and compares its books afterwards.
`node acceptance/cloud/crowd.mjs <app> --people 200 --pace 1000 --seconds 50 --during "wait 3; up -d --no-deps --force-recreate --wait appd-east-a"` says how long people waited.
