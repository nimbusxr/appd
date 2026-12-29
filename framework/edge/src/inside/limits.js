// What a component may take of the machine for one request (framework/core/src/limits.rs), for the JavaScript
// around it: in the cloud, on an edge server and in a browser. The component's own code takes its steps
// off what is left. What is done for it here, outside that code, is taken off here.
//
// A component computes in one go, and nobody else on its thread does anything meanwhile. With what each has by itself that is a
// tenth of a second. One that was given more has code that can be put aside (`pauses` in limits.rs), and gets its steps in
// slices (ADR 148): it counts one down, and where that is used up it calls `$appd_turn`, which is `turn` here, or `more`
// where nobody else is waiting for the thread.

/** What it costs to ask the host for something, and each byte of what is asked and answered: both are
 *  read and written as JSON. An answer comes a turn of the event loop later: that is most of it. `CALLED`:
 *  what any call out of the component's code takes, also one for nothing, or for what is not there. */
const ASKED = 200_000, BYTE = 50, CALLED = 10_000;
/** A slice, in steps, some 25 ms: whoever else is served by the thread comes back to it many times for one request, and may have to wait
 *  for a slice each time; and each time somebody is put aside they are done 2 or 3 ms later. The first of a request is short, as
 *  nobody was let go before it, and many requests may begin at once. */
const SLICE = 500_000_000n, FIRST = 100_000_000n;
/** How many slices were begun in this isolate after somebody was put aside, whichever request they were for. It is a number and
 *  nothing else: no request waits for what another one does, and one that ended in the middle leaves nothing behind. */
let begun = 0;

export function held(instance) {
  const { $appd_left: left, $appd_full: full, $appd_turn: pauses } = instance.exports;
  // What it has besides the slice in `left`. Only this is ever less than nothing while the component does not run: its code takes
  // less than nothing in `left` for its own doing (`begin_loop` in limits.rs).
  let rest = 0n;
  const all = () => left.value + rest, million = () => Number(all()) / 1e6;
  let given = million(), before = 0;
  /** The next slice of all it has. What cannot be put aside has all in one. */
  const give = (slice = SLICE, whole = !pauses) => { const has = all(); left.value = whole || has < slice ? has : slice; rest = has - left.value; };
  // What is more than the slice is taken off the rest, and it is put aside where its code counts next. Below zero that ends
  // it as well, should it catch what is thrown here.
  const take = (steps) => {
    const has = left.value - BigInt(steps);
    left.value = has < 0n ? 0n : has;
    if (has < 0n && (rest += has) < 0n) throw new Error("spent");
  };
  return {
    /** A request begins, with so many million steps. */
    begin(steps) { before += given - million(); given = steps; left.value = 0n; rest = BigInt(steps) * 1_000_000n; give(FIRST); full.value = 0; },
    /** The slice is used up: the next, if there is one, once whoever else waits for this thread had their turn. (Only a timer lets
     *  the other isolates and objects on it go as well: a promise, a message to itself do not. ADR 148 has what was measured.)
     *  Whoever else of this isolate wakes meanwhile has the thread as well before it is anybody else's turn. So one of them goes
     *  on, and those that see that wait once more: else several that compute hand it from one to the next until all are done. */
    async turn() {
      if (all() >= 0n) for (let seen; seen !== begun;) {
        seen = begun;
        await new Promise((on) => setTimeout(on));
      }
      begun++;
      give();
    },
    /** The next at once: `turn` where nobody can be let go first. */
    more() { give(); },
    /** All that is left, in one: for what is called where it cannot be put aside. */
    whole() { give(SLICE, true); },
    /** How many million steps it has taken since it was made, for all requests together. */
    taken: () => before + given - million(),
    copied(bytes) { take(CALLED + (bytes >>> 2)); },
    told(bytes) { take(CALLED + bytes * BYTE); },
    asked(bytes) { take(ASKED + bytes * BYTE); },
    /** Why it ended, where that was for a limit. */
    why(e) {
      if (all() < 0n) return new Error(`it took more than the ${given} million steps it has for one request`);
      if (full.value) return new Error(`it was refused more memory than the ${instance.exports.memory.buffer.byteLength >>> 20} MB it had`);
      return e;
    },
  };
}
