// A press that the device signs instead of sending it, for somebody to hand to another device; and what another device handed to this one.
//
//   { "method": "POST", "path": "/returns", "body": …, "sign": { "agrees": "Hand back Emma at the main library", "into": "code" } }
//
// Who signs, and who checks it, is the device's own node: this is what a page does with that. It asks first (`App.agree`), has the node sign, and
// puts the text on the screen under the name that the component said. How that text gets to the other device is the application's.
import type { App } from "./index.ts";
import type { Screen } from "./screen.ts";

/** What a component says of such a press. */
export interface Sign { agrees: string; holds?: string; records?: string[]; into: string; came?: string }
/** What this device knows of something that was handed to it: the sentence that was agreed to, and its own word on what it did, once it did it. */
export interface Handed { agrees?: string; slip?: string }

/** Is this something that one device handed another? It is for the device to read, and no component is sent it. */
export const handed = (value: unknown): value is string => typeof value === "string" && value.trimStart().startsWith("APPD1:");
/** The name under which a screen hears that more is known of what was handed over. */
export const about = (id: string): string => `$handed/${id}`;

/** What was handed to this device, by the id of what was agreed to, for as long as the same person is here. */
export class Hands {
  private known = new Map<string, Handed>();
  private readonly app: App;
  constructor(app: App) { this.app = app; }
  /** What is known of it. Asked for the first time, that is nothing, and the screen hears when it is more. */
  of(on: Screen, id: string): Handed {
    const had = this.known.get(id);
    if (!had) { this.known.set(id, {}); void this.asks(on, id); }
    return had ?? {};
  }
  /** Something may have been done with it since. */
  again(on: Screen, ids: Iterable<string>): void { for (const id of ids) void this.asks(on, id); }
  private async asks(on: Screen, id: string): Promise<void> {
    // (Only a device that carries the application was handed anything.)
    if (!this.app.shows) return;
    const { known } = this, r = await this.app.ask("GET", `_shown/${encodeURIComponent(id)}`, undefined, { quiet: true }).catch(() => null);
    if (!r?.ok || known !== this.known) return;
    const { agrees = undefined, slip } = r.body, had = known.get(id), now: Handed = { agrees: agrees ?? undefined, slip: slip?.code };
    if (had?.agrees === now.agrees && had?.slip === now.slip) return;
    known.set(id, now); on.heard(about(id));
  }
  /** Somebody else is here. */
  forget(): void { this.known = new Map(); }
}

/** What stands on a screen because this device put it there: what it signed, and what the other one said to it. It can be drawn. Nobody else
 *  changes it, and no request takes it along. */
export class Own {
  private all = new Map<string, { id: string; was: unknown; came?: string; over?: ReturnType<typeof setTimeout> }>();
  private readonly puts: (name: string, value: unknown) => void;
  private readonly had: (name: string) => unknown;
  constructor(puts: (name: string, value: unknown) => void, had: (name: string) => unknown) { this.puts = puts; this.had = had; }
  has(name: string): boolean { return this.all.has(name); }
  /** It was signed: the text stands there until its time is over. `came`: where the answer to it will stand, and what was there is of an earlier one. */
  signed(into: string, came: string | undefined, { id, code, expires }: { id: string; code: string; expires: number }): void {
    this.ends(into); if (came) this.ends(came);
    this.stands(into, { id, was: this.had(into), came, over: setTimeout(() => this.ends(into), Math.max(0, expires - Date.now())) }, code);
  }
  /** The other device said this to it. True: it was signed here. */
  answered(id: string, says: string): boolean {
    const [into, it] = [...this.all].find(([, one]) => one.id === id && one.over !== undefined) ?? [];
    if (!into || !it) return false;
    this.ends(into);
    if (it.came) this.came(it.came, id, says);
    return true;
  }
  came(name: string, id: string, says: string): void { if (!this.all.has(name)) this.stands(name, { id, was: this.had(name) }, says); }
  private stands(name: string, it: { id: string; was: unknown; came?: string; over?: ReturnType<typeof setTimeout> }, value: string): void { this.all.set(name, it); this.puts(name, value); }
  /** It is as it was before. */
  private ends(name: string): void {
    const it = this.all.get(name);
    if (!it) return;
    clearTimeout(it.over); this.all.delete(name); this.puts(name, it.was);
  }
  forget(): void { for (const { over } of this.all.values()) clearTimeout(over); this.all.clear(); }
}
