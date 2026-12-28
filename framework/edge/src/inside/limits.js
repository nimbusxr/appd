// What a component may take of the machine for one request (framework/core/src/limits.rs), for the JavaScript
// around it: in the cloud, on an edge server and in a browser. The component's own code takes its steps
// off what is left. What is done for it here, outside that code, is taken off here.

/** What it costs to ask the host for something, and each byte of what is asked and answered: both are
 *  read and written as JSON. An answer comes a turn of the event loop later: that is most of it. `CALLED`:
 *  what any call out of the component's code takes, also one for nothing, or for what is not there. */
const ASKED = 200_000, BYTE = 50, CALLED = 10_000;

export function held(instance) {
  const { $appd_left: left, $appd_full: full } = instance.exports;
  const million = () => Number(left.value) / 1e6;
  let given = million(), before = 0;
  // Below zero its own code ends it as well, should it catch what is thrown here.
  const take = (steps) => { if ((left.value -= BigInt(steps)) < 0n) throw new Error("spent"); };
  return {
    /** A request begins, with so many million steps. */
    begin(steps) { before += given - million(); given = steps; left.value = BigInt(steps) * 1_000_000n; full.value = 0; },
    /** How many million steps it has taken since it was made, for all requests together. */
    taken: () => before + given - million(),
    copied(bytes) { take(CALLED + (bytes >>> 2)); },
    told(bytes) { take(CALLED + bytes * BYTE); },
    asked(bytes) { take(ASKED + bytes * BYTE); },
    /** Why it ended, where that was for a limit. */
    why(e) {
      if (left.value < 0n) return new Error(`it took more than the ${given} million steps it has for one request`);
      if (full.value) return new Error(`it was refused more memory than the ${instance.exports.memory.buffer.byteLength >>> 20} MB it had`);
      return e;
    },
  };
}
