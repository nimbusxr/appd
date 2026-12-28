#!/usr/bin/env node
// The scene features/appd/signed starts from, for an application of its own: Ada, who has a locker, with a device of her own, and one of the
// operator's, at which somebody called "desk" is signed in. Both were in reach of the origin a moment ago, and now neither is: nor can they
// reach each other.
//
//   node acceptance/scenes/two-devices.mjs <app> [--library]
//
// Hers is the node {app}-own, the operator's {app}-desk. With `--library` it is the example library (examples/library), where the person comes with a phone
// of their own, that a scenario brings: there is the operator's only, at which somebody with the card "card-desk" is.
import assert from "node:assert/strict";
import { told } from "../../examples/host.mjs";
import { DEFAULT_URL, ROOT, api } from "../host.mjs";

const app = process.argv[2], library = process.argv.includes("--library"), EDGE = "http://127.0.0.1:8790", [own, desk] = [`${app}-own`, `${app}-desk`];
const send = async (method, path, body, who, url = DEFAULT_URL) => {
  const r = await api(method, path, body, url, who ? { authorization: `Bearer ${who}` } : {});
  assert.ok(r.status < 300, `${method} ${path} -> ${r.status} ${JSON.stringify(r.body)}`);
  return r.body;
};
const lockers = { scopes: { main: { components: {
  desk: { artifact: "shell@1.0.0", web: "guests-web@1.0.0", config: { home: "mine", shown: "handed" } }, greeter: "greeter@1.0.0", locker: "locker@1.0.0",
} } } };
await send("PUT", `/_admin/apps/${app}/composition`, library ? told(["composition", "examples/library/compositions/library.yaml"]) : lockers);
await Promise.all((library ? [[desk, "card-desk"]] : [[own, "ada"], [desk, "desk"]]).map(async ([node, who]) => {
  const theirs = node === own;
  const { key } = await send("PUT", `/_edge/nodes/${node}`, { origin: DEFAULT_URL, app, ...(theirs ? {} : { scopes: ["main"] }) }, null, EDGE);
  // The operator enrols what is the operator's. A person's own device needs nobody's leave.
  if (!theirs) await send("PUT", `/_admin/apps/${app}/nodes/${node}`, { key, scopes: ["main"] });
  await send("GET", `/@${node}/${app}/main/desk/${library ? "book/persuasion" : "mine"}`, undefined, who, EDGE);
  await send("POST", `/_edge/nodes/${node}/sync`, {}, null, EDGE);
  await send("POST", `/_edge/nodes/${node}/link`, { up: false }, null, EDGE);
}));
console.log(JSON.stringify(library ? { desk } : { own, desk }));
