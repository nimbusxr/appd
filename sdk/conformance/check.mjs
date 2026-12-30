// Is a component told the same, and does it ask and answer the same, whichever SDK it is written
// with? The same component in Rust, Go and Kotlin uses everything its SDK has, once; a host made
// up here writes down every word. What Rust says is what the others have to say.
//
//   node sdk/conformance/check.mjs [go] [kotlin] [--built]
import { deepStrictEqual } from "node:assert";
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { join } from "node:path";

const asked = process.argv.slice(2).filter((a) => !a.startsWith("--")), others = asked.length ? asked : ["go", "kotlin"];
const root = join(import.meta.dirname, "../..");
if (!process.argv.includes("--built")) execFileSync(join(root, "framework/cli/appd"), ["build", ...["rust", ...others].map((language) => `sdk/conformance/${language}`)], { cwd: root, stdio: ["ignore", "ignore", "inherit"] });

const TOOLS = [{ id: "refuse", data: { description: "Refuses", input: {}, acts: true, team: "B" } }, { id: "find", data: { description: "Finds", input: { type: "object" }, team: "A" } }].map((t) => ({ ref: t.id, owner: "x", operation: "tool", callable: false, ...t }));
const refuse = (message, more) => { throw Object.assign(new Error(message), { more }); };
const MORE = { fields: { due: "Not before today", "reader.email": "Not an é-mail address", dues: "Not yours" }, why: "too-soon" };
/** What the host made up here answers. */
const host = (kept) => ({
  call: (q) => ({ missing: () => refuse("[404] no such thing"), hidden: () => refuse("[403] not for you"), away: () => refuse("[503] offline: stock does not run here"), broken: () => refuse("it broke"), extend: () => refuse("[422] that does <not> work", MORE), cards: () => [{ hologram: { of: "emma" }, style: { glow: 3 } }, null] })[q.method]?.() ?? { method: q.method, args: q.args },
  // (The exact time, also to who asks for no more than the minute, as a host does that does not know of that.)
  entity: (q) => q, own: (q) => q, invokeEntry: (q) => q, sequence: () => 41, now: () => 1766440000123, uuid: () => "7e57",
  entries: (q) => (q.operation === "tool" ? TOOLS : [{ ref: "r1", owner: "main/news", operation: "note", id: "n", data: { says: "hi" }, callable: true, release: { name: "bulletin", version: "1.1.0" } }]),
  info: () => ({ app: "a", scope: "main", name: "outer>own~next", entry: "e", artifact: "x@1.0.0", config: { limit: 5, of: ["a"] } }),
  subject: () => "ada",
  presented: () => ({ id: "p1", subject: "ada", scope: "shop", for: { scope: "main", method: "POST", path: "/returns", body: { a: 1 } }, records: ["a/b/c/d"] }),
  // (A printer that may have printed, a mail that nobody asked to be sent, and one that only looked and heard nothing.)
  outside: (q) => ({ printer: () => refuse('[504] unknown: "printer" was asked and did not answer, so nobody knows whether it was done'), mail: () => refuse('[503] offline: only the origin asks "mail" anything'), slow: () => refuse('[504] "slow" does not answer') })[q.system]?.() ?? { status: 200, body: q.body },
  tool: (q) => ({ find: { status: 200, body: { hits: 1 } }, refuse: { status: 403, body: { error: { code: "REFUSED", message: "not yours", ...MORE } } }, wordless: { status: 422, body: null } })[q.name],
  // (Two systems that do not speak HTTP. On the way to the second nothing goes as it should.)
  connect: (q) => ({ away: () => refuse('[503] offline: only the origin asks "away" anything'), nowhere: () => refuse('[504] "nowhere" does not answer at db.example:5432'), quiet: () => ({ line: 1, at: q.at, user: null, mechanism: null }) }[q.system] ?? (() => ({ line: 0, at: "log-1.example:9092", user: "reader", mechanism: "SCRAM-SHA-256" })))(),
  send: (q) => (q.line ? refuse('[504] "quiet" does not answer at quiet-2.example:5432: the connection was lost') : null),
  read: (q) => (q.line ? null : q.many > 1000 ? refuse(`[502] ${q.many} bytes of "log" are more than are read at once (1000)`) : Uint8Array.from({ length: q.many }, (_, i) => 255 - i)),
  proof: (q) => (q.line ? refuse('[503] nobody is named to sign in to "quiet": the composition says who, in "user"') : q.said ? { say: `c=biws,${q.said.split(",")[0]},p=cHJvb2Y=`, expects: "v=ok" } : { say: "n,,n=reader,r=abc", expects: "" }),
  password: (q) => (q.line ? refuse('"quiet" is told the password before anything else is said on a connection, and once') : null),
  assistants: () => [{ id: "q1", name: "Helper", address: "https://helper.example/client.json", shell: "desk", acts: true, since: 1766440000123, used: 1766440600123, ends: 1797976000123 }],
  cutOff: (q) => q.id === "q1",
  "state.get": (q) => kept.get(q.key) ?? null, "state.put": (q) => void kept.set(q.key, q.value), "state.delete": (q) => void kept.delete(q.key),
  "state.list": (q) => [...kept].filter(([key]) => key.startsWith(q.prefix)).map(([key, value]) => ({ key, value })),
});

/** Has a component answer one request, and says all that was said meanwhile. */
function talk(module, request) {
  const said = [], answers = host(new Map()), bytes = (value) => new TextEncoder().encode(JSON.stringify(value)), input = bytes(request);
  let result, answer;
  const memory = (at, length) => new Uint8Array(instance.exports.memory.buffer, at, length), read = (at, length) => JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(memory(at, length)));
  const instance = new WebAssembly.Instance(module, { appd: {
    input_len: () => input.length, input_read: (at) => memory(at, input.length).set(input), result_read: (at) => memory(at, result.length).set(result),
    output: (at, length) => { answer = read(at, length); },
    call: (at, length) => {
      const question = read(at, length);
      said.push(question);
      // (Bytes that were read from a connection come as they are, after a 0.)
      try { const heard = answers[question.op]?.(question) ?? null; result = heard instanceof Uint8Array ? Uint8Array.of(0, ...heard) : bytes({ ok: heard }); } catch (e) { result = bytes({ error: { message: e.message, ...e.more } }); }
      return result.length;
    },
  } });
  instance.exports.appd_handle();
  if (answer.error) answer.error.status ??= null;
  return { said, answer };
}

const http = { method: "POST", path: "/x/7", params: { id: "7" }, under: ["a/b", "50%"], query: { a: "1", b: ["2", "3"] }, body: { n: 1.5, deep: [null] }, type: "application/json", accept: "application/json, text/html;q=0.9", follows: "7" };
const call = (entrypoint, ...args) => ({ kind: "call", entrypoint, method: "handle", args });
/** What a host asks when somebody asks a route. */
const route = (entrypoint) => ({ ...call(entrypoint, http), method: "fetch" });
const REQUESTS = {
  activation: { kind: "activate", entrypoint: "Start", method: "activate", args: [] },
  "everything a host can be asked": call("Hosts"), "a part of a screen": call("Screens"),
  "what is said to a system that does not speak HTTP": call("Lines"),
  "what is asked": call("Asked", { ...http, condition: "is-editor", scope: "main", session: "s", subject: "ada", device: { key: "k", name: "tablet", registered: true } }, { screen: "product", id: "tee", params: { sku: "tee" }, scope: "main", place: { lat: 1.5, lng: -2.25 } }),
  // (By a host from before it said `under`.)
  "asked of nobody": call("Asked", { ...http, params: { "*": "a/b" }, under: undefined, type: null, accept: "application/json", follows: null, condition: "is-editor", scope: "main", session: null, subject: null, device: null }, { screen: "home" }),
  "what has to be there": call("Needs", { ...http, body: { word: "tee", many: 5, half: 1.5, empty: "", none: null, deep: ["tee"] } }), "what has to be there, of nothing": call("Needs", { ...http, body: null }),
  "a yes": call("Holds", { subject: "ada" }), "a no": call("Holds", { subject: null }),
  "a screen in blocks": call("Book"), "whatever else there is in blocks": call("Blocks"), "more of a list in blocks": call("MoreBlocks"), "cards of another component, and what it does not draw, in blocks": call("Cards"),
  // (These are no part of an SDK. They are said in the same three languages, and so they are compared here too.)
  "what the starter package has (starters/pieces), in blocks": call("Pieces"),
  "a screen in blocks, and what its page says of itself": call("HeadedBlocks"),
  "what is drawn for another component in blocks": call("DrawEach", ["Emma", "", "Walden"]),
  "a page": call("Html"), "a text": call("Text"), "an answer that goes on": call("GoesOn"), nothing: call("Hidden"),
  "addresses with names in them": call("Addresses"), "a refusal": call("Refuses"), "a failure": call("Fails"), "a refusal passed on": call("Passes"), "an unknown entrypoint": call("Nope"),
  "a refusal by a route": route("Refuses"), "a refusal that says more, by a route": route("SaysMore"), "the same, to another component": call("SaysMore"), "a part that is missing": route("Lacks"),
  "a reason for what it was refused itself": route("Because"), "and for what is broken": route("Breaks"),
  "a refusal that says more, handed on": call("HandsOn"), "and with names of its own": call("Renames"), "and with one more, and another reason": call("Adds"),
  "what it asks itself": call("Itself"), "what is handed on to whoever answers it": call("Relays", { a: [1, null, "é"] }, "b"), "an entity": { kind: "entity", entity: "bag", id: "b1", method: "add", args: [] }, "an unknown operation": { kind: "entity", entity: "bag", id: "b1", method: "nope", args: [] },
};

const modules = Object.fromEntries(["rust", ...others].map((l) => [l, new WebAssembly.Module(readFileSync(join(root, `.appd/artifacts/sdk-${l}-1.0.0.wasm`)))]));
let wrong = 0;
/** What a language's runtime asks for before the component runs is not the component's (sdk/wasi/adapter). */
const own = ({ said, answer }, name) => ({ answer: name.endsWith("in blocks") ? plain(answer) : answer, said: said.filter((q) => !q.ahead) });
/** In blocks, what is null says as much as if it were not there. */
const plain = (it) => (Array.isArray(it) ? it.map(plain) : it && typeof it === "object" ? Object.fromEntries(Object.entries(it).filter(([, one]) => one !== null).map(([key, one]) => [key, plain(one)])) : it);
const BOOK = JSON.parse(readFileSync(join(import.meta.dirname, "../schemas/book.json"), "utf8"));
for (const language of ["rust", ...others]) try { deepStrictEqual([plain(talk(modules[language], REQUESTS["a screen in blocks"]).answer.ok)], BOOK); } catch (e) { wrong++; console.error(`${language}, the page of sdk/schemas/book.json: ${e.message}\n`); }
for (const language of others) for (const [name, request] of Object.entries(REQUESTS)) {
  try { deepStrictEqual(own(talk(modules[language], request), name), own(talk(modules.rust, request), name)); } catch (e) { wrong++; console.error(`${language}, ${name}: ${e.message}\n`); }
}
// What nothing can be true of is no screen: whoever writes it hears so at once.
for (const language of ["rust", ...others]) { let ended; try { ended = !!talk(modules[language], call("NoComparison")).answer.error; } catch { ended = true; } if (!ended) { wrong++; console.error(`${language}: a condition with nothing to compare a value with was taken for one\n`); } }
const ops = new Set(Object.values(REQUESTS).flatMap((r) => talk(modules.rust, r).said.map((q) => q.op))), untried = Object.keys(host(new Map())).filter((op) => !ops.has(op));
if (untried.length) { wrong++; console.error(`nobody asked for ${untried.join(", ")}`); }
console.log(wrong ? `${wrong} differ` : `${others.join(" and ")} say what rust says: ${Object.keys(REQUESTS).length} requests, ${ops.size} things asked of the host`);
process.exit(wrong ? 1 : 0);
