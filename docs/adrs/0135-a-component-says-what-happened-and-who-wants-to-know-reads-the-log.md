# ADR 135: A component says what happened, and whoever wants to know reads it in the log that is written anyway

Status: accepted

**In the context of** other systems of a company, which want to hear when something happened in an application: a loan was begun, a book came back,
**facing** that a component which tells them itself does so before the change is over or after it. Then they hear of what came to nothing, or never hear of what was done,
**we decided for** one line in the component, `event("loan.returned", &loan, json!({ "book": book }))`. appd keeps it in the same step in which it writes down that the change is over. workerd sends every step to the bucket anyway: who wants to know
reads it there,
**and neglected** that a component asks the other system itself (`outside`, ADR 53: whoever waits for the answer waits for that system too, and it has to be up), that a record keeps the event in a table of its own (a change may be made of several
records and be undone; and there are as many records as there are loans, of which nobody could say which one to look at), reading out of the log what changed in the records (between two pieces only the last state of each page is in it, and it would show
others what a component keeps to itself), and that appd sends the events on itself (then it has to know where to, and the application does that work),
**to achieve** that an event and its change are both there or neither, and that nobody who uses the application waits for anybody who listens,
**accepting** that whoever reads the log goes by the form of workerd's files, which is written down in its source and promised to nobody, and that without a bucket there is nothing to read,
**because** the list of changes is the only place that knows of every change whether it came to something, once, however often it was run. Counts are kept there for the same reason (ADR 76).

## Detail

- **What a component says**: what happened (`loan.returned`, 1 to 100 letters, digits, dots, - and _), to what (the same key for all that happens to one thing), and what there is to say of it, as JSON, 64 KB at most. One request tells of 100 events at most. That is all others
  hear: nothing is taken out of its records, and nothing of who sent the request.
- **Nobody waits for it.** A component goes on as soon as it said it. The host is told with the next thing that the component asks, or with its answer (`invoke` in `framework/host/src/shim.js.txt`). What cannot be told so (it has no key, or is too long) ends the component
  then, and whoever called it is told why.
- **Only a change has events.** A request that only looks is refused one, and so is an entity's operation (the component says it, before or after) and what is undone: what it undoes was told to nobody.
- **Where they are**: the table `events` in each of an application's sixteen lists (`framework/host/src/changes.ts`), under a number that goes up by one and is never given twice. Whoever finds one missing came too late. They stay for 28 hours, as the change does.
  Of the last one its number stays, for the next to go on from. A counter beside the table (SQLite's `AUTOINCREMENT`) would be one more page to write for every change. Each says which application it is of: all lists are in one bucket, and one connector reads those of every application.
  The table's name and columns are what others go by, and stay as they are.
- **In no promised order.** Which of the sixteen lists has a change is decided by the change's id, not by what it was about. So two events about one thing may be in two lists, and with followers each list's file is in the bucket at another moment, up to 13 seconds late: in one of 96
  runs four changes of one record were read as 3, 4, 1, 2. The key says what an event is about, and nothing of when. Which is newer the record knows: it does one thing at a time. A component that wants to tell others lets it count its changes, and says the number in the event.
- **How often**: once in the table. Whoever hands events on may do so twice where they are stopped half way: the id is the same.
- **When a host dies** between the answer and the news that the change is over, somebody finishes the change after 15 to 32 seconds, and its event is there then (it says in `at` when it happened). So both are there, or neither: shown with random histories in which whoever runs a change, or has the
  list, dies at any moment (`framework/host/changes.test.mjs`).
- **One exception**: a sign-in or a new account whose host dies on the way may be there without its event. What is said to a scope's identity component is not kept, for there may be a password in it, so nobody can finish it. Whoever asked was not answered then: there the answer waits until its events
  are kept. Whoever sends the same again has it told as well: it is missing only where somebody gives up.
- **With no connection** a component says the same on a device or in a building that is cut off, and nothing comes of it there. When the change arrives, the origin runs it and keeps what it says: once, also if the device sends it again. `at` is when it was made there. What the origin refuses, or
  holds until somebody has looked at it, is told when it is carried out, or not at all.
- **A new name in the SDK can stop a component from compiling**: one that takes in all of the SDK and all of a library of its own (`use appd::*; use kubernetes::*;`), where that library has an `event` too. It then says which one it means: `use kubernetes::event;`.
- **appd has no word for who listens**, and nothing to do with Kafka. `examples/kafka/connector` is an example of one that listens: it hands on to Kafka what it finds in the bucket. What is said of it below is the example's, and nothing that appd promises.

### With the example's connector: what was broken, and what became of it

Eight people bought things in the retail store without a pause, in a cloud with two instances in one region (`acceptance/cloud`), while something was killed. Whoever got no answer sent the same again. Afterwards every order that somebody was told of was looked for in Kafka, with its payment.

| | Orders | Missing | Twice, with the same id | One thing under two ids |
|---|---|---|---|---|
| Kafka Connect killed 3 times | 712 | 0 | 662 | 0 |
| Both brokers away for 20 seconds | 401 | 0 | 0 | 0 |
| An instance killed as soon as somebody was told that they had bought something, 10 times | 1,738 | 0 | 0 | 0 |
| An instance killed at any moment, 10 times | 1,921 | 0 | 0 | 0 |
| Kafka away for 12 seconds, and meanwhile both instances and Kafka Connect killed | 414 | 0 | 0 | 0 |

All were in Kafka within 20 seconds of the last purchase, the 6 to 9 that it takes to read them included. That so many come twice is Kafka Connect's: every ten seconds it writes down how far it is, and begins there again.

Once the brokers had exchanged their addresses when they came back. Then Kafka Connect did not find its way to them in two minutes; started again it had everything, and nothing was missing. With an address of its own for each broker it went on by itself.

The exception was tried with a component that tells of new accounts, and an instance killed 6 times. Of 268 accounts whose people asked again none was missing. In 12 more deaths nobody asked again: 76 people were told nothing, 28 of them have an account, and of 20 accounts nobody heard.

### Not from a follower, and not in two regions

With followers (ADR 56) the bucket has a change up to ten seconds later, and the bucket of the region may have what no other region has confirmed yet. If that region is lost just then, somebody was told of an event that the application does not know any more. What reads
the log is therefore for an application in one region, without followers. For the other case the events would have to be read where it is known what counts: that is not decided.

### What it costs

A change without an event does nothing more than before. One with events is told of them in the step that says it is over, which is written anyway:

| 100 changes of a small component, one after the other | No event | 2 events each | 100 events each |
|---|---|---|---|
| Files written to the bucket | 217 | 217 | 219 |
| Files read from it | 205 | 202 | 202 |
| Written into the log of the lists for one change, packed | 2.3 to 4.0 KB | 4.0 to 5.4 KB | 9.6 to 11.1 KB |
| Somebody waits longer, by the median of 3,000 pairs | −0.11 ms (−0.13 to −0.09) | −0.10 ms (−0.11 to −0.08) | 1.31 ms (1.30 to 1.33) |
| Processor's time more, 16 at once | | 0.01 ms (±0.43) | 1.90 ms (±0.61) |

The first column of the waiting compares two kinds that are alike: what the order of the questions does is as much as that. So one event takes about 0.01 ms of whoever waits, and 0.02 ms of the processor. A component is charged some 0.3 million steps for it, of the 2,000 million that it has.

A purchase in the retail store tells of two events. It takes about 50 ms of the processor and 130 ms of somebody's time where 16 buy at once. We compared 3,840 with events and as many without, in the same rounds, beside as many of a third kind that is like the second.
The events added −7.9 ms (−24.5 to 9.9) and the kind that is alike −3.8 (−20.5 to 12.9): on a Mac on which other things run nothing smaller can be seen that way. So what we go by is the table.

The example's connector asks the bucket for one list a second, whichever number of applications there is, and for a file or two where something is new. For 50 applications that is some 40 to 65 dollars a month at Amazon's prices: worked out and not measured.
