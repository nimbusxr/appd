// `[whole]`: in this video a phone stands in the picture as a whole, and not closer with its lower end faded out (docs.css). For a screen that
// has to be seen down to its last key, or for several phones beside each other. One cue that says so is enough for all of the video.
axxStage.on('frame', (state) => {
  const whole = state.timeline.segments.some((segment) => (segment.directions || []).some((direction) => direction.name === 'whole'));
  document.querySelector('#stage').toggleAttribute('data-whole', whole);
});

// A card without words at the very beginning (`[card 1.7s solid]`) is the logo: the open block of docs/public/favicon.svg, in the colors it has on
// dark, and the blue cube falls into its gap. It goes by the film's own time, so every picture of it is drawn, and the first one is the still.
const BLOCK = { '#f1f1ee': ['M-16.11 29.3L0 38.6V20l-16.11-9.3z', 'M-33.43 19.3l16.11 9.3V10L-33.43.7z', 'M-33.43-.7l16.11 9.3V-10l-16.11-9.3z'], '#a3a5ae': ['M16.11 29.3L0 38.6V20l16.11-9.3z', 'M33.43 19.3l-16.11 9.3V10L33.43.7z', 'M33.43-.7L17.32 8.6V-10l16.11-9.3z'] };
const CUBE = { '#afbeff': ['M0-38.6l16.11 9.3L0-20l-16.11-9.3z'], '#5f7dff': ['M-16.11-10.7L0-1.4V-20l-16.11-9.3z'], '#445ab8': ['M16.11-10.7L0-1.4V-20l16.11-9.3z'] };
const drawn = (faces) => Object.entries(faces).map(([color, paths]) => `<path fill="${color}" d="${paths.join('')}"/>`).join('');
const [WAITS, FALLS, BOUNCES, SETTLES, GOES] = [0.6, 0.24, 0.17, 0.11, 0.16];
const part = (t, from, lasts) => Math.max(0, Math.min(1, (t - from) / lasts));

// How far below its first place the cube is, and how far the block gives way under it, both in the units of the drawing.
function fallen(t) {
  const fall = part(t, WAITS, FALLS), bounce = part(t, WAITS + FALLS, BOUNCES), settle = part(t, WAITS + FALLS + BOUNCES, SETTLES);
  const gives = bounce > 0 && bounce < 1 ? 1.3 * Math.sin(Math.PI * bounce) * (1 - bounce) : 0;
  const cube = fall < 1 ? 20 * fall * fall : bounce < 1 ? 20 - 13.6 * bounce * (1 - bounce) : 20 - 3.2 * settle * (1 - settle);
  return { cube: cube + gives, gives };
}

axxStage.on('frame', ({ t, timeline }) => {
  const [first] = timeline.segments, stage = document.querySelector('#stage');
  const shows = first?.kind === 'card' && !first.text && t < first.end;
  let logo = stage.querySelector('.logo');
  if (!shows) return logo?.remove();
  if (!logo) {
    stage.insertAdjacentHTML('beforeend', `<div class="logo"><svg viewBox="-168.4 -94.7 336.8 189.5"><g>${drawn(BLOCK)}</g><g>${drawn(CUBE)}</g></svg></div>`);
    logo = stage.querySelector('.logo');
  }
  const { cube, gives } = fallen(t), [block, blue] = logo.querySelectorAll('g');
  block.setAttribute('transform', `translate(0 ${gives})`);
  blue.setAttribute('transform', `translate(0 ${cube})`);
  logo.firstElementChild.style.opacity = 1 - part(t, first.end - GOES, GOES);
});
