// Tools for assistants (ADR 61), and the assistants let in from outside to use them (ADR 62).
// What is allowed is the core's to say (framework/core/src/tools.rs); this hears the requests, keeps what
// has to be kept, and makes the request a tool makes through the front door, as any other.
//
//   POST /{app}/{scope}/_mcp/{shell}       MCP (Streamable HTTP, answered as JSON): the shell's tools
//   POST /{app}/{scope}/_tools/{shell}/{tool}  a tool, used by the person through their own page
//                                          or app (WebMCP, Siri, Gemini), with their own session
//   GET  /.well-known/oauth-protected-resource/{app}/{scope}/_mcp/{shell}
//   GET  /.well-known/oauth-authorization-server/{app}
//   GET  /{app}/_oauth/authorize           the page where the person lets an assistant in
//   POST /{app}/_oauth/authorize           their answer, sent with the session of the application's page
//   POST /{app}/_oauth/token               a code or a refresh token, for an access token
//   POST /{app}/_oauth/revoke              a refresh token, given back: the assistant is cut off
//
// Nothing here works until the operator has set the secret `mcp/token-key` (32 characters or
// more): it signs the tokens, and every host of a deployment has the same.
import { ask } from "./core.ts";
import { registry, within } from "./runtime.ts";
import type { Env } from "./runtime.ts";
import { json as said, written } from "./answers.ts";
import { DEVICE } from "./conditions.ts";
import { taken } from "./taken.ts";
import type { Assistants } from "./assistants.ts";
import type { Answer, Asking, Assistant, Came, Grant, Tool } from "./core.gen.ts";

/** What this needs of the front door (index.ts). */
interface Front {
  business(request: Request, env: Env, ctx: ExecutionContext, url: URL, app: string, scope: string, path: string): Promise<Response>;
  subjectOf(request: Request, env: Env, ctx: ExecutionContext, app: string, scope: string): Promise<Asking>;
  send(a: Answer, more?: Record<string, string>): Response;
}

const json = (body: unknown, status = 200, headers: Record<string, string> = {}) => said(body, status, { "cache-control": "no-store", ...headers });
const refused = (status: number, code: string, message: string) => json({ error: { code, message } }, status);
const enc = encodeURIComponent;
const random = (n = 32) => btoa(String.fromCharCode(...crypto.getRandomValues(new Uint8Array(n)))).replace(/\+/g, "-").replace(/\//g, "_").replace(/=+$/, "");

/** How long the person has to answer. */
const ASKING_MS = 10 * 60_000;

/** What signs what assistants hold. Each of their requests needs it, and it is one for all applications: a thread asks for it
 *  every few seconds, and not each time. (One that is set is there at once.) */
const KEY_MS = 5_000;
let known: { at: number; key: string } | null = null;
async function keyOf(env: Env): Promise<string | null> {
  const now = Date.now();
  if (known && now >= known.at && now < known.at + KEY_MS) return known.key;
  const key = await registry(env).secret("mcp/token-key");
  known = typeof key === "string" && key.length >= 32 ? { at: now, key } : null;
  return known && known.key;
}
const issuerOf = (url: URL, app: string) => `${url.origin}/${enc(app)}`;
const resourceOf = (url: URL, app: string, scope: string, shell: string) => `${url.origin}/${enc(app)}/${enc(scope)}/_mcp/${enc(shell)}`;
const metadataOf = (url: URL, app: string, scope: string, shell: string) => `${url.origin}/.well-known/oauth-protected-resource/${enc(app)}/${enc(scope)}/_mcp/${enc(shell)}`;

/** The assistants that somebody let in to a scope: those are kept at a place of their own (assistants.ts). */
type Place = Pick<Assistants, "letIn" | "came" | "stands" | "there" | "cutOff">;
const at = (env: Env, place: string): Place => env.ASSISTANTS.get(env.ASSISTANTS.idFromName(place));
const placeOf = (key: string, app: string, scope: string, subject: string): string => ask({ op: "assistantsPlace", key, app, scope, subject })!;
/** Whether an assistant is still let in: whoever holds a token that is good was, when they were given it. */
const stands = async (env: Env, key: string, app: string, scope: string, grant: Grant): Promise<boolean> => at(env, placeOf(key, app, scope, grant.subject)).stands(grant.grant);
/** For a component that shows somebody whom they let in (context.ts). `cut`: one of them, who is let in no more. */
export async function letIn(env: Env, app: string, scope: string, subject: string, cut: string | null): Promise<Assistant[] | boolean> {
  const key = await keyOf(env);
  if (!key) return cut === null ? [] : false;
  const place = at(env, placeOf(key, app, scope, subject));
  return cut === null ? place.there() : place.cutOff(cut);
}

/** Who asks, as this passes it on: their session, and the device they ask from. */
const asker = (request: Request): Record<string, string> => Object.fromEntries(["authorization", DEVICE].map((name) => [name, request.headers.get(name)]).filter(([, value]) => value !== null));
/** The tools a shell offers, as whoever `as` says. */
async function toolsOf(front: Front, env: Env, ctx: ExecutionContext, url: URL, app: string, scope: string, shell: string, as: Record<string, string>): Promise<{ brand: string; tools: Tool[]; stays: unknown }> {
  const at = new URL(`/${enc(app)}/${enc(scope)}/tools/${enc(shell)}`, url);
  const r = await front.business(new Request(at, { headers: as }), env, ctx, at, app, scope, within(at));
  if (!r.ok) return { brand: "", tools: [], stays: null };
  const said = (await r.json().catch(() => ({}))) as { brand?: string; tools?: any[]; assistants?: unknown };
  return {
    brand: said.brand ?? "",
    stays: said.assistants ?? null,
    tools: (said.tools ?? []).map((t) => ({ name: String(t.name), description: String(t.description ?? ""), method: String(t.method), path: String(t.path), input: t.input ?? null, acts: t.acts === true })),
  };
}

/** Whether a token is one of ours for assistants: sessions are never three parts with dots. */
export const isAssistantToken = (token: string) => token.split(".").length === 3;

/** Who a request with an assistant's token is from: the person who let it in, on a route one of
 *  the shell's tools calls, and on one that acts only if they let it act. Otherwise nobody. */
export async function assistantAsking(request: Request, env: Env, ctx: ExecutionContext, app: string, scope: string, token: string, front: Front): Promise<Asking> {
  const nobody = (refused: string): Asking => ({ subject: null, closed: true, refused });
  const elsewhere = "an assistant's token is good at the MCP address it was given for, and on the routes of its tools";
  const url = new URL(request.url), prefix = `/${enc(app)}/${enc(scope)}`;
  if (!url.pathname.startsWith(prefix + "/")) return nobody(elsewhere);
  const key = await keyOf(env);
  if (!key) return nobody("this application lets no assistant in");
  // The token says which shell's address it is for; it is then checked as a token for that address.
  let audience: unknown;
  try { audience = JSON.parse(atob(token.split(".")[1].replace(/-/g, "+").replace(/_/g, "/"))).aud; } catch { return nobody("this is not a token of ours"); }
  const base = `${url.origin}${prefix}/_mcp/`;
  if (typeof audience !== "string" || !audience.startsWith(base)) return nobody(elsewhere);
  const shell = decodeURIComponent(audience.slice(base.length));
  const admitted = ask({ op: "toolsAccess", authorization: `Bearer ${token}`, key, issuer: issuerOf(url, app), resource: audience, metadata: "", now: Date.now() });
  if (!admitted.grant) return nobody(JSON.parse(admitted.refused!.body).error.message);
  if (!(await stands(env, key, app, scope, admitted.grant))) return nobody("this assistant was cut off");
  const path = within(url), asking = { subject: admitted.grant.subject, closed: false };
  if (request.method === "GET" && path === `/tools/${enc(shell)}`) return asking;
  const { tools } = await toolsOf(front, env, ctx, url, app, scope, shell, { authorization: `Bearer ${token}` });
  const led = ask({ op: "toolsWays", tools, scopes: admitted.grant.scopes, method: request.method, path });
  // Whether what is served there is what the tool is for is seen where that is found (framework/core/src/data.rs, `route`).
  return led.refused ? nobody(led.refused) : { ...asking, tools: led.ways };
}

/** Which tool a request was made for, noted on it: it is served what that tool leads to, and nothing
 *  else. Whoever else says so of a request of theirs has only less. */
const FOR_TOOL = "x-appd-tool";
export function heldTo(request: Request, asking: Asking): Asking {
  const said = request.headers.get(FOR_TOOL);
  if (said === null || asking.tools) return asking;
  let tool = "";
  try { tool = decodeURIComponent(said); } catch { /* what cannot be read leads nowhere */ }
  return { ...asking, tools: [tool] };
}

/** One MCP message to a shell's address. */
export async function mcp(request: Request, env: Env, ctx: ExecutionContext, url: URL, app: string, scope: string, shell: string, front: Front): Promise<Response> {
  const key = await keyOf(env);
  if (!key) return refused(404, "NOT_FOUND", "this application lets no assistant in");
  // A page of another site may not speak to this address through someone's browser.
  const origin = request.headers.get("origin");
  if (origin && origin !== url.origin) return refused(403, "FORBIDDEN", "not from a page of another site");
  if (request.method !== "POST") return new Response(null, { status: 405, headers: { allow: "POST" } });
  const metadata = metadataOf(url, app, scope, shell), authorization = request.headers.get("authorization");
  const admitted = ask({ op: "toolsAccess", authorization, key, issuer: issuerOf(url, app), resource: resourceOf(url, app, scope, shell), metadata, now: Date.now() });
  if (!admitted.grant) return front.send(admitted.refused!);
  if (!(await stands(env, key, app, scope, admitted.grant))) return front.send(ask({ op: "toolsAccess", authorization: null, key, issuer: "", resource: "", metadata, now: 0 }).refused!);
  const text = await request.text();
  let method = "";
  try { method = String(JSON.parse(text)?.method ?? ""); } catch { /* the core says what is wrong with it */ }
  const tools = method.startsWith("tools/") ? (await toolsOf(front, env, ctx, url, app, scope, shell, { authorization: authorization! })).tools : null;
  const step = ask({ op: "toolsMessage", text, version: request.headers.get("mcp-protocol-version"), tools, scopes: admitted.grant.scopes, challenge: `resource_metadata="${metadata}"` });
  if (step.reply) return step.reply.body ? front.send(step.reply) : new Response(null, { status: step.reply.status });
  // The tool's route, as the person, through the front door: it is finished if this host dies
  // under it, and done once however often the assistant asks.
  const call = step.call!, at = new URL(`/${enc(app)}/${enc(scope)}${call.path}`, url);
  const headers: Record<string, string> = { authorization: authorization! };
  if (call.body !== null) { headers["content-type"] = "application/json"; headers["idempotency-key"] = `mcp-${random(18)}`; }
  const r = await front.business(new Request(at, { method: call.method, headers, body: call.body ?? undefined }), env, ctx, at, app, scope, within(at));
  return front.send(ask({ op: "toolsResult", id: call.id, status: r.status, body: await r.text() }));
}

/** A tool used by the person themselves: the page hands it to the browser's assistant, the app
 *  to Siri and Gemini. The input is checked as an assistant's would be, and the tool's route is
 *  asked as the person, through the front door. The answer is the route's own. */
export async function useTool(request: Request, env: Env, ctx: ExecutionContext, url: URL, app: string, scope: string, shell: string, name: string, front: Front): Promise<Response> {
  if (request.method !== "POST") return new Response(null, { status: 405, headers: { allow: "POST" } });
  const origin = request.headers.get("origin");
  if (origin && origin !== url.origin) return refused(403, "FORBIDDEN", "not from a page of another site");
  let input: unknown;
  try { input = JSON.parse((await request.text()) || "{}"); } catch { return refused(400, "BAD_INPUT", "the input is JSON"); }
  const { tools } = await toolsOf(front, env, ctx, url, app, scope, shell, asker(request));
  const used = ask({ op: "toolsUse", tools, name, input: input as any });
  if (used.refused) return front.send(used.refused);
  const call = used.call!, at = new URL(`/${enc(app)}/${enc(scope)}${call.path}`, url);
  const headers: Record<string, string> = asker(request);
  // Offered by a component of the scope (the application's own assistant, ADR 64), which named
  // a route of its own to be told what came of it: however often the offer is pressed, it is
  // one change, and the component hears of it once it is done.
  const tell = url.searchParams.get("tell");
  if (tell !== null && !ask({ op: "toolsTold", tell, tool: name, input: input as any, status: 0, answer: "" })) return refused(400, "BAD_TELL", "what is told of a pressed tool is a route of this scope");
  if (call.body !== null) { headers["content-type"] = "application/json"; headers["idempotency-key"] = tell ? `offer ${tell}` : request.headers.get("idempotency-key") ?? `tool-${random(18)}`; }
  // What was put into it may be where somebody else serves something, who offered that to no assistant.
  const its = { ...headers, [FOR_TOOL]: encodeURIComponent(tools.find((tool) => tool.name === name)!.path) };
  const done = await front.business(new Request(at, { method: call.method, headers: its, body: call.body ?? undefined }), env, ctx, at, app, scope, within(at));
  if (!tell || !done.ok) return done;
  const told = ask({ op: "toolsTold", tell, tool: name, input: input as any, status: done.status, answer: await done.clone().text() });
  if (!told) return done;
  const to = new URL(`/${enc(app)}/${enc(scope)}${told.path}`, url);
  // Not hearing of it undoes nothing: pressed again, the answer is the same and it is told again.
  await front.business(new Request(to, { method: told.method, headers: { ...headers, "content-type": "application/json", "idempotency-key": `told ${tell}` }, body: told.body! }), env, ctx, to, app, scope, within(to)).catch(() => null);
  return done;
}

/** What is under /.well-known/, at the root of this host's address or at an application's own: the documents that say where an assistant is
 *  let in, and the files of applications. */
export async function wellKnown(env: Env, url: URL): Promise<Response> {
  const it = ask({ op: "wellKnown", path: url.pathname });
  const file = it.do === "file" ? await registry(env).file(it.app, it.name) : null;
  if (file) return written(file.text, file.type, 200);
  if (it.do === "file" || it.do === "nothing") return refused(404, "NOT_FOUND", "nothing is described here");
  if (!(await keyOf(env))) return refused(404, "NOT_FOUND", "this application lets no assistant in");
  const about = it.do === "resource"
    ? ask({ op: "toolsResourceMetadata", resource: resourceOf(url, it.app, it.scope, it.shell), issuer: issuerOf(url, it.app), name: `${it.app} ${it.shell}` })
    : ask({ op: "toolsServerMetadata", issuer: issuerOf(url, it.app) });
  return json(about, 200, { "access-control-allow-origin": "*" });
}

/** What a client says it is, read from its address. */
async function documentOf(env: Env, id: string): Promise<unknown | null> {
  const via = env.DEV_CLIENTS === "1" && id.startsWith("http://") ? env.OUTSIDE : env.CLIENTS;
  try {
    const r: Response = await via.fetch(id, { headers: { accept: "application/json" }, redirect: "manual", signal: AbortSignal.timeout(5000) });
    if (r.status !== 200) return null;
    // Whoever asks says where it is, and may have made it for this: it is read no further than it may be long.
    const text = await taken(r.body, 16_384);
    return text && JSON.parse(new TextDecoder().decode(text));
  } catch { return null; }
}

/** The MCP address an authorization request names, if it is one of this application's. */
function resourceAsked(url: URL, app: string, resource: string): { scope: string; shell: string } | null {
  const base = `${url.origin}/${enc(app)}/`;
  if (!resource.startsWith(base)) return null;
  const rest = resource.slice(base.length).split("/");
  return rest.length === 3 && rest[1] === "_mcp" && rest[0] && rest[2] ? { scope: decodeURIComponent(rest[0]), shell: decodeURIComponent(rest[2]) } : null;
}

const page = (front: Front, why: string) => front.send(ask({ op: "toolsRefusalPage", why }));
const words = (name: string) => name.charAt(0).toUpperCase() + name.slice(1).replace(/_/g, " ");

/** The sign-in: /{app}/_oauth/{authorize|token|revoke}. */
export async function oauth(request: Request, env: Env, ctx: ExecutionContext, url: URL, app: string, what: string, front: Front): Promise<Response> {
  const key = await keyOf(env);
  if (!key) return refused(404, "NOT_FOUND", "this application lets no assistant in");
  const issuer = issuerOf(url, app), now = Date.now();

  if (what === "authorize" && request.method === "GET") {
    const query = ask({ op: "toolsQuery", query: url.search });
    const id = query.client_id ?? "";
    const wrong = ask({ op: "toolsClientUrl", id, dev: env.DEV_CLIENTS === "1" });
    if (wrong) return page(front, wrong);
    const document = await documentOf(env, id);
    if (document === null) return page(front, "this assistant's document could not be read");
    const checked = ask({ op: "toolsClient", id, document: document as any });
    if (!checked.client) return page(front, checked.error!);
    const asked = resourceAsked(url, app, query.resource ?? "");
    const authorizing = ask({ op: "toolsAuthorize", query: url.search, client: checked.client, issuer, resources: asked ? [query.resource] : [] });
    if (authorizing.shown) return page(front, authorizing.shown);
    if (authorizing.back) return new Response(null, { status: 302, headers: { location: authorizing.back, "cache-control": "no-store" } });
    // Anybody can ask. So nothing is kept of it until the person has answered: it goes with the page, and comes back.
    const { brand, tools, stays: said } = await toolsOf(front, env, ctx, url, app, asked!.scope, asked!.shell, {});
    const { stays, error } = ask({ op: "assistantStays", said: said as any });
    if (!stays) return page(front, error!);
    const pending = authorizing.pending!, request_ = ask({ op: "toolsWaiting", key, waiting: { id: random(18), app, scope: asked!.scope, pending, stays, until: now + ASKING_MS } })!;
    return front.send(ask({ op: "toolsConsent", pending, stays, request: request_, brand: brand || app, app, scope: asked!.scope, acting: tools.filter((t) => t.acts).map((t) => words(t.name)) }));
  }

  if (what === "authorize" && request.method === "POST") {
    // Only the page above answers, from this address, with the session the application's page keeps here.
    if (request.headers.get("origin") !== url.origin) return refused(403, "FORBIDDEN", "the answer comes from the page that asked");
    const body = (await request.json().catch(() => ({}))) as { request?: string; allow?: boolean };
    const waiting = ask({ op: "toolsWaited", key, app, token: String(body.request ?? ""), now });
    if (!waiting) return refused(400, "EXPIRED", "this has expired: ask the assistant to connect again");
    const { pending, scope } = waiting;
    const back = (params: [string, string][]) => json({ redirect: ask({ op: "toolsRedirect", redirect: pending.redirect, params: [...params, ...(pending.state !== null ? [["state", pending.state] as [string, string]] : []), ["iss", issuer]] }) });
    if (body.allow !== true) return back([["error", "access_denied"]]);
    // One that was let in already asks for the person, and is not them.
    if (isAssistantToken(ask({ op: "token", authorization: request.headers.get("authorization") }))) return refused(401, "UNAUTHORIZED", "only the person themselves lets an assistant in");
    const asking = await front.subjectOf(new Request(new URL(`/${enc(app)}/${enc(scope)}/`, url), { headers: { authorization: request.headers.get("authorization") ?? "" } }), env, ctx, app, scope);
    if (!asking.subject) return refused(401, "UNAUTHORIZED", "sign in first, then answer");
    const place = placeOf(key, app, scope, asking.subject);
    if (!(await at(env, place).letIn(waiting, asking.subject))) return refused(400, "EXPIRED", "this was answered already");
    return back([["code", ask({ op: "assistantPass", key, app, pass: { place, id: waiting.id, number: 1 } })!]]);
  }

  if (what === "token" && request.method === "POST") {
    const form = await request.text(), given = ask({ op: "toolsQuery", query: form });
    const pass = ask({ op: "assistantPassed", key, app, text: given.code ?? given.refresh_token ?? "" });
    // (One that nobody here signed is asked about nowhere.)
    const came: Omit<Came, "kept"> = pass ? await at(env, pass.place).came(pass.id, pass.number, form) : ask({ op: "assistantCame", kept: null, number: 0, form, now });
    if (!came.grant) return json(came.error, 400);
    const { grant, seconds } = came;
    return json({
      access_token: ask({ op: "toolsSign", key, issuer, grant, jti: random(12), seconds, now }), token_type: "Bearer", expires_in: seconds,
      refresh_token: ask({ op: "assistantPass", key, app, pass: { ...pass!, number: pass!.number + 1 } }), scope: grant.scopes.join(" "),
    });
  }

  if (what === "revoke" && request.method === "POST") {
    const given = ask({ op: "toolsQuery", query: await request.text() }), pass = ask({ op: "assistantPassed", key, app, text: given.token ?? "" });
    if (pass) await at(env, pass.place).cutOff(pass.id);
    return new Response(null, { status: 200 });
  }
  return refused(404, "NOT_FOUND", "use /_oauth/authorize, /_oauth/token or /_oauth/revoke");
}
