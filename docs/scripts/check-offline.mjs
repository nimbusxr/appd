#!/usr/bin/env node
// The built site loads nothing from another host, so that it works without a connection: no script, stylesheet, font,
// picture or frame has an address elsewhere. A link may lead elsewhere, and a video is no part of what is built: it
// (`<video>` and what is in it) comes from the videos' own address, and from no other (ADR 145).
//   node scripts/check-offline.mjs dist
import fs from 'node:fs';
import path from 'node:path';

const site = process.argv[2] ?? 'dist', found = [], video = /^<(?:video|source)\b[^>]*"https:\/\/videos\.appd\.nimbusxr\.us\/[^"]+$/;
const files = fs.readdirSync(site, { recursive: true }).filter((file) => /\.(html|css|m?js)$/.test(file));
const loads = [
	[/\.html$/, /<(?:script|img|source|video|audio|iframe|embed)\b[^>]*?\s(?:src|srcset|poster)\s*=\s*["']?((?:https?:)?\/\/[^"'\s>]+)/gi],
	[/\.html$/, /<link\b(?=[^>]*\brel\s*=\s*["']?(?:stylesheet|preload|modulepreload|icon|preconnect|dns-prefetch|manifest))[^>]*?\shref\s*=\s*["']?((?:https?:)?\/\/[^"'\s>]+)/gi],
	[/\.(html|css)$/, /(?:url\(\s*|@import\s+)["']?((?:https?:)?\/\/[^"')\s]+)/gi],
	[/\.m?js$/, /(?:\bimport\s*\(\s*|\bfrom\s*)["'`]((?:https?:)?\/\/[^"'`]+)/g],
];
for (const file of files) {
	const text = fs.readFileSync(path.join(site, file), 'utf8');
	for (const [which, what] of loads) if (which.test(file)) for (const m of text.matchAll(what)) if (!video.test(m[0])) found.push(`${file} loads ${m[1]}`);
}
if (!files.length) { console.error(`check-offline: nothing is built in ${site}`); process.exit(1); }
if (found.length) { console.error(`check-offline:\n  ${found.join('\n  ')}`); process.exit(1); }
console.log(`check-offline: ${files.length} files load nothing from another host`);
