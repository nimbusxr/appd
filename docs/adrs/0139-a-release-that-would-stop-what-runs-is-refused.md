# ADR 139: A release that would stop what runs is refused

Status: accepted

**In the context of** components that say in their manifest what they require of others and what they offer, each in a version, and that many teams release by themselves,
**facing** that a `books` which offers 2.0.0 only was taken though `loans` requires `books` ^1, so that `loans` stopped and waited, and whoever released `books` learned of it from the people who
borrow books,
**we decided for** an engine that works out before an edit what would run after it, and refuses the edit if a component that runs now and is still in the composition would not; for an answer that names each of
them and what it would lack; and for `--stop <component,...>`, with which it is done all the same for exactly those that are named,
**and neglected** a warning only, `--force` (which is about records that cannot be read, and would have said yes to both at once), to refuse with no way around, and to start the new version first and look what happens,
**to achieve** that nobody stops somebody else's component without knowing it, whether the release goes forward or back,
**accepting** that a release which goes through may still stop something, where a version fails when it starts or no longer installs what another one did; and that a release which was taken yesterday can be refused now,
**because** the manifests say already who needs what, and the engine goes by nothing else when it decides what runs.

## Detail

### The rule

`keeps_running` in `framework/engine/src/desired.rs`, which `edit` asks before it adopts anything. It works out twice what is supported, for the composition as it is and as it would be, with the same function that
the engine goes by (`running`), and compares. A reason to refuse is a component that

- is in both compositions,
- would run by the first, and not by the second,
- has not failed, and
- was not named by whoever asks.

A condition (`when`) is a requirement, so one that nobody would answer any more counts as well. So does what a component can do without (`optional`), where somebody would offer it and not run: that is waited for (ADR 113). A new version of
a component that would itself wait does not take the place of the one that runs. What waits already keeps nothing from being released, and the first time an application is applied there is nothing that could stop.

The answer is 409, `WOULD_STOP`:

```
loans in scope "main" would stop: loans@1.0.0 requires "books" ^1.0.0, and books@2.0.0 provides 2.0.0. Nothing was changed. To do it all the same, and have it wait until what is missing is there: --stop loans
```

What stops only because another one does is named too, with the one it needs. In `detail` are `stops`, the components, and `why`, a sentence for each reason. Components of one name that would stop for the same reason in many scopes are one sentence.

### For what it holds

For a composition that is applied, a component that is replaced, added or configured, a variant, a variant that is made the component, and what is said of a scope. A composition that leaves out what others in it need is refused, because the others stay.

It does not hold for `remove`: whoever takes a component out says so outright. Nor for a variant that is taken away or offered to fewer people, or to more.

### All the same

`--stop loans,holds`, `?stop=loans,holds` at the management API: a name for all scopes, or `main/loans` for one. The refusal prints the words to add. They name everything that would stop, those too that were named before, so they can be copied as they are. One that is not
named still refuses: between the refusal and the second try somebody may have released something that needs it as well.

It is not kept anywhere. A component that waits is no reason the next time, so the same composition can be applied again without the word.

A team may say it with its own key (ADR 88), of components of others too. It may take its own component out without being asked, which does the same to them, and a team that could not say it could not undo a bad release of its own. `appd asked` says who did it.

### Going back

Is the same edit, and can be an emergency.

- **Taking a variant away is never refused**, whether by `appd unvariant` or by a component that steers (ADR 77). Nobody can require a variant (it offers nothing that others plug into), so nothing stops.
- **Going back to the version before** is refused only where something that runs now came to need the newer one. Then it is no way out for that one to go back alone. The answer comes at once and has the words to add.
- **Applying the composition from before** puts back all of it together, and is refused only where that one was already lacking something that is there now.
- **Making a variant everybody's by steering** can be refused, and whoever steers cannot name what may stop: that is not their component. They are told what would stop, and an operator does it with `appd promote … --stop`. Nothing is urgent about it, since the version from before still runs. The answer there is 422 and not 409, as for everything that is refused there because of what else is in the composition:
  a host that asks another system takes a 409 to say that the same question is being answered right now (`heard` in `framework/core/src/outside.rs`), and would ask again and tell nobody.

### While somebody develops

`appd dev` does what would be refused, and says that it would be, with the same words. There half of everything is not written yet.

### What it cannot know

- **That a version fails when it starts.** This is known only by starting it. What needs it then waits, as before.
- **What another version of a component will install.** It says so only while it starts (`install_child`). Until then it is taken to install what the one before did, and a component that is new, or did not run so far, to install nothing. So a release may be refused though it
  would have worked: where a component that runs comes to require what only a new one, released with it, installs. Release that one first, or name what may stop: it waits for a moment, and starts. What a component installed
  itself, and stays as it is, counts like any other.
- **That a component of another application asks this one** (`outside`). Its manifest names no version of anything there.
- **Whether what is offered is what its version says.** The manifest is believed.

### How it was tested

`framework/engine/tests/stops.rs` has a test for each part of the rule, and a random one: it takes compositions and changes to them, compares what the rule says with what the engine does when the change is made all the same, and wants the same components
in both. It leaves out what nobody can know: where a component that is new, that did not run so far, or that is another one by then, has installed others, and, of what stopped and was not refused, where a version failed when it started. With some hundred thousand cases it found
two faults of the engine, each of which has a test of its own now. What somebody installed was taken for gone where they can do without what goes, so a release was refused that stops nothing. And a component that starts again did so while somebody who
leaves still needed what it had installed the last time: it was in its own way, and stayed failed. It waits for that to be gone now.
Scenarios: `acceptance/features/appd/keeps-running/`.
