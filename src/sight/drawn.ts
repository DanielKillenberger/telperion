/* The leaves, flowers and fruit a build drew, as the pieces of a crown
 * (./crown), read as a game's own are (./silhouette). */
import type { LeafMask, TreeOutput } from "../browser/core";
import { LEAF_WORDS, leafTransform, leafWords } from "../browser/leaf";
import { placedPieces, type Pieces } from "./silhouette";

type Organ = NonNullable<TreeOutput["organ"]>;
/** One mesh the tree draws at many placements, the leaves' or the flowers'. */
type Drawn = Pick<Organ, "positions" | "indices" | "leaves" | "development" | "coords"> & {
  reference: Organ["reference"] | null; mask?: LeafMask | null;
};

/** Each placement of a drawn mesh. A developing flower's petals and its
 * fruit's skin (coords.x = 2) are drawn at scales of their own, the low two
 * bytes of its word, so each is a mesh of its own here. */
export function drawnPieces({ positions, indices, mask, leaves, reference, development, coords }: Drawn): Pieces[] {
  const count = leaves.length / LEAF_WORDS;
  if (!count || !reference) return [];
  const alpha = mask ? { width: mask.edge, height: mask.edge, data: mask.texels } : undefined;
  const parts = development && coords ? [0, 1].map(part => indices.filter((_, k) => (coords[2 * indices[k - k % 3]] === 2 ? 1 : 0) === part)) : [indices];
  return parts.map((part, p) => placedPieces({ positions, indices: part, uv: mask?.uv, alpha }, count, i => {
    const m = leafTransform(leafWords(leaves, i), reference);
    if (development) for (let k = 0; k < 12; k++) m[k] *= (development[i] >>> 8 * p & 255) / 255;
    return m;
  }));
}
