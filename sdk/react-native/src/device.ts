// A phone, as what the web SDK runs in.
import type { Device, Owned } from "@nimbusxr/appd-web";
import { AppState } from "react-native";
import native from "./NativeAppdDevice.ts";
import { node, type NodeLibrary } from "./node.ts";
import { visiting } from "./visiting.ts";

// (Hermes has it, and the types that React Native comes with do not say so. Nor do a page's say what else a phone's takes.)
declare const atob: (said: string) => string;
declare const WebSocket: new (at: string, protocols: undefined, more: { headers: Record<string, string> }) => ReturnType<NonNullable<Device["hear"]>>;

export interface Phone extends Device {
  /** What goes with each request to where the application is: what a node inside the app wants to hear. */
  says?: Record<string, string>;
}
/** `address`: where the application is, "https://library.example/library/main/desk". Whoever is signed in is kept with the device's passwords.
 *  `library`: for an app that goes on with no connection, `linked` of the package `@nimbusxr/appd-react-native-node`. `back`: where people come back to who
 *  were led to an address outside. Left out, "<the app's id>:/back", for which there is nothing to set up. */
export function phone(address: string, library?: NodeLibrary, back = `${native.id()}:/back`): Phone {
  const inside = library && node(library, address, native), visits = visiting(native, address, back);
  if (!inside) return { ...device, visits, address: () => address };
  const { says } = inside;
  return {
    ...device, visits, address: () => inside.address, says,
    ask: (at, request) => fetch(at, { ...request, headers: { ...request?.headers, ...says } }),
    hear: (at) => new WebSocket(at, undefined, { headers: says }),
  };
}
const device: Omit<Device, "address"> = {
  get: (name) => native.kept(name),
  set: (name, value) => void native.keep(name, value),
  seen: () => AppState.currentState !== "background",
  // (Nothing here knows. Whoever cannot tell says true.)
  online: () => true,
  random: (bytes) => { const all = atob(native.random(bytes.length)); for (let i = 0; i < bytes.length; i++) bytes[i] = all.charCodeAt(i); return bytes; },
};
/** Whether the app is still worked on: in a simulator, or built to be debugged. */
export const development = (): boolean => native.development();
/** Where somebody was in the app, for whoever comes back to one that Android had ended while it was out of sight: people do not know that it was. What
 *  `remember` was told last, for as long as the app is among those that are open; "" where it was opened anew. */
export const was = (): Promise<string> => native.was();
export const remember = (where: string): void => native.remember(where);
/** Asks the device for its owner, for `app.owner`. On an iPhone with Face ID the app's Info.plist says why (`NSFaceIDUsageDescription`). */
export const owner = (reason: string): Promise<Owned> => native.owner(reason) as Promise<Owned>;
