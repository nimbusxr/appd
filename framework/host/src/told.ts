// What a node decided while this host could not be asked, several changes in one request (ADR 151). What such a list is and what an
// answer to one of them says is the core's (framework/core/src/told.rs). This does them: each as if it had come by itself, after those
// that it names, and the others at the same time.
import { ask } from "./core.ts";
import type { Answer, Became } from "./core.gen.ts";
import { became } from "./answers.ts";
import { onDevice } from "./conditions.ts";

interface Deps {
  send(answer: Answer): Response;
  /** One request, as it is answered when it comes by itself. It never throws. */
  does(request: Request, url: URL): Promise<Response>;
}
/** How many of a list are done at the same time: as many as a node sends at the same time where it sends them one by one. */
const AT_ONCE = 8;
/** Once there is so much to answer with, no other is begun: all of it is in memory here. */
const MUCH = 4_000_000;

export async function told(body: string, url: URL, app: string, { send, does }: Deps): Promise<(Became | null)[] | Response> {
  const { list, refused } = ask({ op: "told", app, body });
  if (!list) return send(refused!);
  const outcomes: (Became | null)[] = list.told.map(() => null), from = Date.now(), place = places(AT_ONCE);
  let begun = false, much = 0, away = false;
  /** Of each, whether it is over: then what comes after it is begun. */
  const over: Promise<boolean>[] = [];
  for (const [i, one] of list.told.entries()) over.push((async () => {
    if ((await Promise.all(one.after.map((before) => over[before]))).includes(false)) return false;
    return place(async () => {
      // (One of them is done however little time there was. Or whoever asks with less than it takes would be told nothing for ever.)
      if (begun && (away || much >= MUCH || Date.now() - from >= list.within)) return false;
      begun = true;
      const at = new URL(one.path, url);
      const answer = await does(new Request(at, { method: one.method, headers: onDevice(new Headers(one.headers), null), body: one.body || undefined }), at);
      away ||= answer.headers.has("x-appd-away");
      const came = ask({ op: "toldCame", status: answer.status, is: became(answer), headers: Object.fromEntries(answer.headers), answer: await answer.text() });
      much += came.answer.length;
      outcomes[i] = came;
      return came.is !== null;
    });
  })());
  await Promise.all(over);
  return outcomes;
}

/** So many at the same time, and whoever comes first is first. */
function places(many: number): <T>(work: () => Promise<T>) => Promise<T> {
  const waits: (() => void)[] = [];
  return async (work) => {
    if (many > 0) many--; else await new Promise<void>((on) => waits.push(on));
    try { return await work(); } finally { const next = waits.shift(); if (next) next(); else many++; }
  };
}
