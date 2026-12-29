# ADR 134: A change is tried anew only once its last try is undone, and nobody is known to be at it still

Status: accepted, adds to 53

**In the context of** a change that came to nothing and is tried anew: somebody has to sign in first, a component broke down over what a node sent, or a person has a claim carried out again. The next attempt is given the same time and
the same ids as the last one (ADRs 41 and 46),
**facing** that two runs of one attempt can be under way at a time, and only the first to come to nothing said what is to be undone. What the other had done stayed: a card charged, something taken off a count. And had it been undone
whenever it was heard of, that would have undone the next attempt, which has the same ids,
**we decided for** three things. Every run hands over what it promised to undo, whenever it ends, and if its attempt came to nothing it is undone. The next attempt begins only once all of that is undone and no run of the last one is
known to be under way; until then the answer is "ask again". And a run that is heard of later than that is a claim for a person, and undoes nothing by itself,
**and neglected** undoing late as well (that cancels what stands), new ids for each attempt (a node has shown the first ones to somebody already), and writing down each promise when it is made,
**to achieve** that what stands was done once and all else was given back, or a person knows of it,
**accepting** that a change whose last try cannot be undone is not tried anew meanwhile, that a change which breaks down each time is run up to eight times where one of its runs died, and that somebody has to look where it cannot be known how far that one got,
**because** the object that has the change hears of every beginning and every end anyway: an ordinary change reads and writes there as much as before.

## Detail

`begin`, `unsettled`, `over`, `gone` and `alarm` in `framework/host/src/changes.ts`, `owed` in `framework/host/src/outside.ts`, `undone_as` in `framework/core/src/outside.rs`.

- **Who waits.** Not whoever presses a button again: a change that broke down was answered with that, and to press again is another change. It is a node that sends what was done with no connection, somebody who signed in and sends the
  same again, and a person who has a claim carried out. Where the run said itself that it is over, as it does whenever its process lives, they wait for the undoing and for nothing else.
- **How long.** For a run that was not heard of since: 17.8 seconds after it began or last asked a system outside, which it says each time. That is the longest it can be silent over one of each: 8 s for an answer, 0.8 s before it asks again, 5 s of
  sleep, and 4 s for the most steps one may be given. After a restart, the object counts from when it is there again. It is no proof: a run that does more than that in a row is heard of too late, and is a claim. In 4000 random histories, in
  which runs die, stop and dawdle far more often than they do anywhere, 1593 changes were tried anew, 727 of these waited for a run, and 1075 for the undoing.
- **Who undoes it.** Whoever ended the attempt, at once, and their sender hears of it after that. What another run of it had done is undone by the object that has the change, at once as well: that sets an alarm, for which only whoever ends such a run waits.
  If somebody was to undo something and died, the clock finds it when it goes round, within half a minute ([ADR 114](0114-one-alarm-does-for-all-the-changes-of-an-application-and-workerd-is-left-as-it-is.md)).
- **What a promise is called.** By what it undoes: which component, which method, with what. So what two runs promised alike is done once, and what only one of them did is done too. The same twice in one run (the same goods on two
  lines) is done twice.
- **What a node may call a change.** The host finds what is to be undone of a change by the change's name, so a node may not give a request a name that is made of another's. An id of a node is what `once` makes of its sender's key, or a UUID
  (`made_at_a_node` in `framework/core/src/once.rs`); any other is refused, before anybody looks what became of it. That holds for what the clock asks for and for what is run after a change as well: their names say what and when, and could be guessed. What a node runs of these by itself it calls by a UUID, as it does everything else.
- **One gives back what one did, by the name the other side gave it.** The ids of a component's own records are the same in each attempt, so a record may already be another attempt's. `payments` in the example is told the PaymentIntent, and
  gives back that one, whatever its record says.
- **What cannot be undone** is tried about every twenty seconds for a day. Meanwhile the change is pending on its node, whose screen shows it as done there. What touches the same record waits behind it, and everything else is sent. A browser or a phone that asks for
  the same change hears "ask again", asks for a minute, and then says that nobody answered; never that it was refused. After a day what could not be undone is a claim, and so is the change: it is tried anew when somebody says so, and not before. A phone with no
  connection notices none of it.
- **What is run every so often, or after a change.** Of that only the last is kept. One of which a run is still not heard of stays for a day beside it: without how it ended, that run would be a claim where nothing is wrong.
- **What a late run leaves.** The claim says which attempt it was, what would have been undone, by which component, and what stands now.
- **What it costs.** An ordinary change, answered or refused: nothing, 3 rows and 2 keys read, 3 rows and 1 key written, as before. A run that was stopped half way, or an answer that somebody has to sign in: one key read and one written more.

## Where a run never got to its end

A run did something, and its process died; or it asked for something, and never heard that it was done. If the next run of the attempt then came to nothing before it got there, nobody had promised to undo that, and it stayed.

**Another run goes on.** An attempt of which an earlier run has no end is not over when a later one breaks down. A record tells each run what it told the one before, so a run gets at least as far as that one, does nothing twice, and makes all its promises again. What
there is to undo is known once one of them gets to its end.

- **Not for ever.** The eighth that breaks down ends the attempt (`once_more` in `framework/core/src/replay.rs`: it is the number that holds for what a node sends again). What was promised is undone, and there is a claim: an earlier run may have done more, and nobody knows of it.
- **What whoever sent it hears.** With a key: "ask again in a moment", and each time they do, one run is made; after the eighth, that it broke down (502). In a trial by hand, where they asked once a second, the 502 came after 10.8 s, with the claim. Without a key nobody can ask again: the clock goes on with it, and there the claim was there after 51 s.
- **A refusal ends the attempt**, whichever run says it. It was told all that the earlier one was told, so it had come as far as that one, promised the same, and all of it is undone. Nobody has to look. There are three exceptions, and then there is a claim beside the refusal: it was not let in any more (401 or
  403); it went by another composition than the attempt began in, and then nothing is undone before somebody has looked ([ADR 149](0149-a-change-goes-by-the-composition-it-began-in.md)); or a system outside may have told it something else (below).
- **Held.** Where a node sent it and somebody has to sign in first, the attempt is not over either, and goes on once they have. If a person settles it instead, it comes to nothing: what was promised is undone, and the claim stays until they
  have looked how far the other run got, and settle it once more.
- **Silence.** A run that was not heard of for half of the 17.8 seconds asks whether it still counts before it changes a record or asks a system outside. If its attempt is over it does nothing more, and hands over what it promised. So the next attempt does not find anything written over by the last.
  What a record does by itself in one long operation is not stopped.
- **What it costs.** An ordinary change: nothing. As many reads and writes as before, counted for an answer and a refusal, of a page and of a node; 11 bytes more in one of them, and some 15 where the request is kept.

What a run hears from a system outside is not always what the one before it heard (`Way::same` in `framework/core/src/outside.rs`):

| What it asks | The run that carries on | If it is refused |
|---|---|---|
| `outside` ([53](0053-what-is-done-outside-has-a-name-and-an-undoing.md)) | asks under the same name and hears the same: nothing is done twice | all is undone, and nobody has to look |
| `outside_http` with POST, PUT or DELETE ([126](0126-a-component-says-how-a-system-outside-is-asked.md)) | asks under the same name. It is done once if the system knows names, or if it makes no difference how often (PUT, DELETE). But it may hear what the second to ask is told: "there is none", "that is taken" | a claim |
| GET, `outside_look`, `outside_http_look` | is told how things are now | a claim |
| a line ([115](0115-a-component-may-be-connected-to-a-system-that-does-not-speak-http.md)) | nothing has a name there. After a run that died there is another, and it says all of it again. After one that was connected and breaks down **nobody carries on**: that would be said up to eight times | a claim |

Before a run says something on a line it asks whether it still counts, as it does before it changes a record. A node sends again what broke down, with a line or without: that is so without any of this, up to eight times.

**What nobody hears of.** What goes well is no claim. If the run that died had been told something else outside, or ran in another composition, and did something else for that, it stays, and nobody is told. Said each time, it would be a claim for every change of such
a component that a dying server interrupts, and nearly always with nothing in it.

**Neglected**: writing down each promise when it is made (one save more for each, which has to be confirmed), and writing down that a system is about to be asked (one for each question, and it says nothing of what was changed here).

**How we know.** `framework/host/undo.test.mjs`: random histories of one change, with the host's own list of changes. Its runs break down, are stopped, die, are heard of late, are not let in, or never hear an answer; what is to be undone cannot be for a while;
another composition begins to run; what is asked outside is answered otherwise the second time, or goes over a line; the object is another in between; the same goods are on two lines; and in every second one the application's clock goes round, in the others it cannot be reached. In 20,000 there was nothing
wrong of which no person heard. The same histories, where a run that breaks down ends the attempt whatever an earlier one did: 1765 wrong. Where an overtaken run says nothing: 2668. Where it only says so and nobody waits: 71. In 4249 a person was told that nobody knows how far a run got, and in 1043 of these it
had got further: runs die far more often there than anywhere. Each part of the rule was taken out once, 32 in all, and a test failed each time. `framework/host/changes.test.mjs` has the single cases, `lines.test.mjs` those of a line, `clock.test.mjs` who wakes up for what is left, and
`features/appd/recovery` a host that dies: beneath a component that breaks down each time, and after a card was charged for an order that is refused then.
