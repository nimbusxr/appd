// The assistants that one person let in, in one scope of an application: what each may do, and which of its passes is good
// now (ADR 109). What comes of a pass, and when one is over, is the core's to say (framework/core/src/assistants.rs).
//
// Each person has a place of their own for them. What is asked with an assistant's token is asked here first, so that one
// that is cut off is cut off at once; and nobody waits here for somebody else's. It is written to when a person lets one in or cuts
// one off, and when an assistant changes its pass, which it does every ten minutes. With the last of them the place goes.
import { DurableObject } from "cloudflare:workers";
import { ask } from "./core.ts";
import type { Assistant, Came, LetIn, Waiting } from "./core.gen.ts";
import type { Env } from "./runtime.ts";

const LET_IN = "let-in:";

export class Assistants extends DurableObject<Env> {
  private get kv() { return (this.ctx.storage as any).kv as { get(key: string): LetIn | undefined; put(key: string, value: LetIn): void; delete(key: string): void; list(of: { prefix: string }): Iterable<[string, LetIn]> }; }
  private of(id: string): LetIn | null { return this.kv.get(LET_IN + id) ?? null; }
  /** `set`: when this wakes up next, as it is. Both are written, or neither. */
  private async keep(it: LetIn, set: number | null): Promise<void> {
    const at = ask({ op: "assistantGoes", kept: it });
    this.kv.put(LET_IN + it.id, it);
    if (set === null || at < set) await this.ctx.storage.setAlarm(at);
  }

  /** Somebody allowed what an assistant asked for. A question is answered once: false, if this one was. */
  async letIn(asked: Waiting, subject: string): Promise<boolean> {
    const set = await this.ctx.storage.getAlarm();
    if (this.of(asked.id)) return false;
    await this.keep(ask({ op: "assistantLetIn", asked, subject, now: Date.now() }), set);
    return true;
  }
  /** An assistant comes with a pass, to change it for the next. */
  async came(id: string, number: number, form: string): Promise<Omit<Came, "kept">> {
    const set = await this.ctx.storage.getAlarm();
    const { kept, ...said } = ask({ op: "assistantCame", kept: this.of(id), number, form, now: Date.now() });
    if (kept) await this.keep(kept, set);
    return said;
  }
  /** Whether it is let in, now. */
  stands(id: string): boolean {
    const it = this.of(id);
    return !!it && ask({ op: "assistantStands", kept: it, now: Date.now() });
  }
  /** Those who are, as the person sees them. */
  there(): Assistant[] {
    return ask({ op: "assistantsShown", kept: [...this.kv.list({ prefix: LET_IN })].map(([, it]) => it), now: Date.now() });
  }
  /** One of them is let in no more. False: it was not. */
  async cutOff(id: string): Promise<boolean> {
    const set = await this.ctx.storage.getAlarm(), it = this.of(id), now = Date.now();
    if (!it || !ask({ op: "assistantStands", kept: it, now })) return false;
    await this.keep({ ...it, cut: now }, set);
    return true;
  }

  async alarm(): Promise<void> {
    const now = Date.now();
    let next = Infinity;
    for (const [key, it] of [...this.kv.list({ prefix: LET_IN })]) {
      const at = ask({ op: "assistantGoes", kept: it });
      if (at <= now) this.kv.delete(key); else next = Math.min(next, at);
    }
    await (next === Infinity ? this.ctx.storage.deleteAll() : this.ctx.storage.setAlarm(next));
  }
}
