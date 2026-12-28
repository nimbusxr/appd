// What the camera sees, and a reader for codes in it. An app that wants one says so where it draws: `pieces: { scanner }`. A component says:
//
//   { "piece": { "name": "scanner", "says": { "name": "code", "formats": ["ean_13"], "over": <block> } },
//     "on": { "found": <press> }, "fallback": <block> }
//
// What was read stands under `name`, and `found` is done: once for each code, and for the same one again after another one, or when it was out
// of sight for two seconds. `formats` are the words of the Barcode Detection API; left out, all that the browser reads. `over` lies over the
// picture. The camera is asked for when this is drawn, and is off while nobody looks at the page. Where there is none, or nobody allows it, or
// the browser reads no codes (Safari and Firefox do not), the `fallback` is drawn.
import type { PieceView, Told } from "@nimbusxr/appd-web/blocks";

interface Detector { detect(from: HTMLVideoElement): Promise<{ rawValue: string }[]> }
declare const BarcodeDetector: { new (how: { formats: string[] }): Detector; getSupportedFormats(): Promise<string[]> };

const AGAIN = 2000, running = new WeakMap<HTMLElement, () => void>();
const wait = (ms: number) => new Promise((over) => setTimeout(over, ms));

export const scanner: PieceView = (at, piece) => {
  const { over } = piece.says;
  let inside = at.firstElementChild as HTMLElement | null;
  if (!inside) {
    inside = document.createElement("div");
    inside.style.cssText = "position:relative;width:100%;height:100%;aspect-ratio:1;overflow:hidden;border-radius:inherit;background:#000";
    const video = document.createElement("video"), above = document.createElement("div");
    video.muted = video.playsInline = true;
    video.style.cssText = "display:block;width:100%;height:100%;object-fit:cover";
    above.style.cssText = "position:absolute;inset:0;display:grid"; above.hidden = true;
    inside.append(video, above); at.append(inside);
    running.set(at, reads(video, piece, () => { above.style.display = "grid"; above.hidden = false; }));
  }
  if (over) piece.draw(inside.lastElementChild as HTMLElement, [over]);
  return () => { running.get(at)?.(); running.delete(at); inside.remove(); };
};

/** Reads codes for as long as nobody calls what this returns. */
function reads(video: HTMLVideoElement, piece: Told, sees: () => void): () => void {
  let on = true, stream: MediaStream | null = null;
  const off = (): void => { for (const track of stream?.getTracks() ?? []) track.stop(); stream = null; };
  void (async () => {
    const reader = await BarcodeDetector.getSupportedFormats(), { formats } = piece.says, wanted = Array.isArray(formats) ? reader.filter((one) => formats.includes(one)) : reader;
    if (!wanted.length) throw new Error("none of these codes can be read here");
    const detector = new BarcodeDetector({ formats: wanted });
    for (let last = "", seen = 0; on; await wait(100)) {
      if (document.hidden) { off(); continue; }
      if (!stream) {
        // (Fine enough for the many small squares of what one device shows another. A browser takes 640 points across where nobody says.)
        stream = await navigator.mediaDevices.getUserMedia({ video: { facingMode: "environment", width: { ideal: 1920 }, height: { ideal: 1080 } } });
        if (!on) return off();
        video.srcObject = stream; await video.play(); sees();
      }
      if (stream.getVideoTracks()[0]?.readyState !== "live") throw new Error("the camera is gone");
      const code = (await detector.detect(video).catch(() => []))[0]?.rawValue, now = Date.now();
      if (!code || !on) continue;
      if (code !== last || now - seen > AGAIN) piece.happened("found", { [piece.says.name]: code });
      last = code; seen = now;
    }
  })().catch(() => { off(); if (on) piece.cannot(); });
  return () => { on = false; off(); };
}
