/* The stems too light to be a piece: all of them are one mesh of wood, one of
 * faces and one of leaves, whose every vertex or placement names its stem
 * (`aStem`), and the vertex stage puts it where that stem is by then. No vertex
 * is written again while they fall. */
import { DataTexture, FloatType, MeshDepthMaterial, MeshDistanceMaterial, Quaternion, RGBADepthPacking, RGBAFormat, Vector3, type BufferGeometry, type InstancedMesh, type Material, type Mesh, type MeshStandardMaterial } from "three";
import type * as TSL from "three/tsl";
import { at, chunk } from "./light";

// eslint-disable-next-line @typescript-eslint/no-explicit-any
type Node = any;
/** What a material has beside Three.js's own: the texture it is drawn by, for
 * `WebGPURenderer`, which draws all of one name by the nodes of the first. */
export type Drawn = Material & { stemRows?: DataTexture; cutRows?: DataTexture; cutSide?: number; positionNode?: Node };

/** Stems beside each other in the texture, two texels each: the turn, and the
 * way after it. */
const WIDE = 128;
const DECLARED = /* glsl */ `
uniform sampler2D stemRows;
attribute vec4 aStem;
vec4 stemTurn;
vec3 stemWay;
vec3 stemTurned(vec3 v) {
	vec3 t = 2.0 * cross(stemTurn.xyz, v);
	return v + stemTurn.w * t + cross(stemTurn.xyz, t);
}
`;
/** Three.js places an instance after these, so its stem's turn and way are
 * written in the element's own space, as the wind's are (`./bend`). */
const FOUND = /* glsl */ `
	int stem = int(dot(aStem.xyz, vec3(255.0, 65280.0, 16711680.0)) + 0.5);
	stemTurn = texelFetch(stemRows, ivec2(stem % ${WIDE} * 2, stem / ${WIDE}), 0);
	stemWay = texelFetch(stemRows, ivec2(stem % ${WIDE} * 2 + 1, stem / ${WIDE}), 0).xyz;
	#ifdef USE_INSTANCING
		mat3 stemPlaced = mat3(instanceMatrix);
		vec3 stemScales = max(vec3(dot(stemPlaced[0], stemPlaced[0]), dot(stemPlaced[1], stemPlaced[1]), dot(stemPlaced[2], stemPlaced[2])), 1e-20);
	#endif
`;
const NORMAL = /* glsl */ `
	#ifdef USE_INSTANCING
		objectNormal = stemTurned(stemPlaced * (objectNormal / stemScales)) * stemPlaced;
	#else
		objectNormal = stemTurned(objectNormal);
	#endif
`;
const POSITION = /* glsl */ `
	#ifdef USE_INSTANCING
		transformed = (stemTurned(stemPlaced * transformed) + (stemTurned(instanceMatrix[3].xyz) + stemWay - instanceMatrix[3].xyz)) * stemPlaced / stemScales;
	#else
		transformed = stemTurned(transformed) + stemWay;
	#endif
`;
/** The pattern of a face turns with its stem, after the wind's turn: the two as
 * one, as `telperionCompose` has it (`./bend`), which only a tree in the wind has. */
const FACE = "vCutTurn = vec4(stemTurn.w * vCutTurn.xyz + vCutTurn.w * stemTurn.xyz + cross(stemTurn.xyz, vCutTurn.xyz), stemTurn.w * vCutTurn.w - dot(stemTurn.xyz, vCutTurn.xyz));";
/** Bark is measured from the foot of the tree, turned as its stem is. */
const FOOT = "mat4 barkStand = modelMatrix;", PLACE = "* transformed / barkSize";

/** The stock vertex shader `source`, already written over, with the stems in it. */
function vertex(source: string): string {
  let made = DECLARED + at(at(source, "void main() {", FOUND), chunk("skinnormal_vertex"), NORMAL);
  made = at(made, chunk("displacementmap_vertex"), POSITION + (source.includes("vCutTurn") ? FACE : ""));
  if (!source.includes(FOOT)) return made;
  return at(at(made, FOOT, "barkStand[3] += modelMatrix * vec4(stemWay, 0.0);"), PLACE, "* (transformed - stemWay) / barkSize", false);
}

const NODES = new WeakMap<object, Node>();
/** The same for `WebGPURenderer`, over what already moves a vertex: here
 * Three.js has placed the instance before. One node serves all that move alike. */
function nodes(tsl: typeof TSL, moved?: Node): Node {
  const t = tsl as unknown as Record<string, Node>, prior = moved ?? t.positionLocal;
  const had = NODES.get(prior);
  if (had) return had;
  const rows = t.texture(new DataTexture()).setName("stem_rows").onObjectUpdate(({ object }: { object: Mesh }) => (object.material as Drawn).stemRows);
  const made = t.Fn(({ geometry, object }: { geometry: BufferGeometry; object: Mesh }) => {
    const name = geometry.hasAttribute("aOrigin") ? t.attribute("aOrigin", "vec4").w : t.attribute("aStem", "vec4").xyz.dot(t.vec3(255, 65280, 16711680));
    const at = t.vec3(prior).toVar(), stem = name.add(0.5).toInt().toVar();
    const of = (k: number) => rows.load(t.ivec2(stem.mod(t.int(WIDE)).mul(2).add(k), stem.div(t.int(WIDE)))).toVar();
    const turn = of(0), way = of(1).xyz;
    // Only wood and its faces read these, and a cone has no room for them:
    // WebGPU hands a fragment sixteen values at most.
    if (!(object as Partial<InstancedMesh>).isInstancedMesh) {
      t.varyingProperty("vec4", "vStemTurn").assign(turn);
      t.varyingProperty("vec3", "vStemWay").assign(way);
    }
    t.normalLocal.assign(stemTurned(t, turn, t.normalLocal));
    return stemTurned(t, turn, at).add(way);
  })();
  NODES.set(prior, made);
  return made;
}
/** `v` turned by the quaternion `turn`, both nodes. */
export function stemTurned(t: Record<string, Node>, turn: Node, v: Node): Node {
  const across = turn.xyz.cross(v).mul(2).toVar();
  return v.add(across.mul(turn.w)).add(turn.xyz.cross(across));
}

/** What a shadow is drawn with where the tree has nothing of its own for it:
 * one for the leaves cut to their outline and one for the rest, since Three.js
 * hands each the map of the mesh it draws. */
const SHADOWS = [0, 1].map(() => [new MeshDepthMaterial({ depthPacking: RGBADepthPacking }), new MeshDistanceMaterial()] as const);

/** Says once that a file did not come without which something is not drawn as
 * it should be. The frame that asked is long over, so the page is told as of
 * any error nothing caught: a throw in a later frame would stop its loop. */
export const unfetched = (what: string) => (cause: unknown): void => reportError(Error(`Drawing a cut tree failed: ${what}`, { cause }));
/** `three/tsl`, asked for once in a page. */
let fetched: Promise<typeof TSL | void> | undefined;

/** Where each of some stems is, and the materials that draw them there. */
export class Stems {
  private readonly rows: DataTexture;
  /** Each material of theirs, by the one it stands in for. */
  private readonly made = new Map<Material, Material>();
  constructor(
    /** The middle of each, which it turns about, one after another. */
    private readonly middles: Float32Array, public tsl?: typeof TSL) {
    const high = Math.ceil(middles.length / (3 * WIDE)), texels = new Float32Array(8 * WIDE * high);
    for (let k = 3; k < texels.length; k += 8) texels[k] = 1;
    this.rows = new DataTexture(texels, 2 * WIDE, high, RGBAFormat, FloatType);
    this.rows.needsUpdate = true;
  }

  /** `material` for what is named by stem. */
  private of<M extends Material>(material: M): M {
    const { made, tsl, rows } = this, had = made.get(material);
    if (had) return had as M;
    const own = material.clone() as M & Drawn;
    // Three.js copies only what it knows: the nodes are the tree's own.
    for (const name of Object.keys(material) as (keyof M)[]) if (!(name in own)) own[name] = (material as M & Drawn)[name];
    own.stemRows = rows;
    if (tsl) own.positionNode = nodes(tsl, own.positionNode);
    own.onBeforeCompile = (shader, renderer) => {
      material.onBeforeCompile(shader, renderer);
      shader.uniforms.stemRows = { value: rows };
      shader.vertexShader = vertex(shader.vertexShader);
    };
    own.customProgramCacheKey = () => `${material.customProgramCacheKey()}:stems`;
    made.set(material, own);
    return own;
  }
  /** Draws `mesh`, and its shadow, where its stems are. */
  draw(mesh: Mesh): void {
    const material = mesh.material as MeshStandardMaterial, [depth, distance] = SHADOWS[+(material.alphaTest > 0)];
    mesh.material = this.of(material);
    mesh.customDepthMaterial = this.of(mesh.customDepthMaterial ?? depth);
    mesh.customDistanceMaterial = this.of(mesh.customDistanceMaterial ?? distance);
    if (!this.tsl) {
      const before = mesh.onBeforeRender;
      mesh.onBeforeRender = (...drawn) => {
        before.apply(mesh, drawn);
        if ("isWebGPURenderer" in drawn[0]) this.noded();
      };
    }
    // They fall out of the bounds they stood in.
    mesh.frustumCulled = false;
  }

  /** Fetches what `WebGPURenderer` moves them by, for a tree built without: it
   * draws plain materials too, but reads none of the shader code in them. */
  private noded(): void {
    fetched ??= import("three/tsl").catch(unfetched("three/tsl could not be fetched, so its light stems hang where they stood. Give buildThreeTree the option tsl"));
    this.noding ??= fetched.then(tsl => {
      if (!tsl) return;
      this.tsl = tsl;
      for (const own of this.made.values() as Iterable<Drawn>) {
        own.positionNode = nodes(tsl, own.positionNode);
        own.needsUpdate = true;
      }
    });
  }
  private noding?: Promise<void>;

  /** Puts each where `ways` has it from `at` on, its middle and its turn, or
   * `share` of the way from there to the next such row. */
  lay(ways: Float32Array, at: number, share: number): void {
    const { rows, middles } = this, texels = rows.image.data as Float32Array, count = middles.length / 3, turn = new Quaternion(), middle = new Vector3();
    for (let k = 0; k < count; k++) {
      const from = at + 7 * k, to = share ? from + 7 * count : from;
      Quaternion.slerpFlat(texels as unknown as number[], 8 * k, ways as unknown as number[], from + 3, ways as unknown as number[], to + 3, share);
      middle.fromArray(middles, 3 * k).applyQuaternion(turn.fromArray(texels, 8 * k));
      for (let c = 0; c < 3; c++) texels[8 * k + 4 + c] = ways[from + c] + share * (ways[to + c] - ways[from + c]) - middle.getComponent(c);
    }
    rows.needsUpdate = true;
  }

  /** The same stems where they are now, for the clones `meshes` of what draws
   * these, to fall by themselves. */
  twin(meshes: readonly Mesh[]): Stems {
    const own = new Stems(this.middles, this.tsl), from = new Map([...this.made].map(([base, made]) => [made, base]));
    (own.rows.image.data as Float32Array).set(this.rows.image.data as Float32Array);
    for (const mesh of meshes) {
      const { material, customDepthMaterial: depth, customDistanceMaterial: distance } = mesh;
      Object.assign(mesh, { material: from.get(material as Material), customDepthMaterial: depth && from.get(depth), customDistanceMaterial: distance && from.get(distance) });
      own.draw(mesh);
    }
    return own;
  }
  dispose(): void { for (const own of [this.rows, ...this.made.values()]) own.dispose(); }
}
