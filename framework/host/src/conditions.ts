// Which conditions hold for a request, or for a node: asked of the application's components.
//
// A component names a condition, and another component of the application answers it (ADR 75).
// Which are asked, of whom and in which order is the core's to say (framework/core/src/conditions.rs);
// this asks. A yes is a yes. Anything else is a no: another answer, or none.
import { always, ask, episodeOf } from "./core.ts";
import { away } from "./again.ts";
import { call } from "./context.ts";
import { published, registry } from "./runtime.ts";
import type { Env } from "./runtime.ts";
import { Answers } from "./promised.ts";
import type { Node, Registry } from "./registry.ts";

/** The device a request was made on, as whoever answers a condition is told of it: its key, the
 *  name its operator gave it, and whether they registered it at all. */
export interface Device { key: string; name: string | null; registered: boolean }
export const deviceOf = (key: string, node: Node | null): Device => ({ key, name: node?.name ?? null, registered: !!node });

/** Who asks: the session they carry (none: nobody is signed in, or an assistant asks for
 *  them), the account the scope's identity component says that is, and on which device. */
interface Asker { session: string | null; subject: string | null; device: Device | null }

const HOLDS_MS = 3000;
const held = new Map<string, { at: number; holds: Promise<string[]> }>();

/** The conditions that hold in a scope for whoever asks, by key. Asked at once for all that a
 *  request there may come to depend on, and remembered for as long as who a session is: a
 *  condition that no longer holds stops being believed within that time. `node`: also what
 *  decides what a node holds. `within`: also what that depends on which was published then, for a change that goes by it. */
export async function holdsOf(env: Env, ctx: ExecutionContext, app: string, scope: string, asker: Asker, node = false, within?: number): Promise<string[]> {
  const { generation } = await published(env, app, true);
  const first = always({ op: "asks", app, scope, node, answered: {}, now: Date.now(), within });
  if (!first.length) return [];
  const key = JSON.stringify([app, generation, scope, node, asker, within]), hit = held.get(key);
  if (hit && Date.now() - hit.at < HOLDS_MS) return hit.holds;
  if (held.size > 5000) held.clear();
  const holds = (async () => {
    const answered: Record<string, boolean> = {};
    const yes = () => Object.keys(answered).filter((key) => answered[key]).sort();
    for (let asks = first; asks.length; asks = ask({ op: "asks", app, scope, node, answered, now: Date.now(), within })) {
      const who = ask({ op: "assigned", app, who: { subject: asker.subject, chosen: {}, generation: -1, holds: yes() } });
      await Promise.all(asks.map(async (one) => {
        const about = { condition: one.name, scope, ...asker };
        try {
          answered[one.key] = (await call(env, ctx, app, episodeOf(app, one.episode), one.entrypoint, "holds", [about], who)) === true;
        } catch (e) {
          // It is not that it does not hold: it cannot be asked right now.
          if (away(e)) throw e;
          answered[one.key] = false;
        }
      }));
    }
    return yes();
  })();
  held.set(key, { at: Date.now(), holds });
  holds.catch(() => { if (held.get(key)?.holds === holds) held.delete(key); });
  return holds;
}

/** The nodes an application's operator enrolled, and the ones they removed. One question for all the devices
 *  there are, not one for each request: each thread goes by the answer for as long as the registry promised
 *  (promised.ts). `alone`: for a request that only looks. */
interface Fleet { turn: number; nodes: Map<string, Node>; gone: Set<string> }
const fleets = new Answers<Fleet>((a, b) => a.turn > b.turn, away);
export const fleetOf = (env: Env, app: string, alone = false): Promise<Fleet> =>
  fleets.get(app, alone, async (known, long) => {
    const { fleet, holds } = await registry(env).fleet(app, known?.turn ?? -1, long) as Awaited<ReturnType<Registry["fleet"]>>;
    return { value: fleet && { turn: fleet.turn, nodes: new Map(fleet.nodes.map((node) => [node.key, node])), gone: new Set(fleet.gone) }, holds };
  });

/** Where this host notes, on a request it has checked, which device it was made on. Never taken
 *  from outside: what comes in with it loses it at the front door. It stays with a request that is kept
 *  to be finished, whose signature would be too old by then. */
export const DEVICE = "x-appd-device";
export function onDevice(headers: Headers, device: Device | null): Headers {
  const out = new Headers(headers);
  if (device) out.set(DEVICE, encodeURIComponent(JSON.stringify(device))); else out.delete(DEVICE);
  return out;
}
export const deviceIn = (request: Request): Device | null => {
  const said = request.headers.get(DEVICE);
  return said ? JSON.parse(decodeURIComponent(said)) : null;
};
