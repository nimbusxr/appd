// What a cloud has from the start: the operator's secrets, and what was built last of these folders (compose.yaml runs it in a container).
//
//   node acceptance/cloud/publish.mjs <folder>...
import { globSync, readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { api, built, patiently, publish } from "../host.mjs";

const read = (file) => JSON.parse(readFileSync(file, "utf8"));
for (const [name, value] of Object.entries(read("acceptance/keys/secrets.json"))) {
  const { status } = await patiently(() => api("PUT", `/_admin/secrets/${name}`, { value }));
  if (status >= 300) throw new Error(`the secret ${name}: ${status}`);
}
/** The manifests in a folder: of its web app, or of its component. */
const said = (dir) => { const all = readdirSync(dir), of = all.includes("web.json") ? "web" : "component"; return all.filter((file) => new RegExp(`^${of}(\\.[\\w-]+)?\\.json$`).test(file)).map((file) => join(dir, file)); };
const all = globSync(process.argv.slice(2)).flatMap((dir) => { const here = said(dir); return here.length ? here : readdirSync(dir, { withFileTypes: true }).filter((one) => one.isDirectory()).flatMap((one) => said(join(dir, one.name))); });
if (!all.length) throw new Error("there is nothing to publish");
await Promise.all(Array.from({ length: 8 }, async () => { for (let file; (file = all.pop());) { const { name, version } = read(file); await publish(built(name, version)); } }));
