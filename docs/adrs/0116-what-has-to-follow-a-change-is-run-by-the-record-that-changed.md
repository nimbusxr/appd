# ADR 116: What has to follow a change is run by the record that changed

Status: accepted

**In the context of** components that run when somebody asks them something, or every so often (ADR 78),
**facing** work that has to happen after the answer (a long job, something another system has to hear, a control plane that makes things as somebody wants them), while whoever changed the
record may die the moment after, so that nobody does what was to follow,
**we decided for** a line in the manifest that says which entrypoint is run after a record of a kind was changed, for the record's own host, which notes on its disk that a run is owed before it
stores the change, and for `again(seconds)`, with which a run asks for the next one:

```json
"entities": { "job": { "schema": 1, "after": "Advance" } }
```

**and neglected** functions that wait in their middle, a queue beside the records, an alarm that a component sets, and a run for each change that is told what was changed,
**to achieve** that nothing gets lost which has to follow a change, and that long work is many short runs, between which a machine may die, a version be released, and one be taken back,
**accepting** two small writes more for each run, that a run may come once more than there is something to do, and that what a node did while it was cut off is done once more at the origin,
**because** a record already has a disk, an alarm and one place where it is. What is to be run stands beside what it is about, and there is nothing new to operate.

## Detail

### What a team can rely on

- **After every change a run begins that sees it**, whatever breaks down meanwhile. Changes that come before it begins share it.
- **It is told which record, and not what was done to it**: `{ "kind": "job", "id": "7" }`. So it looks how things are, compares that with how they should be, and does what is missing. That is right too if
  it comes twice, or late. Kubernetes' controllers [are written like this](https://github.com/kubernetes/design-proposals-archive/blob/main/architecture/principles.md#control-logic), for the same reason.
- **One at a time for each record.** What is changed while one runs is followed by another.
- **Again until it succeeds**: after 2, 4, 8 seconds, and in the end every 17 minutes. A change in between has it run at once. Each failure is a line in the log.
- **What a run writes in its own record is followed by none.** Otherwise a run that notes how far it got would go on for good. If there is more to do, it says so: `again(1)`, up to 30 days. A change does not wait for that.
- **It is a change like any other** (ADR 104), done as nobody, with a name of its own: `after:main/job/7:1798272000000`. If what ran it died, it is gone on with under that name, and what it had done already is not done twice.
- **Emptying a record is a change, and so is that its time is over** (ADR 105). The record's host stays until the run after that is done.
- **Another version makes the next run.** If it says `after` no more, what is owed is forgotten. If the component is gone, the run waits for it to be there again. A run that has failed often is tried with a repaired version when its time comes, so after 17 minutes at most, or as
  soon as the record is changed.
- **Of a component that is split, the component itself runs it**: nobody asks, so there is nobody to be on a side.

### How it is kept

The record's host (`framework/host/src/entity.ts`) has one row: which run it is, when it begins, whether something was changed since, how often it failed. The rules are in `framework/core/src/after.rs`.

- **The row is on the disk before the change is.** Whoever dies in between has a run that finds nothing to do, and never a change without a run.
- **A run begins only when its number is on the disk.** Otherwise a process that dies right after would leave a record that has forgotten which run goes on, and it would begin another beside it.
- An object has one alarm. It is also needed for when a record's time is over, so it stands at whichever comes first.
- Eight of these runs go on at once in a thread, and the others wait: a thousand records may be changed in one moment.

### With no connection

**An enrolled node that is cut off does it by itself**: a device, or the server of a building. The work of a building does not stop because its line is cut. The rules are the same file, and what is owed is noted
in the same transaction as the change. A run is one transaction there too, as every request at a node is: one that fails leaves nothing behind, and is tried again after 2, 4, 8 seconds. While the node reaches
whoever decides for it, the server of its building or the origin, that one runs it. `"after": { "run": "Advance", "offline": "never" }` leaves it to the origin, as with `every` (ADR 78).

**When the line is back, the node sends both, the change and then the run, and the origin makes both.** The rule for the run is one sentence: *it counts as the run after a change that a node brought along, and any
other is dropped, because the origin makes its own.* So every change is followed by one run at the origin, and nothing counts twice.

- The origin makes it with the times and ids it had at the node, as it does with everything an enrolled node did (ADRs 27 and 34). A job that was made in the building keeps its id, and what somebody did with that job meanwhile still
  finds it.
- With the change the node says that a run comes. The origin then waits for it for 30 seconds at most. If the line breaks once more before that, it makes its own, and the one that comes later is dropped.
- What the origin was to run later (`again(600)`) is in the node's copy, with its time. If the line is cut by then, the node runs it, and so does the origin, as neither can know of the other. When the
  line is back the origin's counts. That is right if both come to the same, and they do if a run goes by how the record is.
- A change that the origin refuses changes nothing there, so the run that followed it at the node is dropped. If somebody has it carried out again later (ADR 127), the origin makes a run of its own.
- What a dropped run had made at the node goes with it: the origin's own makes it anew, with other ids, and what was done at the node with the old ones is refused. That happens where the line is cut within seconds of a
  change at the origin: the node's copy still says that a run is owed which the origin has made since. Both have the same in the end.

**Somebody's own phone or browser does not do it.** Nobody has said that its times and ids can be trusted, so the origin could not make the same of it. What they changed is followed once it has arrived.

**Together with `merge` it stays refused.** Such a record has no one place that decides about it: each node changes a copy of its own. So nobody could say that one runs at a time, and each would do the work. Whoever
needs both notes what there is to do in a record of a plain kind.

### What was neglected

- **Functions that wait in their middle**, as [Workflows](https://developers.cloudflare.com/workflows/) have them. After a machine died, the function begins at its first line again and skips what is done, so a new version has to take the same steps as the
  old one. workerd has them, marked as experimental. In a trial with two processes, one of which was killed, a step that was cut short was not gone on with within 90 seconds, since it waits for the step's own time limit (ten minutes, unless it says otherwise). The alarm of a record
  did it after 24.
- **A queue.** The message is written after the record. Whoever dies in between has changed something, and nobody hears of it.
- **An alarm that a component sets.** ADR 78 left it out because what is due would then depend on all that ever happened. `again` can only be said by a run, only for its own record, and the next change replaces it.
- **A run for each change, with what was changed.** They would have to be done in order, and all of them: one that fails holds up all the others.

### What it costs

One write with the first change that calls for a run, one when the run is over; none for changes that share it. On one machine a run begins about 20 milliseconds after the change.

### How we know

- `framework/host/after.test.mjs` plays random days of one record, with a disk, a clock, and processes that die at any moment. After each, every change was followed by a run that saw it, and no two ran at once; also when a node sends what it ran, and the line is lost in between. `SEEDS=4000` runs more of them. It was seen to
  fail with each of seven parts of this taken out.
- `acceptance/features/appd/after/`, with the test component `dominoes`: also with the host killed in the middle, a region lost, and a version replaced. `cut-off.feature` has
  the same at a device and at the server of a building: cut off, killed in the middle, and the line back at any moment.
- `examples/kubernetes` is made of it: six controllers, each run after its own notes.
