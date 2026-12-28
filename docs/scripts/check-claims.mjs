#!/usr/bin/env node
// What the security page says appd takes care of is shown by a scenario, and what a scenario shows is said there: each
// number of a requirement in that part of the page is a tag (@asvs:8.3.1) under acceptance/features, and each tag is there.
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const docs = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..'), features = path.resolve(docs, '../acceptance/features'), page = 'src/content/docs/explanations/security.md';
const part = /^## What appd takes care of\n([\s\S]*?)^## /m.exec(fs.readFileSync(path.join(docs, page), 'utf8'))[1];
const claims = part.split('\n').filter((line) => line.startsWith('- ')).map((line) => ({ line, numbers: /\(([\d., ]+)\)$/.exec(line)?.[1].split(', ') ?? [] }));
const claimed = new Set(claims.flatMap(({ numbers }) => numbers));
const shown = new Set(fs.readdirSync(features, { recursive: true }).filter((file) => file.endsWith('.feature')).flatMap((file) => [...fs.readFileSync(path.join(features, file), 'utf8').matchAll(/@asvs:([\d.]+)/g)].map((m) => m[1])));
const wrong = [
	...claims.filter(({ numbers }) => !numbers.length).map(({ line }) => `it says what no requirement stands for: ${line}`),
	...[...claimed].filter((number) => !shown.has(number)).map((number) => `no scenario shows ${number}`),
	...[...shown].filter((number) => !claimed.has(number)).map((number) => `it does not say ${number}, which a scenario shows`),
];
if (wrong.length) { console.error(`check-claims: ${page}\n  ${wrong.join('\n  ')}`); process.exit(1); }
console.log(`check-claims: a scenario shows each of the ${claimed.size} requirements the security page says appd meets`);
