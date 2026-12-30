/* A flower that becomes a cone: its inner petals turn to scales that stand
 * open in the mesh, and each turns shut about its own foot by how large the
 * placement's scales are and how far they stand open. What the wood looks like
 * is the reference renderer's own maths (`./cone.generated`).
 *
 * A mesh has sixteen attributes at most, under WebGPU and under WebGL, so the
 * two bytes of a placement ride as one number behind its petals' colour, and
 * which vertex is the cone's body behind the foot of a scale. This file is
 * fetched only for a tree with cones. */
import type { BufferGeometry, InstancedMesh } from "three";
import type * as TSL from "three/tsl";
import { CONE_GLSL, CONE_WGSL } from "./cone.generated";
import { coneState, coneWood, scaleWood } from "./light.webgpu";
import { placedColumns, readable } from "./surface.webgpu";

/** What a stalk asks of its flower's cone once `tree_stalk` has laid it: how
 * far that moves it and how much of a cup it leaves, in GLSL and as nodes. */
export interface Coned { stalk: string; widened?(builder: Builder, along: Node, placed: Node, rows: Node): { by: Node; cup: Node } }

/** Before the vertex stage: a vertex off every scale has no turn. */
export const CONE_DECLARED = /* glsl */ `
attribute vec3 aTurn;
${CONE_GLSL}
vec2 coneState() { return vec2(mod(aPetal.w, 256.0), floor(aPetal.w / 256.0)) / 255.0; }
bool coneScale() { return dot(aTurn, aTurn) > 0.0; }
float coneWood(float petals) { return 1.0 - clamp(petals / max(coneState().x, 1e-3), 0.0, 1.0); }
`;
/** After `beginnormal_vertex`. */
export const CONE_NORMAL = "if (coneScale()) objectNormal = tree_shut(objectNormal, aTurn, coneState().y);";
/** After `begin_vertex`, in place of the petal's own growth. */
export const CONE_POSITION = "if (coneScale()) transformed = (aFoot.xyz + tree_shut(position - aFoot.xyz, aTurn, coneState().y)) * coneState().x;";
/** How much of the point is wood, how far its scale stands open and how ripe it is. */
export const CONE_VARYING = "varying vec3 vCone;\nvarying vec2 vScale;\n";
export const CONE_VARIED = "vCone = vec3(coneScale() ? coneWood(aStage.x) : 0.0, coneState().y, aStage.z);\nvScale = aAlong.xy;";
/** A scale is lit as wood, but reads its shadow as a petal does, a step toward
 * the sun on either side: so this comes after the shadow's place is found. */
export const CONE_KIND = "if (vCone.x > 0.5) vShade.y = 0.0;";
export const CONE_COLOUR = /* glsl */ `
if (vCone.x > 0.0) {
vec3 coneColour = diffuse * tree_scale(fruitColour, fruitRgb, 1.0 - vCone.x, vCone.z, vScale, fwidth(vScale.x), vCone.y, gl_FrontFacing);
diffuseColor.rgb = mix(diffuseColor.rgb, coneColour, vCone.x);
}`;
/** After `tree_stalk`: a cone has no cup, and its stalk runs into its foot. */
export const CONE_STALK = /* glsl */ `
float stalkWood = coneWood(aStage.x);
stalkLaid[0].xyz += tree_cone_stalk(aAlong.xy, instanceMatrix, aStage.w, stalkRows) * stalkWood;
stalkLaid[0].y = max(stalkLaid[0].y, 0.0);
if (stalkWood > 0.5) stalkLaid[2].x = min(stalkLaid[2].x, 1.0);`;
/** Bare wood mirrors nothing. */
export const CONE_MIRROR = "treeMirror = mix(treeMirror, 1e-4, vCone.x);";
export { CONE_GLSL };

// eslint-disable-next-line @typescript-eslint/no-explicit-any
type Node = any;
type Nodes = Record<string, Node>;
interface Builder { geometry: BufferGeometry; object: InstancedMesh; renderer: { backend: { isWebGPUBackend?: boolean } } }

/** The generated functions as callable nodes. */
function functions(t: Nodes, wgpu: boolean): Nodes {
  const parts = wgpu ? CONE_WGSL.split(/^(?=fn )/m) : readable(CONE_GLSL).split(/^(?=\w+ \w+\()/m), asked = /^(?:fn|vec3) (tree_\w+)\(/;
  const shared = [(wgpu ? t.wgsl : t.glsl)(parts.filter(part => !asked.test(part)).join(""))];
  return Object.fromEntries(parts.flatMap(part => {
    const name = asked.exec(part)?.[1];
    return name ? [[name, (wgpu ? t.wgslFn : t.glslFn)(part, shared)]] : [];
  }));
}

/** Where a flower that becomes a cone draws its vertices and in what colour,
 * for `WebGPURenderer`: `ripened` is its body's, `skin` that of ripe wood. */
export function coneNodes(tsl: typeof TSL, ripened: Node, skin: readonly [number, number, number]): { drawn: { positionNode: Node; colorNode: Node }; widened: Coned["widened"] } {
  const t = tsl as unknown as Nodes, { size, open } = coneState(t), at = t.attribute("aFoot", "vec4"), foot = at.xyz, body = at.w, turn = t.attribute("aTurn", "vec3");
  const petal = t.attribute("aPetal", "vec4").xyz, stage = t.attribute("aStage", "vec4");
  const made = new Map<boolean, Nodes>();
  const maths = ({ renderer }: Builder) => {
    const wgpu = renderer.backend.isWebGPUBackend === true, held = made.get(wgpu) ?? functions(t, wgpu);
    made.set(wgpu, held);
    return held;
  };
  const positionNode = t.Fn((builder: Builder) => {
    const own = t.positionLocal.toVar(), { tree_shut: shut } = maths(builder);
    const [x, y, z, seat] = placedColumns(t, builder.geometry), placed = (v: Node) => x.xyz.mul(v.x).add(y.xyz.mul(v.y)).add(z.xyz.mul(v.z));
    own.assign(own.sub(seat.xyz).mul(t.mix(stage.x, stage.y, body)).add(seat.xyz));
    t.If(turn.length().greaterThan(0), () => {
      own.assign(placed(shut(t.positionGeometry.sub(foot), turn, open).add(foot).mul(size).toVar()).add(seat.xyz));
      t.normalLocal.assign(placed(shut(t.normalGeometry, turn, open).toVar()).normalize());
    });
    return own;
  })();
  const colorNode = t.Fn((builder: Builder) => {
    const wood = scaleWood(t), place = t.attribute("aAlong", "vec3").xy;
    const scale = maths(builder).tree_scale(petal, t.vec3(...skin), wood.oneMinus(), stage.z, place, t.fwidth(place.x), open, t.frontFacing);
    return t.mix(t.mix(petal, ripened, body), scale, wood);
  })();
  const widened: Coned["widened"] = (builder, along, placed, rows) => {
    const wood = coneWood(t).toVar();
    return { by: maths(builder).tree_cone_stalk(along.xy, placed, stage.w, rows).mul(wood), cup: t.select(wood.greaterThan(0.5), 1, 2) };
  };
  return { drawn: { positionNode, colorNode }, widened };
}
