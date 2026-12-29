// What the SDK asks of whatever it runs in. In a page that is the browser (browser.ts), and nobody hands anything in. Anything else
// that runs JavaScript hands in one of these, `new App(device)`, and is an app like any other from then on. Beside it, it needs what
// all of them have: fetch, WebSocket, AbortController and setTimeout.

import type { Visits } from "./visit.ts";

/** What the app asks of whatever it runs in. */
export interface Device {
  /** Where somebody is, with the host: "https://library.example/library/main/desk/book/42". Where the application is, is read off it once;
   *  an app without addresses of its own says where it begins. Through a node that the app carries it is that one's address. */
  address(): string;
  /** What was kept under a name, or "". Whoever is signed in is among it, as "…:session": it belongs where a password would be kept. */
  get(name: string): string;
  /** Keep it for the next time the app runs; "" is to keep nothing. In the order it is said. Where that takes a moment, a change is sent once
   *  it is over: sent again after the app was closed, it is still that one change. */
  set(name: string, value: string): void | Promise<void>;
  /** Does anybody see the app? */
  seen(): boolean;
  /** False where it knows that there is no connection. Then nobody asks again and again for a minute. Whoever cannot tell says true. */
  online(): boolean;
  /** Fill this with bytes that nobody can guess: a change is known by them. As `crypto.getRandomValues` does. */
  random(bytes: Uint8Array<ArrayBuffer>): Uint8Array;

  // What is left out, the app goes without.
  /** Instead of `fetch`, where a request needs more: the word that a node inside the app wants to hear (ADR 93). */
  ask?(address: string, request?: RequestInit): Promise<Response>;
  /** Instead of `new WebSocket`, for the same. */
  hear?(address: string): Pick<WebSocket, "onmessage" | "onclose">;
  /** Tells where the device is as it moves, if the person allows that. */
  locate?(tell: (at: { lat: number; lng: number }) => void): void;
  /** An assistant that takes the application's tools, if there is one now (WebMCP). */
  assistant?(): { registerTool(tool: object, over: { signal: AbortSignal }): unknown } | undefined;
  /** Tells when another page of the application wrote something down, where there can be another: whoever signs in or out in one tab does so in all. */
  others?(tell: () => void): void;
  /** Takes somebody to an address outside, and back, where a press asks for that (visit.ts). */
  visits?: Visits;
  /** Something of the device's that carries the application, and has no time of its own: a browser's worker (ADR 83). */
  carrier?: Carrier;
}
/** What a device has that runs the application's components beside the app. */
export interface Carrier {
  /** Begins, if it can. `taken`: from now on it answers what the app asks, as the node of this name. `said`: something changed in it. `woke`: the
   *  connection came or went, or somebody looks at the app again. */
  begin(base: string, on: { taken(node: string): void; said(): void; woke(): void }): Promise<void>;
  /** It is to catch up with the origin now. */
  tick(): void;
  /** It has something now that nobody else has yet. */
  holds(): void;
}
