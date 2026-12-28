#!/usr/bin/env node
// What the accounts component keeps of a person's password or PIN, and of a program's standing
// token, in place of either: for `people` in its configuration. `--rounds` is what the component
// is configured with, where that is not 600,000.
//
//   node examples/omnichannel/hash.mjs <password or PIN> [<standing token>] [--rounds 60000]
import { createHash, pbkdf2Sync, randomUUID } from "node:crypto";
import { parseArgs } from "node:util";

const { values: { rounds }, positionals: [password, token] } = parseArgs({ allowPositionals: true, options: { rounds: { type: "string", default: "600000" } } });
if (!password) throw new Error("node examples/omnichannel/hash.mjs <password or PIN> [<standing token>] [--rounds 60000]");
const salt = randomUUID(), hash = pbkdf2Sync(password, salt, Number(rounds), 32, "sha256").toString("hex");
console.log(`salt: ${salt}, hash: ${hash}${token ? `, keyHash: ${createHash("sha256").update(token).digest("hex")}` : ""}`);
