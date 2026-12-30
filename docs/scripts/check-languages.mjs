#!/usr/bin/env node
// Whoever picked Go or Kotlin reads a page as whole as whoever reads it in Rust: wherever a page has something of one language, it has it for the
// others too, one after the other in the order of src/lib/languages.mjs, and headings are the same for all of them. A page that is in Rust
// only so far is listed there (RUST_ONLY), and here at the end.
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { linesOf } from '../src/lib/fences.mjs';
import { INLINE, LANGUAGES, RUST_ONLY, blockOf, inline, opens } from '../src/lib/languages.mjs';

process.chdir(path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..'));
const all = Object.keys(LANGUAGES), listed = (some) => some.map((one) => LANGUAGES[one]).join(' and ');

/** What a page has of one language and what is wrong with it, by the line it is in. */
function look(page) {
	const lines = linesOf(page), wrong = [];
	let some = false, place = [], from = 0;
	/** Everything of one place was seen: it has to have something for each. */
	const over = () => {
		const without = all.filter((one) => !place.includes(one));
		if (place.length && without.length) wrong.push(`${page}:${from}: this is for ${listed([...new Set(place)])}, and there is nothing for ${listed(without)}`);
		place = [];
	};
	const next = (of, line) => {
		if (!of) return over();
		some = true;
		// (One that comes again begins another place.)
		if (all.indexOf(of) < all.indexOf(place.at(-1))) over();
		if (!place.length) from = line;
		place.push(of);
	};
	for (let i = 0; i < lines.length; i++) {
		const line = i + 1, group = opens(lines[i]), block = /^(`{3,})(\w*)\s*(.*)$/.exec(lines[i]);
		if (group) {
			next(group.of, line);
			while (++i < lines.length && lines[i] !== group.ends) {
				if (/^#+ /.test(lines[i])) wrong.push(`${page}:${i + 1}: a heading is the same for every language, so it stands outside of :::${group.of}`);
				const ticks = /^`{3,}/.exec(lines[i])?.[0];
				if (ticks) while (++i < lines.length && lines[i] !== ticks);
			}
			if (i >= lines.length) wrong.push(`${page}:${line}: nothing ends this`);
		} else if (block) {
			next(blockOf(block[2], block[3]), line);
			while (++i < lines.length && lines[i] !== block[1]);
		} else if (lines[i].trim()) {
			over();
			for (const [run] of lines[i].matchAll(INLINE)) {
				some = true;
				if (inline(run).map(({ of }) => of).join() !== all.join()) wrong.push(`${page}:${line}: "${run}" has to say it in ${all.map((one) => LANGUAGES[one]).join(', ')}, in this order and with nothing in between`);
				if (/^#+ /.test(lines[i])) wrong.push(`${page}:${line}: a heading is the same for every language`);
			}
		}
	}
	over();
	return { some, wrong };
}

const pages = ['tutorials', 'guides', 'explanations'].flatMap((folder) => fs.readdirSync(`src/content/docs/${folder}`).map((file) => `${folder}/${path.parse(file).name}`));
const found = pages.map((page) => ({ page, ...look(page) })), wrong = found.filter(({ page }) => !RUST_ONLY.includes(page)).flatMap((it) => it.wrong);
for (const page of RUST_ONLY) if (!found.find((it) => it.page === page)?.wrong.length) wrong.push(`${page} has everything in each language, or is no page: take it off RUST_ONLY in src/lib/languages.mjs`);
if (wrong.length) { console.error(`check-languages:\n  ${wrong.join('\n  ')}\nWrite it in each (docs/README.md says how).`); process.exit(1); }
console.log(`check-languages: ${found.filter(({ page, some }) => some && !RUST_ONLY.includes(page)).length} pages in ${all.map((one) => LANGUAGES[one]).join(', ')}${RUST_ONLY.length ? `; in Rust only so far: ${RUST_ONLY.join(', ')}` : ''}`);
