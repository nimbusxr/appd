// The other region's bucket (ADR 112).
//
// workerd writes into the bucket of the region this host is at home in, and into no other. What is released has to be in both
// before anybody can find it on the list, or it could be lost with a region. The followers can reach both (framework/relay), so
// they see to it. One is enough. Should it take long, the next is asked as well, for the first may be in the region that is gone.
import { nap } from "./again.ts";
import { says } from "./logs.ts";
import type { Env } from "./runtime.ts";

/** After how long the next follower is asked, and how long each may take: longer than it waits for a bucket itself. */
const NEXT_MS = 1_000, PATIENCE_MS = 12_000;
const NOTHING = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
const text = new TextEncoder();

/** Once this is over no region's bucket of builds lacks a file that another has. False: a region is out of reach. */
export async function everywhere(env: Env, file: string): Promise<boolean> {
  // (One region has no other.)
  if (!env.REGION) return true;
  const target = `/v1/everywhere?file=services/r2/builds/${file}`;
  const key = await crypto.subtle.importKey("raw", text.encode(env.FOLLOWERS_KEY!), { name: "HMAC", hash: "SHA-256" }, false, ["sign"]);
  const signature = await crypto.subtle.sign("HMAC", key, text.encode(`relay v1\nPOST\n${target}\n${NOTHING}`));
  const wrong: string[] = [], asks = env.FOLLOWERS!.trim().split(/[\s,]+/).map((follower) => async (): Promise<void> => {
    try {
      const said: Response = await env.OUTSIDE.fetch(follower.replace(/^[^@]*@/, "") + target, { method: "POST", headers: { authorization: `Relay ${new Uint8Array(signature).toHex()}` }, signal: AbortSignal.timeout(PATIENCE_MS) });
      const why = await said.text();
      if (said.status !== 204) throw new Error(`${said.status} ${why}`);
    } catch (e) { wrong.push(`${follower}: ${(e as Error).message}`); throw e; }
  });
  const oneOf = async ([ask, ...others]: typeof asks): Promise<void> => {
    const asked = ask!();
    if (!others.length) return asked;
    const late = await Promise.race([asked.then(() => false, () => true), nap(NEXT_MS).then(() => true)]);
    if (late) await Promise.any([asked, oneOf(others)]);
  };
  return oneOf(asks).then(() => true, () => {
    says("warn", `${file} may be in the bucket of ${env.REGION} only: ${wrong.join("; ")}`);
    return false;
  });
}
