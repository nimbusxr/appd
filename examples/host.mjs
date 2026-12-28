// How the scripts of the examples ask a running host: with the command `appd`, as anybody does, and as somebody who uses
// an application, over HTTP.
import { spawnSync } from "node:child_process";
import { join, resolve } from "node:path";

export const ROOT = resolve(import.meta.dirname, "..");
export const DEFAULT_URL = process.env.APPD_URL ?? "http://127.0.0.1:8787";

/** Runs a command of appd and gives what it printed: `appd(["status", "library"])`. What it says meanwhile is seen. Where it
 *  fails that is an error, with why. `url`: the host it is about. */
export function appd(args, { url = DEFAULT_URL, cwd = ROOT } = {}) {
  const { status, stdout, stderr, error } = spawnSync(join(ROOT, "framework/cli/appd"), args.map(String), { cwd, encoding: "utf8", maxBuffer: 1 << 30, stdio: ["ignore", "pipe", "pipe"], env: { ...process.env, APPD_URL: url } });
  if (error) throw error;
  if (status) throw new Error(stderr.trim().replace(/^appd: /m, "") || `appd ${args[0]} ended with ${status}`);
  process.stderr.write(stderr);
  return stdout;
}
/** The same, of a command that answers in JSON. */
export const told = (args, more) => JSON.parse(appd(args, more));
/** Makes an application what a composition says, all of which has to run then. Gives how it is with each component. */
export function open(composition, name, more) {
  const { components } = told(["apply", composition, "--as", name, "--json"], more);
  if (Object.values(components).some((is) => is !== "active")) throw new Error(`not everything is active: ${JSON.stringify(components)}`);
  return components;
}

/** Asks the host for something, as whoever uses an application does. */
export async function api(method, path, body, url = DEFAULT_URL, headers = {}) {
  const response = await fetch(url + path, { method, headers: { ...(body === undefined ? {} : { "content-type": "application/json" }), ...headers }, body: body === undefined ? undefined : JSON.stringify(body) });
  const text = await response.text();
  let data;
  try { data = JSON.parse(text); } catch { data = text; }
  return { status: response.status, headers: Object.fromEntries(response.headers), body: data };
}
