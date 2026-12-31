// The management API (ADR 88): artifacts, compositions, secrets, nodes, and who may look and steer.
//
// It has a port of its own (framework/host/workerd.capnp), and is nowhere on the one applications are at.
// Whoever asks signs what they ask with a key: an operator's, which this host was started with or was told
// since (ADR 160), or a team's that an application here trusts. Who that is, and what they may ask, is the core's to
// say (framework/core/src/manage.rs). What they ask is written down before it is done (asked.ts).
import { WorkerEntrypoint } from "cloudflare:workers";
import { answer, json, misdirected, moving, notAStep, shown } from "./answers.ts";
import { codeOf, keepBuild, shared } from "./builds.ts";
import { everywhere } from "./regions.ts";
import { added, together } from "./changes.ts";
import type { Replayed } from "./changes.ts";
import { ask, means } from "./core.ts";
import type { Change, Known, Manager, Operators, TeamKey } from "./core.gen.ts";
import { embedsOf } from "./edge.ts";
import { away, busy, nap, why } from "./again.ts";
import { says } from "./logs.ts";
import { OPERATORS } from "./registry.ts";
import type { Keep, Node, Published, Registry, SecretSet } from "./registry.ts";
import { allChanges, b64, changesOf, fingerprint, ledgerOf, originKey, published, registry, supervisor, unb64 } from "./runtime.ts";
import type { Env } from "./runtime.ts";
import { carried } from "./taken.ts";
import { timesFrom, wholeOf } from "./times.ts";
import { inFiles, isCertificate, looksAt } from "./tls.ts";

const BROWSERS = ask({ op: "browsers" });
export class Management extends WorkerEntrypoint<Env> {
  async fetch(request: Request): Promise<Response> { return shown(await this.#answered(request), BROWSERS, request.headers); }
  async #answered(request: Request): Promise<Response> {
    const not = misdirected(request, (said) => ask({ op: "isHost", said }));
    if (not) return not;
    const { env, ctx } = this, url = new URL(request.url), { method } = request;
    try {
      const parts = url.pathname.split("/").filter(Boolean).map(decodeURIComponent);
      if (parts.shift() !== "_admin") return json({ error: { code: "NOT_FOUND", message: "this is the management API: /_admin/..." } }, 404);
      const { looks, carries } = means(request), twice = looks || method === "PUT", id = crypto.randomUUID(), at = Date.now();

      // Who asks. Nothing of the body is read for somebody nobody knows.
      const asked = { method, scheme: url.protocol.slice(0, -1), authority: url.host, path: url.pathname, query: url.search.slice(1), headers: Object.fromEntries(request.headers), body: request.body !== null && request.headers.get("content-length") !== "0" };
      const known = (changed: Operators | null, teams: TeamKey[] | null): Known => ask({ op: "manages", asked, operators: env.OPERATORS ?? "", changed, teams, now: at });
      // (Nobody is asked anything for what is not signed as it should be.)
      const asks = async (): Promise<Known> => {
        const first = known(null, null);
        if (first.is === "refused" && first.code !== "LOCKED") return first;
        const changed = await operators(env), who = known(changed, null);
        return who.is === "stranger" ? known(changed, await stubborn(() => registry(env).teams())) : who;
      };
      let who = await asks();
      if (who.is !== "manager") return turnedAway(request, url, who.is === "refused" ? who : { code: "UNKNOWN_KEY", message: "nobody here knows this key" });
      const may = ask({ op: "carries", path: url.pathname }), bytes = carries ? await carried(request, may) : new Uint8Array();
      if (!bytes) return new Response(may.refusal.body, { status: may.refusal.status, headers: { "content-type": may.refusal.type } });
      // (Whoever sends something slowly may have been removed while they did.)
      if (asked.body && (who = await asks()).is !== "manager") return turnedAway(request, url, who.is === "refused" ? who : { code: "UNKNOWN_KEY", message: "nobody here knows this key" });
      const { manager } = who as Extract<Known, { is: "manager" }>;
      if (asked.body ? manager.digest && b64(new Uint8Array(await crypto.subtle.digest(manager.digest.algorithm, bytes))) !== manager.digest.value : bytes.length > 0) return turnedAway(request, url, { code: "BAD_SIGNATURE", message: "this is not the body that was signed" }, manager);
      let body: any = {};
      try { if (bytes.length) body = JSON.parse(new TextDecoder().decode(bytes)) ?? {}; } catch { return json({ error: { code: "BAD_REQUEST", message: "the body is not JSON" } }, 400); }

      const why = ask({ op: "mayNotManage", manager, method, parts, query: url.search.slice(1) });
      if (looks && why === null) return await patiently(true, () => managed(request, body, manager, env, ctx, url, parts));
      // It is written down where it belongs: with its application, if an operator asks or it is one
      // that trusts the team. Nobody makes an application by being refused at one.
      const app = parts[0] === "apps" && parts[1] && (!manager.team || manager.team.includes(parts[1])) ? parts[1] : null, book = app ? supervisor(env, app) : registry(env);
      const line = await stubborn(() => book.asked({ id, at, who: manager.who, team: manager.team !== null, key: manager.key, nonce: manager.nonce, method, path: url.pathname + url.search, what: typeof body.artifact === "string" ? body.artifact : parts[0] === "operators" && typeof body.key === "string" ? body.key : null })) as number | null;
      if (line === null) return turnedAway(request, url, { code: "ASKED_BEFORE", message: "this very request was asked before: what is asked again is signed again" }, manager);
      const said = why ? json({ error: { code: "FORBIDDEN", message: why } }, 403) : await patiently(twice, () => managed(request, body, manager, env, ctx, url, parts)).catch((e: unknown) => failed(e));
      const code = said.status >= 400 ? ((await said.clone().json().catch(() => null)) as any)?.error?.code ?? null : null;
      if (said.status === 403) refusing(request, url, code, manager);
      await stubborn(() => book.ended(line, said.status, code)).catch(() => {});
      return said;
    } catch (e) { return failed(e); }
  }
}
const failed = (e: unknown): Response => (e instanceof URIError ? json({ error: { code: "BAD_REQUEST", message: "this address cannot be read" } }, 400) : away(e) ? moving(why(e)) : json({ error: { code: "INTERNAL", message: (e as Error).message ?? String(e) } }, 500));

/** Somebody was refused. The process says so where its operator reads what it says, whoever it was:
 *  only what someone with a key was refused is written down as well, or anybody could fill it. */
const refusing = (request: Request, url: URL, code: string | null, manager: Manager | null) =>
  says("warn", "somebody who manages this host was refused", { refused: code, who: manager?.who ?? null, key: manager?.key ?? null, method: request.method, path: url.pathname });
function turnedAway(request: Request, url: URL, { code, message }: { code: string; message: string }, manager: Manager | null = null): Response {
  refusing(request, url, code, manager);
  return json({ error: { code, message } }, 401, { "www-authenticate": 'Bearer realm="appd"' });
}

/** Something this host asks of itself, again while what it needs is being taken over. */
async function stubborn<T>(what: () => Promise<T>): Promise<T> {
  for (let until = Date.now() + 20_000, wait = 200; ; wait = Math.min(wait * 2, 1000)) {
    try { return await what(); } catch (e) { if (!away(e) || busy(e) || Date.now() > until) throw e; }
    await nap(wait);
  }
}

/** What an operator asks that may be asked twice, to look at something or to put a composition,
 *  is tried again here while something it needs is being taken over: a command line is no page
 *  that goes on asking. */
async function patiently(twice: boolean, answer: () => Promise<Response>): Promise<Response> {
  if (!twice) return answer();
  const until = Date.now() + 20_000;
  for (let wait = 200; ; wait = Math.min(wait * 2, 1000)) {
    const said = await answer().catch((e: unknown) => { if (away(e)) return moving(why(e)); throw e; });
    if (said.headers.get("retry-after") !== "1" || !said.headers.has("x-appd-away") || Date.now() > until) return said;
    await nap(wait);
  }
}

/** What was changed about who the operators are, as it is at this moment. */
const operators = (env: Env): Promise<Operators | null> => stubborn(() => registry(env).secret(OPERATORS));

/** Somebody publishes this under a name and a version. All that goes by nothing but what was sent is checked here, and what came
 *  is kept where its fingerprint says (builds.ts): the registry, which there is one of, has no more to do than to look at
 *  its list, and to put it there. It is on the list only once it is kept, in every region that is there. */
async function publish(env: Env, name: string, version: string, body: any, team: string | null): Promise<Published> {
  const { ok: artifact, error } = ask({ op: "artifact", name, version, body });
  if (!artifact) return { error: error! };
  const listed = await registry(env).publish(artifact, team, null) as Published | Keep;
  // (What is on the list and not in the bucket was lost: releasing it again brings it back.)
  if (typeof listed !== "string" && ("error" in listed || await env.BUILDS.head(artifact.digest))) return listed;
  await keepBuild(env, artifact.digest, artifact.manifest, unb64(body.wasm ?? body.files));
  // (Its code is made ready for what most may take, so that not every thread does it when a composition names it.)
  if (body.wasm) void shared(codeOf(env, artifact.digest, ask({ op: "share" })));
  const kept = listed !== "here" && await everywhere(env, artifact.digest) ? "everywhere" : "here";
  // (Somebody else may have published it meanwhile: so it is looked at again.)
  return await registry(env).publish(artifact, team, kept) as Published;
}

/** Claims, each with the component that serves now what was asked there. `team`: the key of the team that asks, if it is one: `not` is
 *  why a claim is not theirs, and of one that is they are told what became of it, and nothing of who asked for what. */
async function theirs(env: Env, app: string, claims: Replayed[], team: string | undefined): Promise<{ not: string | null; told: object }[]> {
  await published(env, app);
  const by = ask({ op: "serving", app, asked: claims.map(({ subject, scope, method, path }) => ({ subject, scope, method, path })), now: Date.now() });
  const signers = team ? await registry(env).signers([...new Set(by.flatMap((it) => (it ? [it.digest] : [])))]) : {};
  return claims.map((claim, i) => {
    const component = by[i]?.component ?? null, { id, state, status, reason, madeAt, receivedAt, undoes } = claim;
    if (!team) return { not: null, told: { ...claim, component } };
    return { not: ask({ op: "notTheirClaim", key: team, state, signer: signers[by[i]?.digest ?? ""] ?? null }), told: { id, state, component, status, reason, madeAt, receivedAt, undoes } };
  });
}

/** What is asked, by somebody who may. `p`: its path, after "/_admin". A team's changes to a
 *  composition are judged where they are made: see `edited` in supervisor.ts. */
async function managed(request: Request, body: any, manager: Manager, env: Env, ctx: ExecutionContext, url: URL, p: string[]): Promise<Response> {
  const method = request.method, team = manager.team ? manager.key : undefined;

  if (p[0] === "artifacts") {
    if (p.length === 1 && method === "GET") return json({ artifacts: await registry(env).list() });
    if (p.length === 3 && method === "GET") {
      const found = await registry(env).describe(p[1], p[2]);
      return found ? json(found) : json({ error: { code: "NO_ARTIFACT", message: `artifact ${p[1]}@${p[2]} has not been published` } }, 404);
    }
    if (p.length === 3 && method === "PUT") {
      // A manifest and one WebAssembly binary; a team may sign what it publishes.
      const r = await publish(env, p[1], p[2], body, team ?? null);
      return "error" in r ? answer(r) : json(r.ok, r.ok.created ? 201 : 200);
    }
  }

  // Whoever started this host has published the artifacts it starts with: it is ready (`GET /_ready`).
  if (p[0] === "ready" && p.length === 1 && method === "POST") { await registry(env).markReady(); return json({ ready: true }); }
  // What was asked here, and by whom, that was no application's.
  if (p[0] === "asked" && p.length === 1 && method === "GET") return json({ asked: await registry(env).whoAsked() });

  // This host's public key: what an operator names when they say which origin an application trusts.
  if (p[0] === "key" && method === "GET") return json({ key: await originKey(env) });
  // A secret: kept here, given to a component running here whose configuration names it, and
  // never sent anywhere else. Its value cannot be read back. One that is a certificate with its key, or takes the place of one, has to be in order (tls.ts).
  // What runs has it from its next request on. What it was before is kept until the next change, and brought back with `{ "back": true }`.
  if (p[0] === "secrets" && p.length >= 2 && (method === "PUT" || method === "POST")) {
    const name = p.slice(1).join("/");
    if (method === "POST" && body.back !== true) return json({ error: { code: "BAD_REQUEST", message: 'the value from before is brought back with { "back": true }' } }, 400);
    const value = body.value, checked = method === "PUT" && (isCertificate(value) || isCertificate(await registry(env).secret(name)));
    const said = !checked ? null : typeof value === "string" ? await looksAt(env, "certificate", value) : { no: "it is no text" };
    if (said && "no" in said) return answer({ error: { code: "BAD_CERTIFICATE", message: `the secret "${name}" stays as it was: ${said.no}` } });
    // (An older appd, while servers are given this one, says nothing: what runs in it has a secret as it was when it was first asked.)
    const set = (method === "PUT" ? await registry(env).setSecret(name, value) : await registry(env).secretBack(name)) as SecretSet | undefined ?? { ok: { secret: name, set: true } };
    return answer("ok" in set && said ? { ok: { ...set.ok, certificate: said.ok[0] } } : set);
  }

  // The authorities of the operator's own: whoever shows a certificate from one of them is believed where a composition says `tls: own`.
  if (p[0] === "authorities" && p.length <= 2) {
    const all = async (r?: Awaited<ReturnType<Registry["changeAuthorities"]>>) => {
      if (r && "error" in r) return answer(r);
      const added = r?.ok ?? await registry(env).authorities() as ReturnType<Registry["authorities"]>, { authorities: files, problem } = await inFiles(env);
      return json({ authorities: [...added.flatMap(({ name, certificates }) => certificates.map(({ name: of, until, fingerprint }) => ({ name, of, until, fingerprint }))), ...files.map(({ name: of, from, until, fingerprint }) => ({ from, of, until, fingerprint }))], ...(problem && { problem }) });
    };
    const change = async (what: Parameters<Registry["changeAuthorities"]>[0]) => all(await registry(env).changeAuthorities(what));
    if (p.length === 1 && method === "GET") return all();
    if (p.length === 1 && method === "POST" && body.back === true) return change({ back: true });
    if (p.length === 2 && method === "DELETE") return change({ remove: p[1] });
    if (p.length === 2 && method === "PUT") {
      const text = String(body.certificate ?? ""), said = await looksAt(env, "authority", text);
      return "no" in said ? answer({ error: { code: "BAD_AUTHORITY", message: said.no } }) : change({ add: p[1], text, known: said.ok });
    }
  }

  // Who the operators are. Only one of them is told, or changes it (`mayNotManage`), and what is changed counts from the answer on.
  if (p[0] === "operators") {
    const change: Change | null = p.length === 2 && method === "PUT" ? { do: "add", name: p[1], key: String(body.key ?? "") } : p.length === 2 && method === "DELETE" ? { do: "remove", name: p[1] } : p.length === 1 && method === "POST" && body.back === true ? { do: "back" } : null;
    if (change) return answer(await registry(env).operators(env.OPERATORS ?? "", manager.key, change));
    if (p.length === 1 && method === "GET") return json(ask({ op: "operatorsAre", operators: env.OPERATORS ?? "", changed: await operators(env) }));
  }

  // Are two applications the same composition, however each got there?
  if (p[0] === "equivalence" && method === "GET") {
    const [left, right] = [url.searchParams.get("left") ?? "", url.searchParams.get("right") ?? ""];
    const [a, b] = await Promise.all([supervisor(env, left).structure(left), supervisor(env, right).structure(right)]);
    const differences: string[] = await supervisor(env, left).compare(left, b.structure);
    return json({
      equivalent: a.fingerprint === b.fingerprint, differences,
      left: { app: left, settled: a.settled, fingerprint: a.fingerprint, summary: a.summary },
      right: { app: right, settled: b.settled, fingerprint: b.fingerprint, summary: b.summary },
    });
  }

  if (p[0] === "apps" && p[1]) {
    const app = p[1], sup = supervisor(env, app), rest = p.slice(2);
    // A brief answer, for whoever asks with `Prefer: return=minimal` (RFC 7240): how many
    // components are in each state and what this change changed, instead of every component.
    const minimal = /\breturn=minimal\b/.test(request.headers.get("prefer") ?? "");
    const applied = { "preference-applied": "return=minimal" };
    // A change that would be refused for what it leaves behind: what is stored, or what a component has still to do.
    const force = url.searchParams.get("force") === "true";
    // The components that may stop by a change, as whoever asks for it names them: "loans,main/holds".
    const stop = (url.searchParams.get("stop") ?? "").split(",").filter(Boolean);
    type Told = { artifact: string; digest: string; config: unknown; audience?: unknown; status: string };
    const told = (c: Told) => JSON.stringify([c.artifact, c.digest, c.config, c.audience ?? null, c.status]);
    const installed = async () => (await sup.structure(app)).structure.components as unknown as Record<string, Told>;
    const count = (all: Record<string, Told>) => {
      const states: Record<string, number> = {};
      for (const c of Object.values(all)) states[c.status] = (states[c.status] ?? 0) + 1;
      return states;
    };
    const was = minimal && method !== "GET" ? await installed() : {};
    const reply = async (r: any, created = false) => {
      if (!minimal || "error" in r) return answer(r, created);
      const now = await installed(), changed: Record<string, string> = {};
      for (const [key, c] of Object.entries(now)) if (!was[key] || told(was[key]) !== told(c)) changed[key] = `${c.artifact} ${c.status}`;
      for (const key of Object.keys(was)) if (!now[key]) changed[key] = "removed";
      // An application's first composition changed nothing that was there: the counts say it all.
      const brief = { generation: r.ok.generation, settled: r.ok.settled, components: count(now), ...(Object.keys(was).length ? { changed } : {}), ...(r.ok.warnings?.length ? { warnings: r.ok.warnings } : {}) };
      return json(brief, created ? 201 : 200, applied);
    };
    if (rest.length === 0 && method === "GET") {
      if (!minimal) return json(await sup.status(app));
      const { generation, settled } = await sup.structure(app);
      return json({ app, generation, settled, components: count(await installed()) }, 200, applied);
    }
    // Who asked what of this application here, and what came of it.
    if (rest[0] === "asked" && rest.length === 1 && method === "GET") return json({ asked: await sup.whoAsked(app) });
    if (rest[0] === "structure" && method === "GET") return json(await sup.structure(app));
    if (rest[0] === "wiring" && method === "GET") return json(await sup.wiring(app));
    // The files are in the registry, and the fingerprint is of both: whoever changes what they read here says it (`was`), and changes nothing else then.
    const printOf = async (files: Record<string, unknown>): Promise<string> => (Object.keys(files).length ? `.${await fingerprint(JSON.stringify(files))}` : "");
    if (rest[0] === "composition" && method === "GET") {
      const [it, files] = await Promise.all([sup.composition(app), registry(env).filesOf(app)]);
      if (!Object.keys(it.composition.scopes).length) return json({ error: { code: "NOT_FOUND", message: `there is no application "${app}" here` } }, 404);
      return json({ ...it, composition: { application: app, ...it.composition, ...(Object.keys(files).length && { wellKnown: files }) }, fingerprint: it.fingerprint + await printOf(files) });
    }
    if (rest[0] === "composition" && method === "PUT") {
      // With it an application says what it has under /.well-known/. That is refused before anything is changed.
      const { ok: files, error } = ask({ op: "knownFiles", files: body?.wellKnown ?? null }), names = Object.keys(files ?? {}).filter((name) => files![name].root);
      const not = error ?? (names.length ? await registry(env).claims(app, names) : null);
      if (not) return answer({ error: not });
      const was = url.searchParams.get("was")?.split(".");
      if (was) {
        const had = await registry(env).filesOf(app), said = Object.fromEntries(Object.keys(files!).sort().map((name) => [name, files![name].root ? files![name].text : { text: files![name].text, root: false }]));
        if (JSON.stringify(had) !== JSON.stringify(said) && await printOf(had) !== (was[1] ? `.${was[1]}` : "")) return answer({ error: { code: "CHANGED", message: `what "${app}" has under /.well-known/ was changed since: it is no longer what this change was made to` } });
      }
      const r = await sup.apply(app, body, force, stop, was?.[0]);
      await registry(env).puts(app, "error" in r ? null : files!);
      return reply(r);
    }
    // Which teams this application trusts, signed by its operator. From then on it runs only
    // what one of them signed.
    if (rest[0] === "trust" && method === "PUT") {
      const r = await registry(env).trust(app, body);
      return "error" in r ? json(r, r.error.code === "BAD_SIGNATURE" || r.error.code === "BAD_TRUST" ? 400 : 409) : json(r.ok);
    }
    if (rest[0] === "trust" && method === "GET") {
      const envelope = await registry(env).trustOf(app);
      return envelope ? json({ ...JSON.parse(envelope.payload), signer: envelope.signer }) : json({ error: { code: "NOT_FOUND", message: `"${app}" has not said which teams it trusts` } }, 404);
    }
    // Whom this application lets look at its releases and steer them: components of another.
    // Its host's public key: what the operator of another application names to let it in there.
    if (rest[0] === "key" && method === "GET") return json({ app, key: await originKey(env) });
    if (rest[0] === "steerers" && rest.length === 1 && method === "GET") return json(await sup.steerers(app));
    if (rest[0] === "steerers" && rest.length === 2 && (method === "PUT" || method === "DELETE")) return answer(await sup.letIn(app, rest[1], method === "PUT" ? body : null));
    // What is embedded where: the nodes that are known, what each holds, and what it cannot
    // do by itself.
    if (rest[0] === "embeds" && rest.length === 1 && method === "GET") return json(await embedsOf(env, ctx, app));
    // A node the operator enrols: the name they give it, its key, the scopes it may hold, and which systems outside it asks by itself.
    if (rest[0] === "nodes" && rest[1] && method === "PUT") {
      let node: Node;
      try { node = ask({ op: "enrolling", name: rest[1], said: body }); } catch (e) { return answer({ error: { code: "BAD_NODE", message: (e as Error).message } }); }
      await registry(env).enrol(app, node);
      await ledgerOf(env, app).restore("node", node.key);
      const { name, key: _, ...is } = node;
      return json({ node: name, ...is });
    }
    // One they remove (lost, or sold): from now on it is given nothing, and when it asks it is
    // told to let go of what it has. What was done on it and not sent yet is kept, for a person.
    if (rest[0] === "nodes" && rest[1] && rest.length === 2 && method === "DELETE") {
      const by = url.searchParams.get("by") ?? manager.who, removed = await registry(env).unenrol(app, rest[1], by);
      if (!removed) return json({ error: { code: "NOT_FOUND", message: `"${app}" has no enrolled node "${rest[1]}"` } }, 404);
      for (const key of removed.keys) await ledgerOf(env, app).withdraw("node", key, by);
      return json({ node: rest[1], removed: true });
    }
    // Withdraw the passes this host gave: an account's (the ones given until now), or a
    // device's (every one, and it is given no more). What was done on the strength of one
    // while nobody could ask here is refused when it arrives, and kept as a claim.
    if (rest[0] === "passes" && rest[1] === "withdraw" && method === "POST") {
      const b = body;
      const what = typeof b.node === "string" && b.node ? "node" : typeof b.subject === "string" && b.subject ? "subject" : null;
      if (!what) return json({ error: { code: "BAD_REQUEST", message: 'whose passes: { "subject": "<account id>" } or { "node": "<a device\'s key>" }' } }, 400);
      return json(await ledgerOf(env, app).withdraw(what, what === "node" ? b.node : b.subject, String(b.by ?? manager.who)));
    }
    if (rest[0] === "passes" && rest[1] === "withdrawn" && method === "GET") return json({ withdrawn: await ledgerOf(env, app).withdrawals() });
    // What was counted: by its components, and how the requests ended that changed something.
    if (rest[0] === "counts" && method === "GET") {
      const now = Date.now(), q = (name: string, otherwise: number) => { const n = Number(url.searchParams.get(name) ?? otherwise); return Number.isFinite(n) ? n : otherwise; };
      const from = q("from", now - 3_600_000), until = q("until", now), step = Math.floor(q("step", 0));
      const says: Record<string, Record<string, string>> = {};
      for (const ep of Object.values((await published(env, app)).episodes)) if (ep.counts) Object.assign(says[ep.entry] ??= {}, ep.counts);
      return json({ app, from, until, says, counts: added(await Promise.all(allChanges(env, app).map((part) => part.counts(from, until, step > 0 ? step : null)))) });
    }
    // How long its components' answers took: how many in all, and within each step of time.
    if (rest[0] === "times" && method === "GET") {
      const now = Date.now(), q = (name: string) => wholeOf(url.searchParams.get(name)), from = q("from") ?? now - 3_600_000, until = q("until") ?? now;
      const [refused, times] = await timesFrom(env, app, { from, until, within: q("within"), step: q("step"), look: null }).then((times) => [null, times] as const, notAStep);
      return refused ?? json({ app, from, until, times });
    }
    // What was done at a node while it was cut off and could not be applied here afterwards.
    if (rest[0] === "claims" && rest.length === 1 && method === "GET") {
      const all = await theirs(env, app, together(await Promise.all(allChanges(env, app).map((part) => part.claims()))), team);
      return json({ claims: all.flatMap(({ not, told }) => (not ? [] : [told])) });
    }
    // What was broken is repaired, say: it is carried out again as if the node sent it now, once, however often this is asked.
    if (rest[0] === "claims" && rest[1] && rest[2] === "again" && rest.length === 3 && method === "POST") {
      const part = changesOf(env, app, rest[1]), found = await part.claim(rest[1]);
      if (!found) return json({ error: { code: "NOT_FOUND", message: `no claim ${rest[1]}` } }, 404);
      const [{ not, told }] = await theirs(env, app, [found.claim], team);
      if (not) return json({ error: { code: "FORBIDDEN", message: not } }, 403);
      if (found.claim.state === "applied") return json(told);
      if (found.claim.settledAt) return json({ error: { code: "SETTLED", message: `${found.claim.settledBy} has dealt with this: it is not carried out again` } }, 409);
      if (!found.brought) return json({ error: { code: "NOT_KEPT", message: "not all that this came with was kept, so it cannot be carried out again: somebody does it anew, and settles it" } }, 409);
      const became = await patiently(true, () => (ctx as any).exports.Finisher({ props: {} }).again(app, found.claim, found.brought));
      if (!became.headers.has("x-appd-replay")) return became;
      return json((await theirs(env, app, [(await part.claim(rest[1]))!.claim], team))[0].told);
    }
    if (rest[0] === "claims" && rest[1] && rest[2] === "settle" && method === "POST") {
      const { by = manager.who, how } = body;
      if (how !== undefined && how !== "stands" && how !== "undo") return json({ error: { code: "BAD_CLAIM", message: '"how" is "stands" or "undo"' } }, 400);
      const settled = await changesOf(env, app, rest[1]).settle(rest[1], String(by), how);
      if (settled && "not" in settled) { const { undoes, ...error } = settled.not; return json({ error, undoes }, 409); }
      return settled ? json(settled) : json({ error: { code: "NOT_FOUND", message: `no claim ${rest[1]}` } }, 404);
    }
    if (rest[0] === "faults" && method === "POST") { await sup.injectFault(app, body); return json({ armed: true }); }
    // What would a request for this subject get of each split component?
    if (rest[0] === "assignment" && method === "GET") {
      const snap = await published(env, app);
      const subject = url.searchParams.get("subject");
      return json({ app, generation: snap.generation, subject, components: ask({ op: "assigned", app, who: { subject, chosen: {}, generation: -1 } }).chosen });
    }
    if (rest[0] === "entities" && rest.length >= 4 && method === "GET") {
      const [, scope, kind] = rest, id = rest.slice(3).join("/");
      return json({ entity: `${kind}/${id}`, scope, owner: await env.ENTITY.get(env.ENTITY.idFromName(`${app}/${scope}/${kind}/${id}`)).owner() });
    }
    if (rest[0] === "scopes" && rest[1]) {
      const scope = rest[1];
      if (rest.length === 2 && method === "PUT") return reply(await sup.scope(app, scope, body, force, stop));
      if (rest[2] === "components") {
        if (rest.length === 3 && method === "POST") {
          const b = body;
          const name = b.name ?? String(b.artifact ?? "").split("@")[0];
          return reply(await sup.install(app, scope, name, { artifact: b.artifact, config: b.config, audience: b.audience, when: b.when, embed: b.embed, limits: b.limits, web: b.web }, force, team, stop), true);
        }
        if (rest.length === 4 && method === "GET") {
          const view = await sup.component(app, scope, rest[3]);
          return view ? json(view) : json({ error: { code: "NOT_FOUND", message: `"${rest[3]}" is not installed in scope "${scope}"` } }, 404);
        }
        // PUT says all of it, and what is left out is nothing. PATCH says what is to be different.
        if (rest.length === 4 && (method === "PUT" || method === "PATCH")) {
          const b = body, said = { artifact: b.artifact, config: b.config, audience: b.audience, when: b.when, embed: b.embed, limits: b.limits, web: b.web };
          return reply(await sup.replace(app, scope, rest[3], said, method === "PATCH" ? Object.entries(said).filter(([, v]) => v !== undefined).map(([name]) => name) : null, force, team, stop));
        }
        // A variant: another version or configuration of the component, beside it, for an audience.
        if (rest[4] === "variants" && rest[5]) {
          if (rest.length === 6 && method === "PUT") {
            const b = body;
            return reply(await sup.variant(app, scope, rest[3], rest[5], { artifact: b.artifact, config: b.config, audience: b.audience }, force, team, stop));
          }
          if (rest.length === 6 && method === "DELETE") return reply(await sup.unvariant(app, scope, rest[3], rest[5], team));
          if (rest.length === 7 && rest[6] === "promote" && method === "POST") return reply(await sup.promote(app, scope, rest[3], rest[5], team, stop));
        }
        if (rest.length === 4 && method === "DELETE") return reply(await sup.remove(app, scope, rest[3], force, team));
        if (rest.length === 5 && rest[4] === "retry" && method === "POST") return reply(await sup.retry(app, scope, rest[3], team));
      }
    }
  }
  return json({ error: { code: "NOT_FOUND", message: `no management operation ${method} ${url.pathname}` } }, 404);
}
