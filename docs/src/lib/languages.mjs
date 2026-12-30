// The languages a component is written in here. Whoever reads picks one in the header (src/components/CodeLanguage.astro), once, and every page
// shows that one, or Rust. What of a page is of one language it says itself, always in the order in which they stand here:
//
//   ```go title="library/loans/main.go"     a block in one of them is of that language, and so is a Cargo.toml (an app's own Kotlin says `app`)
//   ```sh go                                 any other block says it
//   :::go … :::                              words, with the blocks between them
//   :rust[`state`]:go[`Get` and `Put`]:kotlin[`state`]    some words in a sentence
//
// A heading is the same for all of them, so that "On this page", the search and every link to it hold. `npm run check:languages` sees to all this.
export const LANGUAGES = { rust: 'Rust', go: 'Go', kotlin: 'Kotlin' };
const names = Object.keys(LANGUAGES);

/** Pages whose components are in Rust only so far: they show it to everybody, and say so. One that is written in all three comes off this list. */
export const RUST_ONLY = ['tutorials/screens', 'guides/after', 'guides/device', 'guides/events', 'guides/live', 'guides/look', 'guides/providers', 'guides/records', 'guides/rollout', 'guides/titles'];

/** Of which language a code block is, by what stands behind its three ticks, or null where it is for everybody. */
export function blockOf(lang, words = '') {
	const said = words.split(' '), file = /\btitle="(?:[^"]+\/)?([^"/]+)"/.exec(words)?.[1], is = { 'Cargo.toml': 'rust', 'go.mod': 'go' }[file] ?? /\blang="(\w+)"/.exec(words)?.[1] ?? lang;
	return names.find((one) => said.includes(one)) ?? (names.includes(is) && !said.includes('app') ? is : null);
}
/** The line that begins what is of one language, and the one that ends it. */
export const opens = (line) => { const [, dots, of] = /^(:{3,})(\w+)$/.exec(line) ?? []; return names.includes(of) ? { of, ends: dots } : null; };
/** Words in a sentence, one after the other for each language. */
export const INLINE = new RegExp(`(?::(?:${names.join('|')})\\[[^\\]]*\\])+`, 'g');
export const inline = (text) => [...text.matchAll(/:(\w+)\[([^\]]*)\]/g)].map(([, of, words]) => ({ of, words }));

/** What it is kept under in the browser, by its name in words: where Starlight's own tabs keep which one is open, so that those with `syncKey="language"` go by it too. */
export const KEPT = 'starlight-synced-tabs__language';
/** Runs before anything is drawn. Without it, and where nothing was picked, src/styles/custom.css shows Rust. */
export const early = `try{const it=localStorage.getItem('${KEPT}');if(${JSON.stringify(Object.values(LANGUAGES).slice(1))}.includes(it))document.documentElement.dataset.code=it.toLowerCase()}catch{}`;

/** For the site's Markdown: puts a class around what is of one language. */
export function languages({ fileURL }) {
	const page = /\/src\/content\/docs\/(.+)\.mdx?$/.exec(fileURL?.pathname ?? '')?.[1];
	// (The reference of each SDK is about one language, whichever was picked.)
	if (!page || page.startsWith('references/') || RUST_ONLY.includes(page)) return;
	const as = (hName, of, children) => ({ type: 'paragraph', data: { hName, hProperties: { class: of } }, children });
	return {
		name: 'languages',
		code(node) {
			const of = blockOf(node.lang, node.meta ?? '');
			if (of) return as('div', `in-${of}`, [node]);
		},
		containerDirective(node) {
			if (names.includes(node.name)) return as('div', `in-${node.name}`, [...node.children]);
		},
		textDirective(node) {
			if (!names.includes(node.name)) return;
			// (Whoever reads all three, as the search does, is given something between them.)
			const between = node.name === names[0] ? [] : [as('span', 'between', [{ type: 'text', value: ' / ' }])];
			return as('span', `in-${node.name}`, [...between, ...node.children]);
		},
	};
}
/** The same for a page that is handed out as Markdown, with all three in it: whoever reads it is told which is which. */
export function inMarkdown(text) {
	let ends = null;
	return text.split('\n').map((line) => {
		const open = opens(line);
		if (open) { ends = open.ends; return `*In ${LANGUAGES[open.of]}:*\n`; }
		if (ends && line === ends) { ends = null; return ''; }
		return line.replace(INLINE, (all) => inline(all).map(({ of, words }) => `${words} (${LANGUAGES[of]})`).join(' / '));
	}).join('\n').replace(/\n{3,}/g, '\n\n');
}
