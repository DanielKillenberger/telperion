/* How a tree is lit past the standard material: the crown takes the sky from
 * the wood and the leaves inside it, a leaf lets the light through and shows
 * its paler back, and its neighbours and the ground send light into the
 * shade. The maths is the reference renderer's own (`./light.generated`); this
 * file only asks it, from the scene's own lights, shadows and environment.
 *
 * One material lights any mesh of the family, the wood, the leaves, the
 * flowers or all of them merged. What a point is, it reads from `aShade`, four
 * unorm8 a vertex or a placement: the share of the sky the crown hides from
 * it, its kind (`KIND`), and the two numbers that vary a placement's hue and
 * brightness (`vary`). A flower's and a leaf's vertices add `aAlong`: how far
 * along the petal or the blade they stand, and how far across it from -1 to 1.
 * A step's leaves add `aWithin`, whose fourth number is the share of the sun
 * that comes through the group each stands for; without it, all does. A mesh without either is wood under an open sky. Leaves
 * and flowers take their colours from the family's rows, wood from `color`. */
import { BufferAttribute, InstancedBufferAttribute, ShaderChunk, Vector3, Vector4, type MeshStandardMaterial } from "three";
import type { Family } from "telperion";
import type { Stalk } from "./stalk";
import { vary } from "./colour";
import { LIGHT_GLSL } from "./light.generated";
import { lightNodes } from "./light.webgpu";
import { BARK_VERTEX, BARK_VERTEX_DECLARED, barkDeclared, barkFragment, barkRows, barkUniforms, drawable, type Bark } from "./bark";
import { BLADE_STEP, type Blade, LEAF_DECLARED, LEAF_FRAGMENT, leafUniforms } from "./leaf";

/** What a point of a tree is, as the second byte of `aShade` holds it: a
 * rachis is the stalk an inflorescence hangs from, and takes light as a flower. */
export const KIND = { wood: 0, rachis: 96, flower: 128, leaf: 255 } as const;

/** The `aShade` of `count` vertices, or placements, of one kind, from the
 * share of the sky each sees (`skyVisibility`; none sees all of it). */
export function shadeOf(count: number, kind: number, sky: Uint8Array | undefined, Attribute: typeof BufferAttribute | typeof InstancedBufferAttribute): BufferAttribute {
  if (sky?.length && sky.length !== count) throw Error(`${count} vertices or placements and ${sky.length} sky visibilities are not of one build`);
  const shade = new Uint8Array(4 * count);
  // Written number by number: a tree has millions of vertices, and an array for each costs a second.
  for (let i = 0, at = 0; i < count; i++, at += 4) {
    if (sky?.length) shade[at] = 255 - sky[i];
    shade[at + 1] = kind;
    if (!kind) continue;
    const [hue, brightness] = vary(i);
    shade[at + 2] = 255 * hue + 0.5;
    shade[at + 3] = 255 * brightness + 0.5;
  }
  return new Attribute(shade, 4, true);
}

/** The material the core draws `family` with: a legendary family's own
 * colours stand in for its natural ones (`Family::applied`). */
export function applied({ material, supernatural }: Family): Family["material"] {
  return supernatural?.enabled ? { ...material, ...supernatural.material } : material;
}

/** The coloured parts of a family's material. */
export const PARTS = ["bark", "mature", "shoot", "leafFront", "leafBack", "bloomFront", "bloomBack", "bloomEye", "transmission"] as const;
/** The rows of one part's colour. */
export const channels = (part: (typeof PARTS)[number]) => ([`${part}Red`, `${part}Green`, `${part}Blue`] as const);
export const rgb = (m: Family["material"], part: (typeof PARTS)[number]) => channels(part).map(row => m[row]) as [number, number, number];

export type LightRows = ReturnType<typeof uniforms>;
/** The family's rows the light reads, as the material's uniforms. */
function uniforms(family: Family) {
  const m = applied(family), of = (part: (typeof PARTS)[number]) => new Vector3(...rgb(m, part));
  return {
    treeRows: { value: new Vector4(m.skyOcclusionStrength, m.interiorDarkening, m.crownShade, m.lightWrap) },
    treeTissue: { value: new Vector4(m.thickness, m.diffuseTransmission, m.leafReflectance, m.leafSheen) },
    treeLeaf: { value: of("leafFront") },
    treeLeafBack: { value: of("leafBack") },
    treePetalBack: { value: of("bloomBack") },
    treePetalEye: { value: new Vector4(...rgb(m, "bloomEye"), m.bloomEyeShare) },
    treeVariation: { value: new Vector4(m.hueRangeLow, m.hueRangeHigh, m.brightnessRangeLow, m.brightnessRangeHigh) },
    treeBlade: { value: new Vector4(m.bladeMottleStrength, m.cuticleGloss, m.leafBackPubescence, m.marginWidth) },
    treeEdge: { value: new Vector4(m.marginRed, m.marginGreen, m.marginBlue, m.leafChromaVariation) },
    treeLeafThrough: { value: new Vector4(...rgb(m, "transmission"), m.transmissionStrength) },
    treePetalThrough: { value: new Vector4(...rgb(m, "bloomFront"), m.transmissionStrength) },
  };
}

/** Three.js 0.187 keeps an environment's light apart in `main`'s own
 * `iblIrradiance`; from 0.188 on `irradiance` holds it. The global of that
 * name is hidden by the first and stands in, dark, for the second. */
const DECLARED = /* glsl */ `
varying vec4 vShade;
varying vec3 vAlong;
varying float vWithin;
uniform vec4 treeRows, treeTissue, treeBlade, treeEdge, treePetalEye, treeVariation, treeLeafThrough, treePetalThrough;
uniform vec3 treeLeaf, treeLeafBack, treePetalBack;
${LIGHT_GLSL}
vec3 treePassed, treeSunlit, treeSunward = vec3(0), iblIrradiance = vec3(0);
vec4 treeShoot = vec4(0, 0, 0, 1);
float treeOpen = 1.0, treeSelf = 1.0, treeMirror = 0.04, treeKind, treeThick, treeSheen;
void RE_Direct_Tree(IncidentLight light, vec3 position, vec3 normal, vec3 eye, vec3 coat, PhysicalMaterial material, inout ReflectedLight lit) {
light.color *= tree_within(vWithin, eye, light.direction) * treeOpen * (dot(light.direction, treeSunward) > 0.999 ? treeSelf : 1.0);
RE_Direct_Physical(light, position, normal, eye, coat, material, lit);
lit.directDiffuse += RECIPROCAL_PI * light.color * tree_through(vShade.y, material.diffuseContribution, treePassed, normal, eye, light.direction, treeRows.w, treeTissue.y, treeShoot);
treeSunlit += saturate(dot(normal, light.direction)) * light.color;
}
#undef RE_Direct
#define RE_Direct RE_Direct_Tree
`;
/** A fruit's skin, which stands past every petal, lets no light through: it is lit as wood. */
const PLACED = /* glsl */ `vShade = aShade;
vAlong = aAlong;
vWithin = aWithin.w;
vShade.zw = fract(vShade.zw + floor(aAlong.z) * vec2(${BLADE_STEP}));
if (aAlong.x > 1.0) vShade.y = 0.0;`;
const SEEN = "vShade.zw, treeVariation, treeEdge.w, vShade.x);";
/** What the material itself is coloured, under the colour of the leaf. */
const PIGMENT = /* glsl */ `vec3 treeDye = diffuseColor.rgb;
float treePixel = fwidth(vAlong.x), treeFlat = floor(4.0 * fract(vAlong.z) + 0.5);
bool treeFront = treeFlat == 1.0 || treeFlat != 2.0 && gl_FrontFacing;
treeThick = treeTissue.x;
treeSheen = treeTissue.w;
#include <color_fragment>
if (vShade.y > 0.25) diffuseColor.rgb = treeDye * tree_pigment(vShade.y, treeFront, treeLeaf, treeLeafBack, treePetalThrough.rgb, treePetalBack, treePetalEye, vAlong.x, treePixel, ${SEEN}`;
const PASSED = "treePassed = tree_tissue(vShade.y, treeLeafThrough, treePetalThrough, treeThick);";
/** A coarser level's flat blade is lit as the round needles it stands for, and
 * a shoot under a pixel as the whole of its round. */
const ROUND = /* glsl */ `vec3 treeEye = isOrthographic ? vec3(0, 0, 1) : normalize(vViewPosition);
#ifndef FLAT_SHADED
treeShoot = tree_shoot(vShade.y, vNormal, treeEye);
normal = tree_facing(normal, treeEye, treeShoot);
#endif
if (treeFlat > 0.0) normal = tree_round(normal, -vViewPosition, treeEye, vAlong.xy);
`;
const TISSUE = /* glsl */ `
treeKind = vShade.y;
${PASSED}
treeSunlit = vec3(0);
if (treeMirror != 0.04) material.specularColor = material.specularColorBlended = vec3(treeMirror);
`;
/** The light on a level face turned to the sky and one turned to the ground,
 * the sun on level ground, and what the point returns of them. */
const AMBIENT = /* glsl */ `
vec3 treeUp = normalize(viewMatrix[1].xyz);
vec3 treeAbove = getAmbientLightIrradiance(ambientLightColor), treeBelow = treeAbove, treeSun = vec3(0);
#if defined(USE_LIGHT_PROBES)
treeAbove += getLightProbeIrradiance(lightProbe, treeUp);
treeBelow += getLightProbeIrradiance(lightProbe, -treeUp);
#endif
#if NUM_HEMI_LIGHTS > 0
for (int i = 0; i < NUM_HEMI_LIGHTS; i++) {
treeAbove += getHemisphereLightIrradiance(hemisphereLights[i], treeUp);
treeBelow += getHemisphereLightIrradiance(hemisphereLights[i], -treeUp);
}
#endif
#if defined(USE_ENVMAP) && defined(ENVMAP_TYPE_PMREM)
treeAbove += getIBLIrradiance(treeUp);
treeBelow += getIBLIrradiance(- treeUp);
#endif
#if NUM_DIR_LIGHTS > 0
for (int i = 0; i < NUM_DIR_LIGHTS; i++) treeSun += directionalLights[i].color * max(dot(directionalLights[i].direction, treeUp), 0.0);
#endif
#if NUM_SUN_LIGHTS > 0
for (int i = 0; i < NUM_SUN_LIGHTS; i++) treeSun += sunLights[i].color * max(dot(sunLights[i].direction, treeUp), 0.0);
#endif
vec3 treeTaken = tree_ambient(treeKind, vShade.x, dot(normal, treeUp), material.diffuseContribution, treePassed,
vShade.y > 0.25 && vShade.y < 0.75 ? treePetalThrough.rgb : treeLeaf, treeRows, treeTissue.y, treeTissue.z,
irradiance + iblIrradiance, treeAbove, treeBelow, treeSun, saturate(treeSunlit.g / max(treeSun.g, 1e-6)));
irradiance = iblIrradiance = vec3(0);
radiance *= treeOpen * tree_reflected(vShade.y, vShade.x, treeRows, treeSheen * 0.04 / treeMirror);
#include <lights_fragment_end>
reflectedLight.indirectDiffuse += RECIPROCAL_PI * treeOpen * treeTaken;
`;

/** Three.js reads a shadow a little off the surface, along its normal. The
 * two faces of a leaf share one normal, so on the face turned from the sun
 * that step would go behind the leaf and shade it by itself: a leaf steps
 * toward each sun whichever way it faces. */
const SUN_STEP = "shadowWorldNormal * directionalLightShadows[ i ].shadowNormalBias";
const TOWARD = /* glsl */ `
vec3 treeToward(vec3 n, mat4 sun) {
float away = dot(n, vec3(sun[0].z, sun[1].z, sun[2].z));
#ifdef USE_REVERSED_DEPTH_BUFFER
away = -away;
#endif
return vShade.y > 0.25 && away > 0.0 ? -n : n;
}
`;

/** Writes `code` into a stock shader after `anchor`, or in its place. A
 * shader without the anchor is refused by name: a silent miss lights no tree. */
export function at(source: string, anchor: string, code: string, keep = true): string {
  if (!source.includes(anchor)) throw Error(`The Three.js shader has no "${anchor}" to light the tree at`);
  return source.replace(anchor, () => keep ? `${anchor}\n${code}` : code);
}
export const chunk = (name: string) => `#include <${name}>`;
/** Reads the normal inside the triangle. At the centre of a pixel a needle
 * only touches it would point past the needle's edge, and light it wrongly. */
const VARYING = "varying vec3 vNormal;";
const inside = (source: string, name: "normal_pars_vertex" | "normal_pars_fragment") => at(source, chunk(name), at(ShaderChunk[name], VARYING, `centroid ${VARYING}`, false), false);

/** A name for each family lit with nodes. */
const NAMES = new WeakMap<Family, string>();
let named = 0;
function nameOf(family: Family): string {
  const name = NAMES.get(family) ?? `:tree${named++}`;
  NAMES.set(family, name);
  return name;
}

/** Lights every mesh `material` draws as `family`'s tree: under
 * `WebGLRenderer`, and under `WebGPURenderer` too where `tsl`, the three/tsl
 * module, is passed. With `maps` it draws the wood's bark and the leaves'
 * blades up close. What the material already does to its shader stays. */
export function lightTree(material: MeshStandardMaterial, family: Family, tsl?: typeof import("three/tsl"), { bark, leaf, stalk }: { bark?: Bark; leaf?: Blade; stalk?: Stalk } = {}): void {
  const rows = uniforms(family), skin = { ...bark && barkUniforms(bark, applied(family)), ...leaf && leafUniforms(leaf) };
  if (tsl) lightNodes(material, rows, tsl, { bark: bark && Object.assign(Object.create(bark) as Bark, { rows: barkRows(applied(family)) }), leaf, stalk });
  // `WebGPURenderer` draws all materials of one name by the nodes, and so by the
  // numbers and the maps, of the first: maps are one material's, the rest one tree's.
  const whose = !tsl ? "" : bark || leaf || stalk ? `:${material.uuid}` : nameOf(family);
  const prior = material.onBeforeCompile.bind(material), key = `${material.customProgramCacheKey()}${whose}:crown${leaf ? ":leaf" : ""}`;
  material.customProgramCacheKey = () => key + (drawable(bark) ? `:bark${bark.marks ? ":marks" : ""}` : "");
  material.onBeforeCompile = (shader, renderer) => {
    prior(shader, renderer);
    Object.assign(shader.uniforms, rows, skin);
    const drawn = drawable(bark), laid = stalk?.laid;
    let vertex = at(shader.vertexShader, chunk("begin_vertex"), PLACED);
    if (drawn) vertex = BARK_VERTEX_DECLARED + at(vertex, chunk("project_vertex"), BARK_VERTEX);
    if (laid) {
      Object.assign(shader.uniforms, laid.stalkUniforms(stalk));
      vertex = laid.STALK_DECLARED + at(at(vertex, chunk("beginnormal_vertex"), laid.stalkNormal(stalk)), chunk("begin_vertex"), laid.STALK_POSITION);
    }
    shader.vertexShader = `attribute vec4 aShade;\nattribute vec3 aAlong;\nattribute vec4 aWithin;\nvarying float vWithin;\nvarying vec4 vShade;\nvarying vec3 vAlong;\n${TOWARD}` +
      inside(at(vertex, chunk("shadowmap_vertex"), at(ShaderChunk.shadowmap_vertex, SUN_STEP, SUN_STEP.replace("shadowWorldNormal", "treeToward( shadowWorldNormal, directionalShadowMatrix[ i ] )"), false), false), "normal_pars_vertex");
    let f = at(inside(shader.fragmentShader, "normal_pars_fragment"), chunk("lights_physical_pars_fragment"), DECLARED + (drawn ? barkDeclared(bark) : "") + (leaf ? LEAF_DECLARED : ""));
    f = at(f, chunk("normal_fragment_maps"), ROUND + (drawn ? barkFragment(bark) : "") + (leaf ? LEAF_FRAGMENT : ""));
    f = at(f, chunk("color_fragment"), PIGMENT, false);
    f = at(f, chunk("lights_physical_fragment"), TISSUE);
    f = at(f, chunk("lights_fragment_end"), AMBIENT, false);
    if (laid) f = laid.STALK_FRAGMENT_DECLARED + at(at(f, SEEN, laid.STALK_COLOUR), PASSED, laid.STALK_TISSUE);
    shader.fragmentShader = f;
  };
}
