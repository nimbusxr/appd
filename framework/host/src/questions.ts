// Where a machine that the operator enrolled to ask systems outside is given what this host has for it to ask (outside.ts): there is one of these for each such
// machine and application.
//
// Nobody can reach a machine in a building from here. So it asks what there is, and is kept until there is something (edge.ts, `asked`). It asks the system, and
// says what it heard (`answered`). Whoever needs that may be in another process than the one the machine is connected to: here the two meet.
//
// Whether its line still is there nobody can tell from here: one that was cut says nothing, and workerd does not say either that somebody hung up while they wait.
// So of something that changes anything the machine says first that it has it (`takes`), and does it only if somebody still waits. What it did not say that of was
// certainly not done.
//
// Nothing of it is kept on a disk. If this ends, the machine asks again, and whoever waited for an answer asks later, under the same name: the machine does a question once
// that it was given twice, and says what it heard the first time. Which machine that is, is kept with the change (changes.ts, `passes`).
import { DurableObject } from "cloudflare:workers";
import type { Heard, Passed } from "./core.gen.ts";
import type { Env } from "./runtime.ts";

/** What becomes of a question that is to be asked there. `nobody`: the machine did not take it, and never will. `late`: it did, and has not said what it heard. */
export type Came = Heard | { is: "nobody" } | { is: "late" };

/** It is taken to be there for so long after it was here last: it answers what it was given, or its line is slow. */
const LATELY_MS = 3_000;
/** A question that it was given goes to it again after so long, if it asks what there is: what it was sent may be lost with its connection. */
const AGAIN_MS = 3_000;
/** For how long an answer is taken, and kept, after whoever asked has left. */
const KEPT_MS = 20_000;
/** How many connections of one machine wait at once. */
const POLLS = 4;

/** `next`: when it may be handed to the machine again; 0: it never was. `taken`: the machine may have asked it. */
interface Open { question: Passed; next: number; taken: boolean; heard?: Heard; waits: Set<(came: Came) => void>; until: number }

export class Questions extends DurableObject<Env> {
  private open = new Map<string, Open>();
  private polls = new Set<(some: Passed[]) => void>();
  private last = 0;

  /** Is the machine there, as far as anybody can tell? */
  there(): boolean { return this.polls.size > 0 || Date.now() - this.last < LATELY_MS; }

  /** The machine asks what there is. It is answered as soon as there is something, or after so long. */
  async asked(wait: number): Promise<Passed[]> {
    this.last = Date.now();
    const some = this.due();
    if (some.length) return some;
    const [longest] = this.polls;
    if (longest && this.polls.size >= POLLS) longest([]);
    return new Promise((on) => {
      const over = (some: Passed[]) => { if (!this.polls.delete(over)) return; clearTimeout(timer); this.last = Date.now(); on(some); };
      const timer = setTimeout(() => over([]), wait);
      this.polls.add(over);
    });
  }
  /** It has a question that changes something, and asks it now. False: nobody waits for that any more, and it does not. */
  takes(name: string): boolean {
    this.last = Date.now();
    const one = this.open.get(name);
    return !!one?.next && one.waits.size > 0 && (one.taken = true);
  }

  /** Has the machine ask this, if it takes it within so long, and says what it heard, within so long from now. `looks`: it changes nothing, and nobody has to know who has it. */
  asks(question: Passed, looks: boolean, takes: number, answers: number): Promise<Came> {
    this.forgets();
    const one: Open = this.open.get(question.name) ?? { question, next: 0, taken: false, waits: new Set(), until: 0 }, has = () => (looks ? one.next > 0 : one.taken);
    if (one.heard) return Promise.resolve(one.heard);
    this.open.set(question.name, one);
    return new Promise((on) => {
      const over = (came: Came) => {
        if (!one.waits.delete(over)) return;
        for (const timer of timers) clearTimeout(timer);
        // One that nobody waits for is given to nobody. What it has already it may still answer.
        if (!one.waits.size && !has()) this.open.delete(question.name);
        one.until = Date.now() + KEPT_MS;
        on(came);
      };
      const timers = [setTimeout(() => { if (!has()) over({ is: "nobody" }); }, takes), setTimeout(() => over({ is: has() ? "late" : "nobody" }), answers)];
      one.waits.add(over);
      this.hands();
    });
  }
  /** What the machine heard. False: it was not given that question, as far as this knows. */
  answered(name: string, heard: Heard): boolean {
    this.last = Date.now();
    const one = this.open.get(name);
    if (!one?.next) return false;
    // (What nobody knows is asked again, where that does no harm, and how things are now is another answer each time.)
    if (heard.is !== "nothing" || !one.question.idempotent) one.heard = heard;
    for (const waits of [...one.waits]) waits(heard);
    one.until = Date.now() + KEPT_MS;
    return true;
  }

  private forgets(): void { for (const [name, { waits, until }] of this.open) if (!waits.size && until < Date.now()) this.open.delete(name); }
  /** What it is to be given now. */
  private due(): Passed[] {
    const now = Date.now(), some: Passed[] = [];
    this.forgets();
    for (const one of this.open.values()) {
      if (!one.waits.size || one.next > now) continue;
      one.next = now + AGAIN_MS;
      some.push(one.question);
      setTimeout(() => this.hands(), AGAIN_MS);
    }
    return some;
  }
  /** To the connection that came last: one that came before may be gone. */
  private hands(): void {
    const newest = [...this.polls].at(-1), some = newest ? this.due() : [];
    if (some.length) newest!(some);
  }
}
