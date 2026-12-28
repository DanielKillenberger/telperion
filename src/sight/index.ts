/* How much of a target a tree hides from an eye, for a game that asks
 * thousands of times a frame: 0 is hidden, 1 is in the open.
 *
 * A sight object is made once from a built tree's own output and holds two
 * things. What is small (leaves, flowers, fruit, thin wood) is a grid of how
 * much it hides a metre (./crown), and the light left along a line is
 * exp(-sum of density times length), read along the middle line or, where the
 * target is wide beside a cell, along eight rays over it. Limbs of 5 cm radius
 * and up are segments in a hierarchy of spheres (./limbs), each compared with
 * the width of the cone the target fills from the eye; the one that covers
 * most of it counts, so the segments of one limb are not counted twice.
 *
 * A query reads typed arrays and allocates nothing; no Wasm is loaded, so it
 * runs in a page, a worker or Node alike. Wind is not in it: the answer is
 * for the tree at rest, and a tree that is cut or built again needs a new
 * sight object. */
import type { TreeOutput } from "../browser/core";
import { coarser, crown, dim, type Crown } from "./crown";
import { drawnPieces } from "./drawn";
import { HIDDEN } from "./forest";
import { AXES, LIGHT, limbs, NODE, shade, type Limbs, type Line } from "./limbs";
import { shadeStretched } from "./stretched";

export { SightForest } from "./forest";

/** A point: a Three.js `Vector3` is one. */
export interface Point { readonly x: number; readonly y: number; readonly z: number }
/** A rotation as a unit quaternion: a Three.js `Quaternion` is one. */
export interface Rotation extends Point { readonly w: number }
/** What a sight object is made from: the output of a build that asked for
 * `structure` and `foliage`. They are plain arrays that a worker can be sent. */
export type SightTree = Pick<TreeOutput, "structure" | "foliage" | "organ">;
/** Anything that answers for a line: a tree, a placed one, or a forest. */
export interface Seen {
  /** The share, 0 to 1, of a ball of `radius` metres at `target` that is left
   * in view of `eye`. */
  visible(eye: Point, target: Point, radius: number): number;
}
/** What a `SightForest` takes: a placed tree, or a rock or a wall of a game's
 * own. */
export interface SightBlocker extends Seen {
  /** An upright cylinder in the world about all that hides, five finite
   * numbers: its axis' x and z, its foot, its top and its radius. It is read
   * once, when the forest is made, and `visible` is asked only for lines that
   * meet it. */
  bounds(): ArrayLike<number>;
}

/** The line a query is about, in the tree's own space. */
const line: Line = new Float64Array(AXES + 3);

/** One built tree's answers, in its own space. Every instance of the same
 * model shares it. */
export class Sight implements Seen {
  /** An upright cylinder about all that hides: its axis' x and z, its foot,
   * its top and its radius. */
  readonly bounds: Float64Array;
  private readonly coarse: Uint8ClampedArray;
  constructor(private readonly crown: Crown, private readonly limbs: Limbs) {
    this.bounds = around(crown, limbs);
    this.coarse = coarser(crown);
  }

  visible(eye: Point, target: Point, radius: number): number {
    const x = eye.x, y = eye.y, z = eye.z;
    line[0] = x; line[1] = y; line[2] = z;
    line[3] = target.x - x; line[4] = target.y - y; line[5] = target.z - z;
    line[6] = radius;
    return this.through();
  }

  /** The answer for `line`, whose ball is round or stretched. */
  through(stretched = false): number {
    // Zero along an axis would divide by zero; this far off is no distance.
    for (let a = 3; a < 6; a++) if (line[a] === 0) line[a] = 1e-12;
    if (!Number.isFinite(line[0] + line[1] + line[2] + line[3] * line[3] + line[4] * line[4] + line[5] * line[5])) throw RangeError("sight: eye and target are finite points");
    if (!(line[6] >= 0 && line[6] < Infinity)) throw RangeError("sight: radius is a length in metres");
    line[LIGHT] = 1;
    dim(this.crown, this.coarse, line, stretched);
    // What the crown hides, no limb needs to be looked for.
    if (line[LIGHT] <= HIDDEN) return line[LIGHT];
    if (stretched) shadeStretched(this.limbs, line);
    else shade(this.limbs, line);
    return line[LIGHT];
  }
}

/** The cylinder about the crown's filled cells and the limbs' ends. A cell
 * counts with the seven it is one with in the coarser grid, whose
 * half diagonal seen from above is the ball's radius. */
function around({ cell, origin, side, bytes }: Crown, { nodes, next }: Limbs): Float64Array {
  const balls: [number, number, number, number][] = [];
  bytes.forEach((byte, i) => {
    if (byte) balls.push([origin[0] + (i % side[0] | 1) * cell, origin[1] + (Math.floor(i / side[0]) % side[1] | 1) * cell, origin[2] + (Math.floor(i / side[0] / side[1]) | 1) * cell, cell * Math.SQRT2]);
  });
  for (let i = 0, k = 0; i < next.length; i++, k += NODE) if (next[i] === i + 1) for (const t of [0, 1]) {
    balls.push([nodes[k + 4] + t * nodes[k + 7], nodes[k + 5] + t * nodes[k + 8], nodes[k + 6] + t * nodes[k + 9], nodes[k + 11] + t * nodes[k + 12]]);
  }
  const lo = [Infinity, Infinity, Infinity], hi = [-Infinity, -Infinity, -Infinity];
  for (const ball of balls) for (let a = 0; a < 3; a++) {
    lo[a] = Math.min(lo[a], ball[a] - ball[3]);
    hi[a] = Math.max(hi[a], ball[a] + ball[3]);
  }
  if (!balls.length) return new Float64Array(5);
  const x = (lo[0] + hi[0]) / 2, z = (lo[2] + hi[2]) / 2;
  return Float64Array.of(x, z, lo[1], hi[1], balls.reduce((r, b) => Math.max(r, Math.hypot(b[0] - x, b[2] - z) + b[3]), 0));
}

/** The sight object of a tree built with `{ structure: true, foliage: true }`.
 * It counts the leaves, flowers and fruit the build returned, so the answer is
 * for the season the tree was built in. `cells` is how fine the leaf grid is:
 * as many cells as a cube of `cells` a side holds, a byte each. */
export function createSight(tree: SightTree, cells = 64): Sight {
  const { structure, foliage } = tree;
  if (!structure) throw Error("sight: the tree has no structure; build it with { structure: true, foliage: true }");
  if (!foliage) throw Error("sight: the tree has no foliage; build it with { structure: true, foliage: true }");
  if (!Number.isInteger(cells) || cells < 3 || cells > 256) throw RangeError("sight: cells is a whole number from 3 to 256");
  if (!structure.values.every(Number.isFinite)) throw RangeError("sight: the tree's structure has a point that is not finite");
  return new Sight(crown(structure, drawnPieces(tree), cells), limbs(structure));
}

const ORIGIN: Point = { x: 0, y: 0, z: 0 };
const UPRIGHT: Rotation = { x: 0, y: 0, z: 0, w: 1 };

/** A tree where a scene places it, answering in the world's space. It holds
 * the instance's transform and shares the model's sight object. `m` goes from
 * the world to tree space: nine numbers of rotation over scale by rows, the
 * position, the least scale, and the scale along each of the tree's axes. */
export class PlacedSight implements SightBlocker {
  private readonly m = new Float64Array(16);
  constructor(private readonly sight: Sight, position?: Point, rotation?: Rotation, scale?: number | Point) {
    this.set(position, rotation, scale);
  }

  /** Moves the instance. `scale` is a number, or a vector with a scale for
   * each of the tree's own axes: as in an `Object3D`, the tree is scaled first
   * and then turned. */
  set(position: Point = ORIGIN, rotation: Rotation = UPRIGHT, scale: number | Point = 1): this {
    const sx = typeof scale === "number" ? scale : scale.x;
    let sy = typeof scale === "number" ? scale : scale.y, sz = typeof scale === "number" ? scale : scale.z;
    for (const size of [sx, sy, sz]) if (!(size > 0 && size < Infinity)) throw RangeError("sight: an instance's scale is above zero and finite");
    // Parts that differ by a rounding are one scale.
    if (Math.abs(sy - sx) <= 1e-6 * sx && Math.abs(sz - sx) <= 1e-6 * sx) sy = sz = sx;
    if (!Number.isFinite(position.x + position.y + position.z)) throw RangeError("sight: an instance's position is a finite point");
    const { x, y, z, w } = rotation, norm = x * x + y * y + z * z + w * w;
    if (!(Math.abs(norm - 1) < 1e-3)) throw RangeError("sight: an instance's rotation is a unit quaternion");
    const s = 2 / norm, m = this.m;
    m[0] = 1 - s * (y * y + z * z); m[1] = s * (x * y + z * w); m[2] = s * (x * z - y * w);
    m[3] = s * (x * y - z * w); m[4] = 1 - s * (x * x + z * z); m[5] = s * (y * z + x * w);
    m[6] = s * (x * z + y * w); m[7] = s * (y * z - x * w); m[8] = 1 - s * (x * x + y * y);
    for (let i = 0; i < 3; i++) { m[i] /= sx; m[3 + i] /= sy; m[6 + i] /= sz; }
    m[9] = position.x; m[10] = position.y; m[11] = position.z;
    m[12] = Math.min(sx, sy, sz); m[13] = sx; m[14] = sy; m[15] = sz;
    return this;
  }

  visible(eye: Point, target: Point, radius: number): number {
    const m = this.m, x = eye.x - m[9], y = eye.y - m[10], z = eye.z - m[11];
    const dx = target.x - eye.x, dy = target.y - eye.y, dz = target.z - eye.z;
    line[0] = m[0] * x + m[1] * y + m[2] * z; line[1] = m[3] * x + m[4] * y + m[5] * z; line[2] = m[6] * x + m[7] * y + m[8] * z;
    line[3] = m[0] * dx + m[1] * dy + m[2] * dz; line[4] = m[3] * dx + m[4] * dy + m[5] * dz; line[5] = m[6] * dx + m[7] * dy + m[8] * dz;
    line[6] = radius / m[12];
    if (m[13] === m[14] && m[13] === m[15]) return this.sight.through();
    const a = radius / m[13], b = radius / m[14], c = radius / m[15];
    line[AXES] = a * a; line[AXES + 1] = b * b; line[AXES + 2] = c * c;
    return this.sight.through(true);
  }

  /** An upright cylinder in the world about the placed tree, as
   * `Sight.bounds`: exact for a tree that stands and is as wide as it is deep,
   * wider for any other. */
  bounds(): Float64Array {
    const [ax, az, foot, top, reach] = this.sight.bounds, m = this.m, sx = m[13], sy = m[14], sz = m[15], grow = sy * sy;
    const mid = (foot + top) / 2, half = (top - foot) / 2 * grow, across = (sx / sy) ** 2 * ax, along = (sz / sy) ** 2 * az;
    const world = (a: number) => (m[a] * across + m[a + 3] * mid + m[a + 6] * along) * grow + m[a + 9];
    // The axis, half its length, and how far the rim lifts where it leans.
    const x = half * m[3], y = Math.abs(half * m[4]), z = half * m[5], rim = reach * Math.max(sx, sz), lift = y + rim * Math.hypot(m[3], m[5]) * sy;
    return Float64Array.of(world(0), world(2), world(1) - lift, world(1) + lift, rim + Math.hypot(x, z));
  }
}

/** The share of the target left in view through several trees: their answers
 * multiplied, stopping once nothing to speak of is left. */
export function visibleThrough(trees: readonly Seen[], eye: Point, target: Point, radius: number): number {
  let open = 1;
  for (let i = 0; i < trees.length && open > HIDDEN; i++) open *= trees[i].visible(eye, target, radius);
  return open;
}
