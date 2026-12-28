// What the host says to whoever runs it: a line of JSON each time, so that what gathers logs can find all that was said of
// one application or one component, and so that nothing a component says can pass for another line. Never what a request
// carried, nor a configuration: secrets are in both.

export const says = (level: "info" | "warn" | "error", message: string, about: Record<string, unknown> = {}): void =>
  console[level](JSON.stringify({ at: new Date().toISOString(), level, ...about, message }));
export { words as wrong } from "./again.ts";
