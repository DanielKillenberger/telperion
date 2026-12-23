/* A leaf up close: its veins, its mottle, the wax or the felt of either face,
 * from the two maps `./surface` bakes and the reference renderer's own maths
 * (`tree_leaf` of `./light.generated`). A leaf's place on its blade is its
 * `aAlong`; a leaf without one takes the maps' means, so its colour holds. */
import type { Surface } from "./surface";

export const leafUniforms = ({ maps: [a, b], shown }: Surface) => ({ leaf_atlas_a: a, leaf_atlas_b: b, leafShown: shown });

/** Before the fragment stage. */
export const LEAF_DECLARED = /* glsl */ `
uniform sampler2D leaf_atlas_a, leaf_atlas_b;
uniform float leafShown;
`;
/** After `normal_fragment_maps`: the leaf's colour, roughness, normal, the
 * light it mirrors and how thick it stands to the light behind it. */
export const LEAF_FRAGMENT = /* glsl */ `
if (leafShown > 0.0 && vShade.y > 0.75) {
vec2 leafAt = vec2(vAlong.x, 0.5 + 0.5 * vAlong.y), leafStep = fwidth(vAlong);
float leafFar = leafStep.x + leafStep.y == 0.0 ? 16.0 : 0.0;
vec4 leafShape = texture2D(leaf_atlas_a, leafAt, leafFar);
mat4 leaf = tree_leaf(gl_FrontFacing, vAlong, leafShape, texture2D(leaf_atlas_b, leafAt, leafFar), normal, -vViewPosition, normalize(vViewPosition),
treeLeaf, treeLeafBack, vShade.zw, treeVariation, treeBlade, treeEdge, treeTissue.zw, vShade.x);
diffuseColor.rgb = mix(diffuseColor.rgb, treeDye * leaf[0].rgb, leafShown);
roughnessFactor = mix(roughnessFactor, leaf[0].a, leafShown);
normal = normalize(mix(normal, leaf[1].xyz, leafShown));
treeMirror = mix(treeMirror, max(leaf[1].w, 1e-4), leafShown);
treeSheen = mix(treeSheen, leaf[2].x, leafShown);
treeThick = mix(treeThick, leafShape.w / max(1.0 - leafShape.w, 0.004), leafShown);
}
`;
