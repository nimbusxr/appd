// Asking again: when, and what for.
//
// What was asked could not be reached, because the process that had it is gone and another is taking it over. That is
// over in seconds, so it is asked again. What answers that it has too much to do is not: that would be more of it.
// Whoever asked is told to wait longer.

/** The words of an error, without what more a refusal says (framework/core/src/refusals.rs): that is for whoever was refused. */
export const words = (e: any): string => String(e?.message ?? e).split("\x1e", 1)[0]!;
/** What was asked could not be reached, or could not take it on. Nobody's fault, and nothing was done of it: it may be asked again. The words are how it is
 *  known after it has been through a component, which hands on its words. */
export const away = (e: any): boolean => e?.retryable === true || busy(e) || crossed(e) || unknown(e) || /\bmoving: |^(Network connection lost|Durable Object (reset|storage)|Cannot resolve Durable Object|The Durable Object|The execution context which hosts|cluster[ :])/i.test(words(e));
/** It runs in an older version of appd, which was never asked this. It is with a newer one as soon as that process has made way (several.ts). */
export const unknown = (e: any): boolean => /^The RPC receiver does not implement the method /.test(words(e));
/** It was reached, and has more to do than it can (workerd: `overloaded`). */
export const busy = (e: any): boolean => e?.overloaded === true || /\bbusy: /.test(words(e));
/** It waited for a record whose request waited for one that it had itself, and was the one to give way (entity.ts). */
const crossed = (e: any): boolean => /\bcrossed: /.test(words(e));

/** Which of these it was, and the word that says so on the way through a component. */
export type Why = "away" | "busy" | "crossed";
export const why = (e: unknown): Why => (busy(e) ? "busy" : crossed(e) ? "crossed" : "away");
export const WORD: Record<Why, string> = { away: "moving", busy: "busy", crossed: "crossed" };

/** How long to wait before asking again: about this long, and never as long as the others who were refused in the
 *  same moment, or all of them would be back in the same moment too. */
export const about = (ms: number): number => ms * (0.5 + Math.random());
/** `most`: and never longer than this. */
export const nap = (ms: number, most = Infinity): Promise<void> => new Promise((on) => setTimeout(on, Math.min(about(ms), most)));
/** What somebody says, or nothing if they take longer than that. (Exactly that: `nap` is for whoever asks again.) */
export async function atMost<T>(ms: number, asked: Promise<T>): Promise<T | undefined> {
  let timer: ReturnType<typeof setTimeout>;
  return Promise.race([asked, new Promise<undefined>((on) => { timer = setTimeout(on, ms); })]).finally(() => clearTimeout(timer));
}
