#!/usr/bin/env node
// Every page is in the sidebar (astro.config.mjs): one that is left out is one nobody finds. Run it after `npm run gen`.
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const docs = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..'), content = path.join(docs, 'src/content/docs');
const listed = [...fs.readFileSync(path.join(docs, 'astro.config.mjs'), 'utf8').matchAll(/'((?:tutorials|guides|references|explanations)\/[a-z0-9/-]+)'/g)].map((m) => m[1]);
const pages = fs.readdirSync(content, { recursive: true }).filter((file) => /\.mdx?$/.test(file) && !/^(index|404)\./.test(file)).map((file) => file.replace('_gen/', '').replace(/\.mdx?$/, ''));
const lost = pages.filter((page) => !listed.includes(page));
if (lost.length) { console.error(`check-sidebar: not in the sidebar: ${lost.join(', ')}`); process.exit(1); }
console.log(`check-sidebar: ${pages.length} pages, all in the sidebar`);
