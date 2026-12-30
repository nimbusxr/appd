// The code blocks of a page, as they are written there. The home page and the references show some of the
// tutorial's, and scripts/check-commands.mjs runs them all: so what is shown anywhere was run.
import fs from 'node:fs';
import path from 'node:path';
import { blockOf, opens } from './languages.mjs';

/** The lines of a page, which is found from the folder `docs`. */
export const linesOf = (page) => fs.readFileSync(['md', 'mdx'].map((kind) => path.resolve('src/content/docs', `${page}.${kind}`)).find(fs.existsSync), 'utf8').split('\n');
/** Every code block of a page: its language, its title, the other words after the language, its text, its line, and whose it is: `of` a component's
 *  language, or null for everybody (languages.mjs). With one of these named, only what whoever picked it is shown. */
export function fences(page, picked) {
	const lines = linesOf(page), found = [];
	let within = null;
	for (let i = 0; i < lines.length; i++) {
		if (within && lines[i] === within.ends) within = null;
		within = opens(lines[i]) ?? within;
		const open = /^```(\w+)\s*(.*)$/.exec(lines[i]);
		if (!open) continue;
		const from = i + 1;
		while (++i < lines.length && lines[i] !== '```');
		found.push({ lang: open[1], title: /title="([^"]+)"/.exec(open[2])?.[1], words: open[2], text: lines.slice(from, i).join('\n'), line: from, of: within?.of ?? blockOf(open[1], open[2]) });
	}
	return picked ? found.filter(({ of }) => !of || of === picked) : found;
}

/** The last block of a page that shows this file, or the last one with these words in it. */
export function shown(page, title, words = '') {
	const found = fences(page).findLast((fence) => fence.title === title && fence.text.includes(words));
	if (!found) throw new Error(`${page}.md shows no "${title}"${words && ` with "${words}" in it`}`);
	return found;
}
