/* A whole stand's answer (./index): the placed trees, and what else a game
 * says hides, in a flat grid over the ground, so a line looks only at the
 * trees it passes. */
import type { PlacedSight, Point, Seen, SightBlocker } from "./index";

/** The share below which a target is as good as hidden. */
export const HIDDEN = 1e-3;

/** Numbers a tree: `SightBlocker.bounds`. */
const TREE = 5;

/** Many placed trees as one, and anything else that answers as they do. They
 * are read once: a tree added, removed or moved needs a new forest, which
 * copies no tree and is quick to make. */
export class SightForest<Tree extends SightBlocker = PlacedSight> implements Seen {
  /** The trees in the order of their cells, and each one's bounds. */
  private readonly trees: Tree[] = [];
  private readonly bounds: Float64Array;
  /** Where each cell's trees start; one more marks the end. */
  private readonly start: Uint32Array;
  private readonly cell: number;
  private readonly x: number;
  private readonly z: number;
  private readonly wide: number;
  private readonly deep: number;
  /** The widest tree's radius: how far from a line a tree's axis may stand. */
  private readonly reach: number;

  /** An empty one takes placed trees, as a variable to fill later expects. */
  constructor(none: readonly []);
  constructor(trees: readonly Tree[]);
  constructor(trees: readonly Tree[]) {
    const all = trees.map(tree => {
      // Copied at once: a game may hand out one buffer again and again.
      const b = tree.bounds(), own = [b[0], b[1], b[2], b[3], b[4]];
      if (!own.every(Number.isFinite)) throw RangeError("sight: the bounds of what a forest holds are five finite numbers");
      return own;
    }), of = (a: number) => all.map(b => b[a]);
    const least = (v: number[]) => v.reduce((a, b) => Math.min(a, b), Infinity), most = (v: number[]) => v.reduce((a, b) => Math.max(a, b), 0);
    this.x = least(of(0)); this.z = least(of(1)); this.reach = most(of(4));
    const x = most(all.map(b => b[0] - this.x)), z = most(all.map(b => b[1] - this.z)), mean = of(4).reduce((a, b) => a + b, 0) / all.length;
    // A mean crown a cell, and no more than some two cells a tree however far apart they stand.
    this.cell = Math.max(2 * mean, Math.sqrt(x * z / all.length), (x + z) / all.length, 1e-6);
    this.wide = all.length && Math.floor(x / this.cell) + 1;
    this.deep = all.length && Math.floor(z / this.cell) + 1;
    this.start = new Uint32Array(this.wide * this.deep + 1);
    const cell = all.map(b => Math.floor((b[0] - this.x) / this.cell) + this.wide * Math.floor((b[1] - this.z) / this.cell));
    for (const c of cell) this.start[c + 1]++;
    for (let c = 1; c < this.start.length; c++) this.start[c] += this.start[c - 1];
    this.bounds = new Float64Array(TREE * all.length);
    const order = all.map((_, i) => i).sort((a, b) => cell[a] - cell[b]);
    order.forEach((i, k) => { this.trees.push(trees[i]); this.bounds.set(all[i], TREE * k); });
  }

  /** The answers of the trees the line meets, multiplied, stopping once
   * nothing to speak of is left. */
  visible(eye: Point, target: Point, radius: number): number {
    return this.walk(eye, target, radius);
  }

  /** Calls `visit` with each tree whose bounds the line meets, in no set
   * order, until it returns false. */
  each(eye: Point, target: Point, radius: number, visit: (tree: Tree) => boolean | void): void {
    this.walk(eye, target, radius, visit);
  }

  private walk(eye: Point, target: Point, radius: number, visit?: (tree: Tree) => boolean | void): number {
    const ox = eye.x, oy = eye.y, oz = eye.z, dx = target.x - ox, dy = target.y - oy, dz = target.z - oz;
    if (!Number.isFinite(ox + oy + oz + dx * dx + dy * dy + dz * dz)) throw RangeError("sight: eye and target are finite points");
    if (!(radius >= 0 && radius < Infinity)) throw RangeError("sight: radius is a length in metres");
    const { bounds: B, start, cell, wide, deep } = this, level = dx * dx + dz * dz, upright = level === 0, inverse = upright ? 1 : 1 / level, reach = this.reach + radius;
    const low = Math.min(oy, oy + dy) - radius, high = Math.max(oy, oy + dy) + radius;
    // The grid's own space: every row the line passes within `reach` of, and
    // of each the cells beside the part of the line that does.
    const gx = ox - this.x, gz = oz - this.z, rows = Math.min(deep - 1, Math.floor((Math.max(gz, gz + dz) + reach) / cell));
    let open = 1;
    for (let row = Math.max(0, Math.floor((Math.min(gz, gz + dz) - reach) / cell)); row <= rows; row++) {
      let from = 0, to = 1;
      if (Math.abs(dz) > 1e-9) {
        const a = (row * cell - reach - gz) / dz, b = ((row + 1) * cell + reach - gz) / dz;
        from = Math.max(0, Math.min(a, b)); to = Math.min(1, Math.max(a, b));
      }
      const a = gx + dx * from, b = gx + dx * to;
      const first = Math.max(0, Math.floor((Math.min(a, b) - reach) / cell)), last = Math.min(wide - 1, Math.floor((Math.max(a, b) + reach) / cell));
      if (first > last) continue;
      const end = start[row * wide + last + 1];
      for (let i = start[row * wide + first], k = i * TREE; i < end; i++, k += TREE) {
        const x = B[k] - ox, z = B[k + 1] - oz, u = (x * dx + z * dz) * inverse;
        const nx = x - dx * u, nz = z - dz * u, near = B[k + 4] + radius, apart = near * near - nx * nx - nz * nz;
        if (apart < 0 || B[k + 2] > high || B[k + 3] < low) continue;
        // The part of the line over the tree's circle, all of an upright one,
        // and its two heights.
        const half = upright ? 1 : Math.sqrt(apart * inverse), enters = Math.max(0, u - half), leaves = Math.min(1, u + half);
        if (enters > leaves) continue;
        const one = oy + dy * enters, two = oy + dy * leaves;
        if (Math.max(one, two) + radius < B[k + 2] || Math.min(one, two) - radius > B[k + 3]) continue;
        if (visit) {
          if (visit(this.trees[i]) === false) return open;
        } else {
          open *= this.trees[i].visible(eye, target, radius);
          if (open < HIDDEN) return open;
        }
      }
    }
    return open;
  }
}
