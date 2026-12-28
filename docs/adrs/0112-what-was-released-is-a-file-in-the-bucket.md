# ADR 112: What was released is a file in the bucket

Status: accepted, replaces the half of ADR 109 that is about builds

**In the context of** what teams release: the code of each version of a component, and the files of each web app. They are large, they never change, and every instance of appd reads them,
**facing** that each was a durable object of its own, in pieces of 1 MB, because we thought that workerd could not write files into a bucket. It can, since 19 November 2026,
**we decided for** workerd's own code for keeping files in an S3-compatible bucket, which is ours (workerd's name for that interface is R2, which some types in our code and the folder in the bucket have from there): a file for each, under the fingerprint of what is in it. On one machine it is on that machine's disk, in a cluster in the bucket that is there anyway. Where there are two regions, a follower
brings it into the other one's bucket before the list names it,
**and neglected** that the host writes into both buckets itself (workerd's interface knows no bucket but its own cluster's, so the host would have to speak S3 by itself, and know the keys of each kind of store), that the followers
keep these files on their own disks as they keep what objects write (a second kind of log, for things that are large and never change), and that the store copies them by itself, as S3 can (it may take minutes, and nobody says when it is done, so the
list could be in the other region before the file is),
**to achieve** that appd does this the way workerd does, that nothing more has to be operated for it, and that the files of a web app come out of the bucket when somebody wants them, and do not fill each thread's memory,
**accepting** that a release takes longer, and that what is released while a region is gone is in one region only until that one is back,
**because** nothing has to be decided about a file that is named by its own fingerprint, and deciding is what an object is for. Anybody may write it twice or copy it, and whoever reads it can tell whether it is right.

## Detail

`framework/host/src/builds.ts`, `framework/host/src/regions.ts`, `everywhere` in `framework/relay/src/upload.rs`.

- **Its name is the SHA-256 of its manifest and what came with it.** workerd refuses it under any other, and leaves alone what is there under that name. What is to run is checked again when it is read.
- **First the file, then the list.** Whoever is asked for a release checks it. Then the list says whether that name and version may be given to it, the file is kept, and only then is the version on the list. So a version that is there can be
  fetched.
- **What runs is made once.** A component's code is rewritten so that it counts its steps (ADR 89), which takes 6 ms, and 110 for one written in Go. That is done when it is released, for as much memory as most components have, and for another
  size by whoever needs it first. It is kept beside the build. What another version of appd made by other rules goes after a day.
- **A web app's files** are pieces of the one file, and are sent on as they come. Only its page stays in memory, for every address of the app shows that.
- **Releasing something again** brings back what the bucket has lost. It is also what data of an earlier appd needs: its list is as it was, and what it names is not in the bucket. `appd serve` does it for what is at its paths.
- **Old versions stay.** Each is a file, so they could be deleted one by one. Nothing does that yet.

### Two regions

workerd writes into the bucket of the region it is in. So the host asks the followers, who can reach both buckets, to see to it that neither lacks this file (`POST /v1/everywhere`). They keep nothing for it. One is asked, and the next as well once that has
taken a second or could not do it, for it may be in the region that is gone. What is made of a build is not brought over: the other region makes it again when it needs it.

- **Both regions are there**: a version is on the list once both have it. Losing one loses no release.
- **One is gone**: the first release waits for it, up to 14 seconds. Then it is on the list all the same, and so are those after it, without waiting. `appd publish` says `"everywhere": false`. The registry tries again every 15 seconds, and once
  the region is back it has all that it missed.
- **What that costs**: if this region is lost as well before the other is back, those releases are gone, though the list still names them. Everything else that was confirmed is with the third follower then. Releasing them again brings them back.
- **The application moves**, and the other region lacks something: whoever needs it has it brought over.

### With no connection

Nothing is different. A device has the code it runs, and does not ask the bucket. An edge server gets its components from the origin, as before.

### Measured

In the simulated cloud with a bucket that takes 45 ms for each answer and 64 ms between the regions, two instances with four threads, Hartwell's 44 components, as for ADR 109:

| | An object for each | A file for each |
|---|---|---|
| Both instances killed, some 1,200 builds: until a page is there | 3.4 to 3.6 s | 3.0 to 3.2 s |
| The first page at a new instance, nobody there before | 1.0 to 1.5 s | 0.8 s |
| The same ten seconds after it started | 0.5 s | 0.4 s |
| Releasing 1,032 builds, six at a time | 52 s | 75 s into one region's bucket; 104 s into both, when all three followers were still asked at once |

### For whoever runs it

What is larger than 8 MB is sent to the bucket in parts. If that is cut off, the parts stay, and cost something. Give the bucket a rule that removes them (`docs/deploying.md`).

**How we know.** `framework/host/builds.test.mjs`, `framework/relay/tests/follower.rs`, `features/appd/management`, `features/appd/independent-loading`, `features/appd/web`; and `features/appd/cloud/production.feature` for a region that is gone while
something is released, and for the one that is lost after it.
