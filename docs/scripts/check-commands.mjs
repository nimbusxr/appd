#!/usr/bin/env node
// Follows the first tutorial word for word, from an empty folder, as a reader does, and then each other tutorial and guide, from
// where the one before it ends (AFTER says which, where that is not the first): writes each file a page shows, changes what it says is changed, runs each command, and compares what
// is printed with what the page says is printed. "…" on a page stands for anything.
//
//   npm run check:commands                               all of them, in a folder that is removed afterwards
//   npm run check:commands -- [--in <folder>] [<page>…]  in this one, which stays, and these pages only. The pages before
//                                                        them are not followed again where they were in it already
//   npm run check:commands -- --language go …            as whoever picked Go reads them. Without it: as each does, one after the
//                                                        other, wherever the components on a page are in that language
//
// A page that starts containers (CONTAINERS) is followed only where it is named: it needs Docker, builds the image, and
// takes some minutes.
//
// What a reader has from GitHub is made here instead, and nothing of appd is fetched: the release out of this checkout, as it lies here
// (framework/cli/release.mjs), which the reader's install.sh then installs; the images under the names a page gives them; the SDK
// that a component names. The reader's clone is a clone of this repository: what is not committed is not in it.
//
// appd listens where APPD_URL says and a device where APPD_EDGE_URL does, or where the pages say.
//
// The reader has two terminals: in the first one `appd dev` runs, and the commands of a page are run in the second, both
// in the folder of the application. A block of commands is something else where it is marked so:
//   stays          it goes on, in one more terminal, and is waited for until it has printed what the page shows
//   stays instead  the same, in the first terminal, in the place of what ran there
//   fails          it has to be refused
//   unrun          it is not run: it changes the machine of whoever reads it and not only a folder there, or needs what only they have
//   simulator      it needs an iPhone in the Simulator: it is run where APPD_SIMULATOR says which one (its id), and left out otherwise
//   emulator       it needs an Android emulator: it is run where ANDROID_SERIAL says which one, as adb reads it, and left out otherwise
//                  An app that is started on either has to ask the library for its screen: one that only starts may show that it reaches nobody.
//   flutter        it needs Flutter: it is run where there is one, and left out otherwise, as is a file with this word
//   react-native   the same with React Native, where this checkout has it already: it is large, and fetched for nobody who did not ask
// Output marked `stays` is what the first terminal prints next, once the files above it are saved, and output marked
// `stays last` what the one prints next that was opened last.
import { execFileSync, spawn, spawnSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { parseArgs } from 'node:util';
import { fences, linesOf } from '../src/lib/fences.mjs';
import { LANGUAGES, RUST_ONLY } from '../src/lib/languages.mjs';

const docs = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..'), root = path.resolve(docs, '..');
process.chdir(docs);
const { values: { in: kept, language: asked }, positionals } = parseArgs({ allowPositionals: true, options: { in: { type: 'string' }, language: { type: 'string', multiple: true } } });
const TUTORIAL = 'tutorials/first-app', AFTER = { 'guides/look': 'tutorials/screens', 'guides/device': 'tutorials/screens', 'guides/titles': 'tutorials/screens', 'guides/events': 'guides/servers' }, CONTAINERS = ['guides/servers', 'guides/events'];
const pagesIn = (folder) => fs.readdirSync(`src/content/docs/${folder}`).map((file) => `${folder}/${path.parse(file).name}`);
const named = positionals.length ? positionals : [TUTORIAL, ...[...pagesIn('tutorials'), ...pagesIn('guides')].filter((page) => page !== TUTORIAL && !CONTAINERS.includes(page))];
/** The pages to be followed as whoever picked this language reads them. One with nothing in it of any language is followed once. */
const readIn = (language) => named.filter((page) => language === 'rust' || (!RUST_ONLY.includes(page) && (asked || fences(page).some(({ of }) => of))));
const refuse = (why) => { console.error(`check-commands: ${why}`); process.exit(2); };
if (asked?.some((one) => !Object.hasOwn(LANGUAGES, one))) refuse(`--language is one of ${Object.keys(LANGUAGES).join(', ')}`);
for (const [page, before] of Object.entries(AFTER)) if (RUST_ONLY.includes(before) && !RUST_ONLY.includes(page) && fences(page).some(({ of }) => of)) refuse(`${page} goes on from ${before}, which is in Rust only so far`);
for (const page of positionals) if (asked?.some((one) => !readIn(one).includes(page))) refuse(`the components on ${page} are in Rust only so far`);
const home = kept ? path.resolve(kept) : fs.mkdtempSync(path.join(os.tmpdir(), 'appd-pages-'));
fs.mkdirSync(home, { recursive: true });
const simulator = process.env.APPD_SIMULATOR, left = [], unrun = [];
/** What some blocks need, and whether it is here. */
const needs = { simulator, emulator: process.env.ANDROID_SERIAL, flutter: spawnSync('sh', ['-c', 'command -v flutter']).status === 0,
	'react-native': fs.existsSync('../examples/library/react-native/node_modules/react-native') };
const url = new URL(process.env.APPD_URL ?? 'http://127.0.0.1:8787'), device = new URL(process.env.APPD_EDGE_URL ?? 'http://127.0.0.1:8790');
/** The page's words with this machine's addresses in them. */
const here = (text) => text.replaceAll('https://github.com/nimbusxr/appd/releases', `file://${shelf}`)
	// (Two pages have the reader clone it, and here both are followed in one folder.)
	.replaceAll('git clone https://github.com/nimbusxr/appd ../appd', `[ -d ../appd ] || git clone ${root} ../appd`)
	.replaceAll('https://github.com/nimbusxr/appd.git#main:', `${root}/`)
	.replaceAll('git = "https://github.com/nimbusxr/appd", package = "appd-pieces"', `path = "${root}/starters/pieces", package = "appd-pieces"`).replaceAll('git = "https://github.com/nimbusxr/appd"', `path = "${root}/sdk/rust"`)
	// (The number only has to be higher than the one that the pieces ask for: what is taken is what lies here.)
	.replaceAll(/go get (github\.com\/nimbusxr\/appd\/(sdk\/go|starters\/pieces\/go))$/gm, `go mod edit -require=$1@v0.9.0 -replace=$1=${root}/$2`)
	.replaceAll('127.0.0.1:8787', url.host).replaceAll('127.0.0.1:8786', `${url.hostname}:${url.port - 1}`)
	.replaceAll('127.0.0.1:8790', device.host).replaceAll('--port 8790', `--port ${device.port}`).replaceAll('tcp:8787', `tcp:${url.port}`).replaceAll(/(?<=simctl \w+ )booted\b/g, simulator ?? 'booted');

/** A terminal: a shell in a folder, which is given one block after another. */
class Terminal {
	/** All it printed, and how much of that was looked at before. */
	all = '';
	seen = 0;
	/** (What appd is building stands in a terminal only until it says the next thing.) */
	get said() { return this.all.slice(this.seen).replace(/^\[appd\] (?:.* changed: )?building .*\n/gm, ''); }
	read() { this.seen = this.all.length; }
	constructor(folder) {
		// In a group of its own, so that what it started ends with it.
		// (Where the script puts appd, a person's terminal looks already, or is told to once.)
		const env = { ...process.env, APPD_URL: url.origin, APPD_PREFIX: installed, APPD_RELEASES: `file://${shelf}`, PATH: `${installed}/bin:${process.env.PATH}` };
		this.shell = spawn('bash', ['--noprofile', '--norc'], { cwd: folder, detached: true, env });
		for (const from of [this.shell.stdout, this.shell.stderr]) from.setEncoding('utf8').on('data', (text) => { this.all += text; });
		// (To a person at a terminal curl shows no progress.)
		this.shell.stdin.write("shopt -s expand_aliases\nalias curl='curl -sS'\n");
		// (Whoever runs this has a Homebrew of their own. A page that has a reader install something with it marks that `unrun`.)
		this.shell.stdin.write("brew() { echo 'check-commands: brew would change this machine' >&2; return 1; }\n");
	}
	async until(what, minutes = 10, every = 50) {
		for (const end = Date.now() + minutes * 60_000; Date.now() < end; await new Promise((next) => setTimeout(next, every))) if (what(this.said)) return this.said;
		throw new Error(`nothing more happened for ${minutes} minutes; the last it said:\n${this.all.split('\n').slice(-40).join('\n')}`);
	}
	async run(commands) {
		this.read();
		// (Some commands read whatever comes next, `docker compose exec` for one: they are given nothing to read.)
		this.shell.stdin.write(`{ :\n${commands}\n} < /dev/null\nprintf '\\n--ended-- %s\\n' $?\n`);
		const all = await this.until((said) => /\n--ended-- \d+\n/.test(said)), [, said, status] = /^([\s\S]*?)\n--ended-- (\d+)\n/.exec(all);
		return { said, status: Number(status) };
	}
	/** Starts what goes on by itself, and waits until it has printed this. */
	async starts(commands, shown) {
		this.shell.stdin.write(`${commands}\n`);
		await this.prints(shown);
	}
	/** Waits for what it prints next, and until appd has no more to say: nobody saves the next thing while `appd dev` still builds the last. */
	async prints(shown, minutes = 10) {
		await this.until((said) => matches(shown, said), minutes);
		let last;
		await this.until(() => { const was = last; last = this.all.lastIndexOf('[appd]'); return last === was && !/^.* building /.test(this.all.slice(last)); }, minutes, 300);
		this.read();
	}
	/** Ends it, with all that runs in it: its ports are free afterwards. */
	async end() {
		const tell = (signal) => { try { return process.kill(-this.shell.pid, signal); } catch { return false; } };
		tell('SIGTERM');
		for (const late = Date.now() + 10_000; tell(0); await new Promise((next) => setTimeout(next, 50))) if (Date.now() > late) tell('SIGKILL');
	}
}
/** An answer of appd is one line of JSON (ADR 133), and the pages break it up. */
const brokenUp = (said) => said.replace(/^[[{].*$/gm, (line) => { try { return JSON.stringify(JSON.parse(line), null, 2); } catch { return line; } });
const matches = (shown, said) => new RegExp(shown.trim().split('\n').map((line) => (line.trim() === '…' ? '[\\s\\S]*' : line.trimEnd().split('…').map((part) => part.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')).join('.*'))).join('\\s*\\n')).test(said);

/** What a `diff` changes in a file: at each place, the lines with a minus go and those with a plus come. "…" is between two places. */
function change(file, text) {
	for (const place of text.split(/^\s*…\n/m)) {
		const lines = place.trimEnd().split('\n'), side = (left) => lines.filter((line) => !line.startsWith(left)).map((line) => line.slice(1)).join('\n');
		const parts = `\n${fs.readFileSync(file, 'utf8')}`.split(`\n${side('+')}\n`);
		if (parts.length !== 2) throw new Error(`these lines are in ${path.relative(folder, file)} ${parts.length - 1} times, and not once:\n${side('+')}`);
		fs.writeFileSync(file, parts.join(`\n${side('-')}\n`).slice(1));
	}
}

/** What is appd's own in Kotlin comes from this checkout too. The reader has no such file, and Gradle asks for none. */
function beside(file) {
	const uses = fs.readFileSync(file, 'utf8'), ours = { component: 'sdk/kotlin', pieces: 'starters/pieces/kotlin' };
	const said = Object.entries(ours).filter(([name]) => uses.includes(`"us.nimbusxr.appd:${name}:`)).map(([name, at]) => `includeBuild("${root}/${at}") { name = "${name}" }\n`);
	if (said.length) fs.writeFileSync(path.join(path.dirname(file), 'settings.gradle.kts'), said.join(''));
}

const began = performance.now();
/** The language the pages are followed in now, the reader's folder, and the application in it: each language has its own. */
let language, folder, library;
const note = (text) => console.log(`${((performance.now() - began) / 1000).toFixed(1).padStart(6)} s  ${text}`);
/** What GitHub has of a release, laid out as it is there, and where the reader's script puts it. */
const shelf = path.join(home, 'releases'), installed = path.join(home, 'installed'), made = [];
function release() {
	const version = '0.0.1', to = path.join(shelf, 'download', `v${version}`);
	fs.rmSync(shelf, { recursive: true, force: true });
	for (const what of ['archive', 'rest']) execFileSync(process.execPath, [path.join(root, 'framework/cli/release.mjs'), what, to, '--version', version], { stdio: ['ignore', 'ignore', 'inherit'] });
	fs.mkdirSync(path.join(shelf, 'latest'));
	fs.symlinkSync(to, path.join(shelf, 'latest/download'));
	note('made a release of appd out of this checkout');
}
/** The images that a page names, each built here, under its name. One that somebody has already is theirs, and is not replaced. */
function images(page) {
	const text = [...(AFTER[page] ? [AFTER[page]] : []), page].flatMap(linesOf).join('\n');
	const ours = new Set(text.match(/ghcr\.io\/nimbusxr\/appd:\d+\.\d+\.\d+/g));
	for (const name of ours) {
		if (made.includes(name)) continue;
		if (spawnSync('docker', ['image', 'inspect', name], { stdio: 'ignore' }).status === 0) throw new Error(`there is an image ${name} on this machine already, and this would put another in its place`);
		execFileSync(process.execPath, [path.join(root, 'framework/cli/image.mjs'), '--tag', name, '--version', name.split(':')[1]], { stdio: ['ignore', 'ignore', 'inherit'] });
		made.push(name);
		note(`built ${name} out of this checkout`);
	}
}
/** The library as it is where a page ends that others go on from. */
const ending = (page) => path.join(folder, `after-${path.basename(page)}`), goneOnFrom = new Set([TUTORIAL, ...Object.values(AFTER)]);
let first, second, more = [], done = 0, pages = 0, containers = false, released = false;
/** How many times the library has answered with its screen, or a part of it. */
const answered = async () => JSON.parse((await second.run('appd times library')).said).times['main/desk']?.addresses['GET /desk/*']?.answered.total ?? 0;
/** Does what a page says, block by block. */
async function follow(page) {
	pages++;
	const blocks = fences(page, language);
	for (const [i, { lang, title, words, line, text: written }] of blocks.entries()) {
		const text = here(written), at = `${page}.md:${line}`, file = title && path.join(folder, title), marked = (word) => words.split(' ').includes(word);
		try {
			if (Object.keys(needs).some((need) => marked(need) && !needs[need])) { if (lang === 'sh') left.push(at); continue; }
			if (marked('unrun')) { unrun.push(at); continue; }
			if (lang === 'sh') {
				const next = blocks[i + 1], shown = next?.lang === 'console' ? here(next.text) : null;
				if (marked('stays')) {
					if (!first) {
						// What the tutorial starts goes on in the terminal it was started from, and the reader opens another in the same folder.
						const { said: where } = await second.run('pwd');
						second.read();
						[first, second] = [second, new Terminal(where.trim())];
						await first.starts(text, shown);
					} else if (marked('instead')) {
						await first.end();
						await (first = new Terminal(library)).starts(text, shown);
					} else {
						more.push(new Terminal(library));
						await more.at(-1).starts(text, shown);
					}
				} else {
					const before = /simctl launch|am start/.test(text) ? await answered() : null;
					let all = '';
					for (const command of text.replaceAll('\\\n', '').split('\n')) {
						const { said, status } = await second.run(command);
						if (Boolean(status) !== marked('fails')) throw new Error(`"${command}" ended with ${status}\n${said}`);
						all += said;
					}
					for (const until = Date.now() + 30_000; before !== null && await answered() <= before; await new Promise((on) => setTimeout(on, 500))) if (Date.now() > until) throw new Error('the app was started, and never asked the library for its screen');
					if (shown && !/\bstays\b/.test(next.words) && !matches(shown, all) && !matches(shown, brokenUp(all))) throw new Error(`the page says it prints\n${shown}\nand it printed\n${all}`);
				}
				done++;
				note(`${at}  ${text.split('\n')[0]}`);
			} else if (lang === 'console' && marked('stays')) {
				await (marked('last') ? more.at(-1) : first).prints(text, 1);
			} else if (title) {
				fs.mkdirSync(path.dirname(file), { recursive: true });
				if (lang === 'diff') change(file, `${text}\n`);
				else fs.writeFileSync(file, `${text}\n`);
				if (path.basename(file) === 'build.gradle.kts') beside(file);
			}
		} catch (error) {
			throw new Error(`${at}: ${error.message}`);
		}
	}
}
/** Follows a page from where the one before it ends, which is followed first where it was not yet. */
async function visit(page) {
	if (page === TUTORIAL) {
		if (!released) release();
		released = true;
		second = new Terminal(folder);
	} else {
		const before = AFTER[page] ?? TUTORIAL;
		if (!fs.existsSync(ending(before))) await visit(before);
		// The files, and what the library had stored by then.
		copy(ending(before), library);
		const tutorial = fences(TUTORIAL, language), runs = tutorial.findIndex(({ lang, words }) => lang === 'sh' && words.includes('stays'));
		[first, second] = [new Terminal(library), new Terminal(library)];
		// (Which components it has by now, the first tutorial cannot say.)
		await first.starts(here(tutorial[runs].text), here(tutorial[runs + 1].text).split('\n').filter((line) => !line.startsWith(' ')).join('\n'));
	}
	containers = CONTAINERS.includes(page);
	if (containers) images(page);
	await follow(page);
	containers = false;
	await close();
	if (goneOnFrom.has(page)) copy(library, ending(page));
}
const copy = (from, to) => {
	fs.rmSync(to, { recursive: true, force: true });
	fs.cpSync(from, to, { recursive: true, preserveTimestamps: true, verbatimSymlinks: true, mode: fs.constants.COPYFILE_FICLONE });
};
/** Whatever the reader has open is closed. */
const close = async () => { await Promise.all([first, second, ...more].map((terminal) => terminal?.end())); [first, second, more] = [undefined, undefined, []]; };
/** And nothing of it is left. (A page takes its containers away at its end: `containers` says that it did not get there.) */
const leave = async () => {
	await close();
	if (containers) spawnSync('docker', ['compose', 'down', '--volumes', '--remove-orphans'], { cwd: path.join(library, 'servers') });
	if (made.length) spawnSync('docker', ['image', 'rm', ...made], { stdio: 'ignore' });
	if (!kept) fs.rmSync(home, { recursive: true, force: true });
};
for (const signal of ['SIGINT', 'SIGTERM']) process.once(signal, async () => { await leave(); process.exit(1); });

try {
	for (language of asked ?? Object.keys(LANGUAGES)) {
		const all = readIn(language);
		if (!all.length) continue;
		note(`in ${LANGUAGES[language]}`);
		folder = path.join(home, language);
		library = path.join(folder, 'library');
		fs.mkdirSync(folder, { recursive: true });
		for (const page of all) if (positionals.length || page !== TUTORIAL || !fs.existsSync(ending(TUTORIAL))) await visit(page);
	}
	if (!positionals.length) console.log(`check-commands: not followed, for they start containers: ${CONTAINERS.join(', ')}`);
	if (left.length) console.log(`check-commands: not run, for there is no Flutter or no React Native, or APPD_SIMULATOR or ANDROID_SERIAL names no phone: ${left.join(', ')}`);
	if (unrun.length) console.log(`check-commands: not run, for they change the machine or need what only a reader has: ${unrun.join(', ')}`);
	console.log(`check-commands: ${done} blocks of commands on ${pages} ${pages === 1 ? 'page' : 'pages'} did what ${pages === 1 ? 'it says' : 'they say'}`);
} catch (error) {
	console.error(`check-commands: ${error.message}`);
	process.exitCode = 1;
} finally {
	await leave();
}
