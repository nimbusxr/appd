// appd's edge host, which this app carries (../../../../framework/edge): it runs the application's components in here.
import { TurboModuleRegistry, type TurboModule } from "react-native";

export interface Spec extends TurboModule {
  /** Is given what a node has to know, as JSON, and answers with the loopback port it listens on, or with -1. */
  start(config: string): number;
  /** Where it keeps what it has: a folder of the app's own that no backup carries to another device. */
  folder(): string;
  /** What it calls itself when it asks the origin for what it should hold: "Library for iOS 1.0". */
  says(): string;
}
export default TurboModuleRegistry.getEnforcing<Spec>("AppdNode");
