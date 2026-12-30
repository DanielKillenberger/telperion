/* A grown tree as Three.js objects, from `telperion`'s public output alone.
 *
 * The wood is one mesh a chunk on one bark material; the leaves and the
 * flowers are one instanced mesh each, every placement's matrix rebuilt by
 * `leafTransform` and its colour varied by the family's own rows
 * (`./colour`). A lobed or toothed leaf is cut to its outline by the output's
 * own mask, an ordinary alpha test. Only standard materials and instancing are
 * used, so the same group draws under `WebGLRenderer` and `WebGPURenderer`.
 *
 * An output built with `motion` also moves: each mesh carries the limb its
 * vertices or placements ride on, and its material bends them by the limbs'
 * poses (`./bend`), under `WebGLRenderer`. */
import {
  BufferAttribute, BufferGeometry, DataTexture, DoubleSide, Group, InstancedBufferAttribute, InstancedMesh,
  LinearFilter, LinearMipmapLinearFilter, Matrix4, Mesh, MeshDepthMaterial, MeshDistanceMaterial, MeshStandardMaterial, RGBADepthPacking, Vector2, Vector3, Vector4,
  type Material, type MeshStandardMaterialParameters, type Object3D,
} from "three";
import {
  decodeNormals, deformPoint, LEAF_WORDS, leafKey, leafScale, leafTransform, leafWords,
  type Contact, type ElementLevel, type Family, type LeafMask, type LeafReference, type SurfaceChunk, type TreeMotion, type TreeOutput, type Vector,
} from "telperion";
import type { Bark } from "./bark";
import type { Cutter, Standing, CutOptions, CutPiece, CutRegion, CutTool } from "./cut";
import { develop } from "./fruit";
import { bend, poseTexture, type BendUniforms } from "./bend";
import { counted, instanceColours, woodColours, type Seed, type Variation, corkColours } from "./colour";
import { bladed, withStalk } from "./leaf";
import { applied, channels, KIND, lightTree, PARTS, rgb, shadeOf } from "./light";
import type { Coned } from "./cone";
import type { Stalk } from "./stalk";
import { bare, dress, type Baking } from "./surface";

export type { CutOptions, CutPiece, CutPlane, CutRegion, CutTool } from "./cut";
export { buildThreeSteps, type ThreeTreeStep, type ThreeTreeSteps } from "./steps";

type Rows = Family["material"];
/** A moving tree's solver and what its materials read of it. */
interface Moving { solver: TreeMotion; uniforms: BendUniforms }

/** The tree's meshes, owning every geometry and material they draw with. */
export class TelperionThreeTree extends Group {
  // Declared, not defined: a class field costs the entry a helper and its comment.
  declare private disposed?: boolean;
  /** The children this tree added, built or copied, which dispose() detaches. */
  declare private readonly meshes: Object3D[];
  /** The instanced meshes whose instance buffers this tree frees. */
  declare private readonly instanced: InstancedMesh[];

  /** Settles once the tree is drawn with its bark's ridges and its leaves'
   * veins, or refuses by name where they could not be baked. Until then, and
   * where it refuses, the tree stands in its plain colours. */
  declare ready: Promise<void>;
  /** What the tree was drawn from, and what cuts it. */
  declare private skin?: Standing["skin"];
  declare private cutter?: Promise<Cutter>;
  /** Whether a clone draws from this tree's geometries. */
  declare private cloned?: boolean;

  constructor(private readonly parts: Mesh[] = [], private readonly materials: { dispose(): void }[] = [], private moving?: Moving, ready = Promise.resolve(), skin?: Standing["skin"]) {
    super();
    this.skin = skin;
    this.ready = ready;
    this.meshes = [...parts];
    this.instanced = parts.filter(part => part instanceof InstancedMesh);
    if (parts.length) this.add(...parts);
  }

  /** The motion this tree was built with; a tree without one says how to get it. */
  private get motion(): Moving {
    if (!this.moving) throw Error("This tree does not move: build its output with { motion: true }");
    return this.moving;
  }
  /** The poses the tree is drawn with: the pose texture's own floats, a
   * copy no read of the solver rewrites. */
  private get poses(): Float32Array { return this.motion.uniforms.telperionPoses.value.image.data as Float32Array; }

  /** The wind from the next `updateMotion` on (`TreeMotion.setWind`). */
  setWind(strength: number, direction?: number, gust?: number): void { this.motion.solver.setWind(strength, direction, gust); }

  /** The spheres pressing on the tree, in its own space (`TreeMotion.setContacts`). */
  setContacts(contacts: readonly Contact[]): void { this.motion.solver.setContacts(contacts); }

  /** Steps the limbs to `timeSeconds` and returns whether any is off rest.
   * The poses are uploaded only while one is; a tree at rest draws as a still
   * one and costs no upload. */
  updateMotion(timeSeconds: number): boolean {
    const { solver, uniforms } = this.motion;
    this.poses.set(solver.advance(timeSeconds));
    const moves = !solver.settled();
    if (moves) uniforms.telperionPoses.value.needsUpdate = true;
    uniforms.telperionMoving.value = moves;
    return moves;
  }

  /** Draws the tree with `poses`, for a consumer stepping the solver itself:
   * `POSE_FLOATS` floats for each of the tree's limbs, or it is refused by name. */
  applyPoses(poses: Float32Array): void {
    const { uniforms } = this.motion, held = this.poses;
    if (poses.length !== held.length) throw Error(`The tree's limbs take ${held.length} pose floats, not ${poses.length}`);
    if (poses !== held) held.set(poses);
    uniforms.telperionPoses.value.needsUpdate = uniforms.telperionMoving.value = true;
  }

  /** Where `restPoint`, a point of limb `limbId` at rest in the tree's own
   * space, stands as the tree is drawn. */
  deformPoint(limbId: number, restPoint: readonly [number, number, number]): Vector {
    return deformPoint(this.poses, limbId, restPoint);
  }

  /** What cuts the tree, fetched for the first cut. */
  private get cuts(): Promise<Cutter> {
    const { parts, meshes, instanced, materials, ready, skin, cloned } = this;
    if (this.disposed) throw Error("A tree that was disposed of cannot be cut");
    if (!skin || cloned) throw Error("A tree that is a clone, or has clones, cannot be cut: they share their meshes. Build this one its own with buildThreeTree");
    return this.cutter ??= import("./cut").then(({ Cutter }) => new Cutter({ tree: this, skin, parts, meshes, instanced, materials, ready, gone: () => !!this.disposed }));
  }
  /** Cuts off all that lies behind every plane of `region`, in the tree's own
   * space, as `tool` cuts, and answers with the pieces that fall, the heaviest
   * first: none where no wood was in it. They hang on the tree until the game
   * takes them: `scene.attach(piece)`. */
  async cut(region: CutRegion, tool: CutTool = "chainsaw", { smallest, ground }: CutOptions = {}): Promise<CutPiece[]> { return (await this.cuts).cut({ region, tool, smallest, ground }); }
  /** Readies the tree to be cut, so that a cut is there at once. It holds the
   * tree a second time, until `releaseCut`. */
  async prepareCut(): Promise<void> { return (await this.cuts).prepare(); }
  /** Lets go of the tree held to be cut. A later cut holds it again. */
  async releaseCut(): Promise<void> { (await this.cutter)?.release(); }

  /** Three.js clones through here. A clone shares this tree's geometries and
   * materials, which this tree frees, and owns the instance buffers Three.js
   * copied for its own instanced meshes. A moving tree's clone is drawn, and
   * casts its shadow, with the same poses and holds no motion of its own. */
  copy(source: Object3D, recursive?: boolean): this {
    const had = this.children.length;
    super.copy(source, recursive);
    this.ready = (source as this).ready;
    (source as this).cloned = true;
    const copied = this.children.slice(had);
    copied.forEach((child, k) => {
      const original = source.children[k];
      shadowed(child, original);
      // Developing flowers and cut faces ask for what their renderer needs.
      if (original instanceof InstancedMesh && original.geometry.hasAttribute("aStage") || original.name === "cut")
        child.onBeforeRender = original.onBeforeRender;
    });
    this.meshes.push(...copied);
    for (const child of copied) if (child instanceof InstancedMesh) this.instanced.push(child);
    return this;
  }

  /** Frees every geometry, material, instance buffer and pose texture the
   * tree allocated and removes its meshes; a second call does nothing. */
  dispose(): void {
    if (this.disposed) return;
    this.disposed = true;
    void this.releaseCut();
    this.moving?.uniforms.telperionPoses.value.dispose();
    this.moving = undefined;
    for (const part of this.parts) part.geometry.dispose();
    for (const mesh of this.instanced) mesh.dispose();
    for (const material of this.materials) material.dispose();
    if (this.meshes.length) this.remove(...this.meshes);
    this.parts.length = this.materials.length = this.instanced.length = this.meshes.length = 0;
    super.dispose();
  }
}

/** How a tree is drawn. */
export interface ThreeTreeOptions {
  /** The three/tsl module, which WebGPURenderer needs to light the tree as
   * its species is lit and to draw developing fruit. */
  tsl?: typeof import("three/tsl");
  /** `false` leaves the materials as Three.js lights them, for a game that
   * writes its own shader over them; the colours and `aShade` stay. */
  crownLight?: boolean;
  /** How far a leaf or a flower may stray from its finest mesh, in metres at
   * the largest it stands in the tree: the coarsest of its levels within that
   * is drawn. The finest by default. */
  error?: number;
  /** How many texels a side the maps of the bark and of the leaves have, a
   * power of two; 512 unless said. A worker bakes them and `ready` tells when
   * they are drawn. `false` leaves the tree its plain colours, as
   * `crownLight: false` does and as a tree built where no worker runs. */
  maps?: number | false;
  /** `true` draws every part with one material, for a game that merges the
   * tree into one mesh on it, and gives every part a `color` and, where the
   * leaf has an outline, a `uv`. It costs the leaves a longer shader, so it is
   * off unless said. */
  merged?: boolean;
}

/** The tree `output` holds, coloured and lit by the `family` it was built
 * from. An output carrying neither wood nor leaves, a malformed buffer or a
 * material row that is not a number is refused by name. */
export function buildThreeTree(output: TreeOutput, of: Family, { tsl, crownLight = true, error = 0, maps = 512, merged = false }: ThreeTreeOptions = {}): TelperionThreeTree {
  if (!output.surface && !output.foliage) {
    throw Error("Tree output has neither a surface nor foliage: build it with { surface: true } or { foliage: true }");
  }
  // A stored output of 0.6.2 has twelve numbers for its bark's maps, drawn when
  // every bark that did not peel had plates of one shape, whatever its row said.
  const family = output.maps.bark.length > 12 ? of : { ...of, material: { ...of.material, plateStretch: 3.44 } };
  const m = applied(family);
  const variation = rows(m);
  const parts: Mesh[] = [], materials: { dispose(): void }[] = [];
  const moving: Moving | undefined = output.motion && {
    solver: output.motion,
    uniforms: { telperionPoses: { value: poseTexture(output.motion.poses().slice()) }, telperionMoving: { value: !output.motion.settled() } },
  };
  const own = <M extends Material>(made: M): M => {
    if (moving) bend(made, moving.uniforms);
    materials.push(made);
    return made;
  };
  const shadow = () => ({ customDepthMaterial: own(new MeshDepthMaterial({ depthPacking: RGBADepthPacking })), customDistanceMaterial: own(new MeshDistanceMaterial()) });
  const bakings: Baking[] = [], baked = crownLight && maps !== false && typeof Worker !== "undefined";
  const surface = (inputs: readonly number[] | null, repeats: boolean) => {
    if (!baked || !inputs) return;
    const made = bare(repeats);
    bakings.push({ surface: made, inputs, repeats });
    return made;
  };
  const skinned = output.surface && surface(output.maps.bark, true), veins = output.foliage && surface(output.maps.leaf, false);
  // A stored output of 0.6.2 names no place: its bark starts where it did.
  const { barkPlace = [0, 0] } = output.diagnostics as Partial<TreeOutput["diagnostics"]>;
  const bark: Bark | undefined = skinned && { ...skinned, place: new Vector2(...barkPlace) };
  if (bark && output.maps.marks) bark.marks = { rows: new Matrix4().fromArray(output.maps.marks) };
  const blade = veins && { ...veins, margin: output.maps.margin };
  const material = (parameters: MeshStandardMaterialParameters, maps: Parameters<typeof lightTree>[3]) => {
    const made = own(new MeshStandardMaterial(parameters));
    if (crownLight) lightTree(made, family, tsl, maps);
    return made;
  };
  const leaf = { side: DoubleSide, roughness: 1 - m.cuticleGloss }, mask = output.foliage?.mask;
  const cut = mask && { map: outline(mask, output.foliage!.positions.length / 3), alphaTest: 0.5 };
  if (cut) materials.push(cut.map);
  const { stalks, development } = output.organ ?? {}, also: Promise<void>[] = [];
  const stalk: Stalk | undefined = crownLight && stalks && !merged
    ? { rows: new Vector4(...stalks.rows), load: stalks.load, colours: [new Vector3(...stalks.colours[0]), new Vector3(...stalks.colours[1])], staged: !!development } : undefined;
  const whole = merged ? material({ ...leaf, ...cut, vertexColors: true }, { bark, leaf: blade }) : undefined;
  if (output.surface) {
    const skin = whole ?? material({ vertexColors: true, roughness: m.barkRoughness }, { bark });
    output.surface.chunks.forEach((chunk, k) => parts.push(wood(chunk, k, skin, m)));
    if (bark?.marks) also.push(import("./marks").then(({ MARKED }) => {
      bark.marks!.shader = MARKED;
      skin.needsUpdate = true;
    }));
  }
  if (output.foliage) {
    const { positions, coords, leaves, reference } = output.foliage, indices = drawn(output.foliage, error);
    placed("leaves", coords, positions);
    const key: Seed = i => leafKey(leafWords(leaves, i));
    const colours = instanceColours(leaves.length / LEAF_WORDS, rgb(m, "leafFront"), variation, key);
    parts.push(placements("foliage", positions, indices, leaves, reference, whole ?? material({ ...leaf, ...cut }, { leaf: blade }), colours));
    shaded(parts.at(-1)!, KIND.leaf, leaves, output.foliage.skyVisibility, key);
    parts.at(-1)!.geometry.setAttribute("aAlong", new BufferAttribute(bladed(coords, output.foliage.indices, output.foliage.blades), 3));
    if (mask) parts.at(-1)!.geometry.setAttribute("uv", new BufferAttribute(mask.uv, 2));
    if (moving) ride(parts.at(-1)!, output.foliage.limbIds, leaves.length / LEAF_WORDS, InstancedBufferAttribute);
  }
  if (output.prickles) {
    const { positions, up, widths, leaves, reference, skyVisibility, limbIds } = output.prickles, count = leaves.length / LEAF_WORDS;
    const cork = whole ?? material({ vertexColors: true, roughness: m.barkRoughness }, {});
    const prickles = placements("prickles", positions, drawn(output.prickles, error), leaves, reference, cork, new Float32Array(3 * count).fill(1), widths);
    prickles.geometry.setAttribute("color", new BufferAttribute(corkColours(up, rgb(m, "bark")), 3));
    shaded(prickles, KIND.wood, leaves, skyVisibility);
    if (moving) ride(prickles, limbIds, count, InstancedBufferAttribute);
    parts.push(prickles);
  }
  if (output.organ) {
    const { positions, leaves, reference, coords } = output.organ, indices = drawn(output.organ, error);
    placed("flowers", coords, positions);
    const colours = instanceColours(leaves.length / LEAF_WORDS, rgb(m, "bloomFront"), variation);
    parts.push(placements("flowers", positions, indices, leaves, reference, (!development && whole) || material({ ...leaf }, { stalk }), colours));
    shaded(parts.at(-1)!, KIND.flower, leaves, output.organ.skyVisibility);
    // A rachis bears no flower: it draws its own stalk, or nothing.
    const flowers = parts.at(-1) as InstancedMesh, kinds = flowers.geometry.getAttribute("aShade").array;
    for (let i = 0; i < flowers.count; i++) if (leaves[LEAF_WORDS * i + 2] >>> 31) {
      kinds[4 * i + 1] = KIND.rachis;
      if (!stalk) for (let k = 0; k < 12; k++) flowers.instanceMatrix.array[16 * i + k] = 0;
    }
    parts.at(-1)!.geometry.setAttribute("aAlong", new BufferAttribute(coords, 2));
    if (moving) {
      ride(flowers, output.organ.limbIds, flowers.count, InstancedBufferAttribute);
      const seats = seated(leaves, flowers.instanceMatrix.array);
      if (seats) flowers.geometry.setAttribute("aSeat", new InstancedBufferAttribute(seats, 3));
    }
  }
  if (moving) {
    if (output.surface) output.surface.chunks.forEach((chunk, k) => ride(parts[k], chunk.limbIds, chunk.positions.length / 3, BufferAttribute));
    // Three.js hands a shadow material the map of the mesh it draws:
    // the cut leaves take a pair of their own, so no frame recompiles a shared one.
    const uncut = shadow();
    for (const part of parts) shadowed(part, (part.material as MeshStandardMaterial).alphaTest ? shadow() : uncut);
  }
  let coned: Promise<Coned> | undefined;
  if (output.organ?.development) {
    const flowers = parts.at(-1)! as InstancedMesh;
    shadowed(flowers, shadow());
    coned = develop(flowers, output.organ, m, tsl);
    if (coned) also.push(coned.then(() => {}));
  }
  if (stalk) {
    const flowers = parts.at(-1)!.material as MeshStandardMaterial;
    also.push(Promise.all([import("./stalk"), coned]).then(([laid, cone]) => {
      Object.assign(stalk, { laid, cone });
      // What was compiled before the stalks came must not serve after.
      const key = `${flowers.customProgramCacheKey()}:stalk`;
      flowers.customProgramCacheKey = () => key;
      if (tsl) laid.layStalks(flowers, tsl, stalk);
      flowers.needsUpdate = true;
    }));
  }
  if (merged) for (const { geometry } of parts) alike(geometry, mask);
  const dressed = dress(bakings, maps || 0, also);
  materials.push(dressed);
  return new TelperionThreeTree(parts, materials, moving, dressed.ready, { family: of, tsl, moving: moving?.uniforms });
}

/** The coarsest level of a leaf's or a flower's mesh that strays at most
 * `error` metres where it stands largest, or the finest mesh. */
function drawn({ indices, levels, leaves }: { indices: Uint32Array; levels?: ElementLevel[]; leaves: Uint32Array }, error: number): Uint32Array {
  if (!error || !levels) return indices;
  let largest = 0;
  for (let i = 0; i < leaves.length / LEAF_WORDS; i++) largest = Math.max(largest, leafScale(leafWords(leaves, i)));
  const coarse = levels.find(level => level.error * largest <= error)?.indices;
  return coarse ? withStalk(coarse, indices, levels) : indices;
}

/** The leaf's outline as a white texture whose alpha cuts the leaf. */
export function outline({ edge, texels, uv }: LeafMask, vertices = uv.length / 2): DataTexture {
  if (texels.length !== 4 * edge * edge || uv.length !== 2 * vertices) throw Error("The leaf mask is malformed");
  return Object.assign(new DataTexture(texels, edge, edge), {
    magFilter: LinearFilter, minFilter: LinearMipmapLinearFilter, generateMipmaps: false, mipmaps: smaller(edge, texels), needsUpdate: true,
  });
}

/** The outline and its copies for a leaf that shows smaller, each half as wide
 * down to one texel and each texel the mean of the four it stands for. The last
 * always shows: a leaf seen edge-on reads it alone, and would vanish where its
 * outline fills less than half its square. `WebGPURenderer`'s own rounds a
 * maple's just below that. */
function smaller(edge: number, texels: Uint8Array): { data: Uint8Array; width: number; height: number }[] {
  const all = [{ data: texels, width: edge, height: edge }];
  for (let e = edge >> 1, from = texels; e; from = all.at(-1)!.data, e >>= 1) {
    const data = new Uint8Array(4 * e * e).fill(255), row = 8 * e;
    for (let y = 0; y < e; y++) for (let x = 0; x < e; x++) {
      const i = 2 * y * row + 8 * x + 3;
      data[4 * (y * e + x) + 3] = Math.max(e > 1 ? 0 : 128, (from[i] + from[i + 4] + from[i + row] + from[i + row + 4] + 2) >> 2);
    }
    all.push({ data, width: e, height: e });
  }
  return all;
}

/** Gives a part what one material reads of every part of a merged tree: a
 * colour, white where its placements hold it, and a place on the leaf's
 * outline, inside the leaf where the part has none. */
function alike(geometry: BufferGeometry, mask: LeafMask | null | undefined): void {
  const { count } = geometry.getAttribute("position");
  if (!geometry.hasAttribute("color")) geometry.setAttribute("color", new BufferAttribute(new Uint16Array(3 * count).fill(65535), 3, true));
  if (!mask || geometry.hasAttribute("uv")) return;
  let inside = 3;
  for (let i = 3; i < mask.texels.length; i += 4) if (mask.texels[i] > mask.texels[inside]) inside = i;
  const at = inside >> 2, uv = [(at % mask.edge + 0.5) / mask.edge, (Math.floor(at / mask.edge) + 0.5) / mask.edge];
  geometry.setAttribute("uv", new BufferAttribute(Float32Array.from({ length: 2 * count }, (_, i) => uv[i % 2]), 2));
}

/** One place on its blade for every vertex of a mesh. */
function placed(name: string, coords: Float32Array, positions: Float32Array): void {
  if (coords.length * 3 !== positions.length * 2) throw Error(`The ${name}' mesh is malformed: ${coords.length} coordinates for ${positions.length} position floats`);
}

/** Three.js draws a shadow with its own depth materials, which know no
 * bend: a moving mesh casts its shadow through `from`'s bent ones. */
function shadowed(mesh: Object3D, from: Pick<Object3D, "customDepthMaterial" | "customDistanceMaterial">): void {
  mesh.customDepthMaterial = from.customDepthMaterial;
  mesh.customDistanceMaterial = from.customDistanceMaterial;
}

/** Gives `mesh` the limb each of its `count` vertices or placements rides
 * on, as the `aLimbId` its bent material reads. A bend moves a mesh out of
 * the bounds it has at rest, so a moving mesh is never culled by them. */
function ride(
  mesh: Mesh, limbIds: Uint32Array | undefined, count: number,
  Attribute: typeof BufferAttribute | typeof InstancedBufferAttribute,
): void {
  if (limbIds?.length !== count) {
    throw Error(`The ${mesh.name} has ${count} vertices or placements and ${limbIds?.length ?? "no"} limb ids: its motion is of another build`);
  }
  mesh.geometry.setAttribute("aLimbId", new Attribute(limbIds, 1));
  mesh.frustumCulled = false;
}

/** Where each flower's inflorescence sits: at the first rachis from the flower
 * on. All its flowers move about that one point, so their stalks stay joined.
 * None where the flowers have no rachis. */
function seated(leaves: Uint32Array, matrices: ArrayLike<number>): Float32Array | undefined {
  const count = leaves.length / LEAF_WORDS, seats = new Float32Array(3 * count);
  let seat = -1;
  for (let i = count - 1; i >= 0; i--) {
    if (leaves[LEAF_WORDS * i + 2] >>> 31) seat = i;
    if (seat >= 0) for (let k = 0; k < 3; k++) seats[3 * i + k] = matrices[16 * seat + 12 + k];
  }
  return seat < 0 ? undefined : seats;
}

/** Gives every placement of `mesh` what the crown's light reads of it. */
function shaded(mesh: Mesh, kind: number, leaves: Uint32Array, sky: Uint8Array, seed = counted): void {
  mesh.geometry.setAttribute("aShade", shadeOf(leaves.length / LEAF_WORDS, kind, sky, InstancedBufferAttribute, seed));
}

/** Every row the adapter reads, each a finite number, and the variation among them. */
export function rows(m: Rows): Variation {
  const read: (keyof Rows)[] = [
    ...PARTS.flatMap(channels), "barkRoughness", "cuticleGloss", "bloomEyeShare", "transmissionStrength", "thickness", "diffuseTransmission", "leafReflectance", "leafSheen",
    "bladeMottleStrength", "leafBackPubescence", "leafChromaVariation", "marginWidth", "marginRed", "marginGreen", "marginBlue",
    "skyOcclusionStrength", "interiorDarkening", "crownShade", "lightWrap",
    "hueRangeLow", "hueRangeHigh", "brightnessRangeLow", "brightnessRangeHigh",
  ];
  for (const row of read) {
    if (!Number.isFinite(m[row])) throw Error(`Family material row ${row} is not a finite number: ${m[row]}`);
  }
  return { hueLow: m.hueRangeLow, hueHigh: m.hueRangeHigh, brightnessLow: m.brightnessRangeLow, brightnessHigh: m.brightnessRangeHigh };
}

/** One wood chunk as a mesh: its positions, its decoded normals, its 16-bit
 * indices, and each vertex's colour by the age of its bark. */
function wood(chunk: SurfaceChunk, k: number, material: Material, m: Rows): Mesh {
  const name = `Wood chunk ${k}`;
  const vertices = chunk.positions.length / 3;
  if (!Number.isInteger(vertices) || chunk.normals.length !== vertices * 2 || chunk.barkAges.length !== vertices * 2 || chunk.barkChart.length !== vertices * 4) {
    throw Error(`${name} is malformed: ${chunk.positions.length} position floats, ${chunk.normals.length} normal codes, ${chunk.barkAges.length} bark ages and ${chunk.barkChart.length} places on the bark`);
  }
  triangles(name, chunk.indices, vertices);
  const geometry = new BufferGeometry();
  geometry.setAttribute("position", new BufferAttribute(chunk.positions, 3));
  geometry.setAttribute("normal", new BufferAttribute(decodeNormals(chunk.normals), 3));
  const colours = woodColours(chunk.barkAges, rgb(m, "bark"), rgb(m, "mature"), rgb(m, "shoot"));
  geometry.setAttribute("color", new BufferAttribute(colours, 3, true));
  geometry.setAttribute("aBark", new BufferAttribute(chunk.barkChart, 4, true));
  geometry.setAttribute("aShade", shadeOf(vertices, KIND.wood, chunk.skyVisibility, BufferAttribute));
  // WebGL2 always reads 0xffff in a 16-bit index buffer as a primitive
  // restart, and a chunk of 65,536 vertices may index its last vertex.
  const index = chunk.indices.includes(0xffff) ? Uint32Array.from(chunk.indices) : chunk.indices;
  geometry.setIndex(new BufferAttribute(index, 1));
  const mesh = new Mesh(geometry, material);
  mesh.name = `wood ${k}`;
  return mesh;
}

/** One element mesh drawn at every packed placement, each in its own of `colours`. */
function placements(
  name: string, positions: Float32Array, indices: Uint32Array, leaves: Uint32Array,
  reference: LeafReference | null, material: Material, colours: Float32Array, widths?: Float32Array,
): InstancedMesh {
  const vertices = positions.length / 3, count = leaves.length / LEAF_WORDS;
  if (!Number.isInteger(vertices)) throw Error(`The ${name} mesh is malformed: ${positions.length} position floats`);
  if (!Number.isInteger(count)) throw Error(`The ${name} placements are malformed: ${leaves.length} words`);
  if (count && !reference) throw Error(`The ${name} has ${count} placements and no reference box to decode them against`);
  triangles(`The ${name} mesh`, indices, vertices);
  const geometry = new BufferGeometry();
  geometry.setAttribute("position", new BufferAttribute(positions, 3));
  geometry.setIndex(new BufferAttribute(indices, 1));
  geometry.computeVertexNormals();
  const mesh = new InstancedMesh(geometry, material, count);
  mesh.name = name;
  const matrices = mesh.instanceMatrix.array as Float32Array;
  for (let i = 0; i < count; i++) matrices.set(leafTransform(leafWords(leaves, i), reference!), i * 16);
  widths?.forEach((wide, i) => { for (let k = 0; k < 3; k++) matrices[16 * i + k] *= wide; });
  mesh.instanceColor = new InstancedBufferAttribute(colours, 3);
  mesh.computeBoundingBox();
  mesh.computeBoundingSphere();
  return mesh;
}

/** Whole triangles, every index inside the mesh's vertices. */
function triangles(name: string, indices: Uint16Array | Uint32Array, vertices: number): void {
  if (indices.length % 3) throw Error(`${name} is malformed: ${indices.length} indices are not whole triangles`);
  for (let k = 0; k < indices.length; k++) {
    if (indices[k] >= vertices) throw Error(`${name} is malformed: index ${indices[k]} is past its ${vertices} vertices`);
  }
}
