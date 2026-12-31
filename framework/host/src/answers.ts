// How this host puts what it has to say itself: what a component answers is the core's to put.
import type { Why } from "./again.ts";

/** From so many bytes on, words are packed for the way (ADR 133). Fewer are three packets at most as they are, and nobody would have them sooner. */
const PACKED = 4096;
/** What is said of words that are to be packed. workerd does it as it sends them, and goes by this; whoever reads such an
 *  answer in here has it as it was written. */
export const packing = (type: string, bytes: number): { "content-encoding"?: string } => (bytes >= PACKED && /^text\/|json|svg|wasm/.test(type) ? { "content-encoding": "gzip" } : {});
/** An answer in words. */
export const written = (text: string, type: string, status: number, headers: Record<string, string> = {}): Response =>
  new Response(text, { status, headers: { "content-type": type, ...headers, ...packing(type, text.length) } });
export const json = (body: unknown, status = 200, headers: Record<string, string> = {}) => written(JSON.stringify(body) + "\n", "application/json", status, headers);

/** May what is sent to whoever asks this be packed? They have to be able to unpack it. And it is not for a page of another
 *  address: a browser does not let that read what it has it ask for, and by how long the answer is, packed together with words
 *  that the page chose, it could be found out all the same (BREACH). What the browser of a device asks through the device's own
 *  node is asked as that device, whoever made the page. */
const unpacks = (asked: Headers): boolean =>
  /\bgzip\b(?!\s*;\s*q=0(\.0*)?\s*(,|$))/i.test(asked.get("accept-encoding") ?? "") && ["same-origin", "none", null].includes(asked.get("sec-fetch-site"));

/** Why a request is not looked at any further, or nothing: what it says in `Host` has to be one (`is`: framework/core/src/data.rs). */
export function misdirected(request: Request, is: (said: string) => boolean): Response | null {
  const said = request.headers.get("host") ?? "";
  if (said !== known && is(said)) known = said;
  return said === known && request.url.startsWith(`http://${said}/`) ? null : json({ error: { code: "BAD_REQUEST", message: "it cannot be told what this is for: Host is one name or one address, with at most a port, and the line has a path" } }, 400);
}
/** The one that was asked for last: most are asked for the same. */
let known = "";

const STATUS: Record<string, number> = { CHANGED: 409, CONFLICT: 409, EXISTS: 409, IMMUTABLE: 409, LAST_OPERATOR: 409, NOTHING_BEFORE: 409, OWNED: 409, OWN_KEY: 409, UNSPLITTABLE: 409, UNREADABLE: 409, WOULD_STOP: 409, NOT_FOUND: 404, NO_SCOPE: 404, NO_ARTIFACT: 404, FORBIDDEN: 403, STALE: 412 };
export const answer = (r: any, created = false) => ("error" in r ? json(r, STATUS[r.error.code] ?? 400) : json(r.ok, created ? 201 : 200));

/** What a component answered to somebody, in two: what the core is to see of it, and what goes out as it is. JSON the core would only
 *  read and write again, and a screen may be large: it is told what is around the body, and never sees that. A change it sees whole, for
 *  no more than so much of its answer is kept; and what is no JSON, or says up to where somebody was told, it has to look into. */
export function parted(out: any, changes: boolean): { out: any; body?: string } {
  if (changes || !out || typeof out !== "object" || ["html", "text", "follows"].some((word) => typeof out[word] === "string")) return { out };
  const { body = null, ...around } = out;
  return { out: around, body: `${JSON.stringify(body)}\n` };
}

/** What this needs could not be reached. Where it was reached and has too much to do, whoever asks again at once
 *  makes it worse: they are told to wait longer. */
export const moving = (was: Why = "away") => {
  const [code, message, after] = AGAIN[was];
  return json({ error: { code, message: `${message}: ask again in ${after === "1" ? "a moment" : "some seconds"}` } }, 503, { "retry-after": after, "x-appd-away": "1" });
};
const AGAIN: Record<Why, [code: string, message: string, after: string]> = {
  away: ["MOVING", "what this needs cannot be reached right now", "1"],
  busy: ["BUSY", "what this needs has more to do than it can", "5"],
  crossed: ["CROSSED", "this and another request each had a record that the other one waited for, and the other one went on", "1"],
};

/** An answer that is none: something could not be reached, or who is asking could not be told. What was asked
 *  is not done with, and may be gone on with. */
export const UNTOLD = "x-appd-untold", unfinished = (answer: Response): boolean => ["x-appd-away", UNTOLD].some((name) => answer.headers.has(name));

/** What became of a request that a node kept, said in a word with the answer to it: the node goes by that, and by no
 *  status, which whatever stands between the two can give as well (framework/edge/src/node.rs, `settled`). What this host
 *  refused before it had looked whose it is, is said here. None: nothing yet. It is still being carried out, something
 *  could not be reached, or it broke down, a component or this host itself. The node has it still, and sends it again. */
export const became = (answer: Response): string | null => answer.headers.get("x-appd-replay") ?? (answer.status >= 400 && answer.status < 500 ? "refused" : null);

/** Answers in words that were sent before, and those words packed: once, for everybody who is sent them from then on. */
const before = new WeakMap<Response, () => Promise<ArrayBuffer>>();
export const sentBefore = (answer: Response, packed: () => Promise<ArrayBuffer>): Response => { if (answer.headers.has("content-encoding")) before.set(answer, packed); return answer; };
/** Words as workerd would pack them. */
export const pack = (text: string): Promise<ArrayBuffer> => new Response(new Blob([text]).stream().pipeThrough(new CompressionStream("gzip"))).arrayBuffer();

/** An answer as it leaves this host. It says that it is appd's, and a browser is told that there is nothing in it to run,
 *  unless it says itself what may be, to take it for nothing but what it says it is, and of data that there may be a page
 *  at the same address (framework/core/src/browsers.rs, whose word `told` is). Long words are packed for whoever can unpack
 *  them (`asked`: what their request says). */
export async function shown(answer: Response, told: [string, string][], asked: Headers): Promise<Response> {
  const says = (name: string) => answer.headers.has(name), data = answer.headers.get("content-type")?.startsWith("application/json") && !says("content-security-policy");
  const more = told.filter(([name]) => (name === "vary" ? data : !says(name)));
  const packed = says("content-encoding");
  if (answer.status === 101 || !(more.length || packed)) return answer;
  const words = packed && unpacks(asked) ? before.get(answer) : undefined;
  const out = words ? new Response(await words(), { status: answer.status, headers: answer.headers, encodeBody: "manual" }) : new Response(answer.body, answer);
  for (const [name, value] of more) out.headers.append(name, value);
  if (packed && !/\baccept-encoding\b/i.test(out.headers.get("vary") ?? "")) out.headers.append("vary", "accept-encoding");
  if (packed && !unpacks(asked)) out.headers.delete("content-encoding");
  return out;
}

/** workerd ended the isolate a component ran in, for what it had on its heap (`memoryMb` on the loader), and
 *  says of everything that was going on in it that it may be asked again. That would end the next one the
 *  same way: here it failed, as for any other limit (ADR 89). */
export const tooMuch = (e: unknown): Error | null =>
  /exceeded memory limit/i.test((e as Error)?.message) ? new Error("it was asked so much at once that it took more memory than there is for one component") : null;

/** How many were answered within a time appd does not know that of: it says so, and guesses nothing. */
export const notAStep = (e: any): [Response, null, null] => {
  if (e?.code !== "NOT_A_STEP") throw e;
  return [json({ error: { code: "NOT_A_STEP", message: e.message } }, 400), null, null];
};
