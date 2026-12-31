// What is around the library in demos/nothing-restarts.demo.feature, and is not appd's:
//
//   at 9000  the city's register of readers (register.localhost), which takes two keys and answers any other with a 401; two printers,
//            front-desk.localhost and upstairs.localhost; and a page (index.html) with each loan as it is made: the key it was made with, the one the
//            register did not take before, and the printer its slip came out of
//   at 9001  the readers. Once the doors are open (POST /open) somebody borrows a book every second. GET /loans says how many got their book and how
//            many did not
//
// node around.mjs <the address of the library>
import { readFileSync } from "node:fs";
import { createServer } from "node:http";
import { setTimeout as wait } from "node:timers/promises";

const [library] = process.argv.slice(2);
const said = async (request) => { let all = ""; for await (const some of request) all += some; return all && JSON.parse(all); };
const answer = (response, status, body) => response.writeHead(status, { "content-type": "application/json" }).end(JSON.stringify(body));
const of = ({ book, to }) => `${to}/${book}`;

// ------------------------------------------------------------------ the register, the printers, and the page
const KEYS = ["key-1843", "key-2071"], known = new Map(), refused = new Map(), printed = new Map();
const loans = { made: 0, failed: 0, last: [] }, pages = new Set();
const news = () => `data: ${JSON.stringify({ ...loans, last: loans.last.slice(-6) })}\n\n`;
createServer(async (request, response) => {
  const { method, url, headers } = request;
  if (method === "POST" && url === "/readers") {
    const key = headers.authorization?.replace("Bearer ", ""), takes = KEYS.includes(key);
    (takes ? known : refused).set(of(await said(request)), key);
    return answer(response, takes ? 200 : 401, { known: takes });
  }
  if (method === "POST" && url === "/slips") { printed.set(of(await said(request)), headers.host.split(".")[0]); return answer(response, 201, { printed: true }); }
  if (url === "/live") {
    response.writeHead(200, { "content-type": "text/event-stream" }).write(news());
    pages.add(response); request.on("close", () => pages.delete(response));
    return;
  }
  response.writeHead(200, { "content-type": "text/html" }).end(readFileSync(new URL("index.html", import.meta.url)));
}).listen(9000, "127.0.0.1");

// ------------------------------------------------------------------ the readers
const PEOPLE = ["Ada", "Maya", "Robert", "Grace", "Noor", "Eve", "Tomás"];
const BOOKS = ["Emma", "Persuasion", "Middlemarch", "Villette", "Walden", "Cranford", "Dracula", "Ivanhoe", "Shirley"];
async function borrow(n) {
  const loan = { book: BOOKS[n % BOOKS.length], to: PEOPLE[n % PEOPLE.length] };
  refused.delete(of(loan));
  const { status, why } = await fetch(`${library}/library/main/loans`, { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify(loan) })
    .then(async (it) => ({ status: it.status, why: it.ok ? "" : await it.text() }), (e) => ({ status: 0, why: `${e.cause ?? e}` }));
  if (status === 201) { loans.made++; loans.last.push({ ...loan, key: known.get(of(loan)), not: refused.get(of(loan)), printer: printed.get(of(loan)), n: loans.made }); }
  else { loans.failed++; console.error(`a loan failed: ${status} ${why}`); }
  for (const page of pages) page.write(news());
}
let open = false;
createServer(async (request, response) => {
  answer(response, 200, { made: loans.made, failed: loans.failed });
  if (request.url !== "/open" || open) return;
  open = true;
  for (let n = 0; ; n++) { borrow(n); await wait(1_000); }
}).listen(9001, "127.0.0.1");
