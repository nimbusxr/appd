// The blocks that the logo and every drawing are made of: seen from above at the same angle, with the light from the left.
// Whatever is drawn is worked out here, and has its colors from src/styles/custom.css: `ink` for most, `stone` for one that
// has to be told from it, `blue` for the one part that comes, goes or changes, and `plate` for the ground they stand on.
export type Kind = 'ink' | 'stone' | 'blue' | 'plate';
type Space = [x: number, y: number, z: number];
type Paper = [x: number, y: number];

const FLAT = Math.cos(Math.PI / 6);
/** Where a point in space is on the paper: x goes to the right and towards us, y to the left and towards us, z up. */
export const at = ([x, y, z]: Space, size = 1, [left, top]: Paper = [0, 0]): Paper => [left + (x - y) * FLAT * size, top + ((x + y) / 2 - z) * size];
const face = (side: string, points: Paper[]) => `<polygon class="${side}" points="${points.map((p) => p.map((v) => +v.toFixed(2)).join()).join(' ')}"/>`;

/** A block that begins at `from` and is so wide, so deep and so high. */
export function block(kind: Kind, [x, y, z]: Space, [w, d, h]: Space = [1, 1, 1], size = 1, origin: Paper = [0, 0]): string {
	const to = (...p: Space) => at(p, size, origin), [X, Y, Z] = [x + w, y + d, z + h];
	return `<g class="block ${kind}">${face('left', [to(x, Y, z), to(X, Y, z), to(X, Y, Z), to(x, Y, Z)])}${face('right', [to(X, y, z), to(X, Y, z), to(X, Y, Z), to(X, y, Z)])}${face('top', [to(x, y, Z), to(X, y, Z), to(X, Y, Z), to(x, Y, Z)])}</g>`;
}

/** Blocks of one size with a gap between them, as `[kind, x, y, z]`, each in front of those behind it, and the box around them. */
export function pile(blocks: [Kind, ...Space][], gap = 0.09): { box: string; drawn: string } {
	const drawn = [...blocks].sort(([, ...a], [, ...b]) => a[0] + a[1] + a[2] - b[0] - b[1] - b[2])
		.map(([kind, x, y, z]) => block(kind, [x + gap / 2, y + gap / 2, z + gap / 2], [1 - gap, 1 - gap, 1 - gap], 20)).join('');
	const corners = blocks.flatMap(([, x, y, z]) => [at([x, y + 1, z], 20), at([x + 1, y, z], 20), at([x, y, z + 1], 20), at([x + 1, y + 1, z], 20)]);
	const [xs, ys] = [corners.map((c) => c[0]), corners.map((c) => c[1])], left = Math.min(...xs), top = Math.min(...ys);
	return { box: [left, top, Math.max(...xs) - left, Math.max(...ys) - top].map((v) => +v.toFixed(2)).join(' '), drawn };
}

/** What stands for each kind of page: something built up, a way to somewhere, a shelf, and one that is opened. */
export const KINDS = {
	tutorials: { one: 'Tutorial', blocks: [['ink', 0, 0, 0], ['ink', 0, 0, 1], ['blue', 0, 0, 2], ['ink', 1, 0, 0], ['ink', 0, 1, 0]] },
	guides: { one: 'Guide', blocks: [['ink', 0, 0, 0], ['ink', 1, 0, 0], ['ink', 1, 1, 0], ['blue', 1, 2, 0]] },
	references: { one: 'Reference', blocks: [['ink', 0, 0, 0], ['ink', 1, 0, 0], ['ink', 2, 0, 0], ['ink', 0, 0, 1], ['blue', 1, 0, 1], ['ink', 2, 0, 1]] },
	explanations: { one: 'Explanation', blocks: [['ink', 0, 0, 0], ['ink', 1, 0, 0], ['ink', 0, 1, 0], ['ink', 1, 1, 0], ['blue', 0.5, 0.5, 1.6]] },
} satisfies Record<string, { one: string; blocks: [Kind, number, number, number][] }>;
