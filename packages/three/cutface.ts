/* The faces a cut leaves: meshes of the core's own, on a material that asks the
 * reference renderer's maths (`./cut.generated`) what the wood shows there and
 * is lit as the rest of the tree is (`./light`). What the core wrote down of
 * each face, its years and its tool, is one texture of numbers. */
import { BufferAttribute, BufferGeometry, DataTexture, FloatType, InterleavedBuffer, Mesh, MeshStandardMaterial, RGBAFormat, type Material } from "three";
import type { CutFaces, Family } from "telperion";
import { bend, type BendUniforms } from "./bend";
import { stemmed, some } from "./cutmesh";
import { stemTurned, unfetched, type Drawn } from "./cutstems";
import { at, chunk, lightTree } from "./light";
import { readable } from "./surface.webgpu";

/** What a face reads of the tree it is on. */
export interface Skin {
  family: Family; tsl?: typeof import("three/tsl"); moving?: BendUniforms;
  /** The faces' maths, in the languages the tree was drawn in. */
  glsl?: string; wgsl?: string;
  /** What a renderer asked for while it drew, each language once. */
  asked?: Partial<Record<"glsl" | "wgsl", Promise<void>>>;
}
/** Fetches the faces' maths in one language, unless `skin` has it. */
export async function spoken(skin: Skin, wgpu: boolean): Promise<void> {
  if (wgpu) skin.wgsl ??= (await import("./cut-wgsl.generated")).CUT_WGSL;
  else skin.glsl ??= (await import("./cut.generated")).CUT_GLSL;
}
/** Those a renderer drew before there was its language. */
const PLAIN = new WeakSet<Material>();
/** What a face asks before it is drawn: a tree may be drawn by a second kind of
 * renderer, and its faces have the bark's plain colour there until its language is fetched. */
export const heard = (skin: Skin): Mesh["onBeforeRender"] => (renderer, _scene, _camera, _geometry, material) => {
  const wgpu = (renderer as { backend?: { isWebGPUBackend?: boolean } }).backend?.isWebGPUBackend === true;
  const language = wgpu ? "wgsl" : "glsl";
  if (!skin[language]) {
    PLAIN.add(material);
    (skin.asked ??= {})[language] ??= spoken(skin, wgpu).catch(unfetched(`the ${language.toUpperCase()} of its cut faces could not be fetched, so they stay plain`));
  } else if (PLAIN.delete(material)) material.needsUpdate = true;
};
/** What the bark at each face has for the face to go on with: the colour, and
 * the limb it rides on. */
export interface Ends { colours: number[][]; limbs?: number[] }
// eslint-disable-next-line @typescript-eslint/no-explicit-any
type Node = any;

/** `CUT_WIDE` of `three_cut.wgsl`. */
const WIDE = 256;
function numbers(table: Float32Array): DataTexture {
  const high = Math.ceil(table.length / (4 * WIDE)), all = new Float32Array(4 * WIDE * high);
  all.set(table);
  const made = new DataTexture(all, WIDE, high, RGBAFormat, FloatType);
  made.needsUpdate = true;
  return made;
}

const VARYING = "varying vec4 vCut;\nvarying vec3 vCutAt, vCutForm;\nvarying vec4 vCutTurn;\n";
/** Limbs that grew into each other share one cut: the wood that was there first
 * counts as nearer by its years since, as in `cut_face.wgsl`. */
const NEARER = /* glsl */ `
{
	float far = isOrthographic ? 1.0 : max(length(mvPosition.xyz), 1e-6);
	vec3 toward = isOrthographic ? vec3(0, 0, 1) : -mvPosition.xyz / far;
	vec4 near = projectionMatrix * vec4(mvPosition.xyz + toward * aCut.w * (2e-5 + 1e-5 * far), 1.0);
	gl_Position.z = near.z / near.w * gl_Position.w;
}`;
const LOOK = /* glsl */ `
{
	mat4x4 cut = tree_cut(vCut.xyz, vCutAt, cutSide * vCutForm, dFdx(vCutAt), dFdy(vCutAt), diffuseColor.rgb);
	vec3 looks = cutSide * cut[1].xyz, across = 2.0 * cross(vCutTurn.xyz, looks);
	diffuseColor.rgb = cut[0].rgb;
	roughnessFactor = cut[0].w;
	normal = normalize(normalMatrix * (looks + vCutTurn.w * across + cross(vCutTurn.xyz, across)));
}`;

/** The wood of the faces in `rows`: the stump's, whose normals the core's are,
 * or with `side` -1 the piece's, which looks back at it. */
function timber(skin: Skin, rows: DataTexture, side: 1 | -1): Material {
  const { family, tsl, moving } = skin;
  const made = new MeshStandardMaterial({ vertexColors: true });
  if (moving) bend(made, moving);
  lightTree(made, family, tsl);
  const lit = made.onBeforeCompile.bind(made), key = `${made.customProgramCacheKey()}:cut`;
  made.customProgramCacheKey = () => `${key}${+!!skin.glsl}${+!!skin.wgsl}`;
  made.onBeforeCompile = (shader, renderer) => {
    lit(shader, renderer);
    if (!skin.glsl) return;
    Object.assign(shader.uniforms, { cut_rows: { value: rows }, cutSide: { value: side } });
    const turn = moving ? "telperionTurned" : "vec4(0, 0, 0, 1)";
    shader.vertexShader = `attribute vec4 aCut;\n${VARYING}` + at(at(shader.vertexShader, chunk("begin_vertex"),
      `vCut = aCut;\nvCutAt = position;\nvCutForm = normal;\nvCutTurn = ${turn};`), chunk("project_vertex"), NEARER);
    shader.fragmentShader = at(at(shader.fragmentShader, chunk("lights_physical_pars_fragment"), `${VARYING}uniform float cutSide;\nuniform mat3 normalMatrix;\n${skin.glsl}`),
      chunk("lights_physical_fragment"), `${LOOK}\n${chunk("lights_physical_fragment")}`, false);
  };
  if (tsl) nodes(made, tsl, skin, rows, side);
  return made;
}

/** The same for `WebGPURenderer`. */
function nodes(material: Drawn, tsl: typeof import("three/tsl"), skin: Skin, rows: DataTexture, side: 1 | -1): void {
  const t = tsl as unknown as Record<string, Node>;
  const place = t.attribute("aCut", "vec4"), rest = t.varying(t.positionGeometry), form = t.varying(t.normalGeometry);
  // Three.js draws every cut of a tree by the nodes of the first, so they ask for the rows and the side of the one they draw.
  Object.assign(material, { cutRows: rows, cutSide: side });
  const out = t.uniform(1).onObjectUpdate(({ material }: { material: Drawn }) => material.cutSide);
  const map = t.texture(rows).setName("cut_rows").onObjectUpdate(({ material }: { material: Drawn }) => material.cutRows);
  const asked = (wgpu: boolean): Node => {
    const [entry, handed] = wgpu ? ["fn tree_cut(", "cutRows:texture_2d<f32>,"] : ["mat4 tree_cut(", "sampler2D cutRows,"];
    const given = wgpu ? skin.wgsl : skin.glsl && readable(skin.glsl);
    if (!given) return (...[, , , looks, , , colour]: Node[]) => t.mat4(t.vec4(colour, 1), t.vec4(looks, 0), t.vec4(0), t.vec4(0));
    // Three.js declares the texture by its name.
    const source = given.replace(/(@group\(0\)\s*@binding\(0\)\s*var|uniform[^;]*sampler2D)\s*cut_rows[^;]*;/, ""), from = source.indexOf(entry);
    // In GLSL a texture is its own sampler (`barkFunction`).
    const own = wgpu ? "" : "#define cut_rows_sampler cut_rows\n";
    return (wgpu ? t.wgslFn : t.glslFn)(entry + handed + source.slice(from + entry.length), [(wgpu ? t.wgsl : t.glsl)(own + source.slice(0, from))]);
  };
  const look = t.Fn((builder: Node) => asked(builder.renderer.backend.isWebGPUBackend === true)(map, place.xyz, rest, form.mul(out), rest.dFdx(), rest.dFdy(), t.attribute("color", "vec3")), "mat4")().toVar();
  const far = t.positionView.length().max(1e-6);
  const near = t.cameraProjectionMatrix.mul(t.vec4(t.positionView.sub(t.positionView.div(far).mul(place.w).mul(far.mul(1e-5).add(2e-5))), 1));
  const clip = t.cameraProjectionMatrix.mul(t.vec4(t.positionView, 1));
  // The pattern turns with the stem it is on, which is where the mesh says.
  const looks = t.Fn(({ material }: { material: Drawn }) => {
    const way = look.element(1).xyz.mul(out);
    return material.stemRows ? stemTurned(t, t.varyingProperty("vec4", "vStemTurn"), way) : way;
  })();
  Object.assign(material, {
    vertexColors: false,
    colorNode: look.element(0).xyz,
    roughnessNode: look.element(0).w,
    normalNode: t.transformNormalToView(looks).normalize(),
    vertexNode: t.vec4(clip.xy, near.z.div(near.w).mul(clip.w), clip.w),
  });
}

/** The material of the faces of one cut on the stump (1) or on the pieces
 * (-1), and what to free with it. */
export function faceMaterial({ table }: CutFaces, skin: Skin, side: 1 | -1): { material: Material; own: { dispose(): void }[] } {
  const rows = numbers(table), material = timber(skin, rows, side);
  return { material, own: [material, rows] };
}

/** One point's worth of face: with it a renderer readies the program they all
 * are drawn with before there is one. */
export const SPECK: CutFaces = {
  positions: new Float32Array(9), looks: new Float32Array(9), backs: new Float32Array(9), cut: new Float32Array(12), shade: new Uint8Array(24),
  table: new Float32Array(64), rows: [0], firsts: [0], sides: [[-1, new Uint32Array(3)]],
};

/** The faces the stump shows (1), or each piece's (-1), which draw from the same
 * vertices: each by the piece it goes to, -1 for the stump. */
export function faceGeometries({ positions, looks, backs, cut, shade, firsts, sides }: CutFaces, { colours, limbs }: Ends, side: 1 | -1): [to: number, geometry: BufferGeometry][] {
  const count = positions.length / 3, whole = new BufferGeometry(), colour = new Float32Array(3 * count), rides = limbs && new Uint32Array(count);
  for (const [face, first] of firsts.entries()) {
    const end = firsts[face + 1] ?? count, [r, g, b] = colours[face];
    for (let at = 3 * first; at < 3 * end;) {
      colour[at++] = r;
      colour[at++] = g;
      colour[at++] = b;
    }
    rides?.fill(limbs![face], first, end);
  }
  const set = (name: string, array: Float32Array | Uint32Array, size: number) => whole.setAttribute(name, new BufferAttribute(array, size));
  set("position", positions, 3);
  set("normal", side > 0 ? looks : backs, 3);
  set("aCut", cut, 4);
  set("color", colour, 3);
  if (rides) set("aLimbId", rides, 1);
  // A later cut names the stems the stump's go with.
  stemmed(whole, new InterleavedBuffer(side > 0 ? shade.slice() : shade, 8));
  const made = sides.filter(([to]) => to < 0 === side > 0).map(([to, index]): [number, BufferGeometry] => [to, some(whole, index)]);
  // What is left draws from the vertices, and frees them with the last.
  whole.dispose();
  return made;
}
