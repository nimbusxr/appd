#!/usr/bin/env node
// A payment provider, and a carrier, as a shop sees them. The payment provider: a service somebody else runs, which takes money and
// keeps books of its own. It speaks the part of Stripe's API a shop uses to charge a card and give
// money back, so that what an integration with a real provider does can be seen, and what happens
// when its answers are lost, or whoever asked it dies, can be tried and compared with its books.
// It is not Stripe, and nothing here talks to Stripe.
//
//   node examples/omnichannel/provider.mjs [--port 8789] [--host 127.0.0.1]
//
//   POST /v1/payment_intents  amount, currency, payment_method, confirm, metadata[reference]
//   POST /v1/refunds          payment_intent, amount?   (no amount: whatever is left of it)
//                             Authorization: Bearer <key>, Idempotency-Key; a form, as Stripe's API
//                             takes, or JSON
//   POST /v1/parcels          reference, days?: a carrier. It fetches a parcel
//   POST /v1/cancellations    reference: and does not
//   POST /slow/v1/...         the same, and every answer takes over a second; /slow/4/v1/...: so many
//   GET  /books/<key>         what that key's owner was charged and given back
//   GET  /dashboard/<key>     the same, as a page, with every request it was asked and what it did
//
// Like Stripe, it answers a question it was asked before under the same Idempotency-Key as it did
// then, and does nothing. Some cards (payment_method) behave in their own way:
//   tok_decline   is declined
//   tok_lost      is charged, and the line breaks before the first answer
//   tok_slow      is charged at once, and the answer takes three seconds
//   tok_first     is charged at once, and the first answer takes seven seconds; asked again it comes at once
//   tok_unheard   the first question is lost on its way: nothing is charged, and nobody answers
//   tok_stuck     is charged, and whoever asks to give it back is told "busy" the first five times
//
// Anybody can be taken to be slow or away; what a shop's books say and what these say has to
// come to the same in the end.
import { createHash } from "node:crypto";
import { createServer } from "node:http";

const flag = (name, otherwise) => { const at = process.argv.indexOf(name); return at > 0 ? process.argv[at + 1] : otherwise; };
const port = Number(flag("--port", 8789)), host = flag("--host", "127.0.0.1");
const books = new Map(); // key -> { asked: name -> answer, intents: id -> {...}, questions }
const bookOf = (key) => books.get(key) ?? books.set(key, { asked: new Map(), intents: new Map(), unheard: new Set(), parcels: new Set(), questions: 0, log: [] }).get(key);
const say = (r, status, body) => { r.writeHead(status, { "content-type": "application/json" }); r.end(JSON.stringify(body) + "\n"); };
const nap = (ms) => new Promise((done) => setTimeout(done, ms));
const idOf = (prefix, key, name) => `${prefix}_${createHash("sha256").update(`${key}\n${name}`).digest("hex").slice(0, 24)}`;
const failed = (status, type, code, message) => [status, { error: { type, code, message } }];

// A form as Stripe reads one: metadata[reference]=x is { metadata: { reference: "x" } }.
function unform(text) {
  const out = {};
  for (const [whole, raw] of new URLSearchParams(text)) {
    const path = whole.split(/[[\]]+/).filter(Boolean);
    let at = out;
    path.forEach((part, i) => { if (i === path.length - 1) at[part] = raw; else at = at[part] ??= {}; });
  }
  return out;
}

const DO = {
  payment_intents(book, body, key, name) {
    const amount = Number(body.amount), card = body.payment_method;
    if (!(amount > 0)) return failed(400, "invalid_request_error", "parameter_invalid_integer", "amount must be a positive integer");
    if (card === "tok_decline") return failed(402, "card_error", "card_declined", "Your card was declined.");
    const intent = { id: idOf("pi", key, name), object: "payment_intent", amount, amount_received: amount, currency: body.currency || "usd", status: "succeeded", payment_method: card, metadata: body.metadata || {}, refunded: 0, busy: card === "tok_stuck" ? 5 : 0 };
    book.intents.set(intent.id, intent);
    const { refunded, busy, ...shown } = intent;
    return [200, shown];
  },
  refunds(book, body, key, name) {
    const intent = book.intents.get(body.payment_intent);
    if (!intent) return failed(404, "invalid_request_error", "resource_missing", `No such payment_intent: '${body.payment_intent}'`);
    if (intent.busy > 0) { intent.busy--; return [503, { error: { type: "api_error", message: "busy: ask again" } }]; }
    const left = intent.amount - intent.refunded, back = body.amount === undefined ? left : Number(body.amount);
    if (back > left) return failed(400, "invalid_request_error", "amount_too_large", "Refund amount is greater than the amount left on the charge.");
    intent.refunded += back;
    return [200, { id: idOf("re", key, name), object: "refund", amount: back, payment_intent: intent.id, status: "succeeded" }];
  },
  parcels(book, body, key, name) {
    if (!body.reference) return failed(400, "invalid_request_error", "parameter_missing", "reference: which parcel?");
    book.parcels.add(body.reference);
    return [200, { id: idOf("pa", key, name), object: "parcel", reference: body.reference, status: "booked" }];
  },
  cancellations(book, body, key, name) {
    return [200, { id: idOf("ca", key, name), object: "cancellation", reference: body.reference, cancelled: book.parcels.delete(body.reference) }];
  },
};

function account(key) {
  const { intents, parcels, questions, log } = bookOf(key), all = [...intents.values()].map(({ busy, ...shown }) => shown);
  const sum = (of) => all.reduce((n, c) => n + c[of], 0);
  // A charge is one reference (an order's payment); asked under another name, it is charged again.
  return { charges: new Set(all.map((p) => p.metadata.reference)).size, times: all.length, charged: sum("amount"), refunded: sum("refunded"), kept: sum("amount") - sum("refunded"), questions, again: questions > 1, parcels: parcels.size, all, log };
}

const money = (cents) => `$${(cents / 100).toFixed(2)}`;
/** What somebody else said, as text on a page. */
const plain = (said) => String(said ?? "").replace(/[&<>"']/g, (one) => `&#${one.charCodeAt(0)};`);
const page = (key, a) => `<!DOCTYPE html><meta charset="utf-8"><title>Payments · ${plain(key)}</title>
<style>body{font:15px system-ui;margin:32px;color:#1a1f36}h1{font-size:20px}h2{font-size:17px;margin-top:28px}code{font-size:13px}table{border-collapse:collapse;width:100%}td,th{padding:10px;border-bottom:1px solid #e3e8ee;text-align:left}th{color:#697386;font-weight:500}.ok{color:#0e6245;background:#cbf4c9;border-radius:4px;padding:2px 6px}</style>
<h1>Payments</h1><p>${a.charges} ${a.charges === 1 ? "payment" : "payments"} · ${money(a.charged)} charged · ${money(a.refunded)} refunded · ${a.questions} requests</p>
<table><tr><th>Amount</th><th>Status</th><th>Reference</th><th>Id</th></tr>${a.all.map((p) => `<tr><td>${money(p.amount)}</td><td><span class="ok">${p.refunded ? (p.refunded === p.amount ? "Refunded" : "Partially refunded") : "Succeeded"}</span></td><td>${plain(p.metadata.reference)}</td><td>${p.id}</td></tr>`).join("")}</table>
<h2>Requests</h2>
<table><tr><th>Time</th><th>Request</th><th>Idempotency key</th><th>Result</th></tr>${a.log.map((l) => `<tr><td>${new Date(l.at).toISOString().slice(11, 19)}</td><td>POST /v1/${l.path}</td><td><code>${plain(l.name.slice(0, 13))}…</code></td><td>${l.again ? "Asked before under this key: the same answer, nothing done" : l.status < 300 ? `Done (${l.status})` : l.status ? `Refused (${l.status})` : "No answer sent"}</td></tr>`).join("")}</table>`;

// (A connection nobody uses stays longer than whoever asks keeps one, or a question could be lost that comes as it is closed.)
createServer({ keepAliveTimeout: 120_000 }, async (q, r) => {
  const [, ...parts] = q.url.split("/"), slow = parts[0] === "slow" && !!parts.shift() && (/^\d+$/.test(parts[0]) ? Number(parts.shift()) : 1.2), [first, second] = parts;
  if (first === "_health") return say(r, 200, { ok: true });
  if (first === "books") return say(r, 200, account(decodeURIComponent(second)));
  if (first === "dashboard") { r.writeHead(200, { "content-type": "text/html" }); return r.end(page(decodeURIComponent(second), account(decodeURIComponent(second)))); }
  let text = "", body; for await (const part of q) text += part;
  try { body = /x-www-form-urlencoded/.test(q.headers["content-type"] || "") ? unform(text) : JSON.parse(text || "{}"); } catch { return say(r, 400, { error: { message: "that is not a form or JSON" } }); }
  const key = q.headers.authorization?.replace(/^Bearer /, ""), name = q.headers["idempotency-key"];
  if (q.method !== "POST" || first !== "v1" || !Object.hasOwn(DO, second)) return say(r, 404, { error: { type: "invalid_request_error", message: "Unrecognized request URL" } });
  if (!key) return say(r, 401, { error: { type: "invalid_request_error", message: "You did not provide an API key." } });
  if (!name) return say(r, 400, { error: { message: "this stand-in wants every request to have an Idempotency-Key" } });
  const book = bookOf(key), known = book.asked.get(name);
  book.questions++;
  const card = body.payment_method;
  if (card === "tok_unheard" && !book.unheard.has(name)) return book.log.push({ at: Date.now(), path: second, name, again: false, status: 0 }), book.unheard.add(name);
  const [status, answer] = known ?? DO[second](book, body, key, name);
  book.log.push({ at: Date.now(), path: second, name, again: !!known, status });
  if (!known && status !== 503) {
    book.asked.set(name, [status, answer]);
    if (card === "tok_lost") return q.socket.destroy();
  }
  if (card === "tok_slow") await nap(3000); else if (card === "tok_first" && !known) await nap(7000); else if (slow) await nap(slow * 1000);
  say(r, status, answer);
}).listen(port, host, () => console.log(`provider on http://127.0.0.1:${port}`));
