/* How far a grown tree stands from every known tree, in one number read from
 * its structure (`structure` of a glimpse): its size, how it forks, how thick
 * and long its limbs are, how they lean, and where its leaves are. Colour,
 * leaf shape and bark count for nothing, so a known crown in another colour
 * reads as that crown. 1 is how far two seeds of one known tree typically
 * stand apart; from about 2.5 nobody takes two trees for one kind. */

/** A tree's structure, aspect by aspect. */
export type Structure = readonly (readonly number[])[];
export const ASPECTS = ["size", "fork", "limb", "angle", "crown"] as const;

/** The structure in a tree's glimpse; none where there is too little of it. */
export function structureOf(grown: Record<string, unknown>): Structure | null {
  const read = grown.structure as Record<string, number[]> | undefined;
  return read ? ASPECTS.map(aspect => read[aspect]) : null;
}

const mean = (values: readonly number[]) => values.reduce((sum, v) => sum + v, 0) / values.length;
const square = (values: readonly number[]) => Math.sqrt(mean(values.map(v => v * v)));
const spread = (values: readonly number[]) => { const middle = mean(values); return square(values.map(v => v - middle)); };

/** The known trees to tell a tree from, each at several seeds and ages, and
 *  what each number counts against. `finds:build` writes it (`bake.ts`). */
export interface Known { units: Structure; one: number; trees: Structure[] }

/** The five aspects count alike, however many numbers one has. */
const apart = (p: Structure, q: Structure, units: Structure) => square(units.map((unit, a) =>
  square(unit.map((one, i) => Math.min(6, Math.abs(p[a][i] - q[a][i]) / one)))));

/** How far a tree is from the nearest known one. */
export const strangeness = (tree: Structure, { units, one, trees }: Known) =>
  Math.min(...trees.map(known => apart(tree, known, units))) / one;

/** What to measure with, from the seeds of each known kind. A number counts
 *  against how far the seeds of one kind spread in it, and never finer than a
 *  sixth of how far the kinds do. `aged`, the kinds younger and older, are
 *  known trees too, and say nothing of how far seeds spread. */
export function known(kinds: readonly (readonly Structure[])[], aged: readonly Structure[]): Known {
  const units = kinds[0][0].map((aspect, a) => aspect.map((_, i) => {
    const values = kinds.map(seeds => seeds.map(seed => seed[a][i]));
    return Math.max(square(values.map(spread)), spread(values.map(mean)) / 6, 1e-3);
  }));
  const own = kinds.flatMap(seeds => seeds.flatMap((p, i) => seeds.slice(i + 1).map(q => apart(p, q, units)))).sort((a, b) => a - b);
  return { units, one: own[own.length >> 1], trees: [...kinds.flat(), ...aged] };
}
