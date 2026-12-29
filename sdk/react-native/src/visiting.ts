// How somebody gets to an address outside and back (`sdk/web/src/visit.ts`), on a phone.
import type { Visits } from "@nimbusxr/appd-web";
import type { Spec } from "./NativeAppdDevice.ts";

/** What somebody had pressed is kept with the device's passwords while they are outside: Android may end the app meanwhile. `address`: of which application. */
export function visiting(native: Pick<Spec, "keep" | "kept" | "visit" | "came">, address: string, back: string): Visits {
  const name = `visit:${address}`;
  return {
    back,
    async open(to, note, back) {
      native.keep(name, note);
      try { return (await native.visit(to, back)) || null; } finally { native.keep(name, ""); }
    },
    came() {
      const note = native.kept(name);
      if (!note) return null;
      native.keep(name, "");
      const at = native.came();
      return at ? { note, at } : null;
    },
  };
}
