// The small component on the front page, in each language: the files themselves (examples/languages), which are built and run
// by features/appd/languages. What a file begins with that is about the file is left out.
import fs from 'node:fs';
import path from 'node:path';

const read = (file) => fs.readFileSync(path.resolve('../examples/languages', file), 'utf8').trim();
const without = (text, first) => text.slice(text.indexOf(first));
export const tally = {
	manifest: read('rust/component.json').replace('tally-rust', 'tally'),
	code: [
		{ label: 'Rust', lang: 'rust', code: without(read('rust/src/lib.rs'), 'use appd') },
		{ label: 'Go', lang: 'go', code: without(read('go/main.go'), 'func handle') },
		{ label: 'Kotlin', lang: 'kotlin', code: without(read('kotlin/src/wasmWasiMain/kotlin/Tally.kt'), '@WasmExport').replace(/\n\nfun main.*$/s, '') },
	],
};
