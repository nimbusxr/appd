// How the scripts in this folder ask a running host. What they ask of its management API is signed here, as `appd` signs what it
// asks (framework/cli/src/ask.rs). That is said a second time on purpose: scenarios sign what is wrong as well, a change to either shows, and
// some of these run in containers, where there is no `appd`.
import { createHash, createPrivateKey, generateKeyPairSync, randomUUID, sign } from "node:crypto";
import { existsSync, mkdirSync, readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { DatabaseSync } from "node:sqlite";
import { DEFAULT_URL, ROOT, api as ask } from "../examples/host.mjs";

export { DEFAULT_URL, ROOT };

/** Where the management API of the host at an address is: where APPD_ADMIN_URL says, or one port below it. */
export function managementOf(url = DEFAULT_URL) {
  if (process.env.APPD_ADMIN_URL && url === DEFAULT_URL) return process.env.APPD_ADMIN_URL.replace(/\/$/, "");
  const at = new URL(url);
  at.port = String(Number(at.port) - 1);
  return at.origin;
}
/** Something of what appd keeps in the nearest `.appd`, from here upwards. */
export function kept(...path) {
  for (let at = process.cwd(); ; at = dirname(at)) {
    if (existsSync(join(at, ".appd"))) return join(at, ".appd", ...path);
    if (at === dirname(at)) return resolve(".appd", ...path);
  }
}

/** Asks a host for something. What is asked of its management API (`/_admin/...`) is asked where that is, and signed with this machine's key. */
export async function api(method, path, body, url = DEFAULT_URL, headers = {}) {
  if (!/^\/_admin(\/|$)/.test(path)) return ask(method, path, body, url, headers);
  const at = managementOf(url);
  return ask(method, path, body, at, { ...(headers.authorization ? {} : managementHeaders(myKey(), method, at + path, body === undefined ? undefined : JSON.stringify(body))), ...headers });
}
/** Asks, and asks again where the host says to (a process is handing over what it has) or nobody answered: for what
 *  may be asked twice. */
export async function patiently(ask) {
  for (let tries = 0; ; tries++) {
    const r = await ask().catch((e) => { if (!e.cause || tries === 30) throw e; });
    if (r && (r.status !== 503 || !r.headers["retry-after"] || tries === 30)) return r;
    await new Promise((on) => setTimeout(on, Number(r?.headers["retry-after"] ?? 1) * 1000));
  }
}
/** Publishes what was built, `<name>-<version>` of .appd/artifacts, or the same with another name on it. With a team's key, it is published signed. */
export async function publish({ manifest, bytes }, key = null) {
  const { name, version } = manifest;
  const r = await patiently(() => api("PUT", `/_admin/artifacts/${name}/${version}`, { manifest, [manifest.files ? "files" : "wasm"]: bytes.toString("base64"), ...(key ? signArtifact(key, manifest, bytes) : {}) }));
  if (r.status >= 300) throw new Error(`publishing ${name}@${version} failed: ${r.body?.error?.message ?? r.status}`);
}
/** Something as `appd build` left it. */
export function built(name, version) {
  const base = kept("artifacts", `${name}-${version}`), manifest = JSON.parse(readFileSync(`${base}.json`, "utf8"));
  return { manifest, bytes: readFileSync(`${base}.${manifest.files ? "web" : "wasm"}`) };
}

// ------------------------------------------------------------------ keys and signatures
//
// Ed25519. A key file is { "key": "<public half, base64>", "secret": "<private half, PKCS#8, base64>" }.

/** A new key pair, as a key file holds it. */
export function newKey() {
  const { publicKey, privateKey } = generateKeyPairSync("ed25519");
  return { key: publicKey.export({ format: "der", type: "spki" }).subarray(-32).toString("base64"), secret: privateKey.export({ format: "der", type: "pkcs8" }).toString("base64") };
}
export const readKey = (file) => JSON.parse(readFileSync(file, "utf8"));
/** The key the host here is managed with: in the file APPD_KEY names, or the one it was started with. */
let mine;
export const myKey = () => (mine ??= readKey(process.env.APPD_KEY ? resolve(process.env.APPD_KEY) : kept("operator.json")));
export const signature = (key, message) => sign(null, Buffer.from(message), createPrivateKey({ key: Buffer.from(key.secret, "base64"), format: "der", type: "pkcs8" })).toString("base64");
export const sha256hex = (data) => createHash("sha256").update(data).digest("hex");
/** The headers of a request of the management API, signed as RFC 9421 has it. */
export function managementHeaders(key, method, url, body) {
  const { host, pathname, search } = new URL(url), digest = body === undefined ? null : `sha-256=:${createHash("sha256").update(body).digest("base64")}:`;
  const covers = Object.entries({ "@method": method, "@authority": host, "@path": pathname, ...(search ? { "@query": search } : {}), ...(digest ? { "content-digest": digest } : {}) });
  const says = `(${covers.map(([name]) => `"${name}"`).join(" ")});created=${Math.floor(Date.now() / 1000)};nonce="${randomUUID()}";keyid="${key.key}";tag="appd-manage"`;
  const base = [...covers.map(([name, value]) => `"${name}": ${value}`), `"@signature-params": ${says}`].join("\n");
  return { "signature-input": `appd=${says}`, signature: `appd=:${signature(key, base)}:`, ...(digest ? { "content-digest": digest } : {}) };
}
/** A token for what cannot sign: for all this key may do, or for less. */
export function managementToken(key, { minutes = 15, look = false, app } = {}) {
  const part = (value) => Buffer.from(JSON.stringify(value)).toString("base64url"), iat = Math.floor(Date.now() / 1000);
  const what = `${part({ alg: "EdDSA", typ: "appd-manage+jwt", kid: key.key })}.${part({ iat, exp: iat + Math.round(minutes * 60), jti: randomUUID(), ...(look ? { look } : {}), ...(app ? { app } : {}) })}`;
  return `${what}.${Buffer.from(signature(key, what), "base64").toString("base64url")}`;
}
/** JSON with the names in an object in their order: the form a manifest is signed in. */
const canonical = (value) => (value === null || typeof value !== "object" ? JSON.stringify(value ?? null) : Array.isArray(value) ? `[${value.map(canonical).join(",")}]` : `{${Object.keys(value).sort().map((k) => `${JSON.stringify(k)}:${canonical(value[k])}`).join(",")}}`);
/** A team's signature of what it built. */
export const signArtifact = (key, manifest, bytes) => ({ signer: key.key, signature: signature(key, `appd-artifact\n${manifest.name}@${manifest.version}\n${sha256hex(canonical(manifest))}\n${sha256hex(bytes)}`) });
/** The operator's word on which teams, and which origin, an application trusts. `teams` is team name -> public key. */
export function trustDocument(key, app, version, origin, teams) {
  const payload = JSON.stringify({ app, version, origin, teams });
  return { payload, signer: key.key, signature: signature(key, `appd-trust\n${payload}`) };
}

// ------------------------------------------------------------------ what this machine holds only a few of at a time

/** One of so many places, whoever waits for one. It is given back with `free`, or when this process ends, however it does. */
export async function placeAmong(what, most) {
  for (;; await new Promise((on) => setTimeout(on, 300))) for (let no = 1; no <= most; no++) { const it = place(what, no); if (it) return it; }
}
/** This one of them, if nobody has it. */
export function place(what, no) {
  const folder = join(ROOT, ".data", "places", what); mkdirSync(folder, { recursive: true });
  const it = new DatabaseSync(join(folder, String(no)), { timeout: 0 });
  try { it.exec("BEGIN EXCLUSIVE"); return { no, free: () => it.close() }; } catch { it.close(); return null; }
}
