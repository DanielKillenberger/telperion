/* A grown tree as Three.js objects, from `telperion`'s public output alone.
 *
 * The wood is one mesh a chunk on one bark material; the leaves and the
 * flowers are one instanced mesh each, every placement's matrix rebuilt by
 * `leafTransform` and its colour varied by the family's own rows
 * (`./colour`). Only standard materials and instancing are used, so the same
 * group draws under `WebGLRenderer` and `WebGPURenderer`.
 *
 * An output built with `motion` also moves: each mesh carries the limb its
 * vertices or placements ride on, and its material bends them by the limbs'
 * poses (`./bend`), under `WebGLRenderer`. */
import {
  BufferAttribute, BufferGeometry, Color, DataTexture, DoubleSide, Group, InstancedBufferAttribute, InstancedMesh, Mesh, MeshDepthMaterial,
  MeshDistanceMaterial, MeshStandardMaterial, RGBADepthPacking, type Material, type MeshStandardMaterialParameters, type Object3D,
} from "three";
import {
  decodeNormals, deformPoint, LEAF_WORDS, leafTransform, leafWords,
  type Contact, type Family, type LeafReference, type SurfaceChunk, type TreeMotion, type TreeOutput, type Vector,
} from "telperion";
import { bend, poseTexture, type BendUniforms } from "./bend";
import { instanceColours, type Rgb, type Variation } from "./colour";

type Rows = Family["material"];
/** A moving tree's solver and what its materials read of it. */
interface Moving { solver: TreeMotion; uniforms: BendUniforms }

/** The tree's meshes, owning every geometry and material they draw with. */
export class TelperionThreeTree extends Group {
  private disposed = false;
  /** The children this tree added, built or copied, which dispose() detaches. */
  private readonly meshes: Object3D[];
  /** The instanced meshes whose instance buffers this tree frees. */
  private readonly instanced: InstancedMesh[];

  constructor(private readonly parts: Mesh[] = [], private readonly materials: Material[] = [], private moving?: Moving) {
    super();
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

  /** Three.js clones through here. A clone shares this tree's geometries and
   * materials, which this tree frees, and owns the instance buffers Three.js
   * copied for its own instanced meshes. A moving tree's clone is drawn, and
   * casts its shadow, with the same poses and holds no motion of its own. */
  copy(source: Object3D, recursive?: boolean): this {
    const had = this.children.length;
    super.copy(source, recursive);
    const copied = this.children.slice(had);
    copied.forEach((child, k) => shadowed(child, source.children[k]));
    this.meshes.push(...copied);
    for (const child of copied) if (child instanceof InstancedMesh) this.instanced.push(child);
    return this;
  }

  /** Frees every geometry, material, instance buffer and pose texture the
   * tree allocated and removes its meshes; a second call does nothing. */
  dispose(): void {
    if (this.disposed) return;
    this.disposed = true;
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

/** The tree `output` holds, coloured by the `family` it was built from. An
 * output carrying neither wood nor leaves, a malformed buffer or a material
 * row that is not a number is refused by name. */
export function buildThreeTree(output: TreeOutput, family: Family): TelperionThreeTree {
  if (!output.surface && !output.foliage) {
    throw Error("Tree output has neither a surface nor foliage: build it with { surface: true } or { foliage: true }");
  }
  const m = family.material;
  const variation = rows(m);
  const parts: Mesh[] = [], materials: Material[] = [];
  const moving: Moving | undefined = output.motion && {
    solver: output.motion,
    uniforms: { telperionPoses: { value: poseTexture(output.motion.poses().slice()) }, telperionMoving: { value: !output.motion.settled() } },
  };
  const own = <M extends Material>(made: M): M => {
    if (moving) bend(made, moving.uniforms);
    materials.push(made);
    return made;
  };
  const material = (parameters: MeshStandardMaterialParameters) => own(new MeshStandardMaterial(parameters));
  if (output.surface) {
    const bark = material({ color: new Color(m.barkRed, m.barkGreen, m.barkBlue), roughness: m.barkRoughness });
    output.surface.chunks.forEach((chunk, k) => parts.push(wood(chunk, k, bark)));
  }
  const leaf = { side: DoubleSide, roughness: 1 - m.cuticleGloss };
  if (output.foliage) {
    const { positions, indices, leaves, reference } = output.foliage;
    const base: Rgb = [m.leafFrontRed, m.leafFrontGreen, m.leafFrontBlue];
    parts.push(placements("foliage", positions, indices, leaves, reference, material(leaf), base, variation));
    if (moving) ride(parts.at(-1)!, output.foliage.limbIds, leaves.length / LEAF_WORDS, InstancedBufferAttribute);
  }
  if (output.organ) {
    const { positions, indices, leaves, reference } = output.organ;
    const base: Rgb = [m.bloomFrontRed, m.bloomFrontGreen, m.bloomFrontBlue];
    const flowers = material(leaf);
    const mesh = placements("flowers", positions, indices, leaves, reference, flowers, base, variation);
    if (output.organ.development) develop(mesh, flowers, output.organ, m, base);
    parts.push(mesh);
    if (moving) ride(parts.at(-1)!, output.organ.limbIds, leaves.length / LEAF_WORDS, InstancedBufferAttribute);
  }
  if (moving && output.surface) {
    output.surface.chunks.forEach((chunk, k) => ride(parts[k], chunk.limbIds, chunk.positions.length / 3, BufferAttribute));
  }
  if (moving) {
    const shadow = { customDepthMaterial: own(new MeshDepthMaterial({ depthPacking: RGBADepthPacking })), customDistanceMaterial: own(new MeshDistanceMaterial()) };
    for (const part of parts) shadowed(part, shadow);
  }
  return new TelperionThreeTree(parts, materials, moving);
}

/** Relative morph targets work in standard, depth and distance passes.
 * Two scale the petals and skin, one advances the skin pigment. */
function develop(mesh: InstancedMesh, material: MeshStandardMaterial,
  organ: NonNullable<TreeOutput["organ"]>, m: Rows, bloom: Rgb): void {
  const { coords, positions, development } = organ;
  const count = positions.length / 3;
  if (!coords || coords.length !== count * 2 || development?.length !== mesh.count)
    throw Error("Organ development and coordinates must match the flower placements and vertices");
  const leaf = material.roughness;
  const ripe = [m.fruitRed, m.fruitGreen, m.fruitBlue], green = [0.10, 0.24, 0.028];
  if (![...ripe, m.fruitRoughness].every(Number.isFinite)) throw Error("The fruit material must be finite");
  const rgb = new Float32Array(positions.length), uv = new Float32Array(count * 2);
  const targets = () => Array.from({ length: 3 }, () => new BufferAttribute(new Float32Array(positions.length), 3));
  const shape = targets(), pigment = targets();
  for (let i = 0; i < count; i++) {
    const skin = coords[i * 2] === 2;
    uv[i * 2] = skin ? 0.75 : 0.25;
    rgb.set(skin ? green : bloom, i * 3);
    for (let k = 0; k < 3; k++) {
      const at = i * 3 + k;
      shape[skin ? 1 : 0].array[at] = -positions[at];
      if (skin) pigment[2].array[at] = ripe[k] - green[k];
    }
  }
  const g = mesh.geometry;
  g.setAttribute("color", new BufferAttribute(rgb, 3));
  g.setAttribute("uv", new BufferAttribute(uv, 2));
  g.morphTargetsRelative = true;
  g.morphAttributes.position = shape;
  g.morphAttributes.color = pigment;
  mesh.instanceColor = null;
  material.vertexColors = true;
  const roughness = new DataTexture(new Uint8Array([0, Math.round(255 * leaf), 0, 255,
    0, Math.round(255 * m.fruitRoughness), 0, 255]), 2, 1);
  roughness.needsUpdate = true;
  material.roughness = 1;
  material.roughnessMap = roughness;
  material.addEventListener("dispose", () => roughness.dispose());
  const source = new Mesh(g, material);
  for (let i = 0; i < mesh.count; i++) {
    const state = development[i];
    source.morphTargetInfluences = [1 - (state & 255) / 255, 1 - ((state >>> 8) & 255) / 255,
      ((state >>> 16) & 255) / 255];
    mesh.setMorphAt(i, source);
  }
  if (mesh.count === 1) mesh.morphTargetInfluences = source.morphTargetInfluences;
  if (mesh.morphTexture) mesh.morphTexture.needsUpdate = true;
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

/** Every row the adapter reads, each a finite number, and the variation among them. */
function rows(m: Rows): Variation {
  const read: (keyof Rows)[] = [
    "barkRed", "barkGreen", "barkBlue", "barkRoughness", "cuticleGloss",
    "leafFrontRed", "leafFrontGreen", "leafFrontBlue", "bloomFrontRed", "bloomFrontGreen", "bloomFrontBlue",
    "hueRangeLow", "hueRangeHigh", "brightnessRangeLow", "brightnessRangeHigh",
  ];
  for (const row of read) {
    if (!Number.isFinite(m[row])) throw Error(`Family material row ${row} is not a finite number: ${m[row]}`);
  }
  return { hueLow: m.hueRangeLow, hueHigh: m.hueRangeHigh, brightnessLow: m.brightnessRangeLow, brightnessHigh: m.brightnessRangeHigh };
}

/** One wood chunk as a mesh: its positions, its decoded normals, its 16-bit indices. */
function wood(chunk: SurfaceChunk, k: number, material: Material): Mesh {
  const name = `Wood chunk ${k}`;
  const vertices = chunk.positions.length / 3;
  if (!Number.isInteger(vertices) || chunk.normals.length !== vertices * 2) {
    throw Error(`${name} is malformed: ${chunk.positions.length} position floats and ${chunk.normals.length} normal codes`);
  }
  triangles(name, chunk.indices, vertices);
  const geometry = new BufferGeometry();
  geometry.setAttribute("position", new BufferAttribute(chunk.positions, 3));
  geometry.setAttribute("normal", new BufferAttribute(decodeNormals(chunk.normals), 3));
  // WebGL2 always reads 0xffff in a 16-bit index buffer as a primitive
  // restart, and a chunk of 65,536 vertices may index its last vertex.
  const index = chunk.indices.includes(0xffff) ? Uint32Array.from(chunk.indices) : chunk.indices;
  geometry.setIndex(new BufferAttribute(index, 1));
  const mesh = new Mesh(geometry, material);
  mesh.name = `wood ${k}`;
  return mesh;
}

/** One element mesh drawn at every packed placement, each in its own colour. */
function placements(
  name: string, positions: Float32Array, indices: Uint32Array, leaves: Uint32Array,
  reference: LeafReference | null, material: Material, base: Rgb, variation: Variation,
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
  mesh.instanceColor = new InstancedBufferAttribute(instanceColours(count, base, variation), 3);
  mesh.computeBoundingBox();
  mesh.computeBoundingSphere();
  return mesh;
}

/** Whole triangles, every index inside the mesh's vertices. */
function triangles(name: string, indices: Uint16Array | Uint32Array, vertices: number): void {
  if (indices.length % 3) throw Error(`${name} is malformed: ${indices.length} indices are not whole triangles`);
  for (const i of indices) {
    if (i >= vertices) throw Error(`${name} is malformed: index ${i} is past its ${vertices} vertices`);
  }
}
