// Reads what an SDK offers out of its source: each thing that is public, how it is written, what is said
// of it in its comment, and the same of what is in it. gen.mjs makes a page of each SDK out of that.
//
// An item is { name, code, says, parts: [{ name, code, says }] }: `Request::target` in Rust, `Request.Target` in Go and
// `Request.target` in Kotlin are parts, or items of their own where they are functions.

/** The comment as text: what refers to another item is shown as code, what refers to our decision records is left out, and an example is in Rust. */
const words = (lines) => lines.join('\n').replace(/ \(ADRs? \d+(?:(?:,| and) \d+)*\)/g, '').replace(/\[`([^`]+)`\]/g, '`$1`').replace(/^```ignore$/gm, '```rust').trim();

/** What stands before the body of a function, on one line. */
const head = (line) => line.trim().replace(/\s*\{.*$/, '').replace(/;$/, '');

/** Rust: `///` above what is `pub`, and the functions of an `impl` and of a `mod` under its name; those of a trait are in it. */
export function rust(source) {
	const lines = source.split('\n'), items = [];
	const inside = (at, indent) => { let to = at; while (lines[to] !== `${indent}}`) to++; return to; };
	const block = (from, to, indent, within) => {
		let says = [], hidden = false, exported = false;
		for (let i = from; i < to; i++) {
			const line = lines[i].slice(indent.length);
			if (!lines[i].startsWith(indent) || /^\s/.test(line)) continue;
			const comment = /^\/\/\/ ?(.*)$/.exec(line);
			if (comment) { says.push(comment[1]); continue; }
			if (line === '#[doc(hidden)]') { hidden = true; continue; }
			if (line === '#[macro_export]') exported = true;
			if (line.startsWith('#[')) continue;
			const [, kind, name] = /^(?:pub )?(fn|struct|enum|type|trait|mod|impl|macro_rules!) ?([\w:]+)/.exec(line.replace(/^impl<[^>]*> /, 'impl ')) ?? [];
			const open = line.endsWith('{'), end = open ? inside(i, indent) : i;
			if (kind === 'impl') block(i + 1, end, `${indent}    `, `${within}${name}::`);
			else if (kind === 'macro_rules!') { if (exported) items.push({ name: `${name}!`, code: name === 'component' ? `${name}!(handler);` : `${name}! { … }`, says: words(says), parts: [] }); }
			else if (line.startsWith('pub ') && kind && !hidden) {
				const item = { name: within + name, code: head(line).replace(/^pub /, ''), says: words(says), parts: [] };
				items.push(item);
				if (kind === 'struct') item.parts = fields(lines.slice(i + 1, end), /^\s*\/\/\/ ?(.*)$/, /^\s*pub (\w+): (.*),$/);
				if (kind === 'trait') item.parts = calls(lines.slice(i + 1, end));
				if (kind === 'mod') block(i + 1, end, `${indent}    `, `${within}${name}::`);
			}
			says = [];
			hidden = exported = false;
			if (open) i = end;
		}
	};
	block(0, lines.length, '', '');
	return items.filter((item) => !/^(abi|screens|blocks)$/.test(item.name));
}

/** Go: `//` above what begins with a capital. */
export function go(source) {
	const lines = source.split('\n'), items = [];
	let says = [];
	for (let i = 0; i < lines.length; i++) {
		const comment = /^\/\/ ?(.*)$/.exec(lines[i]);
		if (comment) { says.push(comment[1]); continue; }
		const method = /^func \(\w+ \*?(\w+)\) ([A-Z]\w*)/.exec(lines[i]), other = /^(func|type|var) ([A-Z]\w*)/.exec(lines[i]);
		if (method && method[2] !== 'Error') items.push({ name: `${method[1]}.${method[2]}`, code: head(lines[i]), says: words(says), parts: [] });
		else if (other) {
			const item = { name: other[2], code: other[1] === 'var' ? lines[i].replace(/ = /, ' ').replace(/\s*\{$/, '') : head(lines[i]), says: words(says), parts: [] };
			items.push(item);
			if (other[1] === 'type' && lines[i].endsWith('struct {')) {
				const end = lines.indexOf('}', i);
				item.parts = fields(lines.slice(i + 1, end).map((line) => line.replace(/\s*`json:.*`$/, '')), /^\t\/\/ ?(.*)$/, /^\t([A-Z]\w*)\s+(.*)$/);
				i = end;
			}
		}
		says = [];
	}
	return items;
}

/** Kotlin: the comment above what is not private, and what is in a class or an object. */
export function kotlin(source) {
	const lines = source.split('\n'), items = [];
	let says = [], within = null;
	for (let i = 0; i < lines.length; i++) {
		const line = lines[i];
		if (/^\s*\/\*\*/.test(line)) {
			says = [];
			for (;; i++) {
				says.push(lines[i].replace(/^\s*\/?\*+ {0,2}/, '').replace(/\s*\*+\/$/, ''));
				if (lines[i].includes('*/')) break;
			}
			continue;
		}
		// (What the compiler is told stands between a function and its comment.)
		if (/^\s*@\w+(\(.*\))?$/.test(line)) continue;
		if (line === '}') within = null;
		const [, indent, form, name] = /^( {0,4})((?:(?:inline|operator) )?(?:fun(?: <T>)?|class|object|val)) ((?:[\w?]+\.)?\w+)/.exec(line) ?? [];
		if (name !== undefined) {
			const own = name.replace(/^.*\./, ''), said = words(says.map((l) => l.replace(/\[(\w+)\]/g, '`$1`')));
			const code = line.trim().replace(/ internal constructor\([^)]*\)/, '').replace(/ private constructor\([^)]*\)/, '').replace(/^((?:\w+ )*(?:fun|class)\b.*?\))?(?:(: \S.*?)? (?:=|\{|get\(\)).*)$/, (all, before, type) => (before ? before + (type ?? '') : all));
			if (indent && within) within.parts.push({ name: own, code: form.endsWith('val') ? type(line) : '', call: form.endsWith('val') ? null : code, says: said });
			else if (!indent) {
				const item = { name: own, code: form.endsWith('val') ? `${line.replace(/(?<!: \S+)(?:: \S.*?)? get\(\).*$/, '')}: ${type(line)}` : code.replace(/ \{$/, ''), says: said, parts: [] };
				items.push(item);
				if (/^(class|object)$/.test(form) && line.endsWith('{')) within = item;
			}
		}
		if (line.trim()) says = [];
	}
	return items;
}
/** TypeScript: what `entry` exports, its own or another file's, by name. A class has its public members in it, each with how it is called; an
 *  interface or a type is code as it stands, one line for each thing in it. What is `@internal` is left out. `files`: the sources, by name. `only`: these names and no others. */
export function typescript(files, entry, only) {
	const items = new Map(Object.entries(files).flatMap(([, source]) => declared(source)).map((item) => [item.name, item]));
	const names = only ?? [...files[entry].matchAll(/^export (?:type )?\{ ([^}]+) \}/gm)].flatMap((m) => m[1].split(', ')).concat(declared(files[entry]).map((item) => item.name));
	const offered = ({ says }) => !says.includes('@internal');
	return [...new Set(names)].map((name) => items.get(name)).filter(offered).map((item) => ({ ...item, parts: item.parts.filter(offered) }));
}
function declared(source) {
	const lines = source.split('\n'), items = [];
	let says = [];
	for (let i = 0; i < lines.length; i++) {
		if (lines[i].startsWith('/**')) { [says, i] = note(lines, i); continue; }
		const [, kind, name] = /^export (class|interface|type|const) (\w+)/.exec(lines[i]) ?? [];
		if (kind) {
			// (It goes on until something else begins at the margin. A class has empty lines in it.)
			let end = i;
			while (end + 1 < lines.length && /^(?:[\s}]|$)/.test(lines[end + 1])) end++;
			while (!lines[end].trim()) end--;
			items.push({ name, says: words(says), ...(kind === 'class' ? { code: '', parts: members(lines.slice(i + 1, end), name) } : { code: laid(lines.slice(i, end + 1)), parts: [] }) });
			i = end;
		}
		says = [];
	}
	return items;
}
/** A comment from this line on, and the line it ends in. */
function note(lines, at) {
	const says = [];
	for (let i = at; ; i++) {
		says.push(lines[i].replace(/^\s*(?:\/\*\*|\*(?!\/)) ?/, '').replace(/\s*\*\/\s*$/, ''));
		if (lines[i].includes('*/')) return [says, i];
	}
}
/** Where in a line this ends that began at `at`: at the first of `ends` that is in no bracket. */
function until(line, at, ends) {
	let deep = 0;
	for (let i = at; i < line.length; i++) {
		if (!deep && ends.some((end) => line.startsWith(end, i))) return i;
		if ('([{<'.includes(line[i])) deep++; else if (')]}'.includes(line[i]) || (line[i] === '>' && line[i - 1] !== '=')) deep--;
	}
	return line.length;
}
function members(lines, of) {
	const parts = [];
	let says = [];
	for (let i = 0; i < lines.length; i++) {
		if (/^ {2}\/\*\*/.test(lines[i])) { [says, i] = note(lines, i); continue; }
		const [, how = '', name, rest] = /^ {2}(?:readonly |async )*(get )?(\w+)(.*)$/.exec(lines[i]) ?? [];
		if (name && name !== 'private') {
			const given = rest.replace(/^ = (?=\()/, ''), open = given.startsWith('(') ? until(given, 1, [')']) + 1 : 0;
			// (What a request can be told besides is the SDK's own.)
			const takes = how ? '' : given.slice(0, open).replace(/, \{[^{}]*\}: \w+ = \{\}\)$/, ')'), gives = given.slice(open);
			const type = / as (\w+);$/.exec(gives) ? `: ${/ as (\w+);$/.exec(gives)[1]}` : gives.slice(0, until(gives, 2, [' {', ' = ', ';', ...(given === rest ? [] : [' =>'])])).replace(/^: \((\(.*)\)$/, ': $1');
			parts.push({ name, code: name === 'constructor' ? `new ${of}${takes}` : name + takes + type, says: words(says) });
		}
		says = [];
	}
	return parts;
}
/** A type as it is written, without what is the same for whoever reads it: each thing in it on a line, and its comment on one above. */
function laid(lines) {
	const out = [];
	for (let i = 0; i < lines.length; i++) {
		const line = lines[i].replace(/^export /, '').replace(/ \w+\?: undefined;?(?= )/g, '').replace(/;? \}/g, ' }'), indent = /^\s*/.exec(line)[0];
		if (indent && line.trim().startsWith('/**')) {
			const [says, end] = note(lines, i);
			out.push(`${indent}/** ${words([says.join(' ')]).replace(/\s+/g, ' ')} */`);
			i = end;
		} else if (indent && !/^(\||\/\/)/.test(line.trim())) {
			for (let at = 0; at < line.length;) { const end = until(line, at, [';']); out.push(`${indent}${line.slice(at, end).trim()};`); at = end + 1; }
		} else if (/^interface \w+.* \{ .* \}$/.test(line)) {
			const at = line.indexOf('{') + 2;
			out.push(line.slice(0, at - 1), laid([`  ${line.slice(at, -2)}`]), '}');
		} else out.push(line);
	}
	return out.join('\n');
}
/** The type of a property that does not write it down follows from how it is read. */
const type = (line) => /: ([\w?<>]+)(?: get| =)/.exec(line)?.[1]
	?? [[/\.ifEmpty \{ null \}$/, 'String?'], [/\.text$/, 'String'], [/\.int$/, 'Long'], [/\.yes$/, 'Boolean'], [/map \{ it\.text \}$/, 'List<String>'], [/\.list$/, 'List<JsonElement>'], [/ = raw(\["[^"]*"\])+$/, 'JsonElement'], [/ = of\.data(\[".*"\])$/, 'JsonElement'], [/ = of\.id$/, 'String'], [/get\(\) = (\w+)\(arg\(0\)\)$/, '$1'], [/ = (\w+)\(raw\[".*"\]\)$/, '$1'], [/\.any \{.*\}$/, 'Boolean'], [/ = when \(kind\) .* entrypoint \}$/, 'String'], [/\?\.let \{ (\w+)\(.*\) \}$/, '$1?'], [/\.doubleOrNull\?\.let .* lat to it \} \}$/, 'Pair<Double, Double>?']]
		.map(([how, what]) => how.test(line) && what.replace('$1', how.exec(line)[1])).find(Boolean) ?? '';

/** What is in a trait: each function as it is written, and the comment above it. */
function calls(lines) {
	const parts = [];
	let says = [];
	for (const line of lines) {
		const said = /^\s*\/\/\/ ?(.*)$/.exec(line), name = /^\s*fn (\w+)/.exec(line)?.[1];
		if (said) says.push(said[1]);
		else if (name) { parts.push({ name, code: '', call: head(line), says: words(says) }); says = []; }
	}
	return parts;
}

/** What is in a struct: one line for each, a comment above for it and for those that follow without one. */
function fields(lines, comment, field) {
	const parts = [];
	let says = [];
	for (let i = 0; i < lines.length; i++) {
		const said = comment.exec(lines[i]), one = field.exec(lines[i]);
		if (said) { says.push(said[1]); continue; }
		if (!one) continue;
		let [, name, code] = one;
		if (code === 'struct {') {
			const end = lines.findIndex((line, at) => at > i && /^\t\}/.test(line));
			code = `struct { ${lines.slice(i + 1, end).map((line) => line.trim().replace(/\s+/g, ' ')).join('; ')} }`;
			i = end;
		}
		parts.push({ name, code, says: words(says) });
		says = [];
	}
	return parts;
}
