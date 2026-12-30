/* The leaves, flowers and fruit a build drew, as the pieces of a crown
 * (./crown). */
import type { TreeOutput } from "../browser/core";
import { LEAF_WORDS, leafTransform, leafWords } from "../browser/leaf";
import { measureLeaf, type LeafMesh } from "./silhouette";

/** What hides in a crown: for each piece a position, its mean silhouette in
 * square metres and how far it reaches in metres. */
export interface Pieces { positions: Float32Array; areas: Float32Array; radii: Float32Array }

export function drawnPieces({ foliage, organ }: Pick<TreeOutput, "foliage" | "organ">): Pieces[] {
  const pieces = foliage ? [placed(foliage, foliage)] : [];
  if (!organ) return pieces;
  // The top bit marks a placement that is a rachis alone and bears no flower.
  const flower = (i: number) => organ.leaves[LEAF_WORDS * i + 2] >>> 31 ? 0 : 1, { positions, development, coords, hinges, scales } = organ;
  if (!development) return [...pieces, placed(organ, organ, flower)];
  if (hinges && scales) {
    // A cone's scales stand with its body, at a size and an opening of their own.
    // A body that outgrew them, or outlasts them, shows as much more as it is larger.
    const scale = (v: number) => !!(hinges[6 * v + 3] || hinges[6 * v + 4] || hinges[6 * v + 5]);
    const own = (cone: boolean) => organ.indices.filter((_, k) => (scale(organ.indices[k - k % 3]) || coords[2 * organ.indices[k - k % 3]] === 2) === cone);
    return [...pieces, placed({ positions, indices: own(false) }, organ, i => flower(i) * (development[i] & 255) / 255),
      placed([0, 0.5, 1].map(open => ({ positions: posed(positions, hinges, open), indices: own(true) })), organ, i => flower(i) * scales[2 * i] / 255, i => scales[2 * i + 1] / 255),
      placed({ positions, indices: organ.indices.filter((_, k) => coords[2 * organ.indices[k - k % 3]] === 2) }, organ, i => flower(i) * Math.sqrt(Math.max(0, (development[i] >>> 8 & 255) ** 2 - scales[2 * i] ** 2)) / 255)];
  }
  // A developing flower's petals and its fruit's skin (coords.x = 2) are drawn
  // at scales of their own, the low two bytes of its word.
  return [...pieces, ...[0, 1].map(part => placed(
    { positions, indices: organ.indices.filter((_, k) => (coords[2 * organ.indices[k - k % 3]] === 2 ? 1 : 0) === part) },
    organ, i => flower(i) * (development[i] >>> 8 * part & 255) / 255,
  ))];
}

/** A cone's vertices with its scales `open`, one being wide (`Element::posed`). */
export function posed(positions: Float32Array, hinges: Float32Array, open: number): Float32Array {
  const out = positions.slice();
  for (let i = 0, h = 0; i < out.length; i += 3, h += 6) {
    const angle = Math.hypot(hinges[h + 3], hinges[h + 4], hinges[h + 5]), turn = angle * (1 - open);
    if (!turn) continue;
    const [kx, ky, kz] = [3, 4, 5].map(k => hinges[h + k] / angle), [x, y, z] = [0, 1, 2].map(k => positions[i + k] - hinges[h + k]);
    const cos = Math.cos(turn), sin = Math.sin(turn), along = (kx * x + ky * y + kz * z) * (1 - cos);
    out[i] = hinges[h] + x * cos + (ky * z - kz * y) * sin + kx * along;
    out[i + 1] = hinges[h + 1] + y * cos + (kz * x - kx * z) * sin + ky * along;
    out[i + 2] = hinges[h + 2] + z * cos + (kx * y - ky * x) * sin + kz * along;
  }
  return out;
}

/** Each placement of a mesh, at `grown(i)` of its own scale; of several, each
 * a pose from shut to open, the one nearest `open(i)`. */
function placed(mesh: LeafMesh | LeafMesh[], { leaves, reference }: Pick<NonNullable<TreeOutput["foliage"]>, "leaves" | "reference">, grown = (_: number) => 1, open = (_: number) => 0): Pieces {
  const count = reference ? leaves.length / LEAF_WORDS : 0, poses = (Array.isArray(mesh) ? mesh : [mesh]).map(measureLeaf);
  const positions = new Float32Array(3 * count), areas = new Float32Array(count), radii = new Float32Array(count);
  for (let i = 0; i < count; i++) {
    const { area, centre: [x, y, z], radius } = poses[Math.round(open(i) * (poses.length - 1))];
    const m = leafTransform(leafWords(leaves, i), reference!), own = grown(i), size = own * Math.hypot(m[0], m[1], m[2]);
    for (let a = 0; a < 3; a++) positions[3 * i + a] = own * (m[a] * x + m[4 + a] * y + m[8 + a] * z) + m[12 + a];
    areas[i] = area * size * size;
    radii[i] = radius * size;
  }
  return { positions, areas, radii };
}
