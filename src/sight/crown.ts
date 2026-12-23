/* What is small in a sight object (./index), leaves, flowers, fruit and thin
 * wood: a grid of how much they hide a metre of the way, one byte a cell. */
import type { TreeOutput } from "../browser/core";
import { LIGHT, LIMB, segments, type Line } from "./limbs";
import type { Pieces } from "./silhouette";

type Structure = NonNullable<TreeOutput["structure"]>;
/** `side` cells of `cell` metres from `origin`; cell (i, j, k) is at `i +
 * side[0] * (j + side[1] * k)`. A cell's byte is an entry of `density`, the
 * silhouette it holds over its volume, which is what it hides a metre. */
export interface Crown { cell: number; origin: Float64Array; side: Int32Array; bytes: Uint8Array; density: Float64Array }

export function crown(structure: Structure, leaves: readonly Pieces[], cells: number): Crown {
  const held = [thinWood(structure), ...leaves];
  const lo = [Infinity, Infinity, Infinity], hi = [-Infinity, -Infinity, -Infinity];
  for (const { positions: P, areas, radii } of held) {
    if (P.length !== 3 * areas.length || radii.length !== areas.length) throw RangeError("sight: leaves have a position, an area and a radius a piece");
    for (let i = 0; i < areas.length; i++) {
      if (!(areas[i] >= 0 && radii[i] >= 0 && Number.isFinite(P[3 * i] + P[3 * i + 1] + P[3 * i + 2] + areas[i] + radii[i]))) throw RangeError("sight: a leaf's position, area and radius are finite, and no area or radius is below zero");
      if (areas[i]) for (let a = 0; a < 3; a++) {
        lo[a] = Math.min(lo[a], P[3 * i + a] - radii[i]);
        hi[a] = Math.max(hi[a], P[3 * i + a] + radii[i]);
      }
    }
  }
  const long = Math.max(...hi.map((h, a) => h - lo[a]));
  // No leaf and no thin wood: an empty grid no line meets.
  if (!(long >= 0)) return { cell: 1, origin: new Float64Array(3), side: new Int32Array(3), bytes: new Uint8Array(0), density: new Float64Array(256) };
  // As many cells as a cube of `cells` a side holds, over the crown's own box;
  // a pole's cells are held to twice `cells` along it.
  const volume = hi.reduce((v, h, a) => v * (h - lo[a]), 1), cell = Math.max(Math.cbrt(volume), long / 2, 1e-6) / cells;
  const side = Int32Array.from(hi, (h, a) => Math.floor((h - lo[a]) / cell) + 1);
  const total = new Float64Array(side[0] * side[1] * side[2]);
  for (const { positions: P, areas, radii } of held) for (let i = 0; i < areas.length; i++) {
    if (areas[i]) spread(total, side, (P[3 * i] - lo[0]) / cell, (P[3 * i + 1] - lo[1]) / cell, (P[3 * i + 2] - lo[2]) / cell, radii[i] / cell, areas[i] / cell ** 3);
  }
  const peak = total.reduce((a, b) => Math.max(a, b), 0);
  // The root spends the byte's steps on the thin cells, where they show.
  return {
    cell, origin: Float64Array.from(lo), side,
    bytes: Uint8Array.from(total, d => Math.round(255 * Math.sqrt(d / peak))),
    density: Float64Array.from({ length: 256 }, (_, i) => peak * (i / 255) ** 2),
  };
}

/** Adds `amount` about a point, all in cells: to the one cell of a piece that
 * reaches no further than a cell, else to every cell whose middle the piece
 * reaches, less towards its rim. */
function spread(total: Float64Array, side: Int32Array, x: number, y: number, z: number, radius: number, amount: number): void {
  const wide = side[0], tall = side[1];
  if (radius <= 1) {
    total[Math.floor(x) + wide * (Math.floor(y) + tall * Math.floor(z))] += amount;
    return;
  }
  const from = (at: number) => Math.max(0, Math.floor(at - radius)), to = (at: number, a: number) => Math.min(side[a] - 1, Math.floor(at + radius));
  const each = (add: (cell: number, weight: number) => void) => {
    for (let k = from(z); k <= to(z, 2); k++) for (let j = from(y); j <= to(y, 1); j++) for (let i = from(x); i <= to(x, 0); i++) {
      const weight = 1 - Math.hypot(i + 0.5 - x, j + 0.5 - y, k + 0.5 - z) / radius;
      if (weight > 0) add(i + wide * (j + tall * k), weight);
    }
  };
  let sum = 0;
  each((_, weight) => { sum += weight; });
  each((cell, weight) => { total[cell] += amount * weight / sum; });
}

/** Each segment of wood too thin to be a limb. A round body's mean silhouette
 * is a quarter of its surface (Cauchy). */
function thinWood(structure: Structure): Pieces {
  const V = structure.values, positions: number[] = [], areas: number[] = [], radii: number[] = [];
  segments(structure, (p, q, r0, r1) => {
    if (Math.max(r0, r1) >= LIMB) return;
    const long = Math.hypot(V[q] - V[p], V[q + 1] - V[p + 1], V[q + 2] - V[p + 2]);
    positions.push((V[p] + V[q]) / 2, (V[p + 1] + V[q + 1]) / 2, (V[p + 2] + V[q + 2]) / 2);
    areas.push(Math.PI / 4 * (r0 + r1) * long);
    radii.push(long / 2);
  });
  return { positions, areas, radii };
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
