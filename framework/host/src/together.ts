// Several changes in one request (ADR 141): what somebody pressed while an answer was on its way to them. What such a list is and
// what comes of each is the core's to say (framework/core/src/together.rs). This does them, one after the other.
import { ask } from "./core.ts";
import type { Answer } from "./core.gen.ts";
import { json } from "./answers.ts";
import { FOLLOWS } from "./follows.ts";

interface Deps {
  send(answer: Answer): Response;
  /** One request to an address of the scope, as it is answered when it comes by itself. It never throws. */
  does(request: Request, url: URL, scope: string): Promise<Response>;
  /** With this host's word on who asked, where a node wants that. */
  vouched(answer: Response, scope: string): Promise<Response>;
}
/** What is said with the list and is of the list alone, or is said for each. */
const ITS_OWN = ["x-then", "x-then-as", "content-length", "content-type", "idempotency-key", "x-appd-replay", "x-appd-promise", "x-appd-signature", FOLLOWS];

export async function together(request: Request, url: URL, app: string, { send, does, vouched }: Deps): Promise<Response> {
  const { list, refused } = ask({ op: "together", body: await request.text() });
  if (!list) return send(refused!);
  let then = request.headers.get("x-then");
  const scope = decodeURIComponent(list.scope), all = new Headers(request.headers), answers: unknown[] = [];
  for (const name of ITS_OWN) all.delete(name);
  const at = (path: string) => new URL(`/${encodeURIComponent(app)}/${list.scope}${path}`, url);
  const from = Date.now();
  for (const one of list.asks) {
    const headers = new Headers(all), target = at(one.path);
    for (const [name, said] of Object.entries({ ...one.headers, "idempotency-key": one.key, ...(one.body !== undefined && { "content-type": "application/json" }) })) headers.set(name, said);
    const answer = await does(new Request(target, { method: one.method, headers, body: one.body || undefined }), target, scope);
    // (None of it is asked for twice: whoever gets no answer to the first of them is told what whoever sends that alone is told.)
    if (!answers.length && answer.headers.has("retry-after")) return answer;
    const { told, goesOn } = ask({ op: "togetherCame", status: answer.status, headers: Object.fromEntries(answer.headers), answer: await answer.text(), took: Date.now() - from });
    // (Whoever is to ask again does so at once, and the screen comes with that.)
    if (told) answers.push(told); else then = null;
    if (!goesOn) break;
  }
  const next = then === null ? null : at(`/${then.replace(/^\/+/, "")}`), screen = next && await does(new Request(next, { headers: all }), next, scope);
  return vouched(json({ answers, then: screen?.ok ? await screen.json().catch(() => null) : null }), scope);
}
