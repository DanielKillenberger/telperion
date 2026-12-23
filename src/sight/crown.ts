/* The leaves, flowers, fruit and thin wood of a sight object (./index): a
 * grid of how much they hide a metre of the way, one byte a cell. */
import type { LeafMask, TreeOutput } from "../browser/core";
import { LEAF_WORDS, leafTransform, leafWords } from "../browser/leaf";
import { LIGHT, LIMB, segments, type Line } from "./limbs";
import { silhouette } from "./silhouette";

type Structure = NonNullable<TreeOutput["structure"]>;
type Organ = NonNullable<TreeOutput["organ"]>;
/** One mesh the tree draws at many placements, the leaves' or the flowers'. */
type Drawn = Pick<Organ, "positions" | "indices" | "leaves" | "development" | "coords"> & {
  reference: Organ["reference"] | null; mask?: LeafMask | null;
};
/** `side` cells of `cell` metres from `origin`; cell (i, j, k) is at `i +
 * side[0] * (j + side[1] * k)`. A cell's byte is an entry of `density`, the
 * silhouette it holds over its volume, which is what it hides a metre. */
export interface Crown { cell: number; origin: Float64Array; side: Int32Array; bytes: Uint8Array; density: Float64Array }

export function crown({ structure, foliage, organ }: { structure: Structure; foliage: Drawn; organ?: Drawn }, cells: number): Crown {
  const held = [thinWood(structure), ...placed(foliage), ...(organ ? placed(organ) : [])];
  const lo = [Infinity, Infinity, Infinity], hi = [-Infinity, -Infinity, -Infinity];
  for (const h of held) for (let i = 0; i < h.length; i += 4) for (let a = 0; a < 3; a++) {
    if (h[i + a] < lo[a]) lo[a] = h[i + a];
    if (h[i + a] > hi[a]) hi[a] = h[i + a];
  }
  const long = Math.max(...hi.map((h, a) => h - lo[a]));
  // No leaf and no thin wood: an empty grid no line meets.
  if (!(long >= 0)) return { cell: 1, origin: new Float64Array(3), side: new Int32Array(3), bytes: new Uint8Array(0), density: new Float64Array(256) };
  const cell = Math.max(long, 1e-6) / (cells - 0.001), side = Int32Array.from(hi, (h, a) => Math.floor((h - lo[a]) / cell) + 1);
  const total = new Float64Array(side[0] * side[1] * side[2]);
  const at = (h: Float64Array, i: number, a: number) => Math.floor((h[i + a] - lo[a]) / cell);
  for (const h of held) for (let i = 0; i < h.length; i += 4) total[at(h, i, 0) + side[0] * (at(h, i, 1) + side[1] * at(h, i, 2))] += h[i + 3] / cell ** 3;
  const peak = total.reduce((a, b) => Math.max(a, b), 0);
  // The root spends the byte's steps on the thin cells, where they show.
  return {
    cell, origin: Float64Array.from(lo), side,
    bytes: Uint8Array.from(total, d => Math.round(255 * Math.sqrt(d / peak))),
    density: Float64Array.from({ length: 256 }, (_, i) => peak * (i / 255) ** 2),
  };
}

/** Each placement of a mesh as its silhouette's centre and area. A developing
 * flower's petals and its fruit's skin (coords.x = 2) are drawn at scales of
 * their own, the low two bytes of its word, so each is a mesh of its own here. */
function placed({ positions, indices, mask = null, leaves, reference, development, coords }: Drawn): Float64Array[] {
  const count = leaves.length / LEAF_WORDS;
  if (!count || !reference) return [];
  const parts = development && coords ? [0, 1].map(part => indices.filter((_, k) => (coords[2 * indices[k - k % 3]] === 2 ? 1 : 0) === part)) : [indices];
  return parts.flatMap((part, p) => {
    const { area, centre: [x, y, z] } = silhouette({ positions, indices: part, mask });
    if (!area) return [];
    const out = new Float64Array(4 * count);
    for (let i = 0; i < count; i++) {
      const m = leafTransform(leafWords(leaves, i), reference), grown = development ? (development[i] >>> 8 * p & 255) / 255 : 1;
      for (let a = 0; a < 3; a++) out[4 * i + a] = grown * (m[a] * x + m[4 + a] * y + m[8 + a] * z) + m[12 + a];
      out[4 * i + 3] = area * grown * grown * (m[0] * m[0] + m[1] * m[1] + m[2] * m[2]);
    }
    return [out];
  });
}

/** Each segment of wood too thin to be a limb. A round body's mean silhouette
 * is a quarter of its surface (Cauchy). */
function thinWood(structure: Structure): Float64Array {
  const V = structure.values, out: number[] = [];
  segments(structure, (p, q, r0, r1) => {
    if (Math.max(r0, r1) >= LIMB) return;
    const long = Math.hypot(V[q] - V[p], V[q + 1] - V[p + 1], V[q + 2] - V[p + 2]);
    out.push((V[p] + V[q]) / 2, (V[p + 1] + V[q + 1]) / 2, (V[p + 2] + V[q + 2]) / 2, Math.PI / 4 * (r0 + r1) * long);
  });
  return Float64Array.from(out);
}

/** Takes from the light left on `line` what the crown hides, read once in
 * each layer of cells across the axis the line runs along most. */
export function dim({ cell, origin, side, bytes, density }: Crown, line: Line): void {
  let dx = line[3], dy = line[4], dz = line[5];
  const long = Math.sqrt(dx * dx + dy * dy + dz * dz), x = (line[0] - origin[0]) / cell, y = (line[1] - origin[1]) / cell, z = (line[2] - origin[2]) / cell;
  dx /= cell; dy /= cell; dz /= cell;
  const wide = side[0], tall = side[1], deep = side[2], ix = 1 / dx, iy = 1 / dy, iz = 1 / dz;
  // The edge a hair inside, so that no rounding reads the next row.
  const x0 = -x * ix, x1 = (wide - 1e-6 - x) * ix, y0 = -y * iy, y1 = (tall - 1e-6 - y) * iy, z0 = -z * iz, z1 = (deep - 1e-6 - z) * iz;
  const from = Math.max(0, Math.min(x0, x1), Math.min(y0, y1), Math.min(z0, z1)), to = Math.min(1, Math.max(x0, x1), Math.max(y0, y1), Math.max(z0, z1));
  if (!(from < to)) return;
  const steps = Math.ceil((to - from) * Math.max(Math.abs(dx), Math.abs(dy), Math.abs(dz))), step = (to - from) / steps;
  dx *= step; dy *= step; dz *= step;
  const first = from / step + 0.5;
  let px = x + dx * first, py = y + dy * first, pz = z + dz * first, sum = 0;
  for (let i = 0; i < steps; i++) {
    sum += density[bytes[(px | 0) + wide * ((py | 0) + tall * (pz | 0))]];
    px += dx; py += dy; pz += dz;
  }
  line[LIGHT] *= Math.exp(-sum * step * long);
}
