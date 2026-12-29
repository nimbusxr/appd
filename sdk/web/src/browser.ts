// The browser, as what the SDK runs in. Nothing else in here names anything that only a browser has.
import type { Carrier, Device } from "./device.ts";
import type { Visits } from "./visit.ts";

/** Where it is written down, for this tab alone, that somebody was led outside. */
const LEFT = "appd:left";

export const browser: Device = {
  address: () => location.href,
  get: (name) => localStorage.getItem(name) ?? "",
  set: (name, value) => { if (value) localStorage.setItem(name, value); else localStorage.removeItem(name); },
  seen: () => !document.hidden,
  online: () => navigator.onLine,
  random: (bytes) => crypto.getRandomValues(bytes),
  locate: (tell) => navigator.geolocation?.watchPosition(({ coords }) => tell({ lat: coords.latitude, lng: coords.longitude }), () => {}, { enableHighAccuracy: true, maximumAge: 1000 }),
  // (The browser says so to all pages but the one that wrote it.)
  others: (tell) => addEventListener("storage", tell),
  assistant: () => { const its = (document as any).modelContext; return its?.registerTool && its; },
  // The page goes, and another one of the application is there when they are back. That one is at the place where they left: what they came
  // back with is in no address any more, nor in the browser's history.
  visits: {
    open: (to, note, back) => new Promise((over) => {
      sessionStorage.setItem(LEFT, JSON.stringify({ note, back, from: location.href }));
      // (They went back instead, and the browser had kept the page as it was.)
      const again = (e: PageTransitionEvent): void => { if (!e.persisted) return; removeEventListener("pageshow", again); sessionStorage.removeItem(LEFT); over(null); };
      addEventListener("pageshow", again);
      location.assign(to);
    }),
    came() {
      let left: { note: string; back: string; from: string } | null = null;
      try { left = JSON.parse(sessionStorage.getItem(LEFT) ?? "null"); sessionStorage.removeItem(LEFT); } catch { /* nothing is written down here */ }
      const at = location.href;
      // (Opened anew without anything behind the address: they did not come back from there.)
      if (!left || at.split("?")[0] !== left.back || !location.search) return null;
      history.replaceState(null, "", left.from);
      return { note: left.note, at };
    },
  } satisfies Visits,
  // With no connection, this browser answers by itself (ADR 83), where the web app came with the worker
  // that does it (`"offline": true` in its web.json: `appd build` says so in the page) and the browser can run it. Until then, and otherwise, nothing is different.
  carrier: {
    async begin(base, on) {
      const workers = navigator.serviceWorker, worker = document.querySelector?.<HTMLLinkElement>("link[rel=appd-worker]")?.href;
      // (It is a megabyte or two, once. Whoever asked their browser to save data is not sent it.)
      if (!worker || !workers || !("Suspending" in WebAssembly) || (navigator as any).connection?.saveData) return;
      const taken = (): void => { if (workers.controller?.scriptURL.includes(`${base}_web/`)) on.taken("browser"); };
      workers.addEventListener("message", (e) => { if (e.data?.appd === "said") on.said(); });
      workers.addEventListener("controllerchange", taken);
      if (!await workers.register(worker, { scope: base }).catch(() => null)) return;
      taken();
      // A page that is opened in the very moment the worker begins may be left without it, and the browser never gives it one afterwards: it says that it is there.
      if (!workers.controller) void workers.ready.then((its) => its.active?.postMessage({ appd: "here" }));
      addEventListener("online", on.woke); addEventListener("offline", on.woke); document.addEventListener("visibilitychange", on.woke);
    },
    tick: () => navigator.serviceWorker.controller?.postMessage({ appd: "tick" }),
    // A browser may throw away what a site keeps. With this in it, it is asked not to.
    holds: () => void navigator.storage?.persist?.().catch(() => false),
  } satisfies Carrier,
};
