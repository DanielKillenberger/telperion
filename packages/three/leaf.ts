/* A leaf up close: its veins, its mottle, the wax or the felt of either face,
 * from the two maps `./surface` bakes and the reference renderer's own maths
 * (`tree_leaf` of `./light.generated`). A leaf's place on its blade is its
 * `aAlong`; a leaf without one takes the maps' means, so its colour holds. */
import type { ElementLevel } from "telperion";
import type { Surface } from "./surface";

/** The leaves' maps, and the share of a blade its coloured margin covers. */
export interface Blade extends Surface { margin: number }
export const leafUniforms = ({ maps: [a, b], shown, margin }: Blade) => ({ leaf_atlas_a: a, leaf_atlas_b: b, leafShown: shown, leafMargin: { value: margin } });

/** Before the fragment stage. */
export const LEAF_DECLARED = /* glsl */ `
uniform sampler2D leaf_atlas_a, leaf_atlas_b;
uniform float leafShown, leafMargin;
`;
/** After `normal_fragment_maps`: the leaf's colour, roughness, normal, the
 * light it mirrors and how thick it stands to the light behind it. */
export const LEAF_FRAGMENT = /* glsl */ `
if (leafShown > 0.0 && vShade.y > 0.75) {
vec2 leafAt = vec2(vAlong.x, 0.5 + 0.5 * vAlong.y), leafStep = fwidth(vAlong.xy);
float leafFar = leafStep.x + leafStep.y == 0.0 ? 16.0 : 0.0;
vec4 leafShape = texture2D(leaf_atlas_a, leafAt, leafFar);
mat4 leaf = tree_leaf(treeFront, vAlong.xy, leafShape, texture2D(leaf_atlas_b, leafAt, leafFar), normal, -vViewPosition, normalize(vViewPosition),
treeLeaf, treeLeafBack, vShade.zw, treeVariation, treeBlade, treeEdge, leafMargin, treeTissue.zw, vShade.x);
diffuseColor.rgb = mix(diffuseColor.rgb, treeDye * leaf[0].rgb, leafShown);
roughnessFactor = mix(roughnessFactor, leaf[0].a, leafShown);
normal = normalize(mix(normal, leaf[1].xyz, leafShown));
treeMirror = mix(treeMirror, max(leaf[1].w, 1e-4), leafShown);
treeSheen = mix(treeSheen, leaf[2].x, leafShown);
treeThick = mix(treeThick, leafShape.w / max(1.0 - leafShape.w, 0.004), leafShown);
}
`;

/** What each further blade of one placement adds to its two draws: the steps
 * that spread any count of points evenly over the square. */
export const BLADE_STEP = [0.7548776662, 0.5698402910] as const;

/** `aAlong` of a mesh: each vertex's place on its blade, and which blade of the
 * mesh it is on, plus a quarter of what `flat` says of a coarser level's blade
 * (`TreeOutput.foliage.blades`). A blade's vertices stand together, apart from the next one's. */
export function bladed(coords: Float32Array, indices: ArrayLike<number>, flat?: Uint8Array): Float32Array {
  const along = new Float32Array(coords.length / 2 * 3), starts = [0];
  let last = -1;
  for (let i = 0; i < indices.length; i += 3) {
    const [a, b, c] = [indices[i], indices[i + 1], indices[i + 2]];
    if (last >= 0 && Math.min(a, b, c) > last) starts.push(last + 1);
    last = Math.max(last, a, b, c);
  }
  for (let v = 0, blade = 0; v < along.length / 3; v++) {
    if (v >= starts[blade + 1]) blade++;
    along.set([coords[2 * v], coords[2 * v + 1], blade + (flat?.[v] ?? 0) / 4], 3 * v);
  }
  return along;
}

/** A coarser level's triangles, and those of the stalk that stand behind the
 * finest level in `indices`: a stalk has no coarser level of its own. */
export function withStalk(level: Uint32Array, indices: Uint32Array, levels: readonly ElementLevel[]): Uint32Array {
  const stalk = indices.subarray(levels.at(-1)!.indices.length), all = new Uint32Array(level.length + stalk.length);
  all.set(level);
  all.set(stalk, level.length);
  return all;
}
