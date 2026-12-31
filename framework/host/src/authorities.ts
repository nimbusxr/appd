// The authorities of the operator's own that were added while everything runs (ADR 161), for whoever connects to a system that a composition says `tls: own`
// of. The registry has them and promises them (promised.ts), and nobody else asks for them: nothing of this is on the way of every request.
import { away, unknown } from "./again.ts";
import type { Tls } from "./core.gen.ts";
import { Answers } from "./promised.ts";
import type { Registry } from "./registry.ts";
import { registry } from "./runtime.ts";
import type { Env } from "./runtime.ts";

interface Own { turn: number; texts: string[] }
const owns = new Answers<Own>((a, b) => a.turn > b.turn, away);
const ownOf = async (env: Env, alone: boolean): Promise<string[]> => (await owns.get("", alone, async (known, long) => {
  try {
    const { own, holds } = await registry(env).believed(known?.turn ?? -1, long) as Awaited<ReturnType<Registry["believed"]>>;
    return { value: own, holds };
  } catch (e) {
    // (A registry in an older appd has none. Those in files on this server count all the same.)
    if (!unknown(e)) throw e;
    return { value: { turn: -1, texts: [] }, holds: 0 };
  }
})).texts;

/** How a connection is made, for the helper (tls.ts). `alone`: whoever asks only looks. */
export async function tells(env: Env, tls: Tls, alone: boolean): Promise<{ certificate: string | null; own: string[] | null }> {
  return { certificate: tls.certificate, own: tls.own ? await ownOf(env, alone) : null };
}
