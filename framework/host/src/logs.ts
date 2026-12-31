// What the host says to whoever runs it: a line of JSON each time, so that what gathers logs can find all that was said of
// one application or one component, and so that nothing a component says can pass for another line. Never what a request
// carried, nor a configuration: secrets are in both.

export const says = (level: "info" | "warn" | "error", message: string, about: Record<string, unknown> = {}): void =>
  console[level](JSON.stringify({ at: new Date().toISOString(), level, ...about, message }));

/** What is so for each request until somebody does something about it, such as a key that is not taken: said once a minute, by each thread. */
const EVERY_MS = 60_000, MOST = 1_000, said = new Map<string, number>();
export function sometimes(message: string, about: Record<string, unknown> = {}): void {
  const what = JSON.stringify([message, about]), now = Date.now();
  if (now - (said.get(what) ?? -Infinity) < EVERY_MS) return;
  if (said.size >= MOST) said.clear();
  said.set(what, now);
  says("warn", message, about);
}
export { words as wrong } from "./again.ts";
