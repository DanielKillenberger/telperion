/* The thick wood of a sight object (./index): limb segments under a
 * hierarchy of bounding spheres, so a line looks only at the wood near it. */
import type { TreeOutput } from "../browser/core";

type Structure = NonNullable<TreeOutput["structure"]>;
/** Wood of this radius and up, in metres, is a limb; thinner wood hides as
 * leaves do (./crown). */
export const LIMB = 0.05;
/** A query in one buffer, so that no number passed between functions is boxed:
 * the eye, the way from it to the target, the target's radius, and at
 * `LIGHT` the share of the target left in view so far. A ball that an uneven
 * scale stretches has at `AXES` its three half axes squared, and its longest
 * as the radius; a round one has 0 there. The last two are `stretch`'s. */
export type Line = Float64Array;
export const LIGHT = 7, AXES = 8, NUMBERS = 13;
const ALONG = 11;
const ROOT = 0xffffffff;

/** Calls `each` with every wood segment: its two nodes and its radii there. */
export function segments({ values: V, topology: T }: Structure, each: (from: number, to: number, r0: number, r1: number) => void): void {
  for (let i = 0; i < T.length / 3; i++) if (T[3 * i] !== ROOT) each(6 * T[3 * i], 6 * i, V[6 * i + 4], V[6 * i + 3]);
}

/** Floats a node: its sphere, then a segment's start, way, squared length,
 * start radius and radius gained. */
const NODE = 13;
/** The hierarchy, each node before what it holds. `next[i]` is the node after
 * everything under node `i`; a segment's own node holds nothing. */
export interface Limbs { nodes: Float64Array; next: Int32Array }

export function limbs(structure: Structure): Limbs {
  const V = structure.values, all: number[][] = [];
  segments(structure, (p, q, r0, r1) => {
    if (Math.max(r0, r1) < LIMB) return;
    const x = V[q] - V[p], y = V[q + 1] - V[p + 1], z = V[q + 2] - V[p + 2], square = x * x + y * y + z * z;
    all.push([V[p] + x / 2, V[p + 1] + y / 2, V[p + 2] + z / 2, Math.sqrt(square) / 2 + Math.max(r0, r1),
      V[p], V[p + 1], V[p + 2], x, y, z, Math.max(1e-12, square), r0, r1 - r0]);
  });
  const nodes: number[] = [], next: number[] = [];
  const add = (held: number[][]): void => {
    const at = next.push(0) - 1;
    if (held.length === 1) nodes.push(...held[0]);
    else {
      const { sphere, axis } = around(held), half = held.length >> 1;
      nodes.push(...sphere, ...new Array<number>(NODE - 4).fill(0));
      held.sort((a, b) => a[axis] - b[axis]);
      add(held.slice(0, half));
      add(held.slice(half));
    }
    next[at] = next.length;
  };
  if (all.length) add(all);
  return { nodes: Float64Array.from(nodes), next: Int32Array.from(next) };
}

/** A sphere about spheres, and the axis their centres spread along most. */
function around(held: number[][]): { sphere: number[]; axis: number } {
  const lo = [0, 1, 2].map(a => Math.min(...held.map(h => h[a]))), hi = [0, 1, 2].map(a => Math.max(...held.map(h => h[a])));
  const centre = lo.map((l, a) => (l + hi[a]) / 2), spread = lo.map((l, a) => hi[a] - l);
  const reach = Math.max(...held.map(h => Math.hypot(h[0] - centre[0], h[1] - centre[1], h[2] - centre[2]) + h[3]));
  return { sphere: [...centre, reach], axis: spread.indexOf(Math.max(...spread)) };
}

/** The share of a uniform ball below `x`, in radii from its centre. */
const below = (x: number): number => x <= -1 ? 0 : x >= 1 ? 1 : (2 + x * (3 - x * x)) / 4;

/** The share of a stretched ball that the limb at `k` covers, left at `ALONG`
 * of `line`, where `shade` put how far along the line and along the limb the
 * two are closest. It stands apart so that `shade` stays small and fast. */
function stretch(N: Float64Array, k: number, line: Line): void {
  const dx = line[3], dy = line[4], dz = line[5], ax = line[AXES], ay = line[AXES + 1], az = line[AXES + 2], s = line[ALONG], t = line[ALONG + 1];
  const ex = N[k + 7], ey = N[k + 8], ez = N[k + 9], wx = line[0] - N[k + 4] + dx * s - ex * t, wy = line[1] - N[k + 5] + dy * s - ey * t, wz = line[2] - N[k + 6] + dz * s - ez * t;
  const gap = wx * wx + wy * wy + wz * wz, away = Math.sqrt(gap), thick = N[k + 11] + N[k + 12] * t;
  // As wide as it is on the way to the limb. Where the two touch, or past the
  // limb's end, its width square to both the line and the limb counts, past
  // the end the less covered of the two. A limb in the line has no such side.
  let to = gap > 1e-12 ? Math.sqrt((wx * wx * ax + wy * wy * ay + wz * wz * az) / gap) : 0, across = to;
  if (to === 0 || t === 0 || t === 1) {
    const cx = dy * ez - dz * ey, cy = dz * ex - dx * ez, cz = dx * ey - dy * ex, side = cx * cx + cy * cy + cz * cz;
    across = side > 1e-12 * (dx * dx + dy * dy + dz * dz) * N[k + 10] ? Math.sqrt((cx * cx * ax + cy * cy * ay + cz * cz * az) / side) : to || line[6];
    to = to || across;
  }
  const one = 1 / (across * s + 1e-9), two = 1 / (to * s + 1e-9);
  line[ALONG] = Math.min(below((away + thick) * one) - below((away - thick) * one), below((away + thick) * two) - below((away - thick) * two));
}

/** Takes from the light left on `line` the share of the target that the worst
 * limb covers. */
export function shade({ nodes: N, next }: Limbs, line: Line): void {
  const ox = line[0], oy = line[1], oz = line[2], dx = line[3], dy = line[4], dz = line[5], radius = line[6];
  const stretched = line[AXES] > 0;
  const square = dx * dx + dy * dy + dz * dz, inverse = 1 / square, end = next.length;
  // A ball misses the cone where its way off the line, foreshortened by the
  // cone's slope, is more than its radius and the cone's own beside it. A
  // target about as wide as it is far takes a tube of its radius instead.
  const steep = radius * radius * inverse > 0.5, slope = steep ? 1 : 1 - radius * radius * inverse, tube = steep ? radius : 0, opens = radius - tube;
  let worst = 0;
  for (let i = 0; i < end;) {
    const k = i * NODE, x = N[k] - ox, y = N[k + 1] - oy, z = N[k + 2] - oz;
    let u = (x * dx + y * dy + z * dz) * inverse;
    u = u < 0 ? 0 : u > 1 ? 1 : u;
    const nx = x - dx * u, ny = y - dy * u, nz = z - dz * u, reach = N[k + 3] + tube + opens * u;
    if ((nx * nx + ny * ny + nz * nz) * slope > reach * reach) { i = next[i]; continue; }
    if (next[i] !== ++i) continue;
    // Where the line and the segment pass closest: `s` along one, `t` the other.
    const rx = ox - N[k + 4], ry = oy - N[k + 5], rz = oz - N[k + 6], ex = N[k + 7], ey = N[k + 8], ez = N[k + 9], long = N[k + 10];
    const f = ex * rx + ey * ry + ez * rz, c = dx * rx + dy * ry + dz * rz, b = dx * ex + dy * ey + dz * ez, apart = square * long - b * b;
    let s = apart > 1e-12 ? (b * f - c * long) / apart : 0;
    s = s < 0 ? 0 : s > 1 ? 1 : s;
    let t = (b * s + f) / long;
    if (t < 0) { t = 0; s = -c * inverse; } else if (t > 1) { t = 1; s = (b - c) * inverse; }
    s = s < 0 ? 0 : s > 1 ? 1 : s;
    const wx = rx + dx * s - ex * t, wy = ry + dy * s - ey * t, wz = rz + dz * s - ez * t;
    const away = Math.sqrt(wx * wx + wy * wy + wz * wz), thick = N[k + 11] + N[k + 12] * t, wide = 1 / (radius * s + 1e-9);
    let cover = below((away + thick) * wide) - below((away - thick) * wide);
    if (stretched && cover > 0) {
      line[ALONG] = s; line[ALONG + 1] = t;
      stretch(N, k, line);
      cover = line[ALONG];
    }
    if (cover > worst) worst = cover;
    if (worst > 0.999) break;
  }
  line[LIGHT] *= 1 - worst;
}
