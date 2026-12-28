# ADR 105: A record goes when nothing is in it any more, or when its time is over

Status: accepted

**In the context of** records that components keep, one durable object for each bag, session or conversation,
**facing** that none of them ever went: not one that a component had emptied, not a bag from a year ago, and not even one that
somebody had only looked for, since appd wrote down whose it was with the first question,
**we decided for** a record that goes, with everything that was ever kept of it, when its component has deleted everything in it, or so
long after its last change as its team says in the manifest (`"keep": "30d"`), and for writing nothing down for somebody who only looks,
**and neglected** a job that goes through all records every night (it costs the more the more there are, and nobody knows them all), a
button that deletes a person everywhere (only the application knows what is a person's), and an end for every kind by default (a team that
says nothing would lose what it has),
**to achieve** that what is stored grows with what is going on, and not with all that ever was,
**accepting** that it is not gone at once: a day may pass, because until then the last change can still be sent again,
**because** a component already says all there is to say about it, when it deletes, and only the team knows how long a bag is worth keeping.

## Detail

### What a team does

- **Deletes what is in the record** (`state::delete`), as before. When nothing is left, the record goes.
- **Or says how long a kind stays** after its last change:

  ```json
  "entities": { "loan": { "schema": 1, "keep": "30d" } }
  ```

  `"90s"`, `"10m"`, `"6h"` or `"30d"`. Left out, it stays for good. It is what the components say that implement the kind when the time comes, whatever they
  said when it was written; where versions run side by side, the longest holds. Looking does not put it off. A record goes a little later than said, by a
  tenth or an hour, whichever is less, and never earlier: so a busy record notes only now and then that it changed.
- **Records that are settled by merge have no end** (ADR 31), and appd refuses a manifest that says so: a node that is cut off may be writing to its copy of one, and
  would bring it back. For the same reason one stays when it was emptied.

### When it goes

- **26 hours after the change that emptied it.** Until then the change can be sent again, and what its operations said is remembered beside the record
  (ADR 41). Without that, it would be done a second time, to a new record. What only a look wrote is not remembered: a record that one emptied goes at once.
- **At its end, if that comes sooner, everything the component stored is deleted**, and the rest after those 26 hours.
- **Nobody waits for it.** The record wakes itself (`alarm` in `framework/host/src/entity.ts`); whether its time is over is decided in
  `framework/core/src/entity.rs` (`fate`). What is said to it from then on begins a new one.

### What goes

- Its component's database and the host's own, whose it was, what its operations said, and what was to wake it. Followers (ADR 56) forget what they have of it, and
  delete in both regions' buckets every file that has anything from before. So does workerd itself, where there are no followers.
- **The followers' own logs** let go of it within half a minute, and as soon as both regions have what else is in the same file: a follower begins another file that
  often, and a file goes whole once nothing in it is needed.
- **Five minutes later once more.** A follower that was cut off may put something of it into a bucket after everybody else has cleaned up; one that is late looks
  first whether anybody still reads it, but it can be late by up to two minutes without knowing. If nobody has used the record since, everything
  is deleted a second time. The same catches a process that ended, or a bucket that failed, at the very moment a record was put away.
- **On a device, with its next copy.** The origin gives it an empty one, or none, and the device deletes what it had, with what the origin had signed of it. What a node deletes it
  overwrites, always (`secure_delete`): that takes a thirtieth more of the time of a write. What was done with no connection to a record that went meanwhile begins a new one.

### Nothing for somebody who looks

- Whose a record is, is stored with the first thing that is stored in it, and not with the first question. A new record thereby waits once for the disk instead of
  twice.
- What is left is workerd's own: whichever object it opens, it says in the bucket who has it (`leader.json`, 246 bytes). A bag that somebody only looked for took 740
  bytes before.

### What it costs

- A record with an end has one alarm: one small file more in the bucket for as long as it is there. One without has nothing.
- One that goes is put into each region's bucket once more, empty, and each file from before is deleted there. Five minutes later the same again.
- **What stays of it** is 308 bytes in the region where it was at home, and 104 in the other: that name tag, without which a process that was cut off could take the record
  for its own, and a start that says that there is nothing.

### What stays longer

- **What a component deletes in a record that stays** is not to be read any more by anybody who asks appd, but its bytes are in the buckets until the record has been written
  to so much more that they are used for something else. What has to be gone for good on some day gets a record of its own.
- **What a building's servers held of it** (ADR 87) goes from what they work with, and is overwritten there. But they keep everything they hold in one durable object, and that one
  stays: in the building's own store the older bytes are there until as much again has been written as the servers hold, when workerd puts the whole there anew.
- **What people asked for** is in the list of changes, whole for 28 hours (ADR 104), and on a device in its list of what was done there with no connection, for thirty days.
- A bucket that keeps old versions of its files keeps these. One that lets nobody delete is asked five times within half an hour, and not again.
- If a request that nobody repeats is cut off in the moment between "whose it is" and the first thing stored, 200 bytes stay that say which component had it.

**How we know.** `framework/host/entity.test.mjs` runs the host's side and the component's with a disk and a clock of their own: random histories of one record, in which
the process may end at any moment, how long a kind stays changes, versions come and go, and several ask at once. A record never goes early, never in part, always
in time, and each change is made once. 60,000 of them ran while this was built, and found two mistakes; each of thirteen safeguards, switched off, is noticed.
workerd's own simulation of failures looks, at the end of each history, for what was deleted in every file of every bucket: 18,000 of them with followers in two regions, with
followers in one, and without. `framework/relay/tests/follower.rs` and `framework/edge/src/store.rs`: a follower, and a device's files.
`acceptance/features/appd/durable-state/going.feature`: on a running host, on a device, and in the simulated cloud, where a word that was in a record is looked for in both
regions' buckets, with the followers and on every process's disk.
