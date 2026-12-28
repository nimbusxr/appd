// A view in three dimensions. An app that wants one says so where it draws: `pieces: { scene }`. A component says:
//
//   { "piece": { "name": "scene", "says": { "name": "shelf", "chosen": "accent",
//       "things": [{ "box": { "size": [4, 1.6, 0.6] }, "at": [3, 0.8, -2], "color": "#d8dee6", "key": "k-7", "label": "Novels, A to K" }, …],
//       "view": { "turn": 30, "tilt": 50, "labels": { "left": "Turn left", … } } } },
//     "label": "Where Emma stands", "on": { "pressed": <press> }, "fallback": <block> }
//
// Metres; y is up and z towards whoever looks. A thing is a `box`, a `sphere`, a `cylinder`, a `shape` (an outline pulled up), a `line`, or a `block`, which stands
// upright at a place and is drawn as everywhere. What has a `key` can be pressed: the key then stands under `name`, and `pressed` is done. With `transition`, what has the
// same key goes to where it is said to be now. All of it is in sight, whatever its size. Drag turns it; two fingers, or the wheel with Ctrl, come closer; arrows, + and −
// do the same, and there is a button for whatever has one of the `labels` (`left`, `right`, `up`, `down`, `closer`, `further`).
//
// It is drawn when something changed, and not otherwise. Where there is no WebGL the `fallback` is drawn.
import { colour, type Block, type PieceView, type Told } from "@nimbusxr/appd-web/blocks";
import type { Scene as Said, Thing } from "./scene.gen.ts";
import { made, meets, mesh, sides, type At, type Mesh, type Solid } from "./solids.ts";

const VERTEX = `#version 300 es
in vec3 p, n; in vec4 a, b, c, k; uniform mat4 see; out vec3 up; out vec4 ink; out vec2 on; out vec2 wide;
void main() { mat3 m = mat3(a.xyz, b.xyz, c.xyz); vec3 s = vec3(dot(a.xyz, a.xyz), dot(b.xyz, b.xyz), dot(c.xyz, c.xyz));
  gl_Position = see * vec4(m * p + vec3(a.w, b.w, c.w), 1); up = m * (n / s); ink = k; wide = sqrt(s.xz); on = p.xz * wide; }`;
// (`soft`: the dark spot under a solid. The first two numbers of its colour are how far it fades out, and how round its corners are.)
const FRAGMENT = `#version 300 es
precision highp float; in vec3 up; in vec4 ink; in vec2 on; in vec2 wide; uniform bool soft; out vec4 seen;
void main() { if (soft) { seen = vec4(0, 0, 0, ink.a * clamp((ink.g - length(max(abs(on) - wide / 2. + ink.g, 0.))) / ink.r, 0., 1.)); return; }
  vec3 n = normalize(up); float light = .68 + .14 * n.y + .22 * max(0., dot(n, vec3(.37, .8, .47))); seen = vec4(min(ink.rgb * light, 1.) * ink.a, ink.a); }`;
const STYLE = "position:relative;width:100%;height:100%;min-height:200px;overflow:hidden;border-radius:inherit;touch-action:pan-y;user-select:none;-webkit-user-select:none;cursor:grab";
const WAYS: Record<string, [string, number, number, number]> = { left: ["M15 5l-7 7 7 7", 20, 0, 1], right: ["M9 5l7 7-7 7", -20, 0, 1], up: ["M5 15l7-7 7 7", 0, 12, 1], down: ["M5 9l7 7 7-7", 0, -12, 1], closer: ["M12 5v14M5 12h14", 0, 0, 1.4], further: ["M5 12h14", 0, 0, 1 / 1.4] };
const KEYS: Record<string, string> = { ArrowLeft: "left", ArrowRight: "right", ArrowUp: "up", ArrowDown: "down", "+": "closer", "=": "closer", "-": "further" };
const STILL = matchMedia("(prefers-reduced-motion: reduce)"), DARK = matchMedia("(prefers-color-scheme: dark)"), ANGLE = Math.PI / 180, NARROW = Math.tan(20 * ANGLE);
const dot = (a: readonly number[], b: readonly number[]): number => a[0]! * b[0]! + a[1]! * b[1]! + a[2]! * b[2]!;
const mix = (a: readonly number[], b: readonly number[], n: number): number[] => a.map((v, i) => v + (b[i]! - v) * n);

/** A thing as it is shown: its solids, or its block's element, and from where it is on its way. */
interface Shown { solids: Solid[]; to: number[][]; from?: number[][]; begun: number; lasts: number; el?: HTMLElement; key?: string; button?: HTMLButtonElement }
interface View { turn: number; tilt: number; near: number }
interface Built { low: number[]; high: number[]; clear: { mesh: string; is: number[]; all: number[] }[]; dense: Map<string, number[]>; spots: number[]; room: number }

class Scene {
  private stage = document.createElement("div"); private canvas = this.stage.appendChild(document.createElement("canvas")); private above = this.stage.appendChild(document.createElement("div")); private ways = this.stage.appendChild(document.createElement("div"));
  private gl!: WebGL2RenderingContext; private see!: WebGLUniformLocation; private soft!: WebGLUniformLocation; private data!: WebGLBuffer; private meshes = new Map<string, { mesh: Mesh; of: WebGLVertexArrayObject }>();
  private things: Shown[] = []; private built?: Built; private view: View = { turn: 0, tilt: 45, near: 1 }; private want: View = { ...this.view }; private from = "";
  private fingers = new Map<number, [number, number]>(); private went: [number, number] = [0, 0]; private turns = false; private frame = 0; private waits = false; private last = 0; private over = new AbortController(); private eye: At = [0, 0, 1]; private axes: [At, At, At] = [[1, 0, 0], [0, 1, 0], [0, 0, 1]]; private size = [1, 1];

  constructor(at: HTMLElement, private piece: Told) {
    const { stage, canvas, above, ways, over: { signal } } = this, on = (name: string, does: (e: any) => void, at: EventTarget = stage): void => at.addEventListener(name, does, { signal, passive: false }), sizes = new ResizeObserver(() => (this.waits ? this.says() : this.draws()));
    stage.style.cssText = STYLE; canvas.style.cssText = "position:absolute;width:100%;height:100%"; above.style.cssText = "position:absolute;inset:0;pointer-events:none"; ways.style.cssText = "position:absolute;right:8px;bottom:8px;display:flex;gap:4px";
    stage.tabIndex = 0; stage.setAttribute("role", "group"); this.starts(); at.append(stage); sizes.observe(stage); signal.addEventListener("abort", () => sizes.disconnect());
    on("webglcontextlost", (e) => e.preventDefault(), canvas); on("webglcontextrestored", () => { this.starts(); this.draws(); }, canvas); on("change", () => this.says(), DARK);
    on("pointerdown", (e) => { if (e.button || ways.contains(e.target)) return; this.turns = this.fingers.size > 0; if (!this.turns) this.went = [0, 0]; this.fingers.set(e.pointerId, [e.clientX, e.clientY]); });
    on("pointermove", (e) => this.moves(e));
    on("pointerup", (e) => { if (this.fingers.delete(e.pointerId) && !this.turns && e.target === canvas) this.presses(e); }); on("pointercancel", (e) => this.fingers.delete(e.pointerId));
    on("touchmove", (e) => { if (e.touches.length > 1) e.preventDefault(); });
    on("wheel", (e) => { if (e.ctrlKey) { e.preventDefault(); this.goes(0, 0, Math.exp(-e.deltaY / 100)); } });
    on("keydown", (e) => { const way = WAYS[KEYS[e.key]!]; if (way && (e.target === stage || this.things.some(({ button }) => button === e.target)) && !e.ctrlKey && !e.metaKey && !e.altKey) { e.preventDefault(); this.goes(way[1], way[2], way[3]); } });
  }
  ends(): void { this.over.abort(); cancelAnimationFrame(this.frame); this.gl.getExtension("WEBGL_lose_context")?.loseContext(); this.stage.remove(); }

  private starts(): void {
    const gl = this.canvas.getContext("webgl2", { antialias: true }), made = gl?.createProgram(); if (!gl || !made) throw new Error("no WebGL here");
    for (const [kind, text] of [[gl.VERTEX_SHADER, VERTEX], [gl.FRAGMENT_SHADER, FRAGMENT]] as const) { const part = gl.createShader(kind)!; gl.shaderSource(part, text); gl.compileShader(part); gl.attachShader(made, part); }
    ["p", "n", "a", "b", "c", "k"].forEach((name, i) => gl.bindAttribLocation(made, i, name)); gl.linkProgram(made); gl.useProgram(made);
    this.gl = gl; this.see = gl.getUniformLocation(made, "see")!; this.soft = gl.getUniformLocation(made, "soft")!; this.data = gl.createBuffer()!; this.meshes.clear();
    gl.enable(gl.DEPTH_TEST); gl.enable(gl.BLEND); gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA); gl.polygonOffset(-2, -2);
  }
  private mesh(name: string): { mesh: Mesh; of: WebGLVertexArrayObject } {
    const { gl } = this; let one = this.meshes.get(name);
    if (!one) {
      one = { mesh: mesh(name), of: gl.createVertexArray()! }; this.meshes.set(name, one);
      gl.bindVertexArray(one.of); gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer()); gl.bufferData(gl.ARRAY_BUFFER, one.mesh, gl.STATIC_DRAW);
      for (let i = 0; i < 6; i++) { gl.enableVertexAttribArray(i); if (i < 2) gl.vertexAttribPointer(i, 3, gl.FLOAT, false, 24, i * 12); else gl.vertexAttribDivisor(i, 1); }
    }
    return one;
  }

  /** What the component says now, or what is chosen now. */
  says(): void {
    // (Outside of the page no colour is known. The place is looked at as soon as it has a size.)
    if ((this.waits = !this.stage.isConnected)) return;
    const says: Said = this.piece.says, now = performance.now(), chosen = says.name && this.piece.value(says.name), were = this.things, first = !were.length, inks = new Map<unknown, number[]>(), { view = {} } = says;
    const ink = (said: unknown): number[] => { let one = inks.get(said); if (!one) inks.set(said, (one = this.ink(said))); return one; };
    const make = (said: Thing): Shown | null => {
      for (let thing: Thing | undefined = said, n = 0; thing && typeof thing === "object" && n < 9; thing = thing.fallback, n++) {
        const { key, block, label, transition = 0 } = thing, is = key !== undefined && key === chosen, [r, g, b, a] = ink((is && says.chosen) || thing.color) as [number, number, number, number];
        const solids = block ? [{ mesh: "", is: [...[0, 1, 2].map((i) => Number(thing.at?.[i]) || 0), 1] }] : made(thing, [r, g, b, a * (thing.opacity ?? 1)]); if (!solids) continue;
        const to = solids.map(({ is }) => is), old = were.findIndex((one) => one.key === key && !one.el === !block && (key !== undefined || block)), was = old < 0 ? undefined : were.splice(old, 1)[0], one: Shown = { solids, to, key, begun: now, lasts: 0, el: was?.el, button: was?.button };
        const same = was && was.solids.length === solids.length && was.solids.every(({ mesh }, i) => mesh === solids[i]!.mesh);
        if (same && key !== undefined) {
          const heads = was.to.every((is, i) => is.every((v, n) => v === to[i]![n]));
          if (heads) Object.assign(one, { from: was.from, begun: was.begun, lasts: was.lasts }); else if (transition > 0 && !STILL.matches) Object.assign(one, { from: was.solids.map(({ is }) => is), lasts: transition });
          if (one.from) solids.forEach((solid, i) => { solid.is = was.solids[i]!.is; });
        // (What is new beside others comes in. How much of it is seen is its last number.)
        } else if (!was && !first && key !== undefined && transition > 0 && !STILL.matches) { Object.assign(one, { from: to.map((is) => [...is.slice(0, -1), 0]), lasts: transition }); solids.forEach((solid, i) => { solid.is = one.from![i]!; }); }
        if (block) { if (!one.el) { one.el = this.above.appendChild(document.createElement("div")); one.el.style.cssText = "position:absolute;left:0;top:0;width:max-content;pointer-events:auto"; } this.piece.draw(one.el, [block as Block]); }
        else if (key !== undefined && label) {
          const button = (one.button ??= this.above.appendChild(document.createElement("button"))); button.type = "button"; button.setAttribute("aria-label", label); button.setAttribute("aria-pressed", String(is)); button.onclick = () => this.chooses(key);
          button.style.cssText = "position:absolute;left:-22px;top:-22px;width:44px;height:44px;padding:0;border:0;border-radius:50%;background:none";
        }
        return one;
      }
      return null;
    };
    this.built = undefined;
    this.things = (Array.isArray(says.things) ? says.things : []).map(make).filter((one: Shown | null) => one !== null);
    for (const { el, button } of were) { if (el) this.piece.draw(el, []); el?.remove(); button?.remove(); }
    const from = JSON.stringify([view.turn, view.tilt]); if (from !== this.from) { this.want = { turn: view.turn ?? 0, tilt: Math.min(Math.max(view.tilt ?? 45, 0), 90), near: 1 }; if (!this.from) this.view = { ...this.want }; this.from = from; }
    const names: Record<string, string | undefined> = { ...view.labels }, labels = Object.keys(WAYS).filter((way) => names[way]);
    this.ways.replaceChildren(...labels.map((way) => {
      const button = [...this.ways.children].find((one) => (one as HTMLElement).dataset.way === way) as HTMLButtonElement ?? document.createElement("button"), [icon, turn, tilt, near] = WAYS[way]!;
      if (!button.dataset.way) { button.type = "button"; button.dataset.way = way; button.onclick = () => this.goes(turn, tilt, near); button.innerHTML = `<svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true"><path d="${icon}"/></svg>`; }
      button.setAttribute("aria-label", names[way]!); button.style.cssText = `display:grid;place-items:center;width:44px;height:44px;padding:0;border:0;border-radius:50%;background:${colour("paper")};color:${colour("ink")};opacity:.86;cursor:pointer`; return button;
    }));
    this.draws();
  }
  /** A colour as four numbers, whatever way the theme says it. */
  private ink(said: unknown): number[] {
    const { stage } = this, pen = (this.pen ??= new OffscreenCanvas(1, 1).getContext("2d", { willReadFrequently: true })!);
    stage.style.color = colour(said) || colour("line"); pen.clearRect(0, 0, 1, 1); pen.fillStyle = getComputedStyle(stage).color; pen.fillRect(0, 0, 1, 1); stage.style.color = "";
    return [...pen.getImageData(0, 0, 1, 1).data].map((v) => v / 255);
  }
  private pen?: OffscreenCanvasRenderingContext2D;

  // ---- looking around ------------------------------------------------------------------------------
  private goes(turn: number, tilt: number, near: number, now = STILL.matches): void {
    const { want } = this; this.want = { turn: want.turn + turn, tilt: Math.min(Math.max(want.tilt + tilt, 0), 90), near: Math.min(Math.max(want.near * near, 1), 12) }; if (now) this.view = { ...this.want }; this.draws();
  }
  private moves(e: PointerEvent): void {
    const was = this.fingers.get(e.pointerId); if (!was) return;
    const [x, y] = [e.clientX - was[0], e.clientY - was[1]], [other] = [...this.fingers].filter(([id]) => id !== e.pointerId).map(([, at]) => at), n = this.fingers.size; this.fingers.set(e.pointerId, [e.clientX, e.clientY]);
    if (!this.turns) {
      const { went } = this; went[0] += x; went[1] += y; if (Math.hypot(...went) < 8) return;
      // (One finger that begins up or down is on its way over the page.)
      if (e.pointerType === "touch" && Math.abs(went[1]) > Math.abs(went[0])) return void this.fingers.clear();
      this.turns = true;
    }
    if (!this.stage.hasPointerCapture(e.pointerId)) this.stage.setPointerCapture(e.pointerId);
    const far = (at: [number, number]): number => Math.hypot(at[0] - other![0], at[1] - other![1]) || 1;
    this.goes((-x * 0.4) / n, (y * 0.4) / n, other ? far([e.clientX, e.clientY]) / far(was) : 1, true);
  }
  private chooses(key: string): void { const { says } = this.piece; this.piece.happened("pressed", says.name ? { [says.name]: key } : {}); this.says(); }
  private presses(e: PointerEvent): void {
    const box = this.canvas.getBoundingClientRect(), [w, h] = this.size as [number, number], x = ((e.clientX - box.left) / w) * 2 - 1, y = 1 - ((e.clientY - box.top) / h) * 2, [right, up, back] = this.axes, tall = this.tall(), way = right.map((v, i) => v * x * tall * (w / h) + up[i]! * y * tall - back[i]!) as At;
    let first = Infinity, key: string | undefined; for (const solid of this.things.flatMap(({ solids, el }) => (el ? [] : solids))) { const far = meets(solid, this.mesh(solid.mesh).mesh, this.eye, way); if (far < first) { first = far; ({ key } = solid); } }
    if (key !== undefined) this.chooses(key);
  }

  // ---- drawing -------------------------------------------------------------------------------------
  private draws(): void { this.frame ||= requestAnimationFrame((now) => { this.frame = 0; this.draw(now); }); }
  /** How much is seen above the middle, a metre away. (As wide as it is high at least: a narrow place sees as much to its sides.) */
  private tall(): number { return NARROW * Math.max(1, this.size[1]! / this.size[0]!); }

  private draw(now: number): void {
    const { gl, canvas, view, want, things } = this, { clientWidth: w, clientHeight: h } = canvas, scale = Math.min(devicePixelRatio, 2); if (!w || !h) return;
    if (canvas.width !== Math.round(w * scale) || canvas.height !== Math.round(h * scale)) { canvas.width = Math.round(w * scale); canvas.height = Math.round(h * scale); } this.size = [w, h];
    let goes = false; const nearer = STILL.matches ? 1 : 1 - Math.exp(-Math.min(now - this.last, 32) / 70); this.last = now;
    for (const way of ["turn", "tilt", "near"] as const) if (Math.abs(want[way] - view[way]) > 0.002) { view[way] += (want[way] - view[way]) * nearer; goes = true; } else view[way] = want[way];
    for (const one of things) if (one.from) { const n = Math.min(Math.max((now - one.begun) / one.lasts, 0), 1), eased = n * n * (3 - 2 * n); one.solids.forEach((solid, i) => { solid.is = mix(one.from![i]!, one.to[i]!, eased); }); this.built = undefined; if (n < 1) goes = true; else one.from = undefined; }

    const { low, high, clear, dense, spots, room: beside } = (this.built ??= this.builds()); if (!Number.isFinite(low[0])) { gl.viewport(0, 0, canvas.width, canvas.height); return gl.clear(gl.COLOR_BUFFER_BIT); }

    // From where all of it is in sight.
    const middle = mix(low, high, 0.5), [sT, cT, sE, cE] = [Math.sin(view.turn * ANGLE), Math.cos(view.turn * ANGLE), Math.sin(view.tilt * ANGLE), Math.cos(view.tilt * ANGLE)] as const, right: At = [cT, 0, -sT], up: At = [-sE * sT, cE, -sE * cT], back: At = [cE * sT, sE, cE * cT], tall = this.tall(), wide = (tall * w) / h;
    // (Beside it there is room for the blocks that stand on something, and for the buttons.)
    const corners = Array.from({ length: 8 }, (_, n) => [0, 1, 2].map((i) => (n & (1 << i) ? high : low)[i]! - middle[i]!)), room = (px: number, of: number, seen: number): number => seen * Math.max(1 - (2 * px) / of, 0.1), reach = (to: number[], seen: number): number => Math.max(...corners.map((c) => dot(to, c) + seen * dot(back, c)));
    const side = room(12, w, wide), over = room(beside, h, tall), under = room(this.ways.children.length ? 60 : 12, h, tall), less = (v: number[]): number[] => v.map((n) => -n), [r, l, t, b] = [reach(right, side), reach(less(right), side), reach(up, over), reach(less(up), under)] as const;
    const all = Math.max((r + l) / (2 * side), (t + b) / (over + under), 0.01), far = all / view.near, x = (r - l) / 2, y = (t - b + (under - over) * all) / 2, centre = middle.map((v, i) => v + right[i]! * x + up[i]! * y);
    const chosen = things.find(({ key, el }) => key !== undefined && !el && key === this.piece.value(this.piece.says.name ?? "")), look = chosen ? mix(centre, chosen.solids[0]!.is, 1 - 1 / view.near) : mix(centre, middle, 1 - 1 / view.near), eye = look.map((v, i) => v + back[i]! * far) as At, long = 2 * Math.hypot(...corners[0]!) + all, close = far / 50;
    this.eye = eye; this.axes = [right, up, back];
    const see = [right[0] / wide, up[0] / tall, (-back[0] * (long + close)) / (long - close), -back[0], right[1] / wide, up[1] / tall, (-back[1] * (long + close)) / (long - close), -back[1], right[2] / wide, up[2] / tall, (-back[2] * (long + close)) / (long - close), -back[2], -dot(right, eye) / wide, -dot(up, eye) / tall, (dot(back, eye) * (long + close) - 2 * long * close) / (long - close), dot(back, eye)];
    gl.viewport(0, 0, canvas.width, canvas.height); gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT); gl.uniformMatrix4fv(this.see, false, see);

    // The solids, all of one mesh at once; then the soft spots under them; then what one looks through, from the back to the front.
    for (const [mesh, all] of dense) this.puts(mesh, all);
    gl.depthMask(false); if (spots.length) { gl.uniform1i(this.soft, 1); gl.enable(gl.POLYGON_OFFSET_FILL); this.puts("[[-0.5,-0.5],[0.5,-0.5],[0.5,0.5],[-0.5,0.5]]", spots, 24, 6); gl.disable(gl.POLYGON_OFFSET_FILL); gl.uniform1i(this.soft, 0); }
    for (const { mesh, all } of clear.sort((a, b) => dot(back, a.is) - dot(back, b.is))) this.puts(mesh, all); gl.depthMask(true);

    for (const { el, button, solids: [first] } of things) if (el || button) {
      const to = first!.is.slice(0, 3).map((v, i) => v - eye[i]!), deep = -dot(back, to), [x, y] = [((dot(right, to) / deep / wide + 1) * w) / 2, ((1 - dot(up, to) / deep / tall) * h) / 2], at = el ?? button!;
      at.style.transform = `translate(${x.toFixed(1)}px,${y.toFixed(1)}px)${el ? " translate(-50%,-100%)" : ""}`; at.style.visibility = deep > close ? "" : "hidden"; if (el) { el.style.zIndex = String(Math.round(1e4 - (deep / long) * 5e3)); el.style.opacity = String(first!.is[3]); }
    }
    if (goes) this.draws();
  }
  /** What stays as it is while somebody only looks around: how far everything reaches, and what is told of each solid, mesh by mesh. */
  private builds(): Built {
    const solids = this.things.flatMap(({ solids, el }) => (el ? [] : solids.map(({ mesh, is }) => {
      const [a, b, c] = sides(is), half = [0, 1, 2].map((i) => (Math.abs(a[i]!) + Math.abs(b[i]!) + Math.abs(c[i]!)) / 2);
      return { mesh, is, a, b, c, low: half.map((v, i) => is[i]! - v), high: half.map((v, i) => is[i]! + v), all: [...a, is[0]!, ...b, is[1]!, ...c, is[2]!, ...is.slice(9)] };
    })));
    const places = this.things.filter(({ el }) => el).map(({ solids }) => solids[0]!.is), dense = new Map<string, number[]>(), spots: number[] = [], stand = solids.filter(({ is }) => is[12]! >= 1);
    for (const { mesh, all } of stand) { let one = dense.get(mesh); if (!one) dense.set(mesh, (one = [])); for (const n of all) one.push(n); }
    // (What something stands on is looked for among the widest only, or a thousand things would each ask a thousand.)
    const wide = ({ low, high }: (typeof solids)[number]): number => (high[0]! - low[0]!) * (high[2]! - low[2]!), grounds = [...stand].sort((a, b) => wide(b) - wide(a)).slice(0, 50);
    for (const { is, a, b, c, low, high, mesh } of stand) {
      let ground = -Infinity; for (const under of grounds) if (under.high[1]! <= low[1]! + 0.02 && under.high[1]! > ground && [0, 2].every((i) => under.low[i]! <= is[i]! && under.high[i]! >= is[i]!)) ground = under.high[1]!;
      const deep = high[1]! - low[1]!, fades = Math.min(deep, Math.max(high[0]! - low[0]!, high[2]! - low[2]!)) * 0.35, dark = 0.25 * (1 - (low[1]! - ground) / deep); if (!(dark > 0.01)) continue;
      const [u, v] = (Math.hypot(b[0], b[2]) < 1e-6 ? [a, c] : [[high[0]! - low[0]!, 0, 0], [0, 0, high[2]! - low[2]!]]).map((side) => side.map((n) => n * (1 + (2 * fades) / Math.hypot(...side)))) as [number[], number[]];
      spots.push(...u, is[0]!, 0, 0.002, 0, ground, ...v, is[2]!, fades, mesh === "sphere" || mesh === "cylinder" ? Math.min(Math.hypot(...u), Math.hypot(...v)) / 2 : fades, 0, dark);
    }
    const reach = (of: "low" | "high", most: (a: number, b: number) => number, from: number): number[] => [0, 1, 2].map((i) => places.reduce((n, at) => most(n, at[i]!), solids.reduce((n, solid) => most(n, solid[of][i]!), from)));
    return { low: reach("low", Math.min, Infinity), high: reach("high", Math.max, -Infinity), clear: solids.filter(({ is }) => is[12]! < 1), dense, spots, room: places.length ? 44 : 12 };
  }
  private puts(name: string, all: number[], from = 0, many?: number): void {
    const { gl } = this, { mesh, of } = this.mesh(name); gl.bindVertexArray(of); gl.bindBuffer(gl.ARRAY_BUFFER, this.data); gl.bufferData(gl.ARRAY_BUFFER, new Float32Array(all), gl.STREAM_DRAW);
    for (let i = 0; i < 4; i++) gl.vertexAttribPointer(i + 2, 4, gl.FLOAT, false, 64, i * 16); gl.drawArraysInstanced(gl.TRIANGLES, from, many ?? mesh.length / 6, all.length / 16);
  }
}

const scenes = new WeakMap<HTMLElement, Scene>();
export const scene: PieceView = (at, piece) => {
  let one = scenes.get(at);
  try { if (!one) scenes.set(at, (one = new Scene(at, piece))); } catch { return piece.cannot(); }
  one.says();
  return () => { scenes.get(at)?.ends(); scenes.delete(at); };
};
