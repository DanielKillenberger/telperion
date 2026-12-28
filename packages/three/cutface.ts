/* The faces a cut leaves: meshes of the core's own, on a material that asks the
 * reference renderer's maths (`./cut.generated`) what the wood shows there and
 * is lit as the rest of the tree is (`./light`). What the core wrote down of
 * each face, its years and its tool, is one texture of numbers. */
import { BufferAttribute, BufferGeometry, DataTexture, FloatType, Mesh, MeshStandardMaterial, RGBAFormat, type Material } from "three";
import type { CutFaces, Family } from "telperion";
import { bend, type BendUniforms } from "./bend";
import { CUT_GLSL, CUT_WGSL } from "./cut.generated";
import { at, chunk, lightTree } from "./light";
import { readable } from "./surface.webgpu";

/** What a face reads of the tree it is on. */
export interface Skin { family: Family; tsl?: typeof import("three/tsl"); moving?: BendUniforms }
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
function timber({ family, tsl, moving }: Skin, rows: DataTexture, side: 1 | -1): Material {
  const made = new MeshStandardMaterial({ vertexColors: true });
  if (moving) bend(made, moving);
  lightTree(made, family, tsl);
  const lit = made.onBeforeCompile.bind(made), key = `${made.customProgramCacheKey()}:cut`;
  made.customProgramCacheKey = () => key;
  made.onBeforeCompile = (shader, renderer) => {
    lit(shader, renderer);
    Object.assign(shader.uniforms, { cut_rows: { value: rows }, cutSide: { value: side } });
    const turn = moving ? "telperionTurned" : "vec4(0, 0, 0, 1)";
    shader.vertexShader = `attribute vec4 aCut;\n${VARYING}` + at(at(shader.vertexShader, chunk("begin_vertex"),
      `vCut = aCut;\nvCutAt = position;\nvCutForm = normal;\nvCutTurn = ${turn};`), chunk("project_vertex"), NEARER);
    shader.fragmentShader = at(at(shader.fragmentShader, chunk("lights_physical_pars_fragment"), `${VARYING}uniform float cutSide;\nuniform mat3 normalMatrix;\n${CUT_GLSL}`),
      chunk("lights_physical_fragment"), `${LOOK}\n${chunk("lights_physical_fragment")}`, false);
  };
  if (tsl) nodes(made, tsl, rows, side);
  return made;
}

const ROWS = new WeakMap<Material, DataTexture>();
/** The same for `WebGPURenderer`. */
function nodes(material: Material, tsl: typeof import("three/tsl"), rows: DataTexture, side: number): void {
  const t = tsl as unknown as Record<string, Node>;
  const place = t.attribute("aCut", "vec4"), rest = t.varying(t.positionGeometry), form = t.varying(t.normalGeometry);
  // Three.js draws every cut of a tree by the nodes of the first, so they ask for the rows of the one they draw.
  ROWS.set(material, rows);
  const map = t.texture(rows).setName("cut_rows").onObjectUpdate((frame: { material: Material }) => ROWS.get(frame.material));
  const asked = (wgpu: boolean): Node => {
    const [entry, handed] = wgpu ? ["fn tree_cut(", "cutRows:texture_2d<f32>,"] : ["mat4 tree_cut(", "sampler2D cutRows,"];
    // Three.js declares the texture by its name.
    const source = (wgpu ? CUT_WGSL : readable(CUT_GLSL)).replace(/(@group\(0\)\s*@binding\(0\)\s*var|uniform[^;]*sampler2D)\s*cut_rows[^;]*;/, ""), from = source.indexOf(entry);
    // In GLSL a texture is its own sampler (`barkFunction`).
    const own = wgpu ? "" : "#define cut_rows_sampler cut_rows\n";
    return (wgpu ? t.wgslFn : t.glslFn)(entry + handed + source.slice(from + entry.length), [(wgpu ? t.wgsl : t.glsl)(own + source.slice(0, from))]);
  };
  const look = t.Fn((builder: Node) => asked(builder.renderer.backend.isWebGPUBackend === true)(map, place.xyz, rest, form.mul(side), rest.dFdx(), rest.dFdy(), t.attribute("color", "vec3")), "mat4")().toVar();
  const far = t.positionView.length().max(1e-6);
  const near = t.cameraProjectionMatrix.mul(t.vec4(t.positionView.sub(t.positionView.div(far).mul(place.w).mul(far.mul(1e-5).add(2e-5))), 1));
  const clip = t.cameraProjectionMatrix.mul(t.vec4(t.positionView, 1));
  Object.assign(material, {
    vertexColors: false,
    colorNode: look.element(0).xyz,
    roughnessNode: look.element(0).w,
    normalNode: t.transformNormalToView(look.element(1).xyz.mul(side)).normalize(),
    vertexNode: t.vec4(clip.xy, near.z.div(near.w).mul(clip.w), clip.w),
  });
}

/** `faces` as one mesh the stump shows (1) or the piece (-1), and what to free
 * with it. */
export function faceMesh(faces: CutFaces, ends: Ends, skin: Skin, side: 1 | -1): { mesh: Mesh; own: { dispose(): void }[] } {
  const rows = numbers(faces.table), material = timber(skin, rows, side), mesh = new Mesh(faceGeometry(faces, ends, side), material);
  return { mesh, own: [material, rows] };
}

/** One point's worth of face: with it a renderer readies the program they all
 * are drawn with before there is one. */
export const SPECK: CutFaces = { positions: new Float32Array(9), normals: new Int16Array(12), places: new Float32Array(9), indices: new Uint32Array(3), table: new Float32Array(64), rows: [0] };

export function faceGeometry({ positions, normals, places, rows, table, indices }: CutFaces, { colours, limbs }: Ends, side: 1 | -1): BufferGeometry {
  const count = positions.length / 3, geometry = new BufferGeometry();
  const looks = new Float32Array(3 * count), cut = new Float32Array(4 * count), shade = new Uint8Array(4 * count), colour = new Float32Array(3 * count), rides = new Uint32Array(count);
  // Number by number: a face close up has tens of thousands of vertices.
  for (let v = 0, face = 0; v < count; v++) {
    const row = places[3 * v], out = places[3 * v + 1];
    while (rows[face] < row) face++;
    for (let c = 0; c < 3; c++) {
      looks[3 * v + c] = side * normals[4 * v + c] / 32767;
      cut[4 * v + c] = places[3 * v + c];
      colour[3 * v + c] = colours[face][c];
    }
    // The years the wood has, of which the outline has none left.
    cut[4 * v + 3] = (1 - out) * Math.min(table[row + 32], 131000);
    shade[4 * v] = 255 * (1 - normals[4 * v + 3] / 32767) + 0.5;
    if (limbs) rides[v] = limbs[face];
  }
  geometry.setAttribute("position", new BufferAttribute(positions, 3));
  geometry.setAttribute("normal", new BufferAttribute(looks, 3));
  geometry.setAttribute("aCut", new BufferAttribute(cut, 4));
  geometry.setAttribute("aShade", new BufferAttribute(shade, 4, true));
  geometry.setAttribute("color", new BufferAttribute(colour, 3));
  if (limbs) geometry.setAttribute("aLimbId", new BufferAttribute(rides, 1));
  geometry.setIndex(new BufferAttribute(side < 0 ? indices.slice().reverse() : indices, 1));
  return geometry;
}

/** `material` with the tree's pose as it is now: what fell sways no more. */
export function stilled(material: Material, poses: BendUniforms): Material {
  const made = material.clone();
  made.onBeforeCompile = (shader, renderer) => {
    material.onBeforeCompile(shader, renderer);
    Object.assign(shader.uniforms, poses);
  };
  made.customProgramCacheKey = () => material.customProgramCacheKey();
  return made;
}
