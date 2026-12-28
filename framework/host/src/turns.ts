// So many at once, and the others in turn.
//
// One change can be followed by a thousand runs of one component in the same moment: a thousand records were changed with
// it, or a thousand people want to hear of it. Each run takes memory of its own, and a component that has taken as much as
// there is for one is ended, for everybody who uses it.
//
// Two things about workerd are why this is written as it is. A call is dropped in the middle when whoever made it has gone,
// and then nothing more of it happens, not even what stands under `finally`: so whatever has its turn is kept until it is
// over (`waitUntil`). And one that waits only for what another request does is taken for one that hangs, and is ended: so
// whoever waits looks by themselves as well, now and then. Nobody is handed a turn, since they may have gone.
const AT_ONCE = 8, LOOKS_MS = 1_000;
interface Line { going: number; waits: { wake: () => void; late: boolean }[] }
/** By what they are for: few enough that none is ever taken away. */
const lines = new Map<string, Line>();

/** Does this when there is room among all that go by the same name in this thread. None of them may wait for another. */
export async function inTurn<T>(ctx: Pick<ExecutionContext, "waitUntil">, name: string, work: () => Promise<T>): Promise<T> {
  let line = lines.get(name);
  if (!line) lines.set(name, (line = { going: 0, waits: [] }));
  const { waits } = line;
  while (line.going >= AT_ONCE) {
    const me = { wake: () => {}, late: false };
    let looks: ReturnType<typeof setTimeout>;
    await new Promise<void>((on) => { me.wake = on; waits.push(me); looks = setTimeout(() => { me.late = true; on(); }, LOOKS_MS); });
    clearTimeout(looks!);
  }
  line.going++;
  const run = (async () => {
    try { return await work(); } finally {
      line.going--;
      let next;
      while ((next = waits.shift())?.late);
      next?.wake();
    }
  })();
  ctx.waitUntil(run.catch(() => { /* whoever asked hears it */ }));
  return run;
}
