/* What is small in a sight object (./index), leaves, flowers, fruit and thin
 * wood: a grid of how much they hide a metre of the way, one byte a cell, and
 * a coarser one for a target as wide as several cells. */
import type { TreeOutput } from "../browser/core";
import { AXES, LIGHT, LIMB, segments, type Line } from "./limbs";
import type { Pieces } from "./drawn";

type Structure = NonNullable<TreeOutput["structure"]>;
/** `side` cells of `cell` metres from `origin`; cell (i, j, k) is at `i +
 * side[0] * (j + side[1] * k)`. A cell's byte is an entry of `density`, the
 * silhouette it holds over its volume, which is what it hides a metre: entry i
 * of 256 is (i / 255)² of the greatest. */
export interface Crown { cell: number; origin: Float64Array; side: Int32Array; bytes: Uint8Array; density: Float64Array }

export function crown(structure: Structure, leaves: readonly Pieces[], cells: number): Crown {
  const held = [thinWood(structure), ...leaves];
  const lo = [Infinity, Infinity, Infinity], hi = [-Infinity, -Infinity, -Infinity];
  for (const { positions: P, areas, radii } of held) {
    for (let i = 0; i < areas.length; i++) if (areas[i]) for (let a = 0; a < 3; a++) {
      lo[a] = Math.min(lo[a], P[3 * i + a] - radii[i]);
      hi[a] = Math.max(hi[a], P[3 * i + a] + radii[i]);
    }
  }
  const long = Math.max(...hi.map((h, a) => h - lo[a]));
  if (!(long < Infinity)) throw RangeError("sight: the tree's foliage has a point that is not finite");
  // No leaf and no thin wood: an empty grid no line meets.
  if (!(long >= 0)) return { cell: 1, origin: new Float64Array(3), side: new Int32Array(3), bytes: new Uint8Array(0), density: new Float64Array(256) };
  // As many cells as a cube of `cells` a side holds, over the crown's own box;
  // a pole's cells are held to twice `cells` along it.
  const volume = hi.reduce((v, h, a) => v * (h - lo[a]), 1), cell = Math.max(Math.cbrt(volume), long / 2, 1e-6) / cells;
  const side = Int32Array.from(hi, (h, a) => Math.floor((h - lo[a]) / cell) + 1);
  // Each cell is filled as eight, so that leaves which crowd in a part of it
  // leave the rest of it open. A piece wider than a cell fills whole ones.
  const eighths = side.map(n => 2 * n), small = cell / 2, wide = new Float64Array(side[0] * side[1] * side[2]), total = new Float32Array(8 * wide.length);
  for (const { positions: P, areas, radii } of held) for (let i = 0; i < areas.length; i++) if (areas[i]) {
    const [into, sides, size] = radii[i] > cell ? [wide, side, cell] as const : [total, eighths, small] as const;
    spread(into, sides, (P[3 * i] - lo[0]) / size, (P[3 * i + 1] - lo[1]) / size, (P[3 * i + 2] - lo[2]) / size, radii[i] / size, areas[i] / size ** 3);
  }
  let peak = 0;
  for (let z = 0, i = 0; z < eighths[2]; z++) for (let y = 0; y < eighths[1]; y++) for (let x = 0; x < eighths[0]; x++, i++) {
    total[i] += wide[(x >> 1) + side[0] * ((y >> 1) + side[1] * (z >> 1))];
    if (total[i] > peak) peak = total[i];
  }
  return {
    cell, origin: Float64Array.from(lo), side,
    // The root spends the byte's steps on the thin cells, where they show.
    bytes: Uint8Array.from(asOne(eighths, small, i => total[i]), d => Math.round(255 * Math.sqrt(Math.min(1, d / peak)))),
    density: Float64Array.from({ length: 256 }, (_, i) => peak * (i / 255) ** 2),
  };
}

/** The densities in cells twice as large. Eight cells as one let through what
 * they do on average: leaves that crowd in one leave the others open, so that
 * is more than their mean density would. Eight dark ones let nothing through,
 * which no density says: theirs is infinite. */
function asOne([wide, tall, deep]: Int32Array, cell: number, density: (cell: number) => number): Float64Array {
  const row = (wide + 1) >> 1, rows = (tall + 1) >> 1, shut = new Float64Array(row * rows * ((deep + 1) >> 1));
  for (let z = 0, i = 0; z < deep; z++) for (let y = 0; y < tall; y++) for (let x = 0; x < wide; x++, i++) {
    const d = density(i);
    if (d) shut[(x >> 1) + row * ((y >> 1) + rows * (z >> 1))] -= Math.expm1(-cell * d) / 8;
  }
  return shut.map(s => -Math.log1p(-s) / cell);
}

/** The crown's bytes in cells twice as large. */
export function coarser({ cell, side, bytes, density }: Crown): Uint8ClampedArray {
  return Uint8ClampedArray.from(asOne(side, cell, i => density[bytes[i]]), d => 255 * Math.sqrt(d / density[255]));
}

/** Adds `amount` about a point, all in cells: to the one cell of a piece that
 * reaches no further than a cell, else to every cell whose middle the piece
 * reaches, less towards its rim. */
function spread(total: Float64Array | Float32Array, side: Int32Array, x: number, y: number, z: number, radius: number, amount: number): void {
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
  return { positions: Float32Array.from(positions), areas: Float32Array.from(areas), radii: Float32Array.from(radii) };
}

/** The most cells the cone's half width may span for its middle line to stand
 * for it. */
const WIDE = 1.5;
/** Eight rays through a ball, two numbers each, spread evenly over the disc it
 * shows, each a golden angle on from the last. */
const MANY = 8;
const RAYS = Float64Array.from({ length: 2 * MANY }, (_, i) => Math.sqrt(((i >> 1) + 0.5) / MANY) * (i % 2 ? Math.sin : Math.cos)(Math.PI * (3 - Math.sqrt(5)) * (i >> 1) + 0.2));
/** `exp(-i / 128)`: a call of `Math.exp` a ray costs more than its reads. */
const LEFT = Float64Array.from({ length: 1025 }, (_, i) => i < 1024 ? Math.exp(-i / 128) : 0);

/** Takes from the light left on `line` what the crown hides. Where the target's
 * cone leaves the crown no wider than a few cells, the middle line is read,
 * once in each layer of cells across the axis it runs along most. A wider one
 * is read along `RAYS`, for a gap or a clump on the middle line says little
 * about the rest: each reads every fourth layer of the coarse cells from a
 * start of its own, so that all read a little less than one line does. */
export function dim({ cell, origin, side, bytes, density }: Crown, coarse: Uint8ClampedArray, line: Line, stretched: boolean): void {
  let dx = line[3], dy = line[4], dz = line[5];
  const long = Math.sqrt(dx * dx + dy * dy + dz * dz), x = (line[0] - origin[0]) / cell, y = (line[1] - origin[1]) / cell, z = (line[2] - origin[2]) / cell;
  dx /= cell; dy /= cell; dz /= cell;
  const wide = side[0], tall = side[1], deep = side[2], ix = 1 / dx, iy = 1 / dy, iz = 1 / dz;
  // The edge a hair inside, so that no rounding reads the next row.
  const x0 = -x * ix, x1 = (wide - 1e-6 - x) * ix, y0 = -y * iy, y1 = (tall - 1e-6 - y) * iy, z0 = -z * iz, z1 = (deep - 1e-6 - z) * iz;
  const from = Math.max(0, Math.min(x0, x1), Math.min(y0, y1), Math.min(z0, z1)), to = Math.min(1, Math.max(x0, x1), Math.max(y0, y1), Math.max(z0, z1));
  if (!(from < to)) return;
  const layers = (to - from) * Math.max(Math.abs(dx), Math.abs(dy), Math.abs(dz)), broad = line[6] * to > WIDE * cell;
  const steps = Math.ceil(broad ? layers / MANY : layers), step = (to - from) / steps;
  if (!broad) {
    dx *= step; dy *= step; dz *= step;
    const first = from / step + 0.5;
    let px = x + dx * first, py = y + dy * first, pz = z + dz * first, sum = 0;
    for (let i = 0; i < steps; i++) {
      sum += density[bytes[(px | 0) + wide * ((py | 0) + tall * (pz | 0))]];
      px += dx; py += dy; pz += dz;
    }
    line[LIGHT] *= Math.exp(-sum * step * long);
    return;
  }
  // Two ways square to the line where the ball is round, one of them level.
  const a = (stretched ? Math.sqrt(line[AXES]) : line[6]) / cell, b = stretched ? Math.sqrt(line[AXES + 1]) / cell : a, c = stretched ? Math.sqrt(line[AXES + 2]) / cell : a;
  const ox = dx / a, oy = dy / b, oz = dz / c, flat = Math.sqrt(ox * ox + oz * oz) + 1e-30, level = 1 / flat, whole = level / Math.sqrt(flat * flat + oy * oy);
  const ux = -a * oz * level, uz = c * ox * level, vx = -a * oy * ox * whole, vy = b * flat * flat * whole, vz = -c * oy * oz * whole;
  const row = (wide + 1) >> 1, rows = (tall + 1) >> 1, last = (deep + 1) >> 1, half = step / 2, scale = 128 * step * long;
  let open = 0;
  for (let ray = 0; ray < 2 * MANY; ray += 2) {
    const p = RAYS[ray], q = RAYS[ray + 1], first = from + step * (ray + 1) / (2 * MANY), ex = dx + p * ux + q * vx, ey = dy + q * vy, ez = dz + p * uz + q * vz;
    let px = (x + ex * first) / 2, py = (y + ey * first) / 2, pz = (z + ez * first) / 2, sum = 0;
    for (let n = 0; n < steps; n++) {
      const i = px | 0, j = py | 0, k = pz | 0;
      if (px >= 0 && py >= 0 && pz >= 0 && i < row && j < rows && k < last) sum += density[coarse[i + row * (j + rows * k)]];
      px += ex * half; py += ey * half; pz += ez * half;
    }
    open += LEFT[Math.min(1024, sum * scale + 0.5) | 0];
  }
  line[LIGHT] *= open / MANY;
}
