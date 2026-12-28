// What happens to a cloud (compose.yaml) meanwhile, as a scenario says it: one thing after another, with ";" between them.
//
//   wait <s>              nothing, for so many seconds
//   crash <service>...    the workerd in each of these dies, and nothing around it
//   lose <region>         every machine of a region loses its power, and its bucket is out of reach
//   back <region>         and it has them again
//   ask <path> <n>        nothing happens: this is asked for n times, one after the other and never again, and how many were
//                         answered with which status is said
//
// Whatever else is said is said to `docker compose`: "kill appd-east-b", "exec lines down east". It is about the cloud whose
// command this is (own.mjs), or the one that `cloudOf` was asked for, or else the one that everybody shares.
import { join } from "node:path";
import { dockerWith } from "../../framework/cli/docker.mjs";
import { api, patiently } from "../host.mjs";

export const nap = (ms) => new Promise((on) => setTimeout(on, ms));
const FILE = join(import.meta.dirname, "compose.yaml");
export const compose = (...words) => dockerWith({ env: { COMPOSE_FILE: FILE, ...process.env } }, "compose", ...words);
/** From now on all of this is about the cloud that an application is in. It answers what that one is called; and nothing where
 *  one process is all there is. A cloud that was lent is taken back when nobody asks for its application any more (own.mjs): so that is
 *  asked for as long as this program runs. */
export async function cloudOf(app) {
  const ask = () => api("GET", `/${app}/_health`), { status, headers } = await patiently(ask), [called, number] = (headers["x-appd-cloud"] ?? "").split(" ");
  if (status !== 200) throw new Error(`${app} does not answer: HTTP ${status}`);
  if (number) {
    Object.assign(process.env, { COMPOSE_PROJECT_NAME: called, CLOUD: number });
    setInterval(() => ask().catch(() => { /* its region may be lost just then */ }), 2000).unref();
  }
  return called;
}
const machinesOf = (region) => ["a", "b"].flatMap((zone) => [`appd-${region}-${zone}`, `balancer-${region}-${zone}`]).concat(`follower-${region}`);
const WORDS = {
  wait: (seconds) => nap(Number(seconds) * 1000),
  crash: (...services) => Promise.all(services.map((service) => compose("exec", "-T", service, "sh", "-c", "kill -KILL $(pidof workerd)"))),
  lose: (region) => Promise.all([compose("kill", ...machinesOf(region)), compose("pause", `s3-${region}`)]),
  ask: async (path, times) => {
    const answered = {};
    for (let n = 0; n < Number(times); n++) { const { status } = await api("GET", path); answered[status] = (answered[status] ?? 0) + 1; }
    return { answered };
  },
  back: async (region) => { await compose("unpause", `s3-${region}`); await compose("start", ...machinesOf(region)); },
};
/** Do all of that. `more` are words that only the one who asks knows. It answers what was done, when, and how long each took. */
export async function meanwhile(said, more = {}) {
  const done = [], all = { ...WORDS, ...more };
  for (const one of said.split(";").map((c) => c.trim()).filter(Boolean)) {
    const [word, ...rest] = one.split(/\s+/), at = Date.now();
    const told = await (all[word] ? all[word](...rest) : compose(word, ...(word === "exec" ? ["-T"] : []), ...rest));
    done.push({ said: one, at, took: Number(((Date.now() - at) / 1000).toFixed(1)), ...(word === "ask" && told) });
  }
  return done;
}
