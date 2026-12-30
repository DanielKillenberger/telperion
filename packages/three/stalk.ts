/* The stalks of flowers and fruit: the stalk under each floret, the cup it
 * ends in and the rachis an inflorescence hangs from. Their vertices stand
 * together at the flower's base until the vertex stage lays them, by the
 * reference renderer's own maths (`./stalk.generated`), so one flower mesh
 * serves every length and every droop. A rachis is an instance of its own
 * (`KIND.rachis`) and draws nothing else. This file is fetched only for a
 * tree that flowers. */
import type { BufferGeometry, InstancedMesh, MeshStandardMaterial, Vector3, Vector4 } from "three";
import type * as TSL from "three/tsl";
import { STALK_GLSL, STALK_WGSL } from "./stalk.generated";
import type { Coned } from "./cone";
import { placedColumns, readable } from "./surface.webgpu";

/** The family's stalks: what lays them, their two colours, whether their
 * flowers carry a stage of growth, this file once it has come, and what makes
 * a cone's stalk of one. */
export interface Stalk { rows: Vector4; load: number; colours: [Vector3, Vector3]; staged: boolean; laid?: typeof import("./stalk"); cone?: Coned }

export const stalkUniforms = ({ rows, load, colours: [stalk, cup] }: Stalk) =>
  ({ stalkRows: { value: rows }, stalkLoad: { value: load }, stalkColour: { value: stalk }, stalkCup: { value: cup } });

/** Before the vertex stage. */
export const STALK_DECLARED = `varying float vStalk;
uniform vec4 stalkRows;
uniform float stalkLoad;
${STALK_GLSL}
`;
/** After `beginnormal_vertex`: where the stalk's vertex stands and faces, in
 * the flower's own space, since Three.js places the instance after. */
export const stalkNormal = ({ staged, cone }: Stalk) => /* glsl */ `
vStalk = 0.0;
#ifdef USE_INSTANCING
bool stalkOrgan = aShade.y > 0.25 && aShade.y < 0.75, stalkOwn = stalkOrgan && aAlong.x < -0.5;
mat3 stalkBack = transpose(mat3(instanceMatrix)) / max(dot(instanceMatrix[0].xyz, instanceMatrix[0].xyz), 1e-20);
mat4 stalkLaid = mat4(0.0);
if (stalkOwn) {
stalkLaid = tree_stalk(aAlong.xy, instanceMatrix, ${staged ? "aStage.yw" : "vec2(0.0, 1.0)"}, stalkRows, stalkLoad);${cone?.stalk ?? ""}
objectNormal = stalkBack * stalkLaid[1].xyz;
vStalk = stalkLaid[2].x;
}
#endif`;
/** After `begin_vertex`. */
export const STALK_POSITION = /* glsl */ `
#ifdef USE_INSTANCING
if (stalkOwn) transformed = stalkBack * (stalkLaid[0].xyz - instanceMatrix[3].xyz);
if (stalkOrgan && (aAlong.x < -1.5) != (aShade.y < 0.44)) transformed = vec3(0.0);
#endif`;
/** Before the fragment stage. */
export const STALK_FRAGMENT_DECLARED = "varying float vStalk;\nuniform vec3 stalkColour, stalkCup;\n";
/** Once the point has its colour: a stalk's own, which mirrors nothing. */
export const STALK_COLOUR = /* glsl */ `
if (vStalk > 0.5) {
diffuseColor.rgb = treeDye * (vStalk > 1.0001 ? stalkCup : stalkColour);
treeSheen = 0.0;
treeMirror = 1e-4;
}`;
/** Once the tissue is known: no light passes a stalk, and among its flowers it
 * is lit as green tissue, not as a petal. */
export const STALK_TISSUE = "if (vStalk > 0.5) { treePassed = vec3(0); treeKind = 1.0; }";

// eslint-disable-next-line @typescript-eslint/no-explicit-any
type Node = any;
interface Builder { geometry: BufferGeometry; object: InstancedMesh; renderer: { backend: { isWebGPUBackend?: boolean } } }

/** `tree_stalk` as a callable node. */
function stalkFunction(t: Record<string, Node>, wgpu: boolean): Node {
  const source = wgpu ? STALK_WGSL : readable(STALK_GLSL), at = source.indexOf(wgpu ? "fn tree_stalk(" : "mat4 tree_stalk(");
  return (wgpu ? t.wgslFn : t.glslFn)(source.slice(at), [(wgpu ? t.wgsl : t.glsl)(source.slice(0, at))]);
}

/** Lays the stalks under `WebGPURenderer`, over whatever already moves the
 * flowers' vertices: here Three.js has placed the instance before. */
export function layStalks(material: MeshStandardMaterial, tsl: typeof TSL, stalk: Stalk): void {
  const t = tsl as unknown as Record<string, Node>, drawn = material as unknown as { positionNode?: Node };
  const prior = drawn.positionNode ?? t.positionLocal, asked = new Map<boolean, Node>();
  const rows = t.uniform(stalk.rows), load = t.uniform(stalk.load);
  drawn.positionNode = t.Fn((builder: Builder) => {
    const { geometry, object, renderer } = builder, wgpu = renderer.backend.isWebGPUBackend === true;
    const at = t.vec3(prior).toVar(), which = t.varyingProperty("float", "vStalk");
    which.assign(0);
    if (!object.isInstancedMesh || !geometry.hasAttribute("aAlong")) return at;
    if (!asked.has(wgpu)) asked.set(wgpu, stalkFunction(t, wgpu));
    const along = t.attribute("aAlong", "vec3"), kind = t.attribute("aShade", "vec4").y, organ = kind.greaterThan(0.25).and(kind.lessThan(0.75));
    const placed = placedColumns(t, geometry);
    t.If(organ.and(along.x.lessThan(-0.5)), () => {
      const stage = stalk.staged ? t.attribute("aStage", "vec4").yw : t.vec2(0, 1), woody = stalk.cone?.widened?.(builder, along, t.mat4(...placed), rows);
      const laid = asked.get(wgpu)(along.xy, t.mat4(...placed), stage, rows, load).toVar();
      at.assign(laid.element(0).xyz);
      t.normalLocal.assign(laid.element(1).xyz);
      which.assign(laid.element(2).x);
      if (woody) at.assign(at.add(woody.by).max(t.vec3(-1e9, 0, -1e9)));
      if (woody) which.assign(which.min(woody.cup));
    });
    t.If(organ.and(along.x.lessThan(-1.5).notEqual(kind.lessThan(0.44))), () => { at.assign(placed[3].xyz); });
    return at;
  })();
}
