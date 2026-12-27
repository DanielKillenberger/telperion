/* A tree's bark up close: its ridges, plates and moss, in the reference
 * renderer's own shader (`./bark-glsl.generated`) over the maps `./surface`
 * bakes. This file only hands it the family's rows, the point's place on the
 * wood and the sun, and gives what it answers to Three.js's own lighting.
 *
 * A wood vertex says where it stands on the bark by `aBark`, four unorm16
 * (`SurfaceChunk.barkChart`): metres along the wood over `range`, the turn
 * round the limb, the square root of the limb's radius over `range`, and
 * `range` over 1024 m. The tree's `barkPlace` is added to the first two. A vertex without it, a leaf's in a merged mesh, keeps
 * its plain colour. */
import { Matrix4, type Vector2 } from "three";
import type { Family } from "telperion";
import { BARK } from "./bark-glsl.generated";
import type { MARKED } from "./marks";
import type { Surface } from "./surface";

type Row = keyof Family["material"];
/** The family's rows as `tree_bark` takes them, four numbers a line. */
const ROWS: readonly Row[] = [
  "barkRed", "barkGreen", "barkBlue", "barkRoughness",
  "ridgeScale", "plateScale", "roughnessDetail", "furrowStrength",
  "plateIdentity", "directionalOcclusion", "depthStrength", "plateFurrowWidth",
  "barkMottleScale", "barkMottleStrength", "cavityStrength", "skyOcclusionStrength",
  "fissureRed", "fissureGreen", "fissureBlue", "fissureStrength",
  "crestRed", "crestGreen", "crestBlue", "crestStrength",
  "weatheringRed", "weatheringGreen", "weatheringBlue", "weatheringStrength",
  "orientationRed", "orientationGreen", "orientationBlue", "orientationStrength",
  "shootRed", "shootGreen", "shootBlue", "shootRadius",
  "matureRed", "matureGreen", "matureBlue", "matureFurrowStrength",
  "matureRadius", "matureSpan", "upperBarkHeight", "upperBarkSpan",
  "innerBarkRed", "innerBarkGreen", "innerBarkBlue", "innerBarkExposure",
  "lichenRed", "lichenGreen", "lichenBlue", "lichenStrength",
  "lenticelDensity", "lenticelLength", "lenticelStrength", "lenticelTint",
  "peelRed", "peelGreen", "peelBlue", "peelCurl",
  "barkReflectance", "leafReflectance", "leafReflectance", "leafReflectance",
  "plateCellScale", "plateElongation", "plateDome", "plateEdgeLift",
  "plateEdgeShape", "plateEdgeShape", "plateEdgeShape", "plateEdgeShape",
  "barkGrainScale", "barkGrainStrength", "bladeGrainScale", "bladeGrainStrength",
  "barkMoss", "barkMoss", "barkMoss", "barkMoss",
];

/** `ROWS` of a material, sixteen numbers a matrix, each finite or refused by name. */
export function barkRows(m: Family["material"]): Matrix4[] {
  const values = ROWS.map(row => {
    if (!Number.isFinite(m[row])) throw Error(`Family material row ${row} is not a finite number: ${m[row]}`);
    return m[row];
  });
  return Array.from({ length: values.length / 16 }, (_, k) => new Matrix4().fromArray(values, 16 * k));
}

/** A bark's surface and, where it has marks, their rows and the shader that
 * draws them, once it has come. */
export interface Bark extends Surface {
  /** Where the tree's own bark starts on its species' maps (`Diagnostics.barkPlace`). */
  place: Vector2;
  marks?: { rows: Matrix4; shader?: typeof MARKED };
}
/** Whether the bark can be drawn: one with marks waits for their shader, so
 * that Three.js compiles a bark once. */
export const drawable = (bark?: Bark): bark is Bark => !!bark && (!bark.marks || !!bark.marks.shader);

export const barkUniforms = ({ maps: [a, b], shown, place, marks }: Bark, m: Family["material"]) =>
  ({ bark_atlas_a: a, bark_atlas_b: b, barkShown: shown, barkRows: { value: barkRows(m) }, barkPlace: { value: place }, ...marks && { barkMarks: { value: marks.rows } } });

/** Before the vertex stage: what it reads and hands on. */
export const BARK_VERTEX_DECLARED = /* glsl */ `
attribute vec4 aBark;
uniform vec2 barkPlace;
varying vec4 vBark;
varying vec3 vBarkPlace, vBarkEye;
`;
/** After `project_vertex`: the point and the eye in the tree's own metres
 * about its foot, whichever way the tree is placed. */
export const BARK_VERTEX = /* glsl */ `
float barkRange = aBark.w * 1024.0, barkTurn = (aBark.y + barkPlace.x) * PI2;
vBark = vec4(aBark.x * barkRange + barkPlace.y, cos(barkTurn), sin(barkTurn), aBark.z * aBark.z * barkRange);
mat4 barkStand = modelMatrix;
#ifdef USE_BATCHING
barkStand = barkStand * batchingMatrix;
#endif
#ifdef USE_INSTANCING
barkStand = barkStand * instanceMatrix;
#endif
float barkSize = length(barkStand[0].xyz);
vBarkPlace = mat3(barkStand) * transformed / barkSize;
vBarkEye = (cameraPosition - barkStand[3].xyz) / barkSize;
`;
/** Before the fragment stage. */
export const barkDeclared = ({ marks }: Bark) => /* glsl */ `
varying vec4 vBark;
varying vec3 vBarkPlace, vBarkEye;
uniform mat4 barkRows[${ROWS.length / 16}];
uniform mat4 barkMarks;
uniform float barkShown;
${marks?.shader?.glsl ?? BARK}`;
/** After `normal_fragment_maps`. `treeOpen` is the share of all light that
 * reaches the point, `treeSelf` the share of the sun's its furrows leave it. */
export const barkFragment = ({ marks }: Bark) => /* glsl */ `
if (barkShown > 0.0 && vBark.w > 0.0 && vShade.y < 0.25) {
#if NUM_DIR_LIGHTS > 0
treeSunward = directionalLights[0].direction;
#elif NUM_SUN_LIGHTS > 0
treeSunward = sunLights[0].direction;
#endif
mat4 bark = tree_bark(vBarkPlace, vBark, inverseTransformDirection(normal, viewMatrix), vBarkEye,
treeSunward == vec3(0) ? treeSunward : inverseTransformDirection(treeSunward, viewMatrix), barkRows[0], barkRows[1], barkRows[2], barkRows[3], barkRows[4]${marks ? ", barkMarks" : ""});
diffuseColor.rgb = mix(diffuseColor.rgb, diffuse * bark[0].rgb, barkShown);
roughnessFactor = mix(roughnessFactor, bark[0].a, barkShown);
normal = normalize(mix(normal, (viewMatrix * vec4(bark[1].xyz, 0.0)).xyz, barkShown));
treeOpen = mix(1.0, bark[1].w, barkShown);
treeSelf = mix(1.0, bark[2].x, barkShown);
treeMirror = mix(treeMirror, bark[2].y, barkShown);
}
`;
