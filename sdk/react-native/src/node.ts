// A node inside the app: the components that an application embeds on a device, a copy of what this device reads, and what was done here while out of
// reach. The app talks to it exactly as it would talk to the origin; while the origin can be reached it only passes things on.

/** What starts one: `linked`, of the package `@nimbusxr/appd-react-native-node`. An app that names none asks its host each time, and writes nothing about it. */
export interface NodeLibrary {
  /** Is given what a node has to know, as JSON, and answers with the loopback port it listens on, or with -1. */
  start(config: string): number;
  /** Where it keeps what it has: a folder of the app's own that no backup carries to another device. */
  folder(): string;
  /** What it calls itself when it asks the origin for what it should hold: "Library for iOS 1.0". */
  says(): string;
}
/** What it is reached by, and what goes with each request to it. */
export interface Node { address: string; says: Record<string, string> }
/** Where passwords are kept, and what nobody can guess, in Base64. */
interface Safe { kept(name: string): string; keep(name: string, value: string): boolean; random(count: number): string }

/** Every app on a phone reaches the address a node listens at. It answers this one only, which says this with each request: made anew each time the
 *  app starts, kept nowhere and told to nobody. One for all of them, as the listener is. */
let word = "";

/** Starts the node for the application at an address, or finds the one already started. Where there can be none, the app talks to the origin itself. */
export function node(library: NodeLibrary, address: string, safe: Safe): Node | undefined {
  const [, origin, from, app, rest] = /^([a-z]+:\/\/([^/?#]+))\/([^/?#]+)(.*)/i.exec(address) ?? [];
  // (One that is there already, "/@desk-1/library/…", is talked to as it is.)
  if (!origin || !app || app.startsWith("@")) return;
  // Named for the application and where it is from: "library-library-example-443".
  const name = `${app}-${from}`.replace(/[^A-Za-z0-9]/g, "-");
  // The secret half of its key, which is what the origin knows this device by. There is no second place for it: is it not kept, there is no node.
  let key = safe.kept(`node:${name}`);
  if (!key && !safe.keep(`node:${name}`, key = safe.random(32))) return void console.warn("appd: no node, because this device does not keep its key");
  word ||= safe.random(32);
  const port = library.start(JSON.stringify({ node: name, origin, app, data: library.folder(), key, word, says: library.says() }));
  return port > 0 ? { address: `http://127.0.0.1:${port}/@${name}/${app}${rest}`, says: { "x-appd-word": word } } : undefined;
}
