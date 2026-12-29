# ADR 149: A change goes by the composition it began in, for a minute

Status: accepted, adds to 134

**In the context of** a change whose first run died, or was stopped, and which is run again: whatever the first run did, the second one is told what that was told, by the name of the change, the operation and what it was asked with,
**facing** a composition that is another by then. A configuration has a new price in it, the second run asks a record for something else than the first did, and is refused for what the change itself had done: "already exists", though all of it was
there. Its sender heard that it had come to nothing, and what had been promised was undone beside a record that stayed,
**we decided for** every run of a change going by the composition that was published when its first run began, for up to 60 seconds after another took its place, unless a component was replaced by another version meanwhile; and for asking a person, and
undoing nothing until then, where a run that goes by another composition is refused and nobody knows how far an earlier one got,
**and neglected** telling the second run what the first was told though it asks for something else (the answer then belongs to another price than the one it goes on with, and what is charged, held and said no longer fits together); undoing the first
run and trying anew (how far it got is what nobody knows); keeping replaced versions as long (a version that has gone may not touch what the new one stored, so runs that are only on their way would be stopped at every record that is much used);
and keeping compositions for a day,
**to achieve** that a server may die at the moment of a release without anybody being told "no" for something that was done,
**accepting** that something an operator changes or takes out goes on for up to a minute in changes that had begun, that a component replaced by another version gives none of this, one more small record in the supervisor with each release, for a minute, and that a person has to say what becomes of a change of which nobody knows how much was done,
**because** the versions of the components are the same ones, so everything that was stored is in a form they know, and the composition is there anyway: it only has to be kept.

## Detail

`goesBy` in `framework/host/src/runtime.ts`, `before` and `tidied` in `framework/host/src/supervisor.ts`, `still` in `framework/core/src/data.rs`, `close`, `settled` and `stays` in `framework/host/src/changes.ts`.

- **The first run too.** A change that is under way while somebody releases goes on to its end by what it began in. Until now each of its steps went by what was published at that moment, so one that was half way could hold goods for the old price and
  charge the new one.
- **Sixty seconds** is for how long an app asks what became of a change before it says that nobody answered (`patience` in the SDKs). Whoever sent it is still there until then, and the clock has finished what was left ([ADR 114](0114-one-alarm-does-for-all-the-changes-of-an-application-and-workerd-is-left-as-it-is.md)).
  After that a run goes by what is published, and the composition is deleted, whether anything is released again or not.
- **Who may do what is asked by what holds now**, in every run: who somebody is, which conditions a component has, and how they are answered. A component of the old composition that has another condition today needs both. So an operator who takes something away because it is not safe, and cannot wait for a minute, has a condition say no: within three seconds
  no run begins any more. One that is going on already goes to its end, as ever.
- **A record is changed by the component as the change knows it**, with the configuration of then. As it is the same version, it is not kept from a record that the one of today has touched already (`seq` in `still`).
- **Another version** of any component, and the old composition is not kept, nor when the old version is put back within the minute: of two runs of one change, one would go by this and the other by that. What was replaced finishes what is under way within
  ten seconds, as before.
- **Refused by another composition.** That may be for what an earlier run did, or for a good reason. If no earlier run is without an end it is an ordinary refusal, and all is undone. If there is one, whoever sent it hears `409 HALF_DONE`,
  "how far it got is not known: a person has to look", and there is a claim that says what it was refused with. In an app that is no refusal: the outcome of the press is `unreachable` with this sentence, for nobody knows whether it was done, and whoever presses again presses for the same change
  and not for a second one beside it. What was promised to be undone is kept with the change, also what the silent run hands over later. A person looks, and says when they settle the claim
  which it is to be: `--stands`, and what was done stays, also what is only heard of later; or `--undo`, and it is undone. Without either nothing happens, and they are told what would be undone, by component and entrypoint. If they have it carried out again, it is
  undone first. That way a payment and its order stay together or go together. What was not let in (401, 403) or broke down for the last time is as in [ADR 134](0134-a-change-is-tried-anew-only-once-its-last-try-is-undone.md).
- **What a node sends hours later** begins here when it arrives, and goes by what is published then. If the node had passed it on before it was cut off, and it had begun here, that is long over: it goes by what is published as well, and is a claim if it is refused.
- **What it costs.** An ordinary change: nothing. A release: one small record written, which says what was another in the composition before, and deleted by an alarm a minute later. (At first the whole of it was
  written a second time in the same step. With 40 releases one after the other and 60 people that made 95 of 100 answers come within 187 and 208 ms instead of 79 and 87. As it is now they come within 84 and 87 ms, and without any of this within 82 and 83.) A change under way during a release, or run again after one: each thread asks the supervisor once for the old composition, for all of them.
- **During an update of appd** the supervisor may be in the old version, which keeps nothing: then a change goes by what is published, as before.

**What others do.** [Temporal](https://docs.temporal.io/production-deployment/worker-deployments/worker-versioning) pins a run to the version it began in until it ends, and keeps that version's workers for as long. Cloudflare Workflows knows a step by
its name and warns against changing what is asked under it ([rules](https://developers.cloudflare.com/workflows/build/rules-of-workflows/)); what it does when code is deployed during a run we did not find.

**How we know.** A cloud of its own, 10 changes interrupted after they had their number and 10 after they had made their record, with a whole region gone: with the same composition all 20 were answered with 201. With another configuration, the 10 that had made
their record were refused. That is what this decision is for; `features/appd/recovery` has it as scenarios, and one for a version that is replaced. `framework/host/undo.test.mjs` has both kinds of release in its random histories, and finds it if a run goes by what is
published, or if what is refused is undone at once.
