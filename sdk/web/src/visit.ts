// A press that takes somebody to an address outside, where they do something that only they can do there: pay, put their name under a
// paper, let something else of theirs be used, say who they are. What they come back with goes into the press.
//
//   { "method": "POST", "path": "/fees", "body": { "loan": "l-7", "came": { "$value": "came" } }, "visit": { "to": "{address}", "came": "came" } }
//
// Where the address is known they leave at once, and the press is sent once they are back. Where only an answer has it (`{address}`) the press
// is sent first, and once more when they are back. A page is gone meanwhile: so what was pressed is written down, for this tab alone.

/** What a component says of such a press. In `to`, `{back}` is where they come back to, and any other name that property of the answer. */
export interface Visit { to: string; came: string }
/** What the component is told under the name in `came`. `at`: where they come back to. `said`: what stood behind the `?` there, once they are back. */
export interface Came { at: string; said?: Record<string, string> }
/** How somebody gets outside and back, wherever this runs. */
export interface Visits {
  /** Where they come back to, if that is not where the application begins: an app's own address, "library:/back". */
  back?: string;
  /** Opens an address. Says to which one they came back, or null where they closed it. A page is gone with that, and nobody hears it:
   *  so `note` is kept until then, for whoever is there afterwards. */
  open(to: string, note: string, back: string): Promise<string | null>;
  /** The app began anew because somebody came back: what was noted, and to which address they came. It is said once. */
  came?(): { note: string; at: string } | null;
}

const NAMES = /\{([\w.]+)\}/g, KNOWN = "back";
/** Has only the answer the address? */
export const asksFirst = (to = ""): boolean => [...to.matchAll(NAMES)].some(([, name]) => name !== KNOWN);

const encoded = (said: string): string => encodeURIComponent(said).replace(/[!'()*]/g, (one) => `%${one.charCodeAt(0).toString(16).toUpperCase()}`);
/** An address that a device opens: a page, encrypted on its way unless it is this machine's own, and none that looks like another's. */
function opens(to: string): boolean {
  const [, scheme = "", at = ""] = /^(https?):\/\/([^/?#]+)/i.exec(to) ?? [];
  if (!/^[\x21-\x7e]+$/.test(to) || /[\\]/.test(to) || !at || at.includes("@")) return false;
  const name = at.replace(/:\d*$/, "").toLowerCase();
  return scheme.toLowerCase() === "https" || ["localhost", "127.0.0.1", "[::1]"].includes(name) || name.endsWith(".localhost");
}
/** Where it leads. `null`: the answer has no such address, so there is nowhere to go. `"no"`: it is none that is opened. (The cases: sdk/schemas/visits.json.) */
export function leads(to: string | undefined, back: string, answer?: unknown): string | null {
  let none = false;
  const it = (to ?? "").replace(NAMES, (whole, name: string) => {
    if (name === KNOWN) return encoded(back);
    const said = name.split(".").reduce((at: any, key) => at?.[key], answer);
    if (said === undefined || said === "" || typeof said === "object") none = true;
    return whole === to ? String(said) : encoded(String(said));
  });
  return none ? null : opens(it) ? it : "no";
}
/** What somebody came back with, or null where that is no coming back. */
export function broughtBack(address: string, back: string): Came | null {
  const [at = "", ...more] = address.replace(/#.*/s, "").split("?"), said: Record<string, string> = {};
  for (const [name, value] of new URLSearchParams(more.join("?"))) if (name && !Object.hasOwn(said, name)) Object.defineProperty(said, name, { value, enumerable: true, configurable: true, writable: true });
  return at === back && Object.keys(said).length ? { at, said } : null;
}
