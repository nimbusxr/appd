// The `cloud` surface: the two regions the application can be at home in, and the third
// place that only keeps a copy. Which region runs the application at this moment of the film,
// which has lost its power, and who still has the saves.
//
// What it draws is the run's own: what `docker compose ps` printed when the scenario ran it (which
// machines there are, and which of them run), which region answered when the scenario asked for it
// (`helper.mjs until … headers.x-appd-region=`), and what the scenario had happen to the cloud
// (`lose <region>`, `back <region>`). Between a loss and the next answer it draws the region as
// lost and says nothing about the others that the run has not said yet.
//
// Written here and nowhere else: what the film calls each place (PLACES).
(() => {
  const PLACES = {
    east: { name: 'East', what: 'a region' },
    west: { name: 'West', what: 'a region' },
    hub: { name: 'A third place', what: '' },
  };
  const ORDER = Object.keys(PLACES);
  // Which machines a cloud has: "appd-east-a running", "follower-hub exited", one on each line.
  function machines(body) {
    const processes = [], followers = {};
    for (const [, what, place, more, state] of (body || '').matchAll(/^(appd|follower)-(east|west|hub)-?(\S*) (\w+)$/gm)) {
      if (what === 'appd') processes.push({ place, name: `${place}-${more}`, gone: state !== 'running' });
      else followers[place] = state === 'running';
    }
    return processes.length ? { processes, followers } : null;
  }
  const home = (body) => (/"x-appd-region": "(\w+)"/.exec(body || '') || [])[1];
  // What a command said or did about the cloud, if it did.
  const about = (x) => {
    const title = (x.kind === 'command' && x.sent && x.sent.title) || '', body = x.seen && x.seen.body;
    if (/ compose .*\bps\b/.test(title)) return { machines: machines(body) };
    if (/ until .* headers\.x-appd-region=/.test(title)) return { home: home(body) };
    const [, what, region] = /\b(lose|back) (\w+)/.exec(title) || [];
    return PLACES[region] ? { [what]: region } : {};
  };

  // Everything the run says about it, in the steps that are over: a region is lost once the
  // step that killed it is done, not while the film is still coming to it.
  function told(take, done) {
    let seen = null, at = null, toldAt = -1, lostAt = -1;
    const lost = new Set();
    take.steps.forEach((step, i) => {
      if (i >= done) return;
      for (const x of step.exchanges || []) {
        const it = about(x);
        if (it.lose) { lost.add(it.lose); lostAt = i; }
        if (it.back) lost.delete(it.back);
        if (it.machines) seen = it.machines;
        if (it.home) { at = it.home; toldAt = i; }
      }
    });
    // Where it was at home before a region was lost is not known of the moment after it.
    return { seen, at, lost, stale: lostAt > toldAt };
  }

  axxStage.scene('cloud', {
    prepare(data) {
      const take = data && data.take;
      if (!take || !take.steps) return;
      const all = take.steps.flatMap((s) => s.exchanges || []).map(about);
      // A film that loses a region and never asks where the application is would show a guess.
      if (all.some((it) => it.lose) && !(all.some((it) => it.home) && all.some((it) => it.machines))) {
        axxStage.problems.push('the cloud surface does not know where the application is at home: the scenario must ask for it (`helper.mjs until <path> headers.x-appd-region=<region>`) and for the machines (`docker compose ps`)');
      }
    },
    mount(el) {
      const place = (id) =>
        `<div class="cloud-place" data-place="${id}"><div class="cloud-head"><b class="cloud-name">${axxStage.escape(PLACES[id].name)}</b>` +
        `<span class="cloud-what">${axxStage.escape(PLACES[id].what)}</span></div>` +
        '<div class="cloud-state"></div><div class="cloud-row cloud-runs"><span class="cloud-label">runs</span><span class="cloud-list"></span></div>' +
        '<div class="cloud-row cloud-keeps"><span class="cloud-label">keeps</span><span class="cloud-list"></span></div></div>';
      el.innerHTML =
        '<div class="pane cloud-pane">' +
        '<div class="pane-bar"><i></i><i></i><i></i><span class="pane-tab">the cloud</span><span class="pane-path">hartwell</span><b class="pane-note"></b></div>' +
        '<div class="cloud-body"><div class="cloud-top"><span class="cloud-kind">The cloud</span><b>appd, on workerd</b>' +
        '<span class="cloud-what">Hartwell is at home in one region, and every save is kept in more than one place</span></div>' +
        `<div class="cloud-places">${ORDER.map(place).join('')}</div></div></div>`;
    },
    render(el, state) {
      const { seen, at, lost, stale } = told(state.take, state.done);
      const home = !stale || !lost.has(at) ? at : null;
      for (const id of ORDER) {
        const box = el.querySelector(`.cloud-place[data-place="${id}"]`), gone = lost.has(id);
        const runs = ((seen && seen.processes) || []).filter((p) => p.place === id);
        const follows = seen ? seen.followers[id] : undefined;
        box.classList.toggle('lost', gone);
        box.classList.toggle('home', !gone && home === id);
        box.querySelector('.cloud-state').textContent =
          gone ? 'no power: every machine here is gone'
          : home === id ? (lost.size ? 'Hartwell is at home here now' : 'Hartwell is at home here')
          : id === 'hub' ? 'only keeps a copy'
          : lost.size && stale ? 'taking over' : 'standing by';
        box.querySelector('.cloud-runs .cloud-list').innerHTML =
          runs.length ? runs.map((p) => `<span class="cloud-chip${gone || p.gone ? ' off' : ''}">${axxStage.escape(p.name)}</span>`).join('')
          : '<span class="cloud-none">nothing</span>';
        box.querySelector('.cloud-keeps .cloud-list').innerHTML =
          gone || follows === false ? '<span class="cloud-chip off">its copy of the saves</span>'
          : follows ? '<span class="cloud-chip kept">a copy of the saves</span>' : '<span class="cloud-none">not asked yet</span>';
      }
      const note = el.querySelector('.pane-note');
      note.textContent = lost.size ? `${[...lost].map((id) => PLACES[id].name.toLowerCase()).join(', ')} has no power` : home ? `at home in the ${home}` : '';
      note.classList.toggle('failed', lost.size > 0);
    },
  });
})();
