// The `floor` surface: the store's floor from above, where the shopper's phone is on it and,
// once someone is on the way to help her, where their handheld is.
//
// What it draws is the run's own: the plan is what the store's component answered when the
// scenario asked for it (GET .../store-001/floor: the floor, the door, the fixtures, the
// beacons, and where the store is on the earth), and the shopper is where the scenario's
// travel steps have carried the phone by this moment of the film.
//
// One thing is written here and in the feature file both: the points each travel step goes
// through (WALKS, for each app in the order of its travel steps), because a scene is not given
// a step's table. Change one, change the other.
const WALKS = {
  // Ada's phone: in from the street, through the door; then up the middle to the boots.
  phone: [
    [[37.7650457, -122.4196000], [37.7651226, -122.4196000]],
    [[37.7651226, -122.4196000], [37.7651498, -122.4196000], [37.7651498, -122.4195659]],
  ],
  // Maya's handheld: from the back of the store, along the back wall and down the middle to Ada.
  handheld: [
    [[37.7652719, -122.4194750], [37.7652719, -122.4196114], [37.7651498, -122.4196114], [37.7651498, -122.4195773]],
  ],
};
const WHO = { phone: 'Ada', handheld: 'Maya' };
const TRAVEL = new Set(['mobile-core.travel-through', 'mobile-core.travel-route']);
const STREET = 5; // metres of pavement drawn in front of the door

// The store's plan, from the run: the last answers to a request for the floor and to one for
// its beacons. (Two requests, because a take keeps the start of a long answer only.) A floor
// asked for a product (?sku=) says where on its shelf that is: the spot the shopper's screen
// pins, by the store's own rule, which is not repeated here.
function planOf(take) {
  let plan = null, beacons = [], pins = {};
  for (const step of take.steps) {
    for (const x of step.exchanges || []) {
      if (!x.sent || !x.seen || !/^GET \S*\/(floor|beacons)(\?|$)/.test(x.sent.title || '')) continue;
      try {
        const body = JSON.parse(x.seen.body);
        if (body && body.floor && body.fixtures) plan = body;
        if (body && body.pin && body.pin.aisle) pins[body.pin.aisle] = body.pin;
        if (body && Array.isArray(body.beacons)) beacons = body.beacons;
      } catch { /* cut off, or not a plan */ }
    }
  }
  return plan && { ...plan, beacons, pins };
}

// A place on the earth as a spot on the floor: the store's own rule (store-guide), and unlike
// it this keeps going past the walls, to draw someone on the pavement.
function spot(plan, [lat, lng]) {
  const o = plan.origin || {}, rad = Math.PI / 180;
  const east = (lng - o.lng) * 111320 * Math.cos(o.lat * rad), north = (lat - o.lat) * 110540;
  const b = (plan.bearing || 0) * rad;
  return { x: plan.door.x + east * Math.cos(b) - north * Math.sin(b), z: plan.door.z - (east * Math.sin(b) + north * Math.cos(b)) };
}
const inside = (plan, p) => p.x >= -1 && p.x <= plan.floor.w + 1 && p.z >= -1 && p.z <= plan.floor.d + 1;

// Whether the store has anything for a shopper's screen by this step: where the film installs
// the store's guide while it plays, not before that request has gone.
function guided(take, at) {
  let asked = -1;
  take.steps.forEach((step, i) => {
    for (const x of step.exchanges || []) {
      if (x.sent && /POST \S*\/scopes\/store-001\/components$/.test(x.sent.title || '') && /store-guide/.test(x.sent.body || '')) asked = i;
    }
  });
  return asked < 0 || at >= asked;
}

// What she is looking for, and while: from the step where her phone opens a product's page,
// the aisle the store named for that product when the run asked its floor (?sku=), until the
// register has taken her payment for it.
function sought(take) {
  const steps = take.steps, aisles = {};
  for (const step of steps) {
    for (const x of step.exchanges || []) {
      const asked = x.sent && x.seen && /^GET \S*\/floor\?sku=([\w-]+)/.exec(x.sent.title || '');
      if (!asked) continue;
      try { const pin = JSON.parse(x.seen.body).pin; if (pin && pin.aisle) aisles[asked[1]] = pin.aisle; } catch { /* cut off */ }
    }
  }
  let from = -1, sku = null;
  steps.forEach((s, i) => {
    const opened = from < 0 && /app is opened with the "[^"]*\/shop\/product\/([\w-]+)/.exec(s.text);
    if (opened && aisles[opened[1]]) { from = i; sku = opened[1]; }
  });
  if (from < 0) return null;
  let to = steps.findIndex((s, i) => i > from && /"Take payment" button is tapped/.test(s.text));
  if (to < 0) to = steps.length;
  return { from, to, id: aisles[sku], sku };
}

// Where along a walk someone is, having gone a part of it (0 to 1), and what they have walked.
function along(points, part) {
  const legs = points.slice(1).map((p, i) => Math.hypot(p.x - points[i].x, p.z - points[i].z));
  let left = legs.reduce((a, b) => a + b, 0) * Math.max(0, Math.min(1, part));
  const walked = [points[0]];
  for (let i = 0; i < legs.length; i++) {
    if (left >= legs[i]) { walked.push(points[i + 1]); left -= legs[i]; continue; }
    const k = legs[i] ? left / legs[i] : 0;
    walked.push({ x: points[i].x + (points[i + 1].x - points[i].x) * k, z: points[i].z + (points[i + 1].z - points[i].z) * k });
    break;
  }
  return walked;
}

// How far through a walk the film is. A step that moves nothing on a screen plays in a moment,
// whatever it took in the run, so the walk has the step's whole stretch of the film instead:
// while it plays and while the picture holds after it (a cue's [pause], a line still being
// said), arriving a little before the end.
function paced(state, at) {
  const mine = ((state.timeline && state.timeline.segments) || []).filter((g) => g.step === at && (g.kind === 'step' || g.kind === 'hold'));
  if (!mine.length) return state.playing ? state.progress : 1;
  const start = mine[0].start, end = mine[mine.length - 1].end;
  const part = Math.max(0, Math.min(1, (state.t - start) / Math.max(0.2, (end - start) * 0.85)));
  return part * part * (3 - 2 * part); // sets off and arrives gently
}

// Which app a travel step moves: "the handheld app's phone travels ...".
const mover = (step) => (!!step && TRAVEL.has(step.definition) && (/^(?:\w+ )?the (\w+) app's/.exec(step.text || '') || [])[1]) || null;

// Where someone (an app's phone) is at this moment, and the way they came; null for someone
// who has not set off yet and is not the shopper.
function walker(plan, state, app) {
  const steps = state.take.steps;
  let at = steps.indexOf(state.step);
  if (at < 0) at = steps.findIndex((s) => state.step && s.line === state.step.line && s.text === state.step.text);
  if (at < 0) at = Math.min(state.done, steps.length) - 1;
  let before = 0;
  for (let i = 0; i < at; i++) if (mover(steps[i]) === app) before++;
  const walks = (WALKS[app] || []).map((w) => w.map((p) => spot(plan, p)));
  if (!walks.length || (app !== 'phone' && before === 0 && mover(steps[at]) !== app)) return null;
  const trail = [];
  const add = (points) => { for (const p of points) { const last = trail[trail.length - 1]; if (!last || last.x !== p.x || last.z !== p.z) trail.push(p); } };
  for (let i = 0; i < Math.min(before, walks.length); i++) add(walks[i]);
  const now = steps[at];
  let walking = false;
  if (now && mover(now) === app && walks[before]) {
    const part = paced(state, at);
    walking = part < 1;
    add(along(walks[before], part));
  }
  if (!trail.length) trail.push(walks[0][0]);
  const goal = sought(state.take);
  return { at: trail[trail.length - 1], trail, walking, guided: guided(state.take, at), goal: goal && at >= goal.from && at < goal.to ? goal.id : null, wants: goal ? goal.sku : null };
}

const svg = (tag, attrs, text) => {
  const e = document.createElementNS('http://www.w3.org/2000/svg', tag);
  for (const [k, v] of Object.entries(attrs || {})) e.setAttribute(k, v);
  if (text !== undefined) e.textContent = text;
  return e;
};
const n = (v) => Number(v).toFixed(1);

// The floor seen from above the street, looking in: what is farther is smaller and higher in
// the picture. Drawn as shapes, not by turning a flat drawing, so that it stays sharp however
// the film's camera stands. `at(x, z, up)` is where a spot of the floor (up metres above it)
// is in the picture; `size(z)` is how large a metre is there.
const WIDE = 1000, TALL = 640, LEAN = 0.76, FAR = 0.74;
function view(plan) {
  const { w, d } = plan.floor;
  const left = -2, right = w + 2, back = -1.5, front = d + STREET + 1;
  const metre = WIDE / (right - left), deep = front - back;
  const eye = deep * FAR / (1 - FAR); // how far before the front edge the eye stands, in metres
  const fall = deep * metre * LEAN, base = TALL - 14;
  const size = (z) => eye / (eye + (front - z));
  const at = (x, z, up = 0) => {
    const k = size(z);
    return [WIDE / 2 + (x - (left + right) / 2) * metre * k, base - fall * (1 - k) / (1 - size(back)) - up * metre * k * 0.5];
  };
  return { at, size, metre, left, right, back, front };
}
const shape = (v, corners, up = 0) => corners.map(([x, z]) => v.at(x, z, up).map(n).join(',')).join(' ');
const box = (x, z, w, d) => [[x, z], [x + w, z], [x + w, z + d], [x, z + d]];

axxStage.scene('floor', {
  prepare(data) {
    // Nothing to read ahead: the plan comes with the take. A film that shows the floor and
    // never asked for its plan would show an empty window, so it is not made. A film in
    // which no phone goes anywhere has no use for the floor, and nothing is wrong with it.
    const take = data && data.take;
    const walks = !!take && !!take.steps && take.steps.some((step) => /phone (travels|moves|reaches)/.test(step.text || ''));
    if (walks && !planOf(take)) axxStage.problems.push('the floor surface has no plan to draw: the scenario must GET the store\'s /floor (and /beacons), and the answer must be short enough for the take to keep whole');
    // And a film in which she asks the way has to have asked the store where that is.
    const goal = take && take.steps && sought(take), plan = take && take.steps && planOf(take);
    if (goal && plan && !plan.pins[goal.id]) axxStage.problems.push(`the floor surface does not know where on aisle ${goal.id} to put the pin: the scenario must GET the store's /floor?sku= for what she is looking for`);
  },
  mount(el) {
    el.innerHTML =
      '<div class="pane floor-pane">' +
      '<div class="pane-bar"><i></i><i></i><i></i><span class="pane-tab">store floor</span><span class="pane-path"></span><b class="pane-note"></b></div>' +
      '<div class="floor-body"><div class="floor-tilt"></div>' +
      '<div class="floor-facts">' +
      '<div class="floor-fact"><span class="floor-label">the shopper is</span><b class="floor-where"></b></div>' +
      '<div class="floor-fact"><span class="floor-label">nearest beacon</span><b class="floor-heard"></b></div>' +
      '<div class="floor-fact"><span class="floor-label">looking for</span><b class="floor-goal"></b></div>' +
      '<div class="floor-fact" hidden><span class="floor-label">Maya, coming to help her</span><b class="floor-apart"></b></div>' +
      '<div class="floor-fact"><span class="floor-label">her screen is made of</span>' +
      '<div class="floor-made"><span class="floor-scope on" data-scope="online">ecommerce</span><span class="floor-plus">+</span><span class="floor-scope" data-scope="store">store-001</span></div></div>' +
      '<div class="floor-say"></div></div></div></div>';
  },
  render(el, state) {
    const plan = planOf(state.take);
    const tilt = el.querySelector('.floor-tilt');
    if (!plan) { tilt.textContent = ''; el.querySelector('.pane-note').textContent = 'no plan yet'; return; }
    const { w, d } = plan.floor, v = view(plan);
    // What stands still is drawn once.
    const drawn = plan.name + w + d + plan.fixtures.length + (plan.beacons || []).length;
    if (tilt.dataset.plan !== drawn) {
      tilt.dataset.plan = drawn;
      const root = svg('svg', { viewBox: `0 0 ${WIDE} ${TALL}`, class: 'floor-plan' });
      root.append(svg('polygon', { points: shape(v, box(v.left, d + 0.3, v.right - v.left, STREET + 0.7)), class: 'floor-street' }));
      const street = v.at(v.left + 0.8, d + STREET + 0.4);
      root.append(svg('text', { x: n(street[0]), y: n(street[1]), class: 'floor-streetname' }, 'MISSION STREET'));
      // The fence: the edge of where the store's component answers.
      root.append(svg('polygon', { points: shape(v, box(-0.7, -0.7, w + 1.4, d + 1.4)), class: 'floor-fence' }));
      root.append(svg('polygon', { points: shape(v, box(0, 0, w, d)), class: 'floor-ground' }));
      // The door: a gap in the front wall.
      root.append(svg('polygon', { points: shape(v, box(plan.door.x - 1.6, d - 0.3, 3.2, 0.6)), class: 'floor-door' }));
      const door = v.at(plan.door.x, d + 1.7);
      root.append(svg('text', { x: n(door[0]), y: n(door[1]), class: 'floor-doorname', 'text-anchor': 'middle' }, 'ENTRANCE'));
      // Beacons lie on the floor, under what stands on it.
      const beacons = svg('g', { class: 'floor-beacons' });
      for (const b of plan.beacons || []) {
        const [x, y] = v.at(b.x, b.z), k = v.size(b.z) * v.metre;
        const g = svg('g', { 'data-beacon': b.id, 'data-k': n(k), transform: `translate(${n(x)} ${n(y)})` });
        g.append(svg('ellipse', { rx: 0, ry: 0, class: 'floor-ring' }), svg('ellipse', { rx: n(0.24 * k), ry: n(0.24 * k * LEAN), class: 'floor-beacon' }));
        beacons.append(g);
      }
      root.append(beacons);
      root.append(svg('polyline', { class: 'floor-trail', points: '' }));
      // Fixtures, the farthest first: each a lid, lifted, and the side that faces the street.
      for (const f of [...plan.fixtures].sort((a, b) => a.z - b.z)) {
        const up = f.h || 1.6, colour = f.color || '#d8dee6';
        const near = [[f.x, f.z + f.d], [f.x + f.w, f.z + f.d]];
        const side = [v.at(...near[0], up), v.at(...near[1], up), v.at(...near[1]), v.at(...near[0])].map((q) => q.map(n).join(',')).join(' ');
        const g = svg('g', { class: 'floor-fixture', 'data-fixture': f.id });
        g.append(svg('polygon', { points: side, class: 'floor-side', fill: colour }), svg('polygon', { points: shape(v, box(f.x, f.z, f.w, f.d), up), class: 'floor-top', fill: colour }));
        const [x, y] = v.at(f.x + f.w / 2, f.z + f.d / 2, up), k = v.size(f.z + f.d / 2);
        g.append(svg('text', { x: n(x), y: n(y + 6.5 * k), class: 'floor-name', 'text-anchor': 'middle', 'font-size': n(24 * k) }, f.label || f.id));
        root.append(g);
      }
      root.append(svg('polyline', { class: 'floor-trail floor-staff-trail', points: '' }));
      for (const [cls, name] of [['floor-you', WHO.phone], ['floor-staff', WHO.handheld]]) {
        const g = svg('g', { class: cls });
        g.append(svg('ellipse', { class: 'floor-halo' }), svg('ellipse', { class: 'floor-dot' }), svg('text', { class: 'floor-who', 'text-anchor': 'middle' }, name));
        root.append(g);
      }
      const pin = svg('g', { class: 'floor-pin' });
      pin.append(svg('path', { d: 'M0 0 C -22 -32 -27 -42 -27 -56 A 27 27 0 1 1 27 -56 C 27 -42 22 -32 0 0 Z' }), svg('circle', { cx: 0, cy: -56, r: 10 }));
      root.append(pin);
      tilt.replaceChildren(root);
    }
    const who = walker(plan, state, 'phone');
    const helper = walker(plan, state, 'handheld');
    const here = inside(plan, who.at);
    // The halo breathes with the film's own time, so every picture of a moment is the same.
    const beat = (state.t % 1.6) / 1.6;
    // Standing together, their names would print over each other: hers goes under her dot.
    const close = !!helper && Math.hypot(helper.at.x - who.at.x, helper.at.z - who.at.z) < 3;
    const place = (cls, trail, person, under) => {
      const g = tilt.querySelector(`.${cls}`), line = tilt.querySelector(trail);
      g.setAttribute('opacity', person ? 1 : 0); line.setAttribute('points', person ? person.trail.map((p) => v.at(p.x, p.z).map(n).join(',')).join(' ') : '');
      if (!person) return;
      const [x, y] = v.at(person.at.x, person.at.z), k = v.size(person.at.z) * v.metre;
      g.setAttribute('transform', `translate(${n(x)} ${n(y)})`);
      const dot = g.querySelector('.floor-dot'), halo = g.querySelector('.floor-halo'), name = g.querySelector('.floor-who');
      dot.setAttribute('rx', n(0.62 * k)); dot.setAttribute('ry', n(0.62 * k * LEAN)); dot.setAttribute('stroke-width', n(0.2 * k));
      halo.setAttribute('rx', n((0.7 + beat * 1.6) * k)); halo.setAttribute('ry', n((0.7 + beat * 1.6) * k * LEAN)); halo.setAttribute('opacity', (0.5 * (1 - beat)).toFixed(2));
      name.setAttribute('y', n((under ? 1.9 : -1.1) * k)); name.setAttribute('font-size', n(0.9 * k));
      // Only once there are two of them are they named.
      name.setAttribute('opacity', helper ? 1 : 0);
    };
    place('floor-you', '.floor-trail:not(.floor-staff-trail)', who, close);
    place('floor-staff', '.floor-staff-trail', helper);
    // The beacon nearest the phone is the one it would hear best.
    let nearest = null, least = Infinity;
    for (const b of plan.beacons || []) { const far = Math.hypot(b.x - who.at.x, b.z - who.at.z); if (far < least) { least = far; nearest = b; } }
    for (const g of tilt.querySelectorAll('[data-beacon]')) {
      const on = here && nearest && g.dataset.beacon === nearest.id, k = Number(g.dataset.k);
      g.classList.toggle('on', !!on);
      const ring = g.querySelector('.floor-ring'), r = on ? (0.3 + beat * 2.4) * k : 0;
      ring.setAttribute('rx', n(r)); ring.setAttribute('ry', n(r * LEAN)); ring.setAttribute('opacity', on ? (0.8 * (1 - beat)).toFixed(2) : 0);
    }
    // What she is looking for: its aisle lit, and a pin over it.
    const goal = who.goal && plan.fixtures.find((f) => f.id === who.goal);
    for (const g of tilt.querySelectorAll('[data-fixture]')) g.classList.toggle('goal', !!goal && g.dataset.fixture === goal.id);
    const pin = tilt.querySelector('.floor-pin');
    const marked = goal && plan.pins[goal.id];
    pin.setAttribute('opacity', marked ? 1 : 0);
    if (marked) {
      const [px, py] = v.at(marked.x, marked.z, 1.9), k = v.size(marked.z);
      pin.setAttribute('transform', `translate(${n(px)} ${n(py - 9 * Math.abs(Math.sin(state.t * 2.4)))}) scale(${k.toFixed(2)})`);
    }
    tilt.querySelector('.floor-fence').classList.toggle('in', here);
    el.querySelector('.pane-path').textContent = `store-001 · ${plan.name}`;
    el.querySelector('.pane-note').textContent = `${w} m × ${d} m · ${(plan.beacons || []).length} beacons`;
    const where = el.querySelector('.floor-where');
    where.textContent = here ? 'inside the store' : 'on the pavement';
    where.classList.toggle('in', here);
    el.querySelector('.floor-heard').textContent = here && nearest ? `${nearest.id} · ${least.toFixed(1)} m away` : 'none in range';
    // Once someone is on the way, how far apart the two of them are, as the crow flies.
    el.querySelector('.floor-apart').closest('.floor-fact').hidden = !helper;
    if (helper) el.querySelector('.floor-apart').textContent = `${Math.round(Math.hypot(helper.at.x - who.at.x, helper.at.z - who.at.z))} m`;
    el.querySelector('.floor-goal').textContent = goal ? `${who.wants ? `the ${who.wants}, on ` : ''}${goal.label || `aisle ${goal.id}`}` : 'nothing yet';
    const joined = here && who.guided;
    el.querySelector('[data-scope="store"]').classList.toggle('on', joined);
    el.querySelector('.floor-plus').classList.toggle('on', joined);
    el.querySelector('.floor-say').textContent = joined
      ? "The store's components answer her now: its panels are on her screen."
      : here ? 'Inside, and the store has nothing for her screen yet.'
      : "The store's components answer nobody out here.";
  },
});
