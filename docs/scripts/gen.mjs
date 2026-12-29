#!/usr/bin/env node
// Writes the reference pages out of appd's own source, into src/content/docs/references/_gen/ (not kept in git):
//
//   the command       what `appd` prints about itself (framework/cli/src/usage.txt)
//   the manifest      the comments of the Rust types that read it (framework/engine/src/types.rs)
//   the composition   the same, and the comment at the top of the shell (framework/defaults/shell/src/lib.rs)
//   the SDKs          the comments of what is public in sdk/rust, sdk/go and sdk/kotlin (sdks.mjs reads them)
//   the web SDK       the same of sdk/web, and what its README says of each part
//   the blocks        what their schema says (sdk/schemas/blocks.schema.json)
//
// So a page says something wrong only where the source does: correct it there. What only a page needs (an order, a
// heading, an example) is here. It fails where something in the source has no place on a page, or no words.
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { shown } from '../src/lib/fences.mjs';
import { go, kotlin, rust, typescript } from './sdks.mjs';

const docs = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..'), root = path.resolve(docs, '..');
const read = (file) => fs.readFileSync(path.join(root, file), 'utf8');
const fail = (why) => { console.error(`gen: ${why}`); process.exit(1); };
process.chdir(docs);

function page(name, title, description, body) {
	const to = path.join(docs, 'src/content/docs/references/_gen', `${name}.md`);
	fs.mkdirSync(path.dirname(to), { recursive: true });
	fs.writeFileSync(to, `---\n# Made by scripts/gen.mjs. Do not edit.\ntitle: ${title}\ndescription: ${description}\nslug: references/${name}\neditUrl: false\n---\n\n${body.trim()}\n`);
}
const tag = (text) => text.replace(/`[^`]*`|</g, (part) => (part === '<' ? '&lt;' : part));
/** A comment as paragraphs, lists and code: what is set in by a tab or four blanks is code. */
const remark = (lang, text) => text.split(/\n\s*\n/).map((part) => (/^(\t| {4})/.test(part) ? `\`\`\`${lang}\n${part.replace(/^(\t| {4})/gm, '')}\n\`\`\`` : tag(part).replace(/(?<=\S)\s*\n(?!\s*\* )\s*/g, ' ').replace(/^\s*\* /gm, '- '))).join('\n\n');
const same = (what, here, there) => {
	const gone = here.filter((x) => !there.includes(x)), more = there.filter((x) => !here.includes(x));
	if (gone.length || more.length) fail(`${what}: ${[...more.map((x) => `"${x}" is missing here`), ...gone.map((x) => `"${x}" is not in the source`)].join(', ')}`);
};

// ---- the command ------------------------------------------------------------------------------------------

const usage = read('framework/cli/src/usage.txt').split('\n');
/** name -> { forms: how it is written, says: what it does } */
const commands = new Map();
let last;
for (const line of usage.slice(1, usage.findIndex((l) => l.startsWith('The host is at')))) {
	const command = /^ {2}(\S.*)$/.exec(line);
	if (command) {
		const [, form, says] = /^(.*?)(?:\s{2,}(.*))?$/.exec(command[1]);
		last = { form, says: says ? [says] : [] };
		commands.set(form.split(' ')[0], last);
	} else if (line.trim()) last.says.push(line.trim());
}
const groups = {
	'Start appd': ['dev', 'serve'],
	'Build and publish components': ['build', 'publish', 'artifacts'],
	'Compose an application': ['apply', 'composition', 'install', 'replace', 'remove'],
	'Release to some people first': ['variant', 'promote', 'unvariant', 'assignment'],
	'See what runs': ['status', 'wiring', 'structure', 'counts', 'times'],
	'Keys and trust': ['keygen', 'trust', 'token', 'asked', 'secret'],
	'Devices': ['embeds', 'carry', 'enrol', 'unenrol', 'claims', 'settle', 'withdraw'],
	'Let another application look, or steer': ['let-in', 'shut-out', 'steerers'],
};
same('the groups of commands', Object.values(groups).flat(), [...commands.keys()]);
/** What is said of each option goes on a line of its own. */
const options = (text) => text.split(/(?:;\s*|(?<!,)\s+)(?=--[a-z-]+(?:, --[a-z-]+)*: )/).map((part, i) => (part.startsWith('--') ? `- ${prose(part)}` : prose(part)) + (i ? '' : '\n')).join('\n');
const prose = (text) => tag(text).replace(/(--[a-z][a-z-]*|\bAPPD_[A-Z_]+\b|\b[a-z]+\/[a-z][\w/.-]*)/g, '`$1`').replace(/^(.)/, (c) => c.toUpperCase()).replace(/([^.])$/, '$1.');
page('cli', 'The appd command', 'Every command of appd, what it takes and what it does.', `
The command is in the folder \`framework/cli\` of a clone of the repository: \`export PATH="$PWD/framework/cli:$PATH"\` there makes it work in any folder.
It says the same as this page when it is run without anything after it.

It talks to the instance of appd at \`http://127.0.0.1:8787\`, and manages it one port below. These variables say otherwise:

| Variable | What it says |
|---|---|
| \`APPD_URL\` | Where the instance is. \`appd dev\` and \`appd serve\` listen there too, or at another port with \`--port\` |
| \`APPD_ADMIN_URL\` | Where it is managed, if that is not one port below |
| \`APPD_KEY\` | The file with the key that signs what is asked: an operator's or a team's. Left out: the key in the nearest \`.appd\`, which \`appd dev\` and \`appd serve\` make where they are started |
| \`APPD_THREADS\` | For \`appd dev\` and \`appd serve\`: how many cores it uses, where \`--threads\` does not say |

${Object.entries(groups).map(([title, names]) => `## ${title}\n\n${names.map((name) => {
	const { form, says } = commands.get(name);
	if (!says.length) fail(`appd says nothing about "${name}"`);
	return `### \`appd ${name}\`\n\n\`\`\`sh\nappd ${form}\n\`\`\`\n\n${options(says.join(' '))}`;
}).join('\n\n')}`).join('\n\n')}
`);

// ---- what a manifest and a composition say ------------------------------------------------------------------

const types = read('framework/engine/src/types.rs');
/** The comment above something, as paragraphs. */
const comment = (lines) => lines.join('\n').split(/\n\s*\n/).map((p) => p.replace(/\s*\n\s*/g, ' ').trim()).filter(Boolean);
function above(what) {
	const lines = types.slice(0, types.indexOf(what)).split('\n').slice(0, -1).reverse(), said = [];
	for (const line of lines) if (line.startsWith('///')) said.unshift(line.slice(3).trim()); else if (!line.startsWith('#[')) break;
	return comment(said);
}
function fields(struct) {
	const at = types.indexOf(`pub struct ${struct} {`), found = [];
	if (at < 0) fail(`no ${struct} in types.rs`);
	let doc = [], serde = '';
	for (const line of types.slice(types.indexOf('{', at) + 1, types.indexOf('\n}\n', at)).split('\n').map((l) => l.trim())) {
		const field = /^pub (\w+): (.+),$/.exec(line);
		if (line.startsWith('///')) doc.push(line.slice(3).trim());
		else if (line.startsWith('#[serde')) serde += line;
		else if (field) {
			found.push({ name: /rename = "(\w+)"/.exec(serde)?.[1] ?? field[1], type: field[2].replace(/^Option<(.*)>$/, '$1'), says: comment(doc), must: !serde.includes('default') });
			doc = []; serde = '';
		}
	}
	return found;
}
const NAMES = { Provided: 'what-is-offered', Operation: 'what-others-may-add', Route: 'a-route', EntityDecl: 'a-kind-of-record', Sequence: 'a-sequence', ScopeSpec: 'a-scope', EntrySpec: 'a-component', VariantSpec: 'a-variant', Audience: 'an-audience', Limits: 'limits', Follows: 'answers-that-go-on' };
/** What a Rust type is to somebody who writes JSON or YAML. */
const takes = {
	String: 'text', u32: 'a number', bool: '`true` or `false`', Json: 'anything',
	'Vec<String>': 'a list of texts', 'Vec<u32>': 'a list of numbers',
	'BTreeMap<String, String>': 'an object: name → text', 'BTreeMap<String, Json>': 'an object: name → anything',
	'BTreeMap<String, Vec<String>>': 'an object: name → a list of names',
	'BTreeMap<String, BTreeMap<String, Vec<String>>>': 'an object: capability → operation → a list of ids',
	'BTreeMap<String, Every>': 'an object: name → text, or `{ "each": "1m", "offline": "never" }`',
	After: 'text, or `{ "run": "Remind", "offline": "never" }`',
	Allow: '`true`, `false` or `{ "when": ["<condition>", …] }`', Copying: '`true`, `{ "when": ["<condition>", …] }`, `"subject"` or `"owner"`',
	Phase: '`"offer"` or `"service"`', ArtifactRef: 'text: `<name>@<version>`',
	Audience: '[an audience](#an-audience)', Limits: '[limits](#limits)', Follows: '[how many](#answers-that-go-on)',
	'Vec<Route>': 'a list of [routes](#a-route)',
	'BTreeMap<String, Provided>': 'an object: capability → [what is offered](#what-is-offered)',
	'BTreeMap<String, Operation>': 'an object: name → [how it is held](#what-others-may-add)',
	'BTreeMap<String, EntityDecl>': 'an object: name → [a kind of record](#a-kind-of-record)',
	'BTreeMap<String, Sequence>': 'an object: name → [a sequence](#a-sequence)',
	'BTreeMap<String, VariantSpec>': 'an object: name → [a variant](#a-variant)',
	'BTreeMap<String, EntrySpec>': 'an object: name → [a component](#a-component)',
};
const plain = (text) => tag(text).replaceAll(' -> ', ' → ').replace(/\(see \[`Allow`\]\)/g, '(see [conditions](#conditions))').replace(/\[`(?:\w+::)?(\w+)`\]/g, '`$1`').replace(/ \(ADRs? [\d, and]+\)/g, '');
const entry = (level, { name, type, says, must }) => {
	if (!takes[type]) fail(`no words for the type ${type} of "${name}"`);
	if (!says.length) fail(`types.rs says nothing about "${name}"`);
	return `${level} \`${name}\`\n\n<div class="takes">\n\n${takes[type]}${must ? ', required' : ''}\n\n</div>\n\n${says.map(plain).join('\n\n')}`;
};
const section = (title, struct, lead, more = {}) => {
	const all = [...fields(struct).filter((f) => !more.not?.includes(f.name)), ...(more.and ?? [])];
	return `## ${title}\n\n${lead}\n\n${all.map((f) => entry('###', f)).join('\n\n')}`;
};
const code = (lang, title, text) => `\`\`\`${lang} title="${title}"\n${text}\n\`\`\``;
const said = (file) => JSON.parse(`[${/const SAID[^=]*= \[([^\]]*)\]/.exec(read(file))[1]}]`);

// What the engine hands on without reading it.
const besides = [
	{ name: 'description', type: 'String', says: ['What it is, in a sentence, for people.'] },
	{ name: 'build', type: 'Json', says: ['How `appd build` makes the module, where the folder does not say it already (`Cargo.toml`, `go.mod` and `build.gradle.kts` do). `{ "command": "…" }` is run in the component\'s folder and leaves the module at `$OUT`; `{ "features": ["…"] }` are features of the Rust crate.'] },
];
same('the fields of a manifest', [...fields('Manifest'), ...besides].map((f) => f.name), said('framework/core/src/registry.rs'));
page('manifest', 'The component manifest', 'What component.json may say, field by field.', `
A component is a folder with a \`component.json\` and the code it is about. The manifest says what the component needs and what it brings; appd reads it before any of the code runs, and refuses one with a word in it that it does not know.

${code('json', 'component.json', shown('tutorials/first-app', 'library/holds/component.json').text)}

Four words come up again and again:

- The **origin** is where the application is at home: the servers, or your own machine while you write.
- A **node** is anything else that runs some of its components: a device, a server in a building, a browser.
- The **host** is appd wherever a component runs, at the origin or on a node.
- The **subject** is who a request is from, as the component says that provides \`identity\`.

${section('What it says', 'Manifest', 'Only `name` and `version` are required.', { and: besides })}

${section('What is offered', 'Provided', 'One entry of `provides`: a capability that other components can call, by its name.')}

${section('What others may add', 'Operation', 'One entry of `operations`. A component adds to it while it starts (`activate`); what it added goes when it goes.')}

${section('A route', 'Route', 'One entry of `routes`.')}

${section('A kind of record', 'EntityDecl', 'One entry of `entities`. Each record of the kind has an id, storage of its own, and handles one request at a time.')}

${section('A sequence', 'Sequence', 'One entry of `sequences`.')}

## Conditions

${above('pub enum Allow {').slice(0, 2).map(plain).join('\n\n')}
`);

// What the shell that comes with appd is told in its configuration: the list at the top of its code.
const shell = read('framework/defaults/shell/src/lib.rs'), settings = shell.split('\n').filter((line) => line.startsWith('//!')).map((line) => line.slice(4)).join('\n').split(/\n\n/).find((part) => part.startsWith('* `brand`')) ?? '';
same('the list of settings at the top of the shell', [...settings.matchAll(/^\* `(\w+)`/gm)].map((m) => m[1]), [...new Set([...shell.matchAll(/config\(\)\["(\w+)"\]/g)].map((m) => m[1]))]);

same('the fields of a component in a composition', fields('EntrySpec').map((f) => f.name).filter((n) => n !== 'manifest'), said('framework/host/src/supervisor.ts'));
page('composition', 'The composition', 'What a composition file may say, field by field.', `
A composition says which components an application is made of. It is a YAML or JSON file; \`appd apply\` makes a running application what the file says, and touches only what is different. The words origin, node and subject are explained with [the manifest](/references/manifest/).

${code('yaml', 'library.yaml', shown('tutorials/first-app', 'library/library.yaml', 'holds').text)}

An application with one scope lists its \`components\` like this, and the scope is called \`main\`. One with several has \`compositions\` in their place: an object of [scopes](#a-scope) by name.

\`wellKnown\` names the files that are to be found under \`/.well-known/\` at the root of the domain: an object of paths, from where the composition is, by the name of each there. It is for [links that open an app](/guides/titles/#have-links-open-your-app), and for whatever else is looked for there. Each file is at \`/<app>/.well-known/\` too, and with \`{ file: <path>, root: false }\` only there. At the root a name is one application's. Only an operator may say any of this.

${section('A scope', 'ScopeSpec', 'A part of an application with components of its own: a branch, a region, a customer. A component finds what it needs in its own scope, unless `imports` says where else.')}

${section('A component', 'EntrySpec', 'One entry of `components`.', { not: ['manifest'] })}

${section('A variant', 'VariantSpec', 'One entry of `variants`.', { not: ['manifest'] })}

${section('An audience', 'Audience', above('pub struct Audience {').map(plain).join('\n\n'))}

${section('Limits', 'Limits', above('pub struct Limits {').map(plain).join('\n\n').replace(/ \(framework[^)]*\)/, ''))}

${section('Answers that go on', 'Follows', `\`follows\`, beside \`components\` or \`compositions\`. ${above('pub struct Follows {').map(plain).join('\n\n').replace(/ \(framework[^)]*\)/, '')} See [telling people as it happens](/guides/live/).`)}

## The settings of the shell

Which settings there are in a \`config\`, each component decides for itself. One component comes with appd and is in most applications: the shell, on which the others put their [screens](/explanations/how-it-works/#screens). These are its settings, and any of them may be left out:

${remark('', settings)}
`);

// ---- the SDKs for components --------------------------------------------------------------------------------

/** What each group of an SDK is about, and what is in it: the same groups in each language, in the same order. */
const GROUPS = [
	['The component', '', {
		rust: 'component! Request Request::target Request::arg unknown',
		go: 'Handle Request Request.Target Request.Arg Arg Unknown',
		kotlin: 'component Request unknown',
	}],
	['A request to a route', 'What the handler of a [route](/references/manifest/#a-route) is asked.', {
		rust: 'Request::http Http Http::param Http::text Http::int Http::wants_page',
		go: 'Request.HTTP HTTP HTTP.Param HTTP.Text HTTP.Int HTTP.Read HTTP.WantsPage',
		kotlin: 'Http',
	}],
	['Answers and refusals', '', {
		rust: 'ok created respond respond_with answer_with html page going_on refuse Refusal Result Error Error::new Error::status Error::offline found',
		go: 'OK Created Respond Page Text GoingOn Response Refuse Error Error.At Error.Why Rename StatusOf Offline Found',
		kotlin: 'ok created respond html page goingOn refuse Refused rename found',
	}],
	['Records', 'What is kept, and where: [Choosing your records](/guides/records/) says what belongs in one.', {
		rust: 'entity state state::get state::put state::delete state::list again',
		go: 'Entity Get Has Put Delete List Kept Again',
		kotlin: 'entity state again',
	}],
	['Other components', '', {
		rust: 'call call_as own unread register entries entries_where Entry Release invoke_entry invoke_entry_as hand_on install hold release',
		go: 'Call Own Register Entries EntriesWhere Entry Entry.Read Invoke HandOn Install Hold Release',
		kotlin: 'call unread own register entries entriesWhere Entry Release invoke handOn install hold release',
	}],
	['Who is asking', '', {
		rust: 'subject presented Presented',
		go: 'Subject WhoPresented Presented',
		kotlin: 'subject presented Presented',
	}],
	['Conditions', 'For a component that answers a [condition](/references/manifest/#conditions) others name.', {
		rust: 'Request::condition Condition Device holds',
		go: 'Request.Condition Condition Device Holds',
		kotlin: 'Condition Device holds',
	}],
	['Time, ids and numbers', 'A component has no clock and no dice of its own. It asks for these, so that a change that is run again is given the same.', {
		rust: 'now minute uuid sequence count',
		go: 'Now Minute UUID Sequence Count',
		kotlin: 'now minute uuid sequence count',
	}],
	['Systems outside', '`outside` asks another system and waits for it. With `event` a component says what happened, and [others hear of it](/guides/events/) without anybody waiting.', {
		rust: 'event outside outside_look outside_http outside_http_look undo address connect Line Line::send Line::read Line::prove Line::password',
		go: 'Event Outside OutsideLook OutsideHTTP OutsideHTTPLook Reply Reply.Read Undo Address',
		kotlin: 'event outside outsideLook outsideHttp outsideHttpLook undo address',
	}],
	['The component itself', '', {
		rust: 'config scope installed_as info',
		go: 'Config Scope InstalledAs Info Me',
		kotlin: 'config scope installedAs info',
	}],
	['JSON', '', {
		rust: 'text int list parse base64',
		go: '',
		kotlin: 'json obj arr get text int yes list none',
	}],
	['Tools and assistants', 'A shell is the component others put their screens on. What it offers to do, an assistant can do for a person.', {
		rust: 'tools tools::Tool tools::offered tools::look assistants assistants::Assistant assistants::list assistants::cut_off',
		go: 'Tools Tool UseTool Assistants Assistant CutOff',
		kotlin: 'tools Tool useTool assistants Assistant cutOff',
	}],
	['The log, and the host', '', {
		rust: 'log sleep host',
		go: 'Log Sleep To',
		kotlin: 'log sleep host',
	}],
];
const SDKS = {
	rust: {
		title: 'Rust', read: rust, from: ['sdk/rust/src/lib.rs', 'sdk/rust/src/screens.rs', 'sdk/rust/src/blocks.rs'], is: 'the crate `appd`, in `sdk/rust`', screens: 'the module `appd::screens`', blocks: 'the module `appd::blocks`',
		lead: 'This is `holds` from the [tutorial](/tutorials/first-app/), a complete component:', example: () => code('rust', 'src/lib.rs', shown('tutorials/first-app', 'library/holds/src/lib.rs').text),
		json: '`json!`, `Value` and `Map` are those of `serde_json`.',
	},
	go: {
		title: 'Go', read: go, from: ['sdk/go/appd.go', 'sdk/go/screens/screens.go', 'sdk/go/screens/blocks.go'], is: 'the package `github.com/nimbusxr/appd/sdk/go`, which is called `appd`', screens: 'the package `github.com/nimbusxr/appd/sdk/go/screens`', blocks: 'the package `github.com/nimbusxr/appd/sdk/go/screens`',
		lead: 'This is a complete component, a counter:', example: () => code('go', 'main.go', read('examples/languages/go/main.go').trim()),
	},
	kotlin: {
		title: 'Kotlin', read: kotlin, from: ['sdk/kotlin/src/wasmWasiMain/kotlin/appd/Appd.kt', 'sdk/kotlin/src/wasmWasiMain/kotlin/appd/screens/Screens.kt', 'sdk/kotlin/src/wasmWasiMain/kotlin/appd/blocks/Building.kt'], is: 'the package `appd`, in `sdk/kotlin`', screens: 'the package `appd.screens`', blocks: 'the package `appd.blocks`',
		lead: 'This is a complete component, a counter:', example: () => code('kotlin', 'Tally.kt', read('examples/languages/kotlin/src/wasmWasiMain/kotlin/Tally.kt').trim()),
		json: 'Any part of a JSON value can be asked for a name, a place or its text, also where there is none: `r.http.body["book"].text`.',
	},
};
/** What is in a type, one line for each; those without a comment of their own share the one above. */
function parts(lang, owner, all) {
	const lines = [];
	for (const { name, code: is, call, says } of all) {
		const written = `\`${call ?? (lang === 'go' ? `${name} ${is}` : `${name}: ${is}`)}\``;
		if (!call && !is) fail(`sdks.mjs does not know the type of ${owner}.${name}`);
		if (says) lines.push({ names: [written], says });
		else if (!lines.length || call) fail(`the ${lang} SDK says nothing about ${owner}.${name}`);
		else lines.at(-1).names.push(written);
	}
	return lines.map(({ names, says }) => `- ${names.join(', ')}  \n  ${remark(lang, says).replace(/\n+/g, ' ')}`).join('\n');
}
const item = (lang, { name, code: is, says, parts: all }) => {
	if (!says) fail(`the ${lang} SDK says nothing about ${name}`);
	return [`### \`${name}\``, /^mod /.test(is) ? '' : `\`\`\`${lang} wrap frame="none"\n${is}\n\`\`\``, remark(lang, says), all.length ? parts(lang, name, all) : ''].filter(Boolean).join('\n\n');
};
/** What has no words of its own is another form of the one above. */
const together = (all) => all.reduce((had, one) => (one.says || !had.length ? [...had, one] : [...had.slice(0, -1), { ...had.at(-1), code: `${had.at(-1).code}\n${one.code}` }]), []);
for (const [lang, sdk] of Object.entries(SDKS)) {
	const [all, screens, drawing] = sdk.from.map((file) => together(sdk.read(read(file))));
	same(`the groups of the ${sdk.title} SDK`, GROUPS.flatMap(([, , names]) => names[lang].split(' ').filter(Boolean)), all.map((one) => one.name));
	const others = Object.entries(SDKS).filter(([other]) => other !== lang).map(([other, { title }]) => `[${title}](/references/sdk-${other}/)`).join(' and ');
	page(`sdk-${lang}`, `The SDK for ${sdk.title}`, `Everything a component in ${sdk.title} can use.`, `
A component in ${sdk.title} uses ${sdk.is}. Whatever it wants, it asks the **host** for: the program that runs it, which is appd, or a device that has no connection. It can do nothing else. ${others} have the same.

${sdk.lead}

${sdk.example()}

${GROUPS.filter(([, , names]) => names[lang]).map(([title, lead, names]) => `## ${title}\n\n${[lead, title === 'JSON' ? sdk.json : ''].filter(Boolean).join(' ')}\n\n${names[lang].split(' ').flatMap((name) => all.filter((one) => one.name === name)).map((one) => item(lang, one)).join('\n\n')}`).join('\n\n')}

## Screens

For a component that has a screen or a part of one: ${sdk.screens}. [Your first screens](/tutorials/screens/) shows how it is used.

${screens.map((one) => item(lang, one)).join('\n\n')}

## Blocks

What a component draws its part with: ${sdk.blocks}. [Building blocks](/references/blocks/) says what there is to each of them, and has the words of style.

${drawing.map((one) => item(lang, one)).join('\n\n')}
`);
}

// ---- the building blocks ------------------------------------------------------------------------------------

const blocks = JSON.parse(read('sdk/schemas/blocks.schema.json')), { block, style, condition, press, dragged, followed, align } = blocks.$defs;
/** What `block` has, in the order of the page. What a block is, and what stands beside that, are both its properties in the schema. */
const BLOCKS = {
	'Where things stand': 'row column layers over grid scroll table',
	'What is shown': 'text image path',
	'What somebody types or chooses': 'input switch slider choice',
	'What the app brings': 'piece',
}, BESIDE = { 'How it looks': 'style states transition show', 'What it does': 'press hold on values', 'What moves': 'drag follow sticky', 'What it is called': 'key label role fallback' };
same('the building blocks', Object.values({ ...BLOCKS, ...BESIDE }).flatMap((names) => names.split(' ')), Object.keys(block.properties));
/** (The schema says nothing of what is plain from the name.) */
const PLAIN = { image: 'A picture', switch: 'On or off', slider: 'A number between two others', style: 'How it looks: see [style](#style)', press: 'What a press does: see [press](#press)', hold: 'The same, for a finger that stays', show: 'It is there while this holds: see [when](#when)', fallback: 'A block that is drawn in its place where an app does not know this one' };
const sentence = (text) => tag(text).replace(/([^.:!?`])$|(`)$/, '$1$2.'), listed = (words, last = 'or') => words.map((word) => `\`${word}\``).join(', ').replace(/, (?=[^,]*$)/, ` ${last} `);
const REFS = { press: 'a [press](#press)', style: 'a [style](#style)', condition: 'a [condition](#when)', state: 'a [condition](#when) and a [style](#style)', block: 'a block', dragged: 'a [way to drag](#drag)', followed: 'a [number to follow](#follow)' };
/** What a value may be, in words. */
function sort(is) {
	const ref = is.$ref?.split('/').pop();
	if (ref) return REFS[ref] ?? listed(blocks.$defs[ref].enum);
	if (is.enum) return listed(is.enum);
	if (Array.isArray(is.type)) return is.type.map((type) => sort({ type })).join(' or ');
	if (is.type === 'array') return is.items?.$ref === '#/$defs/block' ? 'blocks' : is.items?.$ref ? `a list, each ${sort(is.items)}` : is.items?.properties ? 'a list' : `a list, each ${sort(is.items ?? {})}`;
	return { string: 'text', number: 'a number', integer: 'a whole number', boolean: '`true` or `false`', object: 'an object' }[is.type] ?? 'any value';
}
/** The properties of an object, one on a line, and below each what is in it. What the object around it has in the same words is only named there. */
function inIt(is, around = {}, depth = 0) {
	const all = Object.entries(is.properties ?? {}), again = all.filter(([name, one]) => JSON.stringify(around[name]) === JSON.stringify(one)), begin = `${'  '.repeat(depth)}- `;
	return [...(again.length ? [`${begin}${listed(again.map(([name]) => name), 'and')}: as above.`] : []), ...all.filter((one) => !again.includes(one)).map(([name, one]) => {
		const inside = one.properties ? one : one.items?.properties && one.items;
		return `${begin}\`${name}\`${is.required?.includes(name) ? ' (needed)' : ''}: ${sort(one)}. ${one.description ? sentence(one.description) : ''}`.trimEnd() + (inside ? `\n${inIt(inside, is.properties, depth + 1)}` : '');
	})].join('\n');
}
const about = (name) => {
	const is = block.properties[name], says = is.description ?? PLAIN[name], inside = name === 'drag' || name === 'follow' ? { drag: dragged, follow: followed }[name] : is;
	if (!says) fail(`the schema says nothing about the block "${name}"`);
	const lead = name === 'drag' ? 'It says `x`, `y` or both, and of each:' : name === 'follow' ? `It says one or more of ${listed(Object.keys(is.properties), 'and')}, and of each:` : '';
	return `### \`${name}\`\n\n${says.includes('](#') ? `${says}.` : sentence(says)}${is.enum ? ` It is ${listed(is.enum)}.` : ''}${is.properties || lead ? `\n\n${lead ? `${lead}\n\n` : ''}${inIt(inside)}` : ''}`;
};
/** The words of style that mean what they mean in CSS, and those of which there is more to say. */
const [asInCss, special] = [(one) => !one.description && !one.properties, (one) => one.description || one.properties].map((which) => Object.entries(style.properties).filter(([, one]) => which(one)));
const colors = special.filter(([, one]) => /^A color/.test(one.description ?? ''));
page('blocks', 'Building blocks', 'Every block a component can draw a screen with, how it can look and what it can do.', `
A component answers for its part of a screen with blocks, and an app draws them. This page has them as they are sent, in JSON. In a component each is a function of the same name: [Rust](/references/sdk-rust/), [Go](/references/sdk-go/), [Kotlin](/references/sdk-kotlin/). [Your first screens](/tutorials/screens/) shows how they are used.

A block is an object. One key says what it is, and has what is in it. The others stand beside that key, and are the same for all blocks. What is not marked as needed may be left out.

\`\`\`json
{
  "text": { "value": "Lend it" },
  "style": { "textStyle": "headline", "color": "accent" },
  "press": { "method": "POST", "path": "/loans", "body": { "book": "emma" } }
}
\`\`\`

${sentence(blocks.description.replace(/^.*?platform draws it\. /, ''))}

${Object.entries(BLOCKS).map(([title, names]) => `## ${title}\n\n${names.split(' ').map(about).join('\n\n')}`).join('\n\n')}

${Object.entries(BESIDE).map(([title, names]) => `## ${title}\n\n${names.split(' ').map((name) => (name === 'style' ? `### \`style\`

${sentence(style.description)}

- **As in CSS**: ${listed(asInCss.map(([name]) => name), 'and')}. An alignment is ${listed(align.enum)}.
- **Colors**: ${listed(colors.map(([name]) => name), 'and')}. ${sentence(colors[0][1].description)}
${inIt({ properties: Object.fromEntries(special.filter((one) => !colors.includes(one))) }).replace(/ A color: .*/g, '')}` : name === 'states' ? `### \`states\`

${sentence(block.properties.states.description)} Each is a [condition](#when) with a \`style\` beside it.

### When

${sentence(condition.description)}

${inIt(condition)}` : name === 'press' ? `### \`press\`

${sentence(press.description)}

${inIt(press)}` : about(name))).join('\n\n')}`).join('\n\n')}
`);

// ---- the SDK for the web ------------------------------------------------------------------------------------

/** What is in each part of the page: what the README says of it, by the words each paragraph begins with, and the names. */
const WEB = [
	['The application', '', [], 'App.constructor App.view App.subscribe View Way Link Notice'],
	['Places', '', ['A place'], 'App.place App.href App.to App.onGo App.home Place'],
	['Screens', '', ['A screen is asked for, and hears of changes, while somebody has subscribed to it.'], 'App.screen Screen.view Screen.subscribe Screen.load ScreenView Panel Piece Release'],
	['Drawing blocks', '', ['Blocks', 'A piece of the app\'s own'], ''],
	['Buttons', 'A button in a piece is what its component said, and has this besides.', ['A button knows how it is doing.', 'A list that goes on'], 'Action Outcome Change'],
	['Who is at the page', '', [], 'App.session App.signed'],
	['The owner of the device', '', ['The device\'s owner.'], 'App.owner Owned'],
	['What a device signs', '', ['What a device signs.'], 'App.agree Sign Handed'],
	['A page elsewhere', '', ['Somebody goes to an address outside.'], 'Visit Came Visits'],
	['What stays in the browser', '', ['What a browser has of somebody'], ''],
	['Asking by yourself', '', [], 'App.ask Answered'],
	['Codes that people show each other', 'For an application in which one device shows another who somebody is, or what they have.', [], 'App.shows App.present App.presented App.read App.slip'],
	['Types of your own', '', ['Types.'], ''],
	['With no connection', '', ['No connection.'], ''],
	['With @nimbusxr/appd-react', 'The package `@nimbusxr/appd-react`, in `starters/react`, does all of this for an app that wants a page ready to use: its `app.ts` calls `start`. Whatever the app has of its own it hands over there.', [], 'StartOptions'],
	['Where there is no browser', '', ['Where there is no browser.'], 'Device Carrier'],
];
const web = [...typescript(Object.fromEntries(['index', 'screen', 'press', 'device', 'signed', 'visit'].map((name) => [name, read(`sdk/web/src/${name}.ts`)])), 'index'), ...typescript({ react: read('starters/react/src/index.tsx') }, 'react', ['StartOptions'])];
const inWeb = new Map(web.flatMap((one) => (one.parts.length ? one.parts.map((part) => [`${one.name}.${part.name}`, { ...part, called: part.name === 'constructor' ? 'App' : `${one.name.toLowerCase()}.${part.name}`, code: part.name === 'constructor' ? part.code : `${one.name.toLowerCase()}.${part.code}` }]) : [[one.name, { ...one, called: one.name }]])));
same('the parts of the web SDK', WEB.flatMap(([, , , names]) => names.split(' ').filter(Boolean)), [...inWeb.keys()]);
/** The paragraphs of the README that begin with words in bold, each with all that follows until the next. */
const told = new Map(read('sdk/web/README.md').split(/^(?=\*\*)/m).slice(1).map((part) => /^\*\*(.+?)\*\*([\s\S]*)$/.exec(part)).map(([, lead, rest]) => [lead, rest]));
same('what the README of the web SDK says', [...WEB.flatMap(([, , leads]) => leads), 'A starter', 'Tests'], [...told.keys()]);
/** A table whose last column says which test shows it, as a list without that column: a wide table is cut off on a phone. */
const asList = (table) => {
	const [[, ...head], , ...rows] = table.trim().split('\n').map((line) => line.split('|').slice(1, -2).map((cell) => cell.trim()));
	return `${rows.map(([what, ...cells]) => `- **${what}.** ${cells.map((cell, i) => `${head[i]}: ${cell}.`).join(' ')}`).join('\n')}\n`;
};
/** Its text for a page: what stands in the way of a sentence goes, and what refers to a decision, a test or a file. */
const fromReadme = (lead) => `**${lead}**${told.get(lead)}`.replace(/^\|.*\| Shown by \|\n(?:\|.*\n)+/m, asList).replace(/ \(\[[^\]]*\]\(\.\.[^)]*\)\)/g, '').replace(/ \(`[^`)]*`, ADRs? \d+\)| \(ADRs? \d+\)/g, '').split(/(^```[\s\S]*?^```$)/m).map((part) => (part.startsWith('```') ? part : part.replace(/(?<=\S)[ ]*\n(?=\S)(?!- )/g, ' '))).join('').trim();
const DRAWS = /^function shows\([\s\S]*?^}$/m.exec(read('examples/library/web/app.ts'))?.[0] ?? fail('examples/library/web/app.ts has no function "shows" to show');
page('sdk-web', 'The SDK for the web', 'Everything a web app can use to show the screens of an application.', `
A web app that shows what components send uses the package \`@nimbusxr/appd-web\`, in \`sdk/web\`. It asks for the screens, sends what is pressed and says what came of it. It draws nothing and has no words of its own, so it goes with any UI library. This page is about the web app; what a component says of a screen is in the SDK it is written with: [Rust](/references/sdk-rust/#screens), [Go](/references/sdk-go/#screens) or [Kotlin](/references/sdk-kotlin/#screens).

This draws a screen, in the web app of \`examples/library\` in the repository. Components say what is on it in blocks, and \`draw\` of \`@nimbusxr/appd-web/blocks\` makes elements of them:

${code('ts', 'app.ts', DRAWS)}

${WEB.map(([title, lead, leads, names]) => `## ${title}\n\n${[lead, ...leads.map(fromReadme), ...names.split(' ').filter((name) => inWeb.has(name)).map((name) => {
	const { called, code: is, says } = inWeb.get(name);
	if (!says) fail(`the web SDK says nothing about ${name}`);
	return `### \`${called}\`\n\n\`\`\`ts wrap frame="none"\n${is}\n\`\`\`\n\n${remark('ts', says)}`;
})].filter(Boolean).join('\n\n')}`).join('\n\n')}
`);
console.log('gen: the command, the manifest, the composition, the building blocks and the SDKs');
