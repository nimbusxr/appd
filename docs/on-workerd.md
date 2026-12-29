# What appd does itself, and what it leaves to workerd

**appd uses none of Cloudflare's services.** There is no account with them, and nothing is sent there. appd runs on
[workerd](https://github.com/cloudflare/workerd), an open-source program that Cloudflare publishes and that we run on our own machines. What
appd keeps is in our own S3-compatible bucket, at a cloud provider or on a server in a building; on one machine it is in a folder. workerd
can write files into such a bucket and read them. That part of it is called R2, after the storage service that Cloudflare sells. We use the
part of workerd, with our bucket, and not the service.

Where workerd has a way of doing something, that is the way to do it. These are all the places we found where appd does something itself
although workerd has a way of its own. There are 26. We looked on 26 December 2026, in workerd 1.20261223.1, the newest there was: its source,
its documentation, its open issues, and what came over from celld. What runs on phones and in browsers is left out.

- **Going: 7.** We do not need them, and three are gone already.
- **Kept for speed: 2.** We could do without them, and people would notice.
- **Until workerd can do it: 7.** Most of all the followers.
- **Staying: 10.** workerd has nothing for these, or nothing that fits. Most of all the second region.

## Going

What is done first stands first.

| | Where | What appd does | What workerd does | What it takes to go workerd's way | What that costs |
|---|---|---|---|---|---|
| 1 | What was released: `builds.ts` ([ADR 112](adrs/0112-what-was-released-is-a-file-in-the-bucket.md)) | Each version of a component was a durable object of its own | Has files in the bucket | **Done** | Releasing takes longer: 75 s for 1,032 versions instead of 52 |
| 2 | Two changes to workerd for speed, in `followers.patch` ([ADR 114](adrs/0114-one-alarm-does-for-all-the-changes-of-an-application-and-workerd-is-left-as-it-is.md)) | An object that woke did not ask the bucket whose it is. An alarm that came nearer was not written there each time | Asks, and writes | **Done.** 68 lines of code and 96 of tests have left the patch. One alarm for all the changes of an application, instead of sixteen, does the same | Fifteen writes to the buckets a minute while an application is in use, about $3.30 a month if that is day and night. After three quiet minutes a save takes 206 ms instead of 155 |
| 3 | Open connections: `watch.ts` ([ADR 123](adrs/0123-the-object-that-knows-what-open-pages-show-sleeps-while-nothing-happens.md)) | An object with open connections stayed in memory | It can sleep between messages, and the connections stay open | **Done** | Hardly any memory is saved: 145 KB for each open page instead of 156. A page that shows more than 16 KB of records reads more often |
| 4 | Stopping: `keeper.sh` ([ADR 107](adrs/0107-an-instance-that-leaves-ends-like-one-that-crashed.md)) | An instance of appd that is to stop is killed after three seconds, and others take its objects over | Hands them over one after another | **Later.** With four threads one object was sent away up to 2,000 times, and nobody knows why. Find the cause with workerd as it comes, report it, take the kill out | Somebody waits 3.3 to 5.9 s instead of 1.5 |
| 5 | Repairs in the patch that have nothing to do with followers | A save that failed because the bucket did not answer says "ask again". workerd's simulation breaks more things | It says "failed" | **Once workerd has them.** They have not been offered there yet | Nothing |
| 6 | Types: `Env` in `runtime.ts`, and over a hundred times `as any` | Written by hand, or left out | Its package, which we have installed, knows them all | **File by file.** The list of bindings stays by hand: nothing makes one from a `.capnp` file | Nothing |
| 7 | Our own tables: 30 `CREATE TABLE` | What is added later is added by hand | Has nothing for it. The usual way is a number in each database, and the steps from one to the next | **When a table next changes** | Nothing |

## Kept for speed

| | Where | What appd does | What workerd does | Without it | What to do |
|---|---|---|---|---|---|
| 8 | New records: `ahead.ts`, and a part of the patch ([ADR 58](adrs/0058-records-a-request-will-make-are-opened-before-it-gets-to-them.md)) | The bucket is asked for them before the request gets that far | Asks when they are first used | A cash sale takes 670 ms instead of 400 with a bucket that takes 100 | Look again once workerd has followers. 89 lines would go, and that part of the patch |
| 9 | Saying again what was said: `remembered.ts` ([ADR 106](adrs/0106-what-was-said-is-said-again-once-everything-behind-it-was-asked-again.md)) | Once all that is behind an answer was asked again | Can keep an answer for so many seconds, right or not | A thread gives 305 product pages a second instead of 1,883 | Keep it. Its 263 lines are in our own code and stand in the way of nothing |

## Until workerd can do it

| | Where | What appd does | What workerd does | Until when? | What goes then | What it would cost to go without |
|---|---|---|---|---|---|---|
| 10 | Followers in one region: `followers.rs`, most of the patch, `framework/relay` ([ADR 56](adrs/0056-durable-objects-on-s3-with-followers.md)) | A save is confirmed once two of three other machines have it on disk | Once the bucket has it, and was asked again whose the object is | celld had followers, and they did not come over. [Issue 9051](https://github.com/cloudflare/workerd/issues/9051) asks for them since 9 December; nobody has answered. The plan for the cluster ([8155](https://github.com/cloudflare/workerd/issues/8155)) reckons with them in one sentence | Most of the patch. What row 16 needs would have to be built on theirs | A cash sale takes 1,056 ms instead of 426 with a bucket that takes 30, and 3,031 instead of 670 with one that takes 100 |
| 11 | Signing out a process that died: `gone.rs` ([ADR 103](adrs/0103-whoever-saw-a-process-end-signs-it-out.md)) | Writes into workerd's own record in the bucket | Waits 20 s for its lease to end | "Not planned" ([9015](https://github.com/cloudflare/workerd/issues/9015)). Perhaps once an instance keeps its name when it starts again, which 8155 has for later | 38 lines | Somebody waits 26.5 s after a crash instead of 2.1 |
| 12 | Unloading components: `runtime.ts`, `LIMIT_MB` in `keeper.sh` ([ADR 59](adrs/0059-a-host-unloads-the-components-it-has-not-used.md)) | Asks those not used to end, and replaces a process that grew too big | Keeps all it ever loaded | [8469](https://github.com/cloudflare/workerd/issues/8469). Somebody offered a repair on 11 December; no answer yet | The counting and the numbered names | A process dies at about 115 stores |
| 13 | What a component may take: `limits.rs`, `limits.js` ([ADR 89](adrs/0089-a-component-counts-what-it-takes.md), [148](adrs/0148-a-component-that-was-given-more-lets-others-go-first.md)) | Has its code count its steps, and puts one aside now and then that was given many | Has no limit | No plan found | The counting, and the code kept ready with it | One component can hold a thread for good |
| 14 | How much comes in: `taken.ts` ([ADR 92](adrs/0092-a-host-takes-in-so-much-of-a-request.md)) | Looks how much it is before anything is read | Has no limit | No plan found | 42 lines | One request can fill the memory |
| 15 | Asking again when what was asked has moved: `again.ts`, and where it is used | Says 503, and the SDK asks again | Repeats a `fetch` that did not arrive, and not RPC, which is what our objects use | [9068](https://github.com/cloudflare/workerd/issues/9068). A repair was offered on 16 December ([9069](https://github.com/cloudflare/workerd/pull/9069)); no answer yet | Less than it seems: fewer people are told to ask again. That a change happens once stays ours | Whoever asks while an object moves is told that it failed |
| 26 | Whether all have the same key: `key.rs` ([ADR 131](adrs/0131-one-with-another-key-does-not-start-beside-the-others.md)) | One with another key than those that are signed in is not started | Each says that it is ready, and they refuse each other | Until `/ready` says so, or two keys count at a time. No plan found | 50 lines, and a file in the bucket | A mistyped key is seen only by people, as 503 |

`key.rs` reads who is signed in. `gone.rs`, `copy.rs` and `upload.rs` write files in workerd's own format, which it promises to nobody. Every new version can change it, and
the plan in issue 8155 says that it will. Of all these places they need the most care.

## Staying

| | Where | What workerd has | Why that does not do |
|---|---|---|---|
| 16 | The second region: a part of the patch, `home.rs`, `copy.rs`, `upload.rs` ([ADR 56](adrs/0056-durable-objects-on-s3-with-followers.md)), and `regions.ts` for what is released ([ADR 112](adrs/0112-what-was-released-is-a-file-in-the-bucket.md)) | One bucket. No plan for more was found | Nothing that was confirmed may be lost with a region. No bucket sees to that by itself: S3 and Google copy to the other region after they have answered |
| 17 | Changes that are made once, finished and undone: `changes.ts` ([ADR 41](adrs/0041-a-change-has-a-key-and-happens-once.md)) | Queues and workflows | A workflow is a new object for each change, and a new object waits for the bucket. For undoing it could be tried |
| 18 | What runs every so often: `clock.ts` ([ADR 78](adrs/0078-a-component-says-what-of-it-is-run-every-so-often.md)) | A timetable | It is fixed when the process starts. Components come and go while it runs |
| 19 | What every request goes by: `promised.ts` ([ADR 98](adrs/0098-what-everybody-goes-by-is-promised-to-stay-so.md)) | A key-value store | What it says may be 60 s old. After a release nobody may get the version before |
| 20 | Releases, and who may make them: `registry.ts`, `supervisor.ts`, `manage.ts` ([ADR 88](adrs/0088-a-host-is-managed-with-keys-at-a-port-of-its-own.md)) | `workerd deploy` | It is read when the process starts, and replaces a whole program. One component at a time, while it runs, is what appd is for |
| 21 | Counts and times ([ADR 76](adrs/0076-what-is-counted-is-counted-once-and-knows-what-was-split.md), [ADR 82](adrs/0082-how-long-an-answer-took-is-measured-by-whoever-gave-it.md)) | An interface to write counts to | There is nothing behind it |
| 22 | Assistants that a person let in, and secrets: `tools.ts`, `assistants.ts` ([ADR 62](adrs/0062-an-outside-assistant-is-let-in-by-the-person.md)) | The key-value store, and secrets out of the environment | What a person ended would count for another minute. The secrets are read when the process starts |
| 23 | A component's answer is read whole before it is sent | Streams | How much it is has to be known before anybody is told anything of it |
| 24 | An edge server's one object never sleeps: `server.ts` ([ADR 87](adrs/0087-an-edge-server-runs-the-device-host-inside-workerd.md)) | A setting for just that, `preventEviction` | It does: we use it |
| 25 | What a process may do: `framework/server/confined` ([ADR 90](adrs/0090-a-servers-process-has-only-what-it-needs.md)) | "Run it in a virtual machine or another sandbox" | It comes on top of that, for whoever does not |

In all else appd already goes workerd's way: records are facets with a database each, components come in through the worker loader, objects
call each other by RPC, and alarms, logs and traces are workerd's.

## What leaves our patch, and when

| Part of `followers.patch` | Goes |
|---|---|
| "Ask again", and the simulation that breaks more | when workerd takes them (row 5) |
| Followers in one region, shared by the threads; what was deleted leaves them too ([ADR 105](adrs/0105-a-record-goes-when-nothing-is-in-it-or-its-time-is-over.md)) | when workerd has followers (row 10) |
| A new object is claimed in one turn | with `ahead.ts` (row 8) |
| The second region | not in sight (row 16) |

Today that is 1,162 lines of code in workerd's files, 1,291 of tests, and `followers.rs` with 1,081.

## What was tried, and what was not

Tried with workerd as it comes, and floci 2.4.0 as the bucket. No speed was measured.

- **Connections that sleep**: the object left memory after ten quiet seconds, the connections stayed, also one that came in through the other
  process, and a message woke it. When its process is told to leave, the connections end, as they do now: whoever had one connects again.
- **Loading**: under a name whose first load failed nothing loads again as long as the process lives. A component that ended itself loads again
  under the same name. So the numbers in our names (row 12) are needed only where a load failed.
- **What the bucket is asked** before a save is answered, with one process. After 16 seconds, when the object had left memory, two things, the least there is: here is
  something new, and is the object still mine? After 160 seconds a third: whose is it? An alarm that comes nearer is one more each time.

To be tried before anything of it is taken on:

- workerd's files in a bucket at Google or Azure, where nothing of appd was tried.
- Whether every `as any` can go.
