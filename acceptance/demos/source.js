// The `source` surface: the few lines of a file the film is talking about, and nothing else.
//
// A step that checks that a file contains a text ("the hartwell.yaml file in the compositions
// folder contains ...") shows where: the paragraph of the file the text is in, with its line
// lit and the text marked. A paragraph too long for the window is shown from its first line
// that is not a comment. So a line about one entry of a file shows that entry, and not the
// file from its top.
//
// What it draws is the run's own: the file as the step read it, which the take keeps.
(() => {
  // Rows of text the window has room for, and letters across a row (source.css gives the lines that width). A
  // stylesheet may say others, with letters of another size: --source-rows and --source-across on #stage.
  const said = (name) => Number(getComputedStyle(document.querySelector('#stage')).getPropertyValue(name));
  let ROWS = 16, ACROSS = 100;
  const holdsFiles = (kind) => /folder|bucket|container/.test(kind || '');

  // What a step read and what it looked for there; null for a step that read no file.
  function read(step) {
    const wanted = /\bcontains (?:"((?:[^"\\]|\\.)*)"|'((?:[^'\\]|\\.)*)')\s*$/.exec((step && step.text) || '');
    if (!wanted) return null;
    for (const x of axxStage.acts(step)) {
      if (!holdsFiles(x.kind) || !x.seen || typeof x.seen.body !== 'string') continue;
      return { file: x.seen.title || '', folder: x.peer || '', body: x.seen.body, media: x.seen.mediaType, wanted: wanted[1] !== undefined ? wanted[1] : wanted[2] };
    }
    return null;
  }

  // The file a moment of the film is about: the one its step read; and between two, the
  // nearer, so that a window the camera comes to a moment early already has its own lines.
  function about(state) {
    const steps = state.take.steps;
    let at = steps.indexOf(state.step);
    if (at < 0) at = steps.findIndex((s) => state.step && s.line === state.step.line && s.text === state.step.text);
    if (at < 0) at = Math.min(state.done, steps.length) - 1;
    for (let far = 0; far < steps.length; far++) {
      const before = at - far >= 0 && read(steps[at - far]);
      if (before) return before;
      const after = far > 0 && at + far < steps.length && read(steps[at + far]);
      if (after) return after;
    }
    return null;
  }

  const indent = (line) => /^ */.exec(line)[0].length;
  // How many rows a line takes: a long one goes on under itself, as far in as it began.
  const rowsOf = (line) => Math.max(1, Math.ceil((line.length - indent(line)) / Math.max(20, (ACROSS - indent(line)) * 0.92)));

  // The lines to show for the one found: its paragraph, as far as there is room.
  function lines(all, found) {
    const blank = (i) => all[i].trim() === '';
    const comment = (i) => /^\s*(#|\/\/)/.test(all[i]);
    const rows = (a, b) => { let n = 0; for (let i = a; i <= b; i++) n += rowsOf(all[i]); return n; };
    let first = found, end = found;
    while (first > 0 && !blank(first - 1)) first--;
    while (end < all.length - 1 && !blank(end + 1)) end++;
    if (rows(first, end) > ROWS) while (first < found && comment(first)) first++;
    if (rows(first, found) > ROWS) first = Math.max(first, found - 3);
    if (rows(first, found) > ROWS) first = found;
    let last = first, used = rowsOf(all[first]);
    while (last < end && (last < found || used + rowsOf(all[last + 1]) <= ROWS)) { last++; used += rowsOf(all[last]); }
    return [first, last];
  }

  // Marks the letters from..to of a line, whatever colors they are in.
  function mark(line, from, to) {
    const walk = document.createTreeWalker(line, NodeFilter.SHOW_TEXT);
    const parts = [];
    for (let node = walk.nextNode(), at = 0; node; at += node.data.length, node = walk.nextNode()) {
      const a = Math.max(from, at) - at, b = Math.min(to, at + node.data.length) - at;
      if (a < b) parts.push([node, a, b]);
    }
    for (const [node, a, b] of parts) {
      const hit = node.splitText(a); hit.splitText(b - a);
      const m = document.createElement('mark'); m.className = 'src-hit';
      hit.replaceWith(m); m.append(hit);
    }
  }

  axxStage.scene('source', {
    prepare(data) {
      // A file's line the take did not keep cannot be shown, and a window with the wrong
      // lines in it is worse than no film.
      for (const step of (data && data.take && data.take.steps) || []) {
        const r = read(step);
        if (r && !r.body.includes(r.wanted)) axxStage.problems.push(`the source surface cannot show ${JSON.stringify(r.wanted)} in ${r.file}: the take kept only the start of the file, and it is not in that`);
      }
    },
    mount(el) {
      el.innerHTML =
        '<div class="pane src-pane">' +
        '<div class="pane-bar"><i></i><i></i><i></i><span class="pane-tab"></span><span class="pane-path"></span><b class="pane-note"></b></div>' +
        '<div class="src-lines"></div></div>';
    },
    render(el, state) {
      const list = el.querySelector('.src-lines'), shown = about(state);
      const key = shown ? `${shown.folder}/${shown.file}\n${shown.wanted}\n${shown.body.length}` : '';
      // Drawn again only when it is about something else.
      if (list.dataset.key === key) return;
      list.dataset.key = key;
      if (!shown) { list.textContent = ''; return; }
      const all = shown.body.split('\n');
      const found = all.findIndex((l) => l.includes(shown.wanted));
      if (found < 0) { list.textContent = ''; return; }
      ROWS = said('--source-rows') || 16; ACROSS = said('--source-across') || 100;
      const [first, last] = lines(all, found);
      const coloured = axxStage.colourLines(shown.body, axxStage.languageOf(shown.file, shown.media, shown.body));
      list.innerHTML = all.slice(first, last + 1).map((line, i) =>
        `<div class="src-line${first + i === found ? ' src-lit' : ''}"><span class="src-no">${first + i + 1}</span>` +
        `<span class="src-code" style="--in:${indent(line)}">${coloured[first + i] || axxStage.escape(line) || ' '}</span></div>`).join('');
      const at = all[found].indexOf(shown.wanted);
      mark(list.querySelector('.src-lit .src-code'), at, at + shown.wanted.length);
      el.querySelector('.pane-tab').textContent = shown.file;
      el.querySelector('.pane-path').textContent = shown.folder;
      el.querySelector('.pane-note').textContent = `lines ${first + 1} to ${last + 1}`;
    },
  });
})();
