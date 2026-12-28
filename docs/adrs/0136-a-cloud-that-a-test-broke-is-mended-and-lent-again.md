# ADR 136: A cloud that a test broke is mended, and lent to the next

Status: accepted, changes 108

**In the context of** the tests that kill what applications run in, forty of 808, each of which gets a cloud to itself (ADR 108),
**facing** that such a cloud was thrown away after each of them: of 879 containers that a full run started, 787 were for these, and each time
it took half a minute, and 36 seconds of a processor, until one could be used,
**we decided for** undoing afterwards what was done to it, and lending it to the next,
**and neglected** throwing them away, as ADR 108 had it (there, lending one on had saved five seconds each time: a cloud was there in eight, on a
machine that did nothing else), more than five at a time (this machine knows too few network addresses), and emptying their buckets for each test,
**to achieve** that the tests are over sooner, because the machine has less to do,
**accepting** that a test finds in its cloud what others stored there, as it does in the one that all the others share,
**because** what is broken there is always the same few things, and each of them can be undone and looked at.

## Detail

`mended` in `acceptance/cloud/own.mjs`.

- **What is undone.** Servers that were added are removed, what was stopped goes on, a region has its lines again, and the cloud is at home in the east. The applications of that test run nothing any more.
- **When it is well.** Both servers in the east are ready, and each of the three followers says that it is at home there and that no bucket waits for anything. That is asked before it is given back, and once more before it is lent.
- **When it is not.** What is not well within a minute is removed, and the next test starts a new one. The same holds for a cloud that has had one of the applications it is wanted for: its records are still there.
- **When they go.** All of them with the cloud that everybody shares, and one that nobody wanted for four minutes: it takes a tenth of a processor while it stands there, so by then it has cost nearly as much as a new one.
- **What it brought.** These tests alone, twelve at once, in three different orders: 451, 501 and 540 seconds before, 376, 381 and 373 since. Before, 41 or 42 clouds were started for them, since then five, and none of these had to be given up; 733 to 750
  containers before, 124 since. To be lent one that stands there takes a second. To mend one takes 4 to 7 seconds, and 20 where it had moved to the other region.
