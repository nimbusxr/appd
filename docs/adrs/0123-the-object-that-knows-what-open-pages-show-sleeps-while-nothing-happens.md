# ADR 123: The object that knows what open pages show sleeps while nothing happens

Status: accepted, adds to ADR 99

**In the context of** open pages, which hear at once when something they show was changed. Each has a connection to one of eight objects of its application, and that object knows what the page shows ([ADR 99](0099-what-everything-passes-by-is-in-parts.md)),
**facing** that such an object stayed in memory for as long as one page was open, though workerd can let it sleep while the connections stay open,
**we decided for** letting it sleep. What a page shows is kept with its connection, and is there again when the object wakes,
**and neglected** keeping that in the object's database (every page that is read would be a write to confirm), and leaving it as it was,
**to achieve** that appd does this the way workerd does. It saves hardly any memory (below),
**accepting** that a page which shows more than there is room for with its connection reads again whatever is saved, once the object has slept, and that on a host with one thread and 1,000 open pages the first change after a pause is heard of about 40 ms later,
**because** all that has to outlive the sleep is what each page shows, and that is known when it was read.

## Detail

`framework/host/src/watch.ts`; `ctx.acceptWebSocket`, `serializeAttachment` and `ctx.getWebSockets` in workerd.

- **What is kept with a connection**: for each part of the page the records it was read from, with how many writes of each it had seen, and the version of the composition that made it. There is room for 16 KB, which is about 190 records.
- **A page that shows more** is told of every change in the application once the object has slept. It reads again, though it may show nothing of it, and never misses one. When it has read, the object knows again what it shows, until it sleeps the next time.
- **When it sleeps**: ten seconds after it has nothing to wait for. It waits for 20 seconds after each write in the application, and for 40 after a release. A page that was being read meanwhile may not have seen it, and has to be told once it says what it read. So the
  objects of an application in which somebody always saves something do not sleep.
- **When a client closes its connection** workerd does not answer it, as it does for one that keeps its object awake. So the object does (`webSocketClose`), or the client would wait until it gives up.
- **When its process ends**, or the application moves to the other region, the connections end, as before. The page connects again and reads again.
- **With no connection** a page hears nothing, as before. When it is back it reads again. The node of a device or a building tells the pages that are open there by itself, and has nothing to do with this object.

### Measured

1,000 pages open in the simulated cloud, each of which had read a product; two instances of appd with four threads each. Once with the code before and once with this:

| | awake all the time | sleeps |
|---|---|---|
| Memory of the two instances with no page open | 916 and 890 MB | 900 and 889 MB |
| After two quiet minutes | 956 and 1,003 MB | 934 and 996 MB |
| So each page takes | 156 KB | 145 KB |
| A change after these two minutes: who heard of it | all 1,000 | all 1,000 |
| Half of them, and the last, after it was saved | 69 and 72 ms | 66 and 70 ms |

Nearly all that a page takes is its connection, and that stays. When the application had moved to the other region all 1,000 pages connected again, and all heard of a change there, at once and after two more quiet minutes, the last after 73 and 70 ms.

Waking asks the bucket nothing: an object with connections stays the one its instance has, also while it sleeps (`has_clients` in workerd's `src/workerd/server/server/actor.rs`).

On one host here the object says so itself, in a line of its log that we added for the trial: with one thread and with four, all eight had left memory after 45 quiet seconds, and the next change loaded them again, with all their connections.
In the cloud it is the same, in the first region and in the other after the home had moved: with 200 pages open and nobody doing anything for 45 seconds, the next change loaded all eight again, with all 200 connections, and the last page heard of it 54 ms after it was saved.

**How we know.** `framework/host/watch.test.mjs` lets people open pages, read, change things, release and do nothing for minutes, in random histories with a clock of its own, some with reads that take 18 seconds; in the end everybody has to see what
there is. 3,000 of them held, and mistakes made on purpose were noticed. `features/appd/screens/screens.feature` has an open page that hears of a change after a quiet minute, which no scenario had, and
`features/appd/cloud/production.feature` one whose application moves to the other region meanwhile.
