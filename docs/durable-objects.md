# Durable objects: which rules appd keeps, and how

Every record of a component is a durable object of its own, and so is much of what appd keeps for itself. Whoever writes a component finds
how to choose records in the guide [Choosing your records](src/content/docs/guides/records.md). This note is for whoever works on appd: what
Cloudflare, who invented durable objects, recommends ([sources](#sources)), what appd does of it and which test holds that, and where it does something else.
It is their advice that we take, and none of their services: appd runs on [workerd](https://github.com/cloudflare/workerd), which is open source, on our own machines.

## What appd sees to

| Recommended | What appd does | Shown by |
|---|---|---|
| Nothing that every request needs may be one object: no routine request waits for a shared one that manages things | Which version of each component runs is decided by one object, the supervisor. It promises for how long that stays so, and a thread goes by that for every request it has ([ADR 98](adrs/0098-what-everybody-goes-by-is-promised-to-stay-so.md)) | `framework/host/promised.test.mjs`, and `crowd.mjs --releases` |
| About 1,000 requests a second for one object, at most | What every change passes by is in sixteen parts, what every screen passes by in eight ([ADR 99](adrs/0099-what-everything-passes-by-is-in-parts.md)) | `crowd.mjs` |
| Send together what can wait 50 ms | Who watches what, and what was written, is told together twenty times a second | `features/appd/screens` |
| Asking again: later each time, at a moment of one's own | So do the host and every SDK for apps | `sdk/web/test/screen.test.mjs` |
| Objects that ask each other do not wait for each other for good | A record does nothing else while it asks another one, unlike Cloudflare's, so appd has to see to it: a request that comes back to a record it is in is refused, and of two that cross one gives way ([ADR 119](adrs/0119-a-request-that-comes-back-to-a-record-is-refused-and-of-two-that-cross-one-gives-way.md)) | `framework/host/crossing.test.mjs`, `features/appd/durable-state/circles.feature` |
| Do not ask an object again that says it has too much to do | The answer is `503`, `BUSY`, and says to come back in five seconds. An SDK waits at least that long | `sdk/web/test/screen.test.mjs` |
| Built for being shut down at any moment | Each change has a key and is run until it is done once. The tests kill processes, zones and regions | `features/appd/recovery`, `features/appd/cloud` |
| Tables with an index for what is looked up | Nothing that grows is read whole | `framework/host/tables.test.mjs` |
| Its own storage only, and SQLite | Each record has a database that no other component can open | `features/appd/durable-state` |
| Alarms only while there is something to do | While people change something, the application's clock looks every 15 seconds whether something was left half done, with one alarm for all sixteen lists of changes. An hour or so after the last change it stops ([ADR 114](adrs/0114-one-alarm-does-for-all-the-changes-of-an-application-and-workerd-is-left-as-it-is.md)) | `framework/host/clock.test.mjs`, `features/appd/recovery/once.feature` |
| Each object schedules its own work, and sets the next alarm itself: one that [failed six times](https://developers.cloudflare.com/durable-objects/api/alarms/) is not tried again | What has to follow a change is run by the record's own alarm, which stands at whichever comes first: that, or the end of its time. A run that fails is no failed alarm: the record notes when to try again, without end ([ADR 116](adrs/0116-what-has-to-follow-a-change-is-run-by-the-record-that-changed.md)) | `framework/host/after.test.mjs`, `features/appd/after/after.feature` |
| Delete what nobody needs, all of it, alarms too | A record goes when it was emptied or its time is over, from every place it was ever in ([ADR 105](adrs/0105-a-record-goes-when-nothing-is-in-it-or-its-time-is-over.md)) | `framework/host/entity.test.mjs`, `features/appd/durable-state/going.feature` |
| Let an object with open connections sleep | The one that knows what open pages show sleeps while nothing is saved in the application. What each page shows is kept with its connection ([ADR 123](adrs/0123-the-object-that-knows-what-open-pages-show-sleeps-while-nothing-happens.md)) | `framework/host/watch.test.mjs`, `features/appd/screens` |
| Number the form of what is stored, and bring an object up to date when it is used | Each record keeps the number of the form it was stored in, and each version says which it can read. One that cannot read every form there ever was is refused before anything changes, also when somebody goes back to it ([ADR 120](adrs/0120-a-version-runs-only-where-it-can-read-all-that-may-be-stored.md)). What is brought up to date, and when, is up to the component: [how to do it](src/content/docs/guides/records.md#storing-it-in-another-form) | `features/appd/durable-state/forms.feature` |
| Keep nothing for somebody who only asks | What an assistant asked for is kept once a person allowed it, and goes when its time is over ([ADR 62](adrs/0062-an-outside-assistant-is-let-in-by-the-person.md)) | `framework/host/assistants.test.mjs`, `features/appd/assistants/sign-in.feature` |
| An object has what is decided about, and not the large contents | The registry is a list. What was released is in the bucket, under the fingerprint of what is in it ([ADR 112](adrs/0112-what-was-released-is-a-file-in-the-bucket.md)) | `framework/host/builds.test.mjs` |
| What has to be over at once asks a small object of its own | Each request of an assistant asks the object of the person who let it in ([ADR 109](adrs/0109-every-build-has-an-object-of-its-own-and-so-has-each-person-with-assistants.md)) | `features/appd/assistants/sign-in.feature` |
| State in memory only where nothing is lost with it | What an enrolled machine is to ask a system outside waits in a small object of that machine's own, which writes nothing down: the machine asks what there is, again and again, and a question that changes something is noted with its change before the machine is given it | `framework/host/outside.test.mjs` |
| Heavy work in no object that others share | A release is read and checked by the thread that was asked, before the list hears of it | `features/appd/management` |

## Where appd does not do what is recommended

- **Our own tables have no numbered versions.** No release has changed one so far. The first that does has to bring what is stored into the new form by itself, and needs them.
- **How many parts there are is fixed.** Another number would mean moving what is there.

## The rest of the host

Around the objects there is what workerd calls a Worker: the code that takes a request, asks the objects and answers. It has rules too.

| Recommended | What appd does |
|---|---|
| Nothing about one request in a variable that outlives it | What a module keeps is known by a name of its own (a composition, a build, a session's token) and has a time or a size at which it goes |
| Every promise is waited for, handed on, or given to `waitUntil` | So it is. What several requests wait for together is given to it too, or it would end with whoever asked first |
| Look how large something is before you read it whole | Nothing that comes from outside is read before somebody looked ([ADR 92](adrs/0092-a-host-takes-in-so-much-of-a-request.md)) |
| Send on what need not be read whole | A web app's files are sent on as they come out of the bucket ([ADR 112](adrs/0112-what-was-released-is-a-file-in-the-bucket.md)). What a component answers is read whole: how much that is has to be known before anybody is told anything of it |
| Ids and tokens from the runtime's own cryptography | All of them. `Math.random` only spreads when things are asked again, and what goes to which part |
| Compare secrets so that the time it takes says nothing | Signatures and codes are compared in the core, by libraries that do |
| Logs as JSON, and never with a secret in them | A line of JSON each time, with the application and the component it is about (`framework/host/src/logs.ts`). Never a request or a configuration |
| Traces | workerd's own, with the application's words in them, to wherever `OTEL_EXPORTER_OTLP_ENDPOINT` says |
| A current compatibility date | Set anew when we move to a new workerd (`framework/host/workerd.capnp`) |
| Say why something failed, never let it pass by itself | Every error has a code and a status |
| Tests in the runtime itself | The scenarios run against workerd, alone and as a cluster. Only what needs a clock of its own runs outside it |

Not so: **the types of what the host is bound to are written by hand** (`Env` in `framework/host/src/runtime.ts`), for nothing makes them from workerd's configuration. A binding that is missing shows when the first
scenario runs. And of what workerd brings besides, appd uses its files in the bucket, and neither queues nor workflows nor the key-value store: a change that is left is finished by the objects it is written down in
([ADR 41](adrs/0041-a-change-has-a-key-and-happens-once.md)). [What appd does itself, and what it leaves to workerd](on-workerd.md) says why.

## Sources

Cloudflare: [Rules of Durable Objects](https://developers.cloudflare.com/durable-objects/best-practices/rules-of-durable-objects/),
[architecture](https://developers.cloudflare.com/durable-objects/best-practices/architecture-guidance/),
[storage](https://developers.cloudflare.com/durable-objects/best-practices/access-durable-objects-storage/),
[errors](https://developers.cloudflare.com/durable-objects/best-practices/error-handling/),
[connections](https://developers.cloudflare.com/durable-objects/best-practices/websockets/),
[limits](https://developers.cloudflare.com/durable-objects/platform/limits/),
[Workers](https://developers.cloudflare.com/workers/best-practices/),
[Workers that are loaded while others run](https://developers.cloudflare.com/workers/runtime-apis/bindings/worker-loader/). Read on 25 December 2026.
