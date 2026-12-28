// The clock: one Durable Object per application, for what is to be done every so often with nobody asking.
//
// That is what its components say (`every` in a manifest, ADR 78). What there is to run follows from the composition that was
// published, and from nothing else: a component that is gone has nothing left behind here. Each time has a name, and is run as
// any change is, by that name: once, whatever dies, and finished by whoever keeps the changes if what ran it did (changes.ts).
// Which time it is, and when the next one begins, says the core (`turn` in framework/core/src/data.rs), here and on every node.
// Times that passed while nothing ran are not made up for: whoever is woken looks at how things
// are, and not at how often it should have.
//
// And while people change something, it goes round the lists of changes (changes.ts) every few seconds: what was begun by
// somebody who died is finished. So one alarm does for all sixteen, and there is none once nothing was changed for a while (ADR 114).
import { DurableObject } from "cloudflare:workers";
import type { Due } from "./core.gen.ts";
import { ask } from "./core.ts";
import { says, wrong } from "./logs.ts";
import { allChanges } from "./runtime.ts";
import type { Env } from "./runtime.ts";

interface Wound { app: string; due: Due[] }
/** `at`: when it goes round next. `until`: for how long it goes on, as the lists have heard, which rely on it. */
interface Round { app: string; at: number; until: number }
/** What was left half done, and nobody asks for again, waits for this at most, after the fifteen seconds that every change is given. */
const ROUND_MS = 15_000;
/** It says for an hour ahead that it goes on, and says so again in the middle of it: each list writes that down. */
const GOES_ON_MS = 3_600_000;

export class Clock extends DurableObject<Env> {
  private get kv(): any { return (this.ctx.storage as any).kv; }

  /** What there is to run from now on, as the supervisor published it. */
  async wind(app: string, due: Due[]): Promise<void> {
    const last = (this.kv.get("last") ?? {}) as Record<string, number>, kept: Record<string, number> = {}, turns = turnsOf(app, due);
    // The first time is the next one that comes round, not the one that is half over.
    due.forEach((d, i) => { kept[nameOf(d)] = last[nameOf(d)] ?? turns[i].n; });
    this.kv.put("wound", { app, due } satisfies Wound);
    this.kv.put("last", kept);
    await this.next();
  }
  /** Something begins in a list that has not heard of a round: there is one, from now on. */
  async goesRound(app: string): Promise<void> {
    this.kv.put("round", { app, at: Date.now(), until: Math.max(Date.now() + GOES_ON_MS, (this.kv.get("round") as Round | undefined)?.until ?? 0) } satisfies Round);
    await this.next();
  }
  async alarm(): Promise<void> {
    await Promise.all([this.runs(), this.looks()]);
    await this.next();
  }
  /** What is due is run. */
  private async runs(): Promise<void> {
    const { app, due } = (this.kv.get("wound") ?? { app: "", due: [] }) as Wound, last = this.kv.get("last") as Record<string, number>, turns = turnsOf(app, due);
    const ready = due.map((d, i) => ({ d, name: nameOf(d), n: turns[i].n })).filter(({ name, n }) => n > (last[name] ?? 0));
    if (!ready.length) return;
    const finisher = (this.ctx as any).exports.Finisher({ props: {} });
    // It is begun before it is written down that it was: a process that dies in between begins
    // it again by the same name, and that is one change.
    await Promise.all(ready.map(({ d, n }) => finisher.wake(app, d.scope, d.path, n).catch((e: unknown) => says("error", wrong(e), { app, scope: d.scope, every: d.path }))));
    const wound = this.kv.get("last") as Record<string, number>;
    for (const { name, n } of ready) if (name in wound) wound[name] = n;
    this.kv.put("last", wound);
  }
  /** Every list is asked whether there is something to go round for. Where no list had anything for a while, this was the last time. */
  private async looks(): Promise<void> {
    const round = this.kv.get("round") as Round | undefined, now = Date.now();
    if (!round || round.at > now) return;
    // (One that cannot be asked just now may have something.)
    const said = await Promise.all(allChanges(this.env, round.app).map((list) => atMost(ROUND_MS, list.look(round.until)).catch(() => true)));
    // If another change asked for one meanwhile, that is still to be gone.
    if ((this.kv.get("round") as Round).until !== round.until) return;
    const some = said.some((some) => some !== false);
    if (!some && now >= round.until) this.kv.delete("round");
    else this.kv.put("round", { ...round, at: now + ROUND_MS, until: some && round.until < now + GOES_ON_MS / 2 ? now + GOES_ON_MS : round.until } satisfies Round);
  }
  private async next(): Promise<void> {
    const { app, due } = (this.kv.get("wound") ?? { app: "", due: [] }) as Wound, turns = turnsOf(app, due), last = this.kv.get("last") as Record<string, number>, round = this.kv.get("round") as Round | undefined;
    // (Now, where one began meanwhile.)
    const times = due.map((d, i) => (turns[i].n > (last[nameOf(d)] ?? 0) ? 0 : turns[i].next));
    if (round) times.push(round.at);
    if (!times.length) return this.ctx.storage.deleteAlarm();
    await this.ctx.storage.setAlarm(Math.max(Date.now(), Math.min(...times)));
  }
}

const turnsOf = (app: string, due: Due[]) => ask({ op: "turns", app, due, now: Date.now() });
/** How often is part of the name, so that a component that wants it more often is not told it was already done. */
const nameOf = (d: Due): string => `${d.scope}${d.path}:${d.seconds}`;
/** What somebody says, or nothing if they take longer than that. */
async function atMost<T>(ms: number, asked: Promise<T>): Promise<T | undefined> {
  let timer: ReturnType<typeof setTimeout>;
  return Promise.race([asked, new Promise<undefined>((on) => { timer = setTimeout(on, ms); })]).finally(() => clearTimeout(timer));
}
