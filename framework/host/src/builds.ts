// Builds: the code of each version of a component, and the files of each web app (ADR 112).
//
// What somebody released is a file, whose name is the fingerprint of what is in it: it never changes. workerd's own code
// keeps it, in an S3-compatible bucket, which is ours. (workerd's name for that interface is R2, which the types here have from there.)
// The list of all that was released (registry.ts) has these names, and nothing of what they stand for. So whoever needs some
// reads them side by side, and nobody waits until everything that was ever released is there.
//
// Before a component's code runs, it is made to count its steps (framework/core/src/limits.rs). That takes longer than all else
// there is to do about it: 6 ms, or 100 for one in Go, in which a thread does nothing else. So what was made is kept beside
// what it was made of, for every thread of every instance there is.
import { waitUntil } from "cloudflare:workers";
import { ask, limited } from "./core.ts";
import { everywhere } from "./regions.ts";
import type { Share } from "./core.gen.ts";
import type { Env } from "./runtime.ts";

/** What was made by other rules goes when something is made by these, but not on the same day: while a new version of appd
 *  takes the place of an old one, both ask. */
const OTHERS_MS = 24 * 3_600_000;

const printOf = async (bytes: Uint8Array): Promise<string> => new Uint8Array(await crypto.subtle.digest("SHA-256", bytes as BufferSource)).toHex();
/** Under a name that has something already, that stays. */
const keep = async (env: Env, name: string, bytes: Uint8Array, print: string) => { await env.BUILDS.put(name, bytes, { sha256: print, onlyIf: { etagDoesNotMatch: "*" } }); };

/** Keep what was released, before it is on the list. */
export async function keepBuild(env: Env, digest: string, manifest: string, bytes: Uint8Array): Promise<void> {
  const before = new TextEncoder().encode(`${manifest}\n`), all = new Uint8Array(before.length + bytes.length);
  all.set(before);
  all.set(bytes, before.length);
  await keep(env, digest, all, digest);
}

/** Out of the bucket. What it lacks may be in the other region's: this was at home there until just now. */
async function read(env: Env, digest: string, options?: R2GetOptions): Promise<R2ObjectBody> {
  const got = await env.BUILDS.get(digest, options) ?? (await everywhere(env, digest) ? await env.BUILDS.get(digest, options) : null);
  if (!got) throw new Error(`there is no build ${digest}`);
  return got;
}

/** What was released: its manifest, as text, and what came with it (`digest` in framework/core/src/sign.rs). */
export async function released(env: Env, digest: string): Promise<{ manifest: string; bytes: Uint8Array }> {
  const all = await (await read(env, digest)).bytes();
  if (await printOf(all) !== digest) throw new Error(`what is kept under ${digest} is not what was released`);
  const end = all.indexOf(10);
  return { manifest: new TextDecoder().decode(all.subarray(0, end)), bytes: all.subarray(end + 1) };
}

/** Where what came with a manifest begins in what was released. */
export const beginsAfter = (manifest: string): number => new TextEncoder().encode(manifest).length + 1;
/** A piece of what was released, as it comes out of the bucket: one file of a web app. */
export async function piece(env: Env, digest: string, from: number, to: number): Promise<Response> {
  if (from === to) return new Response("");
  return new Response((await read(env, digest, { range: { offset: from, length: to - from } })).body);
}

/** The code of a component, ready to run where it may take this: one that was given more steps than each has can be put aside. */
export async function codeOf(env: Env, digest: string, may: Share): Promise<Uint8Array> {
  const name = `${digest}/${ask({ op: "counted", may })}`, had = await env.BUILDS.get(name);
  if (!had) {
    const made = limited((await released(env, digest)).bytes, may);
    shared(keepMade(env, digest, name, made));
    return made;
  }
  const code = await had.bytes();
  if (await printOf(code) !== new Uint8Array(had.checksums.sha256!).toHex()) throw new Error(`the code of ${digest} is not what was made of it`);
  return code;
}
async function keepMade(env: Env, digest: string, name: string, made: Uint8Array): Promise<void> {
  await keep(env, name, made, await printOf(made));
  const { objects } = await env.BUILDS.list({ prefix: `${digest}/` });
  const [, rules] = name.split("/"), others = objects.filter(({ key, uploaded }) => !key.startsWith(`${digest}/${rules}/`) && uploaded.getTime() < Date.now() - OTHERS_MS);
  if (others.length) await env.BUILDS.delete(others.map(({ key }) => key));
}
/** Something that whoever else asks waits for as well: it is finished also when the first to ask has left. */
export function shared<T>(work: Promise<T>): Promise<T> { waitUntil(work.catch(() => { /* whoever waits hears of it */ })); return work; }
