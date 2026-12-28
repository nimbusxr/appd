# ADR 120: A version runs only where it can read all that may be stored

Status: accepted

**In the context of** a component whose new version stores its records in another form than the one before,
**facing** that a record stays as it was stored until somebody changes it, however long that takes, and that appd compared forms only between versions that run
beside each other, so that whoever forgot to say `reads` learned of it from the people who were given errors,
**we decided for** an engine that keeps every form in which records of a kind were ever stored, in each scope, and that refuses an edit which brings a version that does not say it
can read all of them; for `--force`, with which it is done all the same; and for a record whose number changes when something is stored in it, and not when somebody looks,
**and neglected** to compare with the version before only, to ask the records themselves, to refuse with no way around, and to delete or rewrite anything,
**to achieve** that a release after which some records could not be read is stopped before anything changes, whether it goes forward or back,
**accepting** that a form is never forgotten, though the last record in it may be gone, that an instance which is brought to this takes what runs on it to read all it has, and
that of a component which another one installs it can only be said afterwards,
**because** what is stored outlives every version, and the manifest says already what each of them can read.

## Detail

### What is kept

`stored` in the engine's state (`framework/engine/src/types.rs`): for each kind in each scope the number of every form, and the last version that stored it so. It is written down when a version has started
(`finish` in `calculus.rs`). Before that a version can store nothing (ADR 6), so one that never came up does not count, and nobody is kept from going back from it. The host has it on disk
before anybody can reach that version (ADR 13). It stays when the component goes, as its records do.

### The rule

`readable` in `desired.rs`, which `Held` asks after every edit: a composition, a component, a variant, a scope. The answer is 409, `UNREADABLE`. It names every kind that is concerned, the number of the form, which version stored it so,
and what to say in the manifest.

Where a version that runs already cannot read such a form either, nothing gets worse. Then it is not refused, but said each time (`warnings`). Otherwise nobody could apply the same composition again after a release by force, or
repair something else in it.

### By force

`--force` for `apply`, `replace`, `install` and `variant`, `?force=true` at the management API: the word that `remove` has. A record that cannot be read then answers with an error, as it did before, and nothing is changed in it. A team may do it with its own components (ADR 88),
since these are its own records, and it could have released anything there. `appd asked` says who did.

### Going back

Is the same edit, and can be an emergency. Whoever released in two steps (first a version that reads the new form, then the one that stores it) is never refused. For all others there is `--force`, and then as few records as possible should be out of
reach. So the number of a record now changes when something is stored in it (`own` in `framework/core/src/entity.rs`, `stores` in `framework/host/src/entity.ts`). Until now it changed when a new version looked at one, and after going back
nobody could read any record that somebody had looked at since. On a device it was right already.

### While somebody develops

`appd dev` does what would be refused, and says that it would be, with the same words. The records there are one person's own, and that person tries things out. To refuse would stop their application at every other form, and to delete the records would be a surprise. `appd dev --fresh` begins
with nothing stored.

### An instance that is brought to this

It never kept which forms there are. So it takes what is installed to be able to read all it has: the form that each version stores, and those in its `reads` (`stored_so_far`). What only an earlier version could read it does not know of, nor what a component
stored that is not installed at that moment. From then on it keeps all.

### With no connection

A device runs only versions that were released at the origin, so every form it stores is one the origin knows of, and whatever is released next has to read it. From the origin it gets a version before it gets copies in its form. There is nothing to refuse on a
device, then, but there are three places where a record meets a version that is not its own, and each had to learn to look:

- **Two devices that reach each other and not the origin** can have different versions. What one of them hands over in a form that nobody on the other can read is not taken there (`readable_here` in `framework/edge/src/node.rs`): the copy from before stays, and it is offered
  again the next time.
- **A device that comes back** brings its own copies of the records that are settled by merge. It says now in which form each of them is, and an origin where the version from before runs again, by force, does not merge what that cannot read. It stays on the device until a version runs that can
  (`$settle` in `framework/host/src/entity.ts`). In both places such a copy was merged under the older number until now, and then read as what it was not.
- **A record that the origin cannot read**, after a release by force: the origin took the error for a refusal, and told the device to let go of its copy, with whatever was stored in it while the device was cut off. That was lost. Now it says nothing of such a record, and the device keeps what it has
  (`replica` in `framework/host/src/edge.ts`).

What was merged is in the newest form that anything in it came in. A copy that somebody's own device shows to another said its form already, and is answered with an error where it cannot be read.

### What it does not do

- **Forget a form.** The engine has no clock, and does not know that `keep` has ended the last record in one. Whoever does know it leaves the number in `reads`, or says `--force`.
- **Refuse what another component installs** (`install_child`). Which ones these are is known only while that component starts, and by then the version before is gone. It runs, and there is a warning.
- **Look into the code.** `reads` is what the team says.
