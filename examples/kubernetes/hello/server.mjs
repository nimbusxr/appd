// Something to run in a cluster: a page that shows which pod answered, and goes on asking. Its version is given when its
// image is made (Dockerfile). Version 3 does not start: for a rollout that comes to a stop, and is undone.
import { readFileSync } from "node:fs";
import { createServer } from "node:http";
import { hostname } from "node:os";

const version = process.env.VERSION ?? "1", pod = hostname(), page = readFileSync(new URL("page.html", import.meta.url));
if (version === "3") {
  console.error("hello 3: it needs GREETING, and nobody set it");
  process.exit(1);
}
let answered = 0;
const server = createServer((request, response) => {
  // Each answer closes its connection, so that the next request may go to another pod.
  const say = (status, type, body) => { response.writeHead(status, { "content-type": type, "cache-control": "no-store", connection: "close" }); response.end(body); };
  if (request.url === "/healthz") return say(200, "text/plain", "ok\n");
  if (request.url !== "/") return say(404, "text/plain", "there is only /\n");
  const shows = request.headers.accept?.includes("text/html");
  console.log(`${request.method} / ${shows ? "the page" : `answer ${++answered}`}`);
  return shows ? say(200, "text/html; charset=utf-8", page) : say(200, "application/json", `${JSON.stringify({ pod, version, answered })}\n`);
});
server.listen(8080, () => console.log(`hello ${version}: ${pod} listens at 8080`));
// It is told to end while some still send it requests: it goes on for a moment, until nobody does.
process.on("SIGTERM", () => { console.log("told to end"); setTimeout(() => server.close(() => process.exit(0)), 1000); });
