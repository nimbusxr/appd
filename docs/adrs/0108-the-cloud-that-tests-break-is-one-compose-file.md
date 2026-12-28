# ADR 108: The cloud that tests break is one Compose file, and a scenario is written in its steps

Status: accepted; what becomes of a cloud that was lent is superseded by ADR 136

**In the context of** tests that need a whole cloud, two regions of it, and that break it in many ways side by side,
**facing** that all of this was done by some forty scripts of our own: one that did what Docker Compose does, in 700
lines, and one for nearly every situation a scenario needed, so that a scenario said "run this script" and nobody but
its author knew what was tested,
**we decided for** one Docker Compose file that is the cloud, through which nearly everything is done to it, and for
axx's own steps in the scenarios; a program of ours only for what neither has a word for,
**and neglected** a program that starts and looks after the containers (it lent them on from one test to the next, which
saved five seconds each time and took half of its lines), steps of our own in axx (they are Go, compiled into it: one
kind of script for another), and one cloud that all scenarios break one after another,
**to achieve** that whoever knows Compose and can read a scenario sees what is started, what is broken and what is
looked at,
**accepting** that this cloud has no name servers of its own any more and one cell instead of several, and that each
scenario that breaks something waits eight seconds for a cloud,
**because** what everybody knows already does not have to be explained, or kept working.

## Detail

- **The file** is `acceptance/cloud/compose.yaml`; its README says how to lose a server, a zone or a region's lines
  with `docker compose` alone. The same file is started several times side by side, each with a number: its addresses and
  its ports follow from that.
- **Where it is at home** the entry finds out as a DNS service with health checks does: it asks each region whether it is
  at home. Before, three name servers did (ADR 39 had them decide it, which followers have done since ADR 56).
- **A cloud of its own** is lent by `own.mjs`. The application is asked at the same address as all the others, because the
  entry of the shared cloud leads there who asks for it: a scenario is the same whether it runs in a cloud of its own, in the
  shared one, or against one process. It goes once nobody has asked it anything for eight seconds, and the next one starts
  while it is being removed: each of thirty scenarios held one of the few places for half a minute longer than it needed it.
  Where all that matters is that what runs an application dies and comes back, `--process` lends it one process instead
  (`appd serve`), at the same address and for as long: that is there in two seconds, and waits for no place among the clouds.
  What a cloud does when a process dies has its own scenarios, so another of it proves nothing more.
- **A script serves several scenarios, or it goes.** What one scenario needs is written in its steps. What several need, such
  as "ask until it says so" or "kill what runs this while it answers", is a verb of `acceptance/helper.mjs`; a situation that
  many start from is in `acceptance/scenes/`.
- **What is a program still**, because it compares or measures: a store that trades while a region is lost, and its books
  (`trade.mjs`); a crowd (`crowd.mjs`); where a deleted word is still written (`holds.mjs`); three servers in a building that
  are broken while people work (`edge-servers.mjs`).
- **What the program had and this has not**: name servers, several cells in one cloud, and giving up a follower for good. No
  scenario used the last two.
