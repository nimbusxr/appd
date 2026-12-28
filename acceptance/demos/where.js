// The `where` surface: what runs where. The cloud, and the store's two devices under it, each
// with the components it runs itself; which of them has a line to the cloud at this moment of
// the film, and what the two have swapped between themselves.
//
// What it draws is the run's own: what each device's node answered when the scenario asked
// it (its `components`), the scenario's own requests that cut a node's line and gave it back
// (POST .../link with `up`), and the node's answer when it was told to meet the other
// (POST .../mesh: how many records each merged).
//
// Written here and nowhere else: what the film calls each node (NAMES).
(() => {
  const NAMES = {
    'hartwell-pos': { kind: 'iPad', name: 'The POS' },
    'hartwell-handheld': { kind: 'iPhone', name: "Maya's handheld" },
  };
  const ORDER = Object.keys(NAMES);
  const NODE = /^(GET|POST) \S*\/_edge\/nodes\/([\w-]+)(?:\/(\w+))?(?:\?|$)/;

  // What a node said it runs, from an answer the take kept the start of: "scope/name artifact".
  function running(body) {
    const from = body.indexOf('"components"');
    if (from < 0) return null;
    const upTo = body.indexOf(']', from);
    const found = [...body.slice(from, upTo < 0 ? undefined : upTo).matchAll(/"([\w-]+)\/([\w-]+) [\w.@-]+"/g)].map((m) => ({ scope: m[1], name: m[2] }));
    return found.length ? found : null;
  }

  // Everything the run says about the nodes, up to a step: what each runs, whether its line
  // is up, since which step, whether it was ever down, and the last meeting.
  function told(take, at) {
    const nodes = {};
    const node = (name) => (nodes[name] = nodes[name] || { runs: null, up: true, since: -1, wasDown: false });
    let met = null;
    take.steps.forEach((step, i) => {
      for (const x of step.exchanges || []) {
        const m = x.sent && NODE.exec(x.sent.title || '');
        if (!m || !NAMES[m[2]]) continue;
        const n = node(m[2]), body = (x.seen && x.seen.body) || '';
        // What a node runs does not change in the film, so the picture has it from the start.
        n.runs = n.runs || running(body);
        if (i > at) continue;
        if (m[3] === 'link') {
          let up = null;
          try { up = JSON.parse(x.sent.body || '{}').up; } catch { /* not a change of the line */ }
          if (typeof up === 'boolean') { n.up = up; n.since = i; if (!up) n.wasDown = true; }
        }
        if (m[3] === 'mesh') {
          try { const peer = (JSON.parse(body).peers || [])[0]; if (peer && !peer.problem) met = { at: i, merged: peer.merged, theirs: peer.theyMerged }; } catch { /* cut off */ }
        }
      }
    });
    return { nodes, met };
  }

  const stepAt = (state) => {
    const steps = state.take.steps;
    let at = steps.indexOf(state.step);
    if (at < 0) at = steps.findIndex((s) => state.step && s.line === state.step.line && s.text === state.step.text);
    return at < 0 ? Math.min(state.done, steps.length) - 1 : at;
  };

  axxStage.scene('where', {
    prepare(data) {
      const take = data && data.take;
      if (!take || !take.steps) return;
      const { nodes } = told(take, take.steps.length);
      // A film that shows this and never asked a node what it runs would show empty boxes.
      const asked = take.steps.some((s) => (s.exchanges || []).some((x) => x.sent && NODE.test(x.sent.title || '')));
      for (const name of ORDER) if (asked && !(nodes[name] && nodes[name].runs)) axxStage.problems.push(`the where surface does not know what ${name} runs: the scenario must ask the node (GET or POST /_edge/nodes/${name}...), and its components must be in the part of the answer the take keeps`);
    },
    mount(el) {
      const device = (name) =>
        `<div class="where-place where-device" data-node="${name}"><div class="where-head"><span class="where-kind">${axxStage.escape(NAMES[name].kind)}</span>` +
        `<b class="where-name">${axxStage.escape(NAMES[name].name)}</b><span class="where-state"></span></div>` +
        '<div class="where-chips"></div></div>';
      const link = (name) => `<div class="where-link" data-node="${name}"><i></i><span></span></div>`;
      el.innerHTML =
        '<div class="pane where-pane">' +
        '<div class="pane-bar"><i></i><i></i><i></i><span class="pane-tab">what runs where</span><span class="pane-path">hartwell</span><b class="pane-note"></b></div>' +
        '<div class="where-body">' +
        '<div class="where-place where-cloud"><div class="where-head"><span class="where-kind">The cloud</span><b class="where-name">appd, on workerd</b>' +
        '<span class="where-label">two regions · every component runs here</span></div></div>' +
        `<div class="where-links">${link(ORDER[0])}<span></span>${link(ORDER[1])}</div>` +
        '<div class="where-store"><span class="where-kind where-fence">Hartwell Mission Street · each of the store\'s devices runs these components itself</span>' +
        `<div class="where-devices">${device(ORDER[0])}<div class="where-mesh"><i></i><span></span></div>${device(ORDER[1])}</div></div>` +
        '</div></div>';
    },
    render(el, state) {
      const at = stepAt(state), { nodes, met } = told(state.take, at);
      let down = 0;
      for (const name of ORDER) {
        const n = nodes[name] || { runs: null, up: true, since: -1, wasDown: false };
        const box = el.querySelector(`.where-device[data-node="${name}"]`), link = el.querySelector(`.where-link[data-node="${name}"]`);
        // Chips are drawn once: what a node runs is the same all through the film.
        const chips = box.querySelector('.where-chips'), runs = n.runs || [];
        if (chips.dataset.n !== String(runs.length)) {
          chips.dataset.n = String(runs.length);
          chips.innerHTML = runs.map((c) => `<span class="where-chip" data-scope="${axxStage.escape(c.scope)}">${axxStage.escape(c.name)}</span>`).join('');
        }
        if (!n.up) down++;
        // Back after having been cut off: for a while it is sending what it did meanwhile.
        const back = n.up && n.wasDown && at - n.since <= 3;
        box.classList.toggle('alone', !n.up);
        link.dataset.line = !n.up ? 'down' : back ? 'sending' : 'up';
        link.querySelector('span').textContent = !n.up ? 'no line' : back ? 'sending what it did' : 'connected';
        box.querySelector('.where-state').textContent = !n.up ? 'cut off, and still working' : back ? 'back, sending what it did' : 'connected';
        // What it sends goes up the line with the film's own time.
        link.style.setProperty('--go', ((state.t * 9) % 6).toFixed(2));
      }
      const mesh = el.querySelector('.where-mesh'), swapped = !!met && down > 0;
      mesh.classList.toggle('on', swapped);
      mesh.classList.toggle('quiet', !swapped && down === 0);
      mesh.querySelector('span').textContent = swapped ? (met.merged === met.theirs ? `swapped records: ${met.merged} each way` : `swapped records: ${met.merged} and ${met.theirs}`) : down > 0 ? 'still reach each other' : '';
      const note = el.querySelector('.pane-note');
      note.textContent = down ? 'the store is cut off' : 'the store is connected';
      note.classList.toggle('failed', down > 0);
    },
  });
})();
