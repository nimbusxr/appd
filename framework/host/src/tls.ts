// The encrypted connections that are not like everybody's (ADR 161): a system outside that is shown a certificate, or that shows one from an authority
// of the operator's own.
//
// workerd is told of both when it starts, and never again. So the helper beside it makes these connections (framework/tls), which is told with each question
// what to connect with, and keeps nothing. What it is told goes over a socket that only the two can open. All else goes out of workerd itself, as ever.
//
// (An edge server uses this as well: so there is nothing here that has the whole host come with it. Which authorities there are is in authorities.ts.)
import type { Certificate } from "./core.gen.ts";
import type { Env } from "./runtime.ts";

/** The header in which it is told, and in which it says that there is no answer. */
export const TELLS = "x-appd-tls";

/** As a header takes it: what is not plain is written with its number. */
const written = (said: object): string => JSON.stringify(said).replace(/[\u007f-\uffff]/g, (c) => `\\u${c.charCodeAt(0).toString(16).padStart(4, "0")}`);

/** The two did not come to trust each other. So nothing of the question was read there. */
export class Refused extends Error {}
/** It was our certificate that is not taken there. Another one may be. */
export class OursRefused extends Refused {}
/** Why there is no answer, if there is none. */
export async function none(answer: Response): Promise<{ what: string; why: string } | null> {
  const what = answer.headers.get(TELLS);
  return what === null ? null : { what, why: await answer.text() };
}
/** Asks somebody, as `fetch` does. `how`: what the helper is told (authorities.ts), or null for whoever is asked like everybody. */
export async function asks(env: Pick<Env, "OUTSIDE" | "TLS">, how: object | null, url: string, { headers, ...init }: RequestInit & { headers: Record<string, string> }): Promise<Response> {
  if (!how) return env.OUTSIDE.fetch(url, { ...init, headers });
  const answer: Response = await env.TLS.fetch(url, { ...init, headers: { ...headers, [TELLS]: written({ to: new URL(url).origin, ...how }) } }), no = await none(answer);
  if (no) throw no.what === "ours" ? new OursRefused(no.why) : no.what === "refused" ? new Refused(no.why) : new Error(no.why);
  return answer;
}

/** An open line to somebody who does not speak HTTP. `left`: what has come already. */
export interface Open { socket: Socket; from: ReadableStreamDefaultReader<Uint8Array>; to: WritableStreamDefaultWriter<Uint8Array>; left: Uint8Array; id: string }
/** Nobody is there. */
export class Nobody extends Error {}
/** Opens one. `within`: gives up on what takes too long, and closes the socket then. */
export async function opens(env: Env, address: string, how: object, within: <T>(socket: Socket, for_: Promise<T>) => Promise<T>): Promise<Open> {
  const id = crypto.randomUUID(), socket: Socket = env.TLS.connect(address, { secureTransport: "off", allowHalfOpen: false });
  const from = socket.readable.getReader(), to = socket.writable.getWriter();
  const said = await within(socket, (async () => {
    await to.write(new TextEncoder().encode(`${JSON.stringify({ to: address, id, ...how })}\n`));
    for (let all = new Uint8Array(0); ;) {
      const { done, value } = await from.read();
      if (done) throw new Nobody("nobody makes this connection");
      const more = new Uint8Array(all.length + value.length);
      more.set(all); more.set(value, all.length); all = more;
      const end = all.indexOf(10);
      if (end >= 0) return { ...JSON.parse(new TextDecoder().decode(all.subarray(0, end))) as { no?: string; there: boolean }, left: all.subarray(end + 1) };
    }
  })());
  if (said.no === undefined) return { socket, from, to, left: said.left, id };
  socket.close().catch(() => { /* it is closed */ });
  throw said.there ? new Refused(said.no) : new Nobody(said.no);
}
/** Why the other side ended a line, if it said so: that it does not take our certificate it may say only once it is open. */
export async function ended(env: Env, id: string): Promise<string | null> {
  try { return (await (await env.TLS.fetch(`http://tls/ended/${id}`, { signal: AbortSignal.timeout(1_000) })).json() as { why: string | null }).why; } catch { return null; }
}

/** What an operator hands over is looked at before anybody goes by it: a certificate with its key, or an authority's. */
export async function looksAt(env: Env, what: "certificate" | "authority", text: string): Promise<{ ok: Certificate[] } | { no: string }> {
  const said = await (await env.TLS.fetch(`http://tls/${what}`, { method: "POST", body: text })).json() as { ok: Certificate[] } | { no: string };
  return "no" in said ? said : { ok: said.ok.map(({ name, until, fingerprint }) => ({ name, until, fingerprint })) };
}
/** The authorities in files on this server, and what is wrong with these files. */
export async function inFiles(env: Env): Promise<{ authorities: (Certificate & { from: string })[]; problem: string | null }> {
  return (await env.TLS.fetch("http://tls/authorities")).json();
}
/** Is this text a certificate, whatever else is in it? */
export const isCertificate = (value: unknown): value is string => typeof value === "string" && value.includes("-----BEGIN CERTIFICATE-----");
