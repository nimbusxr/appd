#!/usr/bin/env node
// What the accounts component keeps of a member of staff's PIN, and of a program's standing token, in place of
// either: for `people` in its configuration. (Of a customer's password it keeps nothing: the provider has it.)
//
//   node examples/omnichannel/hash.mjs <PIN> [<standing token>]
import { createHash, pbkdf2Sync, randomUUID } from "node:crypto";

const [pin, token] = process.argv.slice(2);
if (!pin) throw new Error("node examples/omnichannel/hash.mjs <PIN> [<standing token>]");
// As often as the component does it (ROUNDS in components/accounts/src/lib.rs).
const salt = randomUUID(), hash = pbkdf2Sync(pin, salt, 60_000, 32, "sha256").toString("hex");
console.log(`salt: ${salt}, hash: ${hash}${token ? `, keyHash: ${createHash("sha256").update(token).digest("hex")}` : ""}`);
