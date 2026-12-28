// The device's owner, asked for by a browser: `app.owner = passkey(app)`.
//
// A browser asks for them with their finger, their face or the device's code (WebAuthn), and only on behalf of a key. To make the key it asks for
// them too: so the first press that wants the owner makes it, and those after it use it. It stands among the person's passwords, one for each
// application and device. The browser's own dialog has no room for what it is about: the page says that while it is there (a notice, `asks`).
//
// Nothing of it is sent. It protects somebody whose device lies open, and proves nothing to whoever answers the request.
import type { App, Owned } from "./src/index.ts";

const some = (): Uint8Array<ArrayBuffer> => crypto.getRandomValues(new Uint8Array(32));
const text = (bytes: ArrayBuffer | Uint8Array): string => btoa(String.fromCharCode(...new Uint8Array(bytes))), bytes = (text: string) => Uint8Array.from(atob(text), (c) => c.charCodeAt(0));
/** Whoever the reader saw was the owner, and not only somebody. */
const saw = (data: ArrayBuffer): Owned => (new Uint8Array(data)[32]! & 4 ? "yes" : "no");

export function passkey(app: App): (reason: string) => Promise<Owned> {
  const at = `${app.base}owner`;
  return async (reason) => {
    // (No key can be for an address of numbers, http://127.0.0.1: use a name, http://localhost.)
    if (/^[\d.]+$|:/.test(location.hostname) || !(await globalThis.PublicKeyCredential?.isUserVerifyingPlatformAuthenticatorAvailable?.())) return "none";
    // `user`: whom the key is of. A key made anew for the same one stands where the last one stood.
    const had: { user: string; key?: string; missed?: boolean } = JSON.parse(localStorage.getItem(at) || "null") ?? { user: text(some()) }, keep = (more: Partial<typeof had>) => localStorage.setItem(at, JSON.stringify({ ...had, ...more }));
    const name = app.view.shell.brand || location.host;
    app.tell("asks", reason);
    try {
      if (had.key) {
        const { response } = (await navigator.credentials.get({ publicKey: { challenge: some(), userVerification: "required", allowCredentials: [{ type: "public-key", id: bytes(had.key), transports: ["internal"] }] } })) as PublicKeyCredential;
        keep({ missed: false });
        return saw((response as AuthenticatorAssertionResponse).authenticatorData);
      }
      const made = (await navigator.credentials.create({ publicKey: {
        challenge: some(), rp: { name }, user: { id: bytes(had.user), name, displayName: name }, pubKeyCredParams: [{ type: "public-key", alg: -7 }, { type: "public-key", alg: -257 }],
        authenticatorSelection: { authenticatorAttachment: "platform", userVerification: "required", residentKey: "discouraged" },
      } })) as PublicKeyCredential;
      keep({ key: text(made.rawId), missed: false });
      return saw((made.response as AuthenticatorAttestationResponse).getAuthenticatorData());
    } catch {
      // It says the same of a no and of a key that somebody deleted. After two of these the next press makes another key.
      if (had.key) keep(had.missed ? { key: undefined, missed: false } : { missed: true });
      return "no";
    }
  };
}
