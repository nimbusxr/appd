// The code blocks of a page, as they are written there. The home page and the references show some of the
// tutorial's, and scripts/check-commands.mjs runs them all: so what is shown anywhere was run.
import fs from 'node:fs';
import path from 'node:path';

const pages = path.join(process.cwd(), 'src/content/docs');

/** Every code block of a page: its language, its title, the other words after the language, its text and its line. */
export function fences(page) {
	const lines = fs.readFileSync(['md', 'mdx'].map((kind) => path.join(pages, `${page}.${kind}`)).find(fs.existsSync), 'utf8').split('\n'), found = [];
	for (let i = 0; i < lines.length; i++) {
		const open = /^```(\w+)\s*(.*)$/.exec(lines[i]);
		if (!open) continue;
		const from = i + 1;
		while (++i < lines.length && lines[i] !== '```');
		found.push({ lang: open[1], title: /title="([^"]+)"/.exec(open[2])?.[1], words: open[2], text: lines.slice(from, i).join('\n'), line: from });
	}
	return found;
}

/** The last block of a page that shows this file, or the last one with these words in it. */
export function shown(page, title, words = '') {
	const found = fences(page).findLast((fence) => fence.title === title && fence.text.includes(words));
	if (!found) throw new Error(`${page}.md shows no "${title}"${words && ` with "${words}" in it`}`);
	return found;
}
