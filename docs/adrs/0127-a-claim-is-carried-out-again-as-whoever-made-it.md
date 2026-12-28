# ADR 127: A claim is carried out again as whoever made it, once what was wrong is put right

Status: accepted

**In the context of** changes that people made with no connection, and that could not be applied when they arrived: refused, or broken down over eight times by a component with a fault (ADRs 26 and 118),
**facing** that nothing could be done with such a claim but to settle it: a component that was broken for more than two minutes cost everybody whose device came back in that time their work, and they did it a second time by hand,
**we decided for** letting whoever looks after an application say "again" of a claim. It then goes the way it came: the request as its node signed it, under the same id, through the same route, as whoever made it, and by the rules of that moment,
**and neglected** carrying claims out by themselves after each release, as a version that no longer breaks may still do the wrong thing with what is weeks old; making a new change of it, which could then be done beside the old one; and carrying it out as
whoever says "again",
**to achieve** that nobody has to do their work twice because of a fault that was not theirs,
**accepting** that a person has to say it, that whoever made it is no longer there to see what comes of it, and that a claim keeps all that its node sent until somebody has dealt with it,
**because** the request is still there, signed, and all that makes a change happen once however often it is sent was built already.

## Detail

`again` in `Finisher` and `replayed` in `framework/host/src/index.ts`, `begin` and `record` in `framework/host/src/changes.ts`, `again_as` in `framework/core/src/replay.rs`, `serving` in `framework/core/src/data.rs`, `not_their_claim` in
`framework/core/src/manage.rs`. `appd claims <app> --again <id>`, or `--again --component <name>` for everything that one component broke down over; `POST /_admin/apps/{app}/claims/{id}/again`.

- **It is the same change.** A claim that is said "again" of is begun anew from the start, under its id, in the one step in which it is seen that it is still a claim. If two people say it at once, or the node sends it meanwhile, there is one run, and the
  others hear what that came to. A node that had not heard yet that it became a claim is told to ask again while a run has just begun, and then hears what it came to. (If a run takes longer than a second it may still hear that it is a claim.) One that was told already is not told again: whoever stands
  there was told that it is with a person.
- **As whom.** As whoever was asking when it arrived, by the session it came with; or, where that session was over, as whom the origin had vouched for on that node (its grant). Where only the node says who it was, it stays held: whoever has a device could otherwise
  have anything done in anybody's name, if only somebody says "again" often enough. It comes with no session, like what an assistant does for a person (ADR 61), so a component that answers a condition is told the account and the device, and no session.
- **By the rules of that moment.** The conditions are asked again. What somebody's own device showed is checked again, as of when it was used. What was done on a device that the operator has removed since stays refused. What it came to is written down with the claim, whatever it is.
- **Once is enough.** A component that breaks down over it again makes it a claim again at once, not after eight times: there is nobody who sends it in the meantime.
- **In which order.** One after the other, in the order in which they were made. Of a single one it cannot be said whether an older one has to go first: only the device knew what each of them touched.
- **What was counted at an enrolled node** stays counted there, as it did when the change became a claim (ADR 48). It is not counted a second time.
- **What is kept.** With each claim the headers that its node sent, without the session, and what was given to it (the time, ids) for as long as it is a claim. Nobody is shown the headers. What was said to the component that says who people are (a PIN) is not kept, and
  such a claim cannot be carried out again; nor can one from before this version, nor one that was made at the origin and was half done when a process died.
- **A team's key** (ADR 88) can say it of what its own component refused or broke down over, and is shown those claims without who asked for what: the id, how it ended and why, and when. A held claim is about who somebody is, and stays an operator's.

**How we know.** The tests of `again_as`, `serving` and `not_their_claim` in the core, `framework/host/changes.test.mjs`, and `features/appd/offline/again.feature`.
