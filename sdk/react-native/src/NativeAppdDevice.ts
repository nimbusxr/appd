// What React Native itself has not: bytes that nobody can guess, a place where a password would be kept, to ask for the device's owner, and to get to an address
// outside and back.
import { TurboModuleRegistry, type TurboModule } from "react-native";

export interface Spec extends TurboModule {
  /** So many of them, in Base64. */
  random(count: number): string;
  /** What was kept under a name, or "". */
  kept(name: string): string;
  /** "" keeps nothing. Whether it is kept: it is when this returns. (What answers nothing React Native does later, on another thread.) */
  keep(name: string, value: string): boolean;
  /** Whether whoever holds it is its owner: their face, their finger or how they unlock it. "yes", "no", or "none" where there is no way to ask. */
  owner(reason: string): Promise<string>;
  /** What the device knows this app by: "example.library". */
  id(): string;
  /** Takes the person to an address outside: in the system's own window on an iPhone, and in a tab of the browser over the app on Android. To which address they came back
   *  (it begins with `back`), or "" where they closed it. */
  visit(to: string, back: string): Promise<string>;
  /** To which address somebody came back whose app Android had ended meanwhile, said once; or "". */
  came(): string;
  /** Whether the app is still worked on: in a simulator, or built to be debugged. A link opens more there (`link.ts`). */
  development(): boolean;
  /** What `remember` was told last, where Android ended the app behind somebody's back, or began its activity anew, and they are coming back to it. ""
   *  in an app that was opened anew, and on an iPhone. */
  was(): Promise<string>;
  remember(where: string): void;
}
export default TurboModuleRegistry.getEnforcing<Spec>("AppdDevice");
