/* How a tree is lit past the standard material: the crown takes the sky from
 * the wood and the leaves inside it, a leaf lets the light through and shows
 * its paler back, and its neighbours and the ground send light into the
 * shade. The maths is the reference renderer's own (`./light.generated`); this
 * file only asks it, from the scene's own lights, shadows and environment.
 *
 * One material lights any mesh of the family, the wood, the leaves, the
 * flowers or all of them merged. What a point is, it reads from `aShade`, two
 * unorm8 a vertex or a placement: the share of the sky the crown hides from
 * it, and its kind (`KIND`). A mesh without it is wood under an open sky. */
import { BufferAttribute, InstancedBufferAttribute, ShaderChunk, Vector3, Vector4, type MeshStandardMaterial } from "three";
import type { Family } from "telperion";
import { LIGHT_GLSL } from "./light.generated";
import { lightNodes } from "./light.webgpu";

/** What a point of a tree is, as the second byte of `aShade` holds it. */
export const KIND = { wood: 0, flower: 128, leaf: 255 } as const;

/** The `aShade` of `count` vertices, or placements, of one kind, from the
 * share of the sky each sees (`skyVisibility`; none sees all of it). */
export function shadeOf(count: number, kind: number, sky: Uint8Array | undefined, Attribute: typeof BufferAttribute | typeof InstancedBufferAttribute): BufferAttribute {
  if (sky?.length && sky.length !== count) throw Error(`${count} vertices or placements and ${sky.length} sky visibilities are not of one build`);
  const shade = new Uint8Array(2 * count);
  for (let i = 0; i < count; i++) {
    shade[2 * i] = sky?.length ? 255 - sky[i] : 0;
    shade[2 * i + 1] = kind;
  }
  return new Attribute(shade, 2, true);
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
  const front = of("leafFront"), bloom = of("bloomFront");
  // What the back adds to the front, for each unit of light the front returns:
  // a leaf brighter than its family has a back as much brighter. The small
  // light added to both keeps the back of a black front.
  const under = (back: Vector3, face: Vector3) => back.sub(face).divideScalar(0.2126 * face.x + 0.7152 * face.y + 0.0722 * face.z + 1e-3);
  return {
    treeRows: { value: new Vector4(m.skyOcclusionStrength, m.interiorDarkening, m.crownShade, m.lightWrap) },
    treeTissue: { value: new Vector4(m.thickness, m.diffuseTransmission, m.leafReflectance, m.leafSheen) },
    treeLeaf: { value: front },
    treeLeafBack: { value: under(of("leafBack"), front) },
    treePetalBack: { value: under(of("bloomBack"), bloom) },
    treeLeafThrough: { value: new Vector4(...rgb(m, "transmission"), m.transmissionStrength) },
    treePetalThrough: { value: new Vector4(...bloom.toArray(), m.transmissionStrength) },
  };
}

const DECLARED = /* glsl */ `
varying vec2 vShade;
uniform vec4 treeRows, treeTissue, treeLeafThrough, treePetalThrough;
uniform vec3 treeLeaf, treeLeafBack, treePetalBack;
${LIGHT_GLSL}
vec3 treePassed, treeSunlit;
void RE_Direct_Tree(IncidentLight light, vec3 position, vec3 normal, vec3 eye, vec3 coat, PhysicalMaterial material, inout ReflectedLight lit) {
RE_Direct_Physical(light, position, normal, eye, coat, material, lit);
lit.directDiffuse += RECIPROCAL_PI * light.color * tree_through(vShade.y, material.diffuseContribution, treePassed, normal, eye, light.direction, treeRows.w, treeTissue.y);
treeSunlit += saturate(dot(normal, light.direction)) * light.color;
}
#undef RE_Direct
#define RE_Direct RE_Direct_Tree
`;
const BACK = /* glsl */ `if (vShade.y > 0.25 && !gl_FrontFacing) diffuseColor.rgb = max(diffuseColor.rgb + (luminance(diffuseColor.rgb) + 0.001) * (vShade.y > 0.75 ? treeLeafBack : treePetalBack), 0.0);`;
const TISSUE = /* glsl */ `
treePassed = tree_tissue(vShade.y, treeLeafThrough, treePetalThrough, treeTissue.x);
treeSunlit = vec3(0);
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
vec3 treeTaken = tree_ambient(vShade.y, vShade.x, dot(normal, treeUp), material.diffuseContribution, treePassed,
vShade.y > 0.25 && vShade.y < 0.75 ? treePetalThrough.rgb : treeLeaf, treeRows, treeTissue.y, treeTissue.z,
irradiance + iblIrradiance, treeAbove, treeBelow, treeSun, saturate(treeSunlit.g / max(treeSun.g, 1e-6)));
irradiance = iblIrradiance = vec3(0);
radiance *= tree_reflected(vShade.y, vShade.x, treeRows, treeTissue.w);
#include <lights_fragment_end>
reflectedLight.indirectDiffuse += RECIPROCAL_PI * treeTaken;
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
function at(source: string, anchor: string, code: string, keep = true): string {
  if (!source.includes(anchor)) throw Error(`The Three.js shader has no "${anchor}" to light the tree at`);
  return source.replace(anchor, () => keep ? `${anchor}\n${code}` : code);
}
const chunk = (name: string) => `#include <${name}>`;

/** Lights every mesh `material` draws as `family`'s tree: under
 * `WebGLRenderer`, and under `WebGPURenderer` too where `tsl`, the three/tsl
 * module, is passed. What the material already does to its shader stays. */
export function lightTree(material: MeshStandardMaterial, family: Family, tsl?: typeof import("three/tsl")): void {
  const rows = uniforms(family);
  if (tsl) lightNodes(material, rows, tsl);
  const prior = material.onBeforeCompile.bind(material), key = `${material.customProgramCacheKey()}:crown`;
  material.customProgramCacheKey = () => key;
  material.onBeforeCompile = (shader, renderer) => {
    prior(shader, renderer);
    Object.assign(shader.uniforms, rows);
    const vertex = at(shader.vertexShader, chunk("begin_vertex"), "vShade = aShade;");
    shader.vertexShader = `attribute vec2 aShade;\nvarying vec2 vShade;\n${TOWARD}` +
      at(vertex, chunk("shadowmap_vertex"), at(ShaderChunk.shadowmap_vertex, SUN_STEP, SUN_STEP.replace("shadowWorldNormal", "treeToward( shadowWorldNormal, directionalShadowMatrix[ i ] )"), false), false);
    let f = at(shader.fragmentShader, chunk("lights_physical_pars_fragment"), DECLARED);
    f = at(f, chunk("color_fragment"), BACK);
    f = at(f, chunk("lights_physical_fragment"), TISSUE);
    shader.fragmentShader = at(f, chunk("lights_fragment_end"), AMBIENT, false);
  };
}
