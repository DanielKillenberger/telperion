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
  const flower = (i: number) => organ.leaves[LEAF_WORDS * i + 2] >>> 31 ? 0 : 1, { positions, development, coords } = organ;
  if (!development) return [...pieces, placed(organ, organ, flower)];
  // A developing flower's petals and its fruit's skin (coords.x = 2) are drawn
  // at scales of their own, the low two bytes of its word.
  return [...pieces, ...[0, 1].map(part => placed(
    { positions, indices: organ.indices.filter((_, k) => (coords[2 * organ.indices[k - k % 3]] === 2 ? 1 : 0) === part) },
    organ, i => flower(i) * (development[i] >>> 8 * part & 255) / 255,
  ))];
}

/** Each placement of a mesh, at `grown(i)` of its own scale. */
function placed(mesh: LeafMesh, { leaves, reference }: Pick<NonNullable<TreeOutput["foliage"]>, "leaves" | "reference">, grown = (_: number) => 1): Pieces {
  const count = reference ? leaves.length / LEAF_WORDS : 0, { area, centre: [x, y, z], radius } = measureLeaf(mesh);
  const positions = new Float32Array(3 * count), areas = new Float32Array(count), radii = new Float32Array(count);
  for (let i = 0; i < count; i++) {
    const m = leafTransform(leafWords(leaves, i), reference!), own = grown(i), size = own * Math.hypot(m[0], m[1], m[2]);
    for (let a = 0; a < 3; a++) positions[3 * i + a] = own * (m[a] * x + m[4 + a] * y + m[8 + a] * z) + m[12 + a];
    areas[i] = area * size * size;
    radii[i] = radius * size;
  }
  return { positions, areas, radii };
}
